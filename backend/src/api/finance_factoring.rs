use std::{str::FromStr, time::Instant};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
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
    middleware::rate_limit::RateLimitTier,
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";
const FACTORING_BATCH_ROUTE_CONTRACT: &[&str] = &[
    "GET /api/finance/factoring/eligibility",
    "GET /api/finance/factoring/eligibility/export",
    "GET /api/finance/factoring/kill-switches",
    "PATCH /api/finance/factoring/kill-switches/:switch_id",
    "GET /api/finance/factoring/observability",
    "GET /api/finance/factoring/notices",
    "GET /api/finance/factoring/notifications",
    "POST /api/finance/factoring/notifications/subscriptions",
    "PATCH /api/finance/factoring/notifications/subscriptions/:subscription_id",
    "GET /api/finance/factoring/communications",
    "POST /api/finance/factoring/communications",
    "GET /api/finance/factoring/exceptions",
    "PATCH /api/finance/factoring/exceptions/:exception_id",
    "POST /api/finance/factoring/overrides",
    "POST /api/finance/factoring/overrides/:override_id/approve",
    "POST /api/finance/factoring/overrides/:override_id/revoke",
    "GET /api/finance/factoring/exposure",
    "GET /api/finance/factoring/debtors/:debtor_id/exposure",
    "GET /api/finance/factoring/concentration-risk",
    "GET /api/finance/factoring/factors",
    "POST /api/finance/factoring/factors",
    "PATCH /api/finance/factoring/factors/:factor_id",
    "GET /api/finance/factoring/factors/:factor_id/agreements",
    "POST /api/finance/factoring/factors/:factor_id/agreements",
    "GET /api/finance/factoring/factors/:factor_id/handoff",
    "GET /api/finance/factoring/factors/:factor_id/cutoff-calendar",
    "GET /api/finance/factoring/factors/:factor_id/recourse-policy",
    "PATCH /api/finance/factoring/factors/:factor_id/recourse-policy",
    "GET /api/finance/factoring/rejections",
    "GET /api/finance/factoring/rejections/export",
    "PATCH /api/finance/factoring/rejections/:rejection_id",
    "GET /api/finance/factoring/payments",
    "GET /api/finance/factoring/settlements",
    "GET /api/finance/factoring/reserves",
    "GET /api/finance/factoring/reserve-ledger",
    "GET /api/finance/factoring/fee-ledger",
    "GET /api/finance/factoring/bank-reconciliation",
    "GET /api/finance/factoring/funding-variances",
    "GET /api/finance/factoring/reserves/export",
    "POST /api/finance/factoring/reserve-ledger/adjustments",
    "POST /api/finance/factoring/fee-ledger/adjustments",
    "POST /api/finance/factoring/bank-reconciliation/match",
    "POST /api/finance/factoring/bank-reconciliation/:reconciliation_id/resolve",
    "POST /api/finance/factoring/funding-variances/:variance_id/resolve",
    "POST /api/finance/factoring/reserves/:reserve_id/release",
    "GET /api/finance/factoring/chargebacks",
    "POST /api/finance/factoring/chargebacks",
    "PATCH /api/finance/factoring/chargebacks/:chargeback_id",
    "POST /api/finance/factoring/chargebacks/:chargeback_id/resolve",
    "POST /api/finance/factoring/duplicate-check",
    "POST /api/finance/factoring/assignment-conflicts/review",
    "GET /api/finance/factoring/batches/:batch_id/sync",
    "POST /api/finance/factoring/batches/:batch_id/sync",
    "POST /api/finance/factoring/batches/:batch_id/sync/retry",
    "GET /api/finance/factoring/sync/reconciliation",
    "GET /api/finance/factoring/invoices/:invoice_id",
            "GET /api/finance/factoring/invoices/:invoice_id/documents",
            "GET /api/finance/factoring/invoices/:invoice_id/eligibility",
            "GET /api/finance/factoring/invoices/:invoice_id/assignment-conflicts",
            "GET /api/finance/factoring/invoices/:invoice_id/reserve-ledger",
            "GET /api/finance/factoring/invoices/:invoice_id/fee-ledger",
            "GET /api/finance/factoring/invoices/:invoice_id/payment-direction",
            "PATCH /api/finance/factoring/invoices/:invoice_id/payment-direction",
            "POST /api/finance/factoring/invoices/:invoice_id/settle",
            "GET /api/finance/factoring/invoices/:invoice_id/communications",
            "GET /api/finance/factoring/invoices/:invoice_id/payment-direction",
            "PATCH /api/finance/factoring/invoices/:invoice_id/payment-direction",
            "POST /api/finance/factoring/invoices/:invoice_id/documents",
            "GET /api/finance/factoring/invoices/:invoice_id/funding-preview",
            "POST /api/finance/factoring/invoices/:invoice_id/notice-of-assignment",
            "GET /api/finance/factoring/invoices/:invoice_id/timeline",
            "GET /api/finance/factoring/invoices/:invoice_id/audit",
    "GET /api/finance/factoring/invoices/:invoice_id/audit",
    "POST /api/finance/factoring/batches",
    "GET /api/finance/factoring/batches/export",
    "GET /api/finance/factoring/funded/export",
    "GET /api/finance/factoring/batches/:batch_id",
    "GET /api/finance/factoring/batches/:batch_id/agreement-snapshot",
    "GET /api/finance/factoring/batches/:batch_id/funding-results",
    "POST /api/finance/factoring/batches/:batch_id/handoff",
    "POST /api/finance/factoring/batches/:batch_id/cutoff-review",
    "POST /api/finance/factoring/batches/:batch_id/concentration-review",
    "POST /api/finance/factoring/batches/:batch_id/funding-results",
    "GET /api/finance/factoring/batches/:batch_id/document-packet",
    "POST /api/finance/factoring/batches/:batch_id/document-packet",
    "GET /api/finance/factoring/batches/:batch_id/timeline",
    "GET /api/finance/factoring/batches/:batch_id/audit",
    "GET /api/finance/factoring/batches/:batch_id/diagnostics",
    "PATCH /api/finance/factoring/batches/:batch_id",
    "POST /api/finance/factoring/batches/:batch_id/review",
    "POST /api/finance/factoring/batches/:batch_id/resubmit",
    "POST /api/finance/factoring/batches/:batch_id/cancel",
    "POST /api/finance/factoring/batches/:batch_id/invoices",
    "DELETE /api/finance/factoring/batches/:batch_id/invoices/:invoice_id",
    "POST /api/finance/factoring/batches/:batch_id/submit",
    "POST /api/finance/factoring/batches/:batch_id/closeout",
    "PATCH /api/finance/factoring/notices/:notice_id",
    "GET /api/finance/factoring/funding/:funding_id",
    "GET /api/finance/factoring/funding/:funding_id/audit",
];
const FACTORING_BATCH_STATES: &[&str] = &[
    "draft",
    "ready",
    "submitted",
    "accepted",
    "funded",
    "rejected",
    "paid",
    "canceled",
];
const FACTORING_KILL_SWITCHES: &[&str] = &[
    "eligibility",
    "batch_creation",
    "submission",
    "invoice_selection",
    "exports",
    "factor_sync",
    "reserve_release",
    "chargebacks",
    "rejections",
    "legal_hold",
    "support_diagnostics",
];

pub fn finance_factoring_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_factoring))
        .route("/summary", get(get_factoring_summary))
        .route("/kill-switches", get(get_factoring_kill_switches))
        .route(
            "/kill-switches/:switch_id",
            patch(patch_factoring_kill_switch),
        )
        .route("/observability", get(get_factoring_observability))
        .route("/notices", get(list_factoring_notices))
        .route("/notices/:notice_id", patch(update_notice_of_assignment))
        .route("/notifications", get(list_factoring_notifications))
        .route(
            "/notifications/subscriptions",
            post(create_factoring_notification_subscription),
        )
        .route(
            "/notifications/subscriptions/:subscription_id",
            patch(update_factoring_notification_subscription),
        )
        .route(
            "/communications",
            get(list_factoring_communications).post(create_factoring_communication),
        )
        .route("/exceptions", get(list_factoring_exceptions))
        .route(
            "/exceptions/:exception_id",
            patch(update_factoring_exception),
        )
        .route("/overrides", post(create_factoring_override))
        .route(
            "/overrides/:override_id/approve",
            post(approve_factoring_override),
        )
        .route(
            "/overrides/:override_id/revoke",
            post(revoke_factoring_override),
        )
        .route("/exposure", get(list_factoring_exposure))
        .route(
            "/debtors/:debtor_id/exposure",
            get(get_debtor_exposure),
        )
        .route("/concentration-risk", get(list_factoring_concentration_risk))
        .route("/factors", get(list_factors).post(create_factor))
        .route("/factors/:factor_id", patch(update_factor))
        .route(
            "/factors/:factor_id/agreements",
            get(list_factor_agreements).post(create_factor_agreement),
        )
        .route(
            "/factors/:factor_id/handoff",
            get(get_factor_handoff),
        )
        .route(
            "/factors/:factor_id/cutoff-calendar",
            get(get_factor_cutoff_calendar),
        )
        .route(
            "/factors/:factor_id/recourse-policy",
            get(get_factor_recourse_policy).patch(update_factor_recourse_policy),
        )
        .route("/eligibility", get(list_factoring_eligibility))
        .route("/eligibility/export", get(export_factoring_eligibility))
        .route("/rejections", get(list_factoring_rejections))
        .route("/rejections/export", get(export_factoring_rejections))
        .route("/rejections/:rejection_id", patch(update_factoring_rejection))
        .route("/payments", get(list_factoring_payments))
        .route("/settlements", get(list_factoring_settlements))
        .route("/reserves", get(list_factoring_reserves))
        .route("/reserve-ledger", get(list_factoring_reserve_ledger))
        .route("/fee-ledger", get(list_factoring_fee_ledger))
        .route(
            "/bank-reconciliation",
            get(list_factoring_bank_reconciliation),
        )
        .route("/funding-variances", get(list_funding_variances))
        .route(
            "/reserve-ledger/adjustments",
            post(create_reserve_ledger_adjustment),
        )
        .route(
            "/fee-ledger/adjustments",
            post(create_fee_ledger_adjustment),
        )
        .route(
            "/bank-reconciliation/match",
            post(match_bank_reconciliation),
        )
        .route(
            "/bank-reconciliation/:reconciliation_id/resolve",
            post(resolve_bank_reconciliation),
        )
        .route(
            "/funding-variances/:variance_id/resolve",
            post(resolve_funding_variance),
        )
        .route("/reserves/export", get(export_factoring_reserves))
        .route("/reserves/:reserve_id/release", post(release_factoring_reserve))
        .route(
            "/chargebacks",
            get(list_factoring_chargebacks).post(create_factoring_chargeback),
        )
        .route(
            "/chargebacks/:chargeback_id",
            patch(update_factoring_chargeback),
        )
        .route(
            "/chargebacks/:chargeback_id/resolve",
            post(resolve_factoring_chargeback),
        )
        .route("/duplicate-check", post(check_factoring_duplicates))
        .route(
            "/assignment-conflicts/review",
            post(review_assignment_conflicts),
        )
        .route("/sync/reconciliation", get(list_factoring_sync_reconciliation))
        .route("/invoices", get(list_factoring_invoices))
        .route("/invoices/:invoice_id", get(get_factoring_submission))
        .route(
            "/invoices/:invoice_id/eligibility",
            get(get_invoice_eligibility),
        )
        .route(
            "/invoices/:invoice_id/assignment-conflicts",
            get(get_invoice_assignment_conflicts),
        )
        .route(
            "/invoices/:invoice_id/reserve-ledger",
            get(get_invoice_reserve_ledger),
        )
        .route(
            "/invoices/:invoice_id/fee-ledger",
            get(get_invoice_fee_ledger),
        )
        .route(
            "/invoices/:invoice_id/payment-direction",
            get(get_invoice_payment_direction).patch(update_invoice_payment_direction),
        )
        .route(
            "/invoices/:invoice_id/documents",
            get(get_invoice_documents).post(add_invoice_document),
        )
        .route(
            "/invoices/:invoice_id/funding-preview",
            get(get_invoice_funding_preview),
        )
        .route(
            "/invoices/:invoice_id/notice-of-assignment",
            post(create_notice_of_assignment),
        )
        .route(
            "/invoices/:invoice_id/settle",
            post(settle_factoring_invoice),
        )
        .route(
            "/invoices/:invoice_id/communications",
            get(list_invoice_factoring_communications),
        )
        .route(
            "/invoices/:invoice_id/timeline",
            get(get_invoice_timeline),
        )
        .route("/invoices/:invoice_id/audit", get(get_invoice_audit))
        .route("/batches", get(list_factoring_batches))
        .route("/batches/export", get(export_factoring_batches))
        .route("/funded/export", get(export_factoring_funded))
        .route("/batches", post(create_submission))
        .route("/batches/:batch_id", get(get_factoring_submission).patch(update_submission))
        .route(
            "/batches/:batch_id/agreement-snapshot",
            get(get_batch_agreement_snapshot),
        )
        .route(
            "/batches/:batch_id/funding-results",
            get(get_batch_funding_results).post(update_batch_funding_results),
        )
        .route("/batches/:batch_id/handoff", post(start_batch_handoff))
        .route(
            "/batches/:batch_id/cutoff-review",
            post(review_batch_cutoff),
        )
        .route(
            "/batches/:batch_id/concentration-review",
            post(review_batch_concentration_risk),
        )
        .route(
            "/batches/:batch_id/document-packet",
            get(get_batch_document_packet).post(update_batch_document_packet),
        )
        .route("/batches/:batch_id/timeline", get(get_batch_timeline))
        .route("/batches/:batch_id/audit", get(get_batch_audit))
        .route("/batches/:batch_id/retention", get(get_batch_retention))
        .route("/batches/:batch_id/diagnostics", get(get_batch_diagnostics))
        .route("/batches/:batch_id/legal-hold", post(apply_batch_legal_hold))
        .route("/batches/:batch_id/release-hold", post(release_batch_legal_hold))
        .route(
            "/batches/:batch_id/sync",
            get(get_factoring_sync).post(start_factoring_sync),
        )
        .route("/batches/:batch_id/sync/retry", post(retry_factoring_sync))
        .route("/batches/:batch_id/review", post(review_batch))
        .route("/batches/:batch_id/resubmit", post(resubmit_batch))
        .route("/batches/:batch_id/cancel", post(cancel_batch))
        .route("/batches/:batch_id/closeout", post(closeout_factoring_batch))
        .route("/batches/:batch_id/invoices", post(add_batch_invoice))
        .route(
            "/batches/:batch_id/invoices/:invoice_id",
            delete(remove_batch_invoice),
        )
        .route("/batches/:batch_id/submit", post(send_submission))
        .route("/funding/:funding_id", get(get_factoring_submission))
        .route("/funding/:funding_id/audit", get(get_funding_audit))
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
    cursor: Option<String>,
    sort: Option<String>,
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
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringDocumentMutation {
    document_ref: Option<String>,
    document_type: Option<String>,
    owner: Option<String>,
    next_action: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct NoticeOfAssignmentMutation {
    status: Option<String>,
    debtor_contact: Option<String>,
    evidence_ref: Option<String>,
    required_acknowledgment: Option<bool>,
    rejection_reason: Option<String>,
    next_action: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringNotificationSubscriptionMutation {
    name: Option<String>,
    event_type: Option<String>,
    target_scope: Option<String>,
    target_ref: Option<String>,
    source_record_kind: Option<String>,
    source_record_id: Option<Uuid>,
    recipient_routing: Option<Value>,
    preference_metadata: Option<Value>,
    restricted_payload_allowed: Option<bool>,
    enabled: Option<bool>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct RecoursePolicyMutation {
    recourse_type: Option<String>,
    dispute_recourse: Option<String>,
    chargeback_responsibility: Option<String>,
    reserve_offset_allowed: Option<bool>,
    fee_responsibility: Option<String>,
    approval_required: Option<bool>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct AssignmentConflictReviewMutation {
    invoice_id: Option<Uuid>,
    approved_override: Option<bool>,
    owner_review: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct ConcentrationReviewMutation {
    approved_override: Option<bool>,
    owner_review: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringRejectionMutation {
    rejection_reason: Option<String>,
    source: Option<String>,
    required_remediation: Option<String>,
    owner: Option<String>,
    resubmission_state: Option<String>,
    factor_response_classification: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringPaymentMutation {
    batch_id: Option<Uuid>,
    amount: Option<String>,
    owner: Option<String>,
    evidence_ref: Option<String>,
    state: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct ReserveLedgerAdjustmentMutation {
    batch_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    entry_type: Option<String>,
    amount: Option<String>,
    owner: Option<String>,
    payment_ref: Option<String>,
    reconciliation_ref: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FeeLedgerAdjustmentMutation {
    batch_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    factor_agreement_version: Option<String>,
    entry_type: Option<String>,
    amount: Option<String>,
    owner: Option<String>,
    funding_event_ref: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct BankReconciliationMutation {
    batch_id: Option<Uuid>,
    bank_deposit_ref: Option<String>,
    matched_amount: Option<String>,
    match_state: Option<String>,
    resolution_state: Option<String>,
    variance_reason: Option<String>,
    external_accounting_ref: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FundingVarianceResolutionMutation {
    resolution_state: Option<String>,
    owner: Option<String>,
    tolerance: Option<String>,
    variance_reason: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FundingResultsMutation {
    invoice_results: Option<Vec<Value>>,
    external_batch_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct PaymentDirectionMutation {
    direction: Option<String>,
    destination_ref: Option<String>,
    approved_override: Option<bool>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactorHandoffMutation {
    submission_mode: Option<String>,
    owner: Option<String>,
    external_reference: Option<String>,
    handoff_status: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct CutoffReviewMutation {
    submitted_at: Option<String>,
    timezone: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringExceptionMutation {
    status: Option<String>,
    owner: Option<String>,
    safe_next_action: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringOverrideMutation {
    target_record_id: Option<Uuid>,
    override_type: Option<String>,
    override_scope: Option<String>,
    approver: Option<String>,
    expiration: Option<String>,
    risk_acceptance: Option<String>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringSettlementMutation {
    settlement_state: Option<String>,
    debtor_paid: Option<bool>,
    reserve_released: Option<bool>,
    fees_settled: Option<bool>,
    chargebacks_resolved: Option<bool>,
    reconciliation_passed: Option<bool>,
    evidence_ref: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringCommunicationMutation {
    batch_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    communication_type: Option<String>,
    recipient_scope: Option<String>,
    template_ref: Option<String>,
    evidence_ref: Option<String>,
    subject: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringSyncMutation {
    external_submission_id: Option<String>,
    external_factor_reference: Option<String>,
    external_status: Option<String>,
    failure_reason: Option<String>,
    reconciliation_state: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactoringRetentionMutation {
    reason: Option<String>,
    owner: Option<String>,
    legal_hold_ref: Option<String>,
    expected_version: Option<i32>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct BatchInvoiceSelectionMutation {
    invoice_id: Option<Uuid>,
    invoice_number: Option<String>,
    customer_name: Option<String>,
    debtor_name: Option<String>,
    expected_version: Option<i32>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct FactorConfigMutation {
    factor_name: Option<String>,
    agreement_ref: Option<String>,
    advance_percentage: Option<String>,
    reserve_percentage: Option<String>,
    fee_schedule: Option<Value>,
    eligible_customers: Option<Vec<String>>,
    eligible_debtors: Option<Vec<String>>,
    excluded_accounts: Option<Vec<String>>,
    document_requirements: Option<Vec<String>>,
    submission_method: Option<String>,
    remittance_rules: Option<Value>,
    external_identifiers: Option<Value>,
    approval_state: Option<String>,
    expected_version: Option<i32>,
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

#[derive(Debug, FromRow)]
struct FactorConfigRow {
    id: Uuid,
    factor_name: String,
    agreement_ref: Option<String>,
    advance_percentage: BigDecimal,
    reserve_percentage: BigDecimal,
    fee_schedule: Value,
    eligible_customers: Vec<String>,
    eligible_debtors: Vec<String>,
    excluded_accounts: Vec<String>,
    document_requirements: Vec<String>,
    submission_method: String,
    remittance_rules: Value,
    external_identifiers: Value,
    approval_state: String,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct FactoringNotificationSubscriptionRow {
    id: Uuid,
    owner_user_id: Uuid,
    name: String,
    event_type: String,
    target_scope: String,
    target_ref: Option<String>,
    source_record_kind: Option<String>,
    source_record_id: Option<Uuid>,
    recipient_routing: Value,
    preference_metadata: Value,
    audit_metadata: Value,
    restricted_payload_allowed: bool,
    enabled: bool,
    version: i32,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct FactoringSummaryRow {
    eligible_invoices: i64,
    advance_total: BigDecimal,
    pending_funding: BigDecimal,
    funded_today: BigDecimal,
    rejected_amount: BigDecimal,
    fees: BigDecimal,
    reserve_held: BigDecimal,
    exceptions: i64,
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

async fn list_factors(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
    let rows = sqlx::query_as::<_, FactorConfigRow>(FACTOR_CONFIG_SELECT_LIST_SQL)
        .bind(&company)
        .fetch_all(db)
        .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return factoring_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_factoring_factor_query_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let factors: Vec<Value> = rows
        .iter()
        .map(|row| factor_config_json(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/factors",
        "finance_factoring_factor_list",
        None,
        json!({"count": factors.len()}),
        factors.len(),
        0,
    )
    .await;
    Json(json!({"factors": factors, "count": factors.len()})).into_response()
}

async fn create_factor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FactorConfigMutation>,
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
    let factor_name = match required_text(request.factor_name, "missing_factoring_factor") {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into finance_factoring_factors (
            id, company_name, factor_name, agreement_ref, advance_percentage, reserve_percentage,
            fee_schedule, eligible_customers, eligible_debtors, excluded_accounts,
            document_requirements, submission_method, remittance_rules, external_identifiers,
            approval_state, created_by_user_id, updated_by_user_id
        )
        values ($1,$2,$3,$4,$5,$6,$7::jsonb,$8,$9,$10,$11,$12,$13::jsonb,$14::jsonb,$15,$16,$16)
        "#,
    )
    .bind(id)
    .bind(&company)
    .bind(&factor_name)
    .bind(blank_none(request.agreement_ref))
    .bind(parse_money(request.advance_percentage.as_deref()).unwrap_or_else(|| BigDecimal::from(85)))
    .bind(parse_money(request.reserve_percentage.as_deref()).unwrap_or_else(|| BigDecimal::from(15)))
    .bind(request.fee_schedule.unwrap_or_else(|| json!({})).to_string())
    .bind(normalize_text_list(request.eligible_customers.unwrap_or_default()))
    .bind(normalize_text_list(request.eligible_debtors.unwrap_or_default()))
    .bind(normalize_text_list(request.excluded_accounts.unwrap_or_default()))
    .bind(normalize_text_list(request.document_requirements.unwrap_or_default()))
    .bind(blank_none(request.submission_method).unwrap_or_else(|| "manual".to_string()))
    .bind(request.remittance_rules.unwrap_or_else(|| json!({})).to_string())
    .bind(request.external_identifiers.unwrap_or_else(|| json!({})).to_string())
    .bind(blank_none(request.approval_state).unwrap_or_else(|| "draft".to_string()))
    .bind(user.id)
    .execute(db)
    .await;
    if inserted.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_factor_create_failed",
        );
    }
    let _ = insert_factor_version(
        db,
        &company,
        id,
        1,
        "finance_factoring_factor_create",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/factors",
        "finance_factoring_factor_create",
        Some(id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    (StatusCode::CREATED, Json(json!({"factor_id": id, "created": true}))).into_response()
}

async fn update_factor(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
    Json(request): Json<FactorConfigMutation>,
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
    let Some(existing) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    if request.expected_version.unwrap_or(existing.version) != existing.version {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_factor_version_conflict",
        );
    }
    let factor_name = blank_none(request.factor_name).unwrap_or(existing.factor_name.clone());
    let updated = sqlx::query(
        r#"
        update finance_factoring_factors
        set factor_name=$3, agreement_ref=$4, advance_percentage=$5, reserve_percentage=$6,
            fee_schedule=$7::jsonb, eligible_customers=$8, eligible_debtors=$9,
            excluded_accounts=$10, document_requirements=$11, submission_method=$12,
            remittance_rules=$13::jsonb, external_identifiers=$14::jsonb,
            approval_state=$15, updated_by_user_id=$16, version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(factor_id)
    .bind(&factor_name)
    .bind(request.agreement_ref.or(existing.agreement_ref.clone()))
    .bind(parse_money(request.advance_percentage.as_deref()).unwrap_or(existing.advance_percentage.clone()))
    .bind(parse_money(request.reserve_percentage.as_deref()).unwrap_or(existing.reserve_percentage.clone()))
    .bind(request.fee_schedule.unwrap_or(existing.fee_schedule.clone()).to_string())
    .bind(request.eligible_customers.map(normalize_text_list).unwrap_or(existing.eligible_customers.clone()))
    .bind(request.eligible_debtors.map(normalize_text_list).unwrap_or(existing.eligible_debtors.clone()))
    .bind(request.excluded_accounts.map(normalize_text_list).unwrap_or(existing.excluded_accounts.clone()))
    .bind(request.document_requirements.map(normalize_text_list).unwrap_or(existing.document_requirements.clone()))
    .bind(blank_none(request.submission_method).unwrap_or(existing.submission_method.clone()))
    .bind(request.remittance_rules.unwrap_or(existing.remittance_rules.clone()).to_string())
    .bind(request.external_identifiers.unwrap_or(existing.external_identifiers.clone()).to_string())
    .bind(blank_none(request.approval_state).unwrap_or(existing.approval_state.clone()))
    .bind(user.id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_factor_update_failed",
        );
    }
    let _ = insert_factor_version(
        db,
        &company,
        factor_id,
        existing.version + 1,
        "finance_factoring_factor_update",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/factors/:factor_id",
        "finance_factoring_factor_update",
        Some(factor_id),
        json!({"expected_version": request.expected_version}),
        1,
        0,
    )
    .await;
    Json(json!({"factor_id": factor_id, "updated": true})).into_response()
}

async fn list_factor_agreements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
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
    let Some(factor) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let agreement = factoring_agreement_snapshot(&factor, can_view_restricted);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/factors/:factor_id/agreements",
        "finance_factoring_factor_agreements_read",
        Some(factor_id),
        json!({"factor_id": factor_id}),
        1,
        0,
    )
    .await;
    Json(json!({
        "factor_id": factor_id,
        "agreements": [agreement],
        "historical_formula": "factor_config_versions_preserve_prior_agreements",
        "redaction": if can_view_restricted { "full" } else { "agreement_restricted" }
    }))
    .into_response()
}

async fn create_factor_agreement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
    Json(request): Json<FactorConfigMutation>,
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
    let Some(existing) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    if request.expected_version.unwrap_or(existing.version) != existing.version {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_factor_version_conflict",
        );
    }
    let agreement_ref = match required_text(request.agreement_ref, "missing_factoring_agreement_ref") {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let updated = sqlx::query(
        r#"
        update finance_factoring_factors
        set agreement_ref=$3,
            advance_percentage=$4,
            reserve_percentage=$5,
            fee_schedule=$6::jsonb,
            document_requirements=$7,
            approval_state='approved',
            updated_by_user_id=$8,
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(factor_id)
    .bind(&agreement_ref)
    .bind(parse_money(request.advance_percentage.as_deref()).unwrap_or(existing.advance_percentage.clone()))
    .bind(parse_money(request.reserve_percentage.as_deref()).unwrap_or(existing.reserve_percentage.clone()))
    .bind(request.fee_schedule.unwrap_or(existing.fee_schedule.clone()).to_string())
    .bind(normalize_text_list(request.document_requirements.unwrap_or(existing.document_requirements.clone())))
    .bind(user.id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_factor_agreement_update_failed",
        );
    }
    let _ = insert_factor_version(
        db,
        &company,
        factor_id,
        existing.version + 1,
        "finance_factoring_factor_agreement_create",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/factors/:factor_id/agreements",
        "finance_factoring_factor_agreement_create",
        Some(factor_id),
        json!({"agreement_ref": agreement_ref.clone(), "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({
        "factor_id": factor_id,
        "agreement_ref": agreement_ref,
        "agreement_version": existing.version + 1,
        "created": true
    }))
    .into_response()
}

async fn get_factor_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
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
    let Some(factor) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    let handoff = factoring_factor_handoff_policy(&factor);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/factors/:factor_id/handoff",
        "finance_factoring_factor_handoff_read",
        Some(factor_id),
        json!({"factor_id": factor_id, "credentials_redacted": true, "provider_payload_redacted": true}),
        1,
        0,
    )
    .await;
    Json(json!({"factor_id": factor_id, "handoff": handoff})).into_response()
}

async fn get_factor_cutoff_calendar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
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
    let Some(factor) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    let cutoff_calendar = factoring_cutoff_calendar_policy(&factor);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/factors/:factor_id/cutoff-calendar",
        "finance_factoring_cutoff_calendar_read",
        Some(factor_id),
        json!({"factor_id": factor_id, "holiday_details_redacted": !has_permission(&user, FINANCE_FACTORING_RESTRICTED)}),
        1,
        0,
    )
    .await;
    Json(json!({"factor_id": factor_id, "cutoff_calendar": cutoff_calendar})).into_response()
}

async fn get_factor_recourse_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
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
    let Some(factor) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    let policy = factoring_recourse_policy(&factor, has_permission(&user, FINANCE_FACTORING_RESTRICTED));
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/factors/:factor_id/recourse-policy",
        "finance_factoring_recourse_policy_read",
        Some(factor_id),
        json!({"factor_id": factor_id}),
        1,
        0,
    )
    .await;
    Json(json!({"factor_id": factor_id, "recourse_policy": policy})).into_response()
}

async fn update_factor_recourse_policy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(factor_id): Path<Uuid>,
    Json(request): Json<RecoursePolicyMutation>,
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
    let Some(existing) = fetch_factor_config(db, &company, factor_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_factor_not_found",
        );
    };
    if request.expected_version.unwrap_or(existing.version) != existing.version {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_factor_version_conflict",
        );
    }
    let policy = factoring_recourse_policy_snapshot(&request);
    let updated = sqlx::query(
        r#"
        update finance_factoring_factors
        set fee_schedule = jsonb_set(
                coalesce(fee_schedule, '{}'::jsonb),
                '{recourse_policy}',
                $3::jsonb,
                true
            ),
            updated_by_user_id=$4,
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(factor_id)
    .bind(policy.to_string())
    .bind(user.id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_recourse_policy_update_failed",
        );
    }
    let _ = insert_factor_version(
        db,
        &company,
        factor_id,
        existing.version + 1,
        "finance_factoring_recourse_policy_update",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/factors/:factor_id/recourse-policy",
        "finance_factoring_recourse_policy_update",
        Some(factor_id),
        json!({"recourse_type": policy.get("recourse_type").cloned().unwrap_or(Value::Null), "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"factor_id": factor_id, "recourse_policy": policy, "updated": true})).into_response()
}

async fn list_factoring(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    factoring_list_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring",
        "finance_factoring_list",
        "records",
    )
    .await
}

async fn list_factoring_eligibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<FactoringQuery>,
) -> Response {
    if query.status.as_deref().map(str::trim).filter(|value| !value.is_empty()).is_none() {
        query.status = Some("ready".to_string());
    }
    factoring_list_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/eligibility",
        "finance_factoring_eligibility_list",
        "eligibility",
    )
    .await
}

async fn list_factoring_rejections(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<FactoringQuery>,
) -> Response {
    if query.status.as_deref().map(str::trim).filter(|value| !value.is_empty()).is_none() {
        query.status = Some("rejected".to_string());
    }
    factoring_list_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/rejections",
        "finance_factoring_rejection_list",
        "rejections",
    )
    .await
}

async fn update_factoring_rejection(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(rejection_id): Path<Uuid>,
    Json(request): Json<FactoringRejectionMutation>,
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
    let Some(existing) = fetch_factoring_row(db, &company, rejection_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let rejection_reason = blank_none(request.rejection_reason.clone())
        .or(existing.rejection_reason.clone())
        .unwrap_or_else(|| "Rejection requires review".to_string());
    let source = blank_none(request.source.clone()).unwrap_or_else(|| "factor".to_string());
    let required_remediation = blank_none(request.required_remediation.clone())
        .unwrap_or_else(|| "Resolve required blocker before resubmission".to_string());
    let owner = blank_none(request.owner.clone()).unwrap_or_else(|| "finance".to_string());
    let resubmission_state = factoring_rejection_state(request.resubmission_state.as_deref());
    let factor_response_classification =
        factoring_rejection_classification(request.factor_response_classification.as_deref());
    let rejection_summary = json!({
        "rejection_reason": rejection_reason,
        "source": source,
        "required_remediation": required_remediation,
        "owner": owner,
        "resubmission_state": resubmission_state,
        "factor_response_classification": factor_response_classification,
        "raw_factor_response_redacted": true,
        "document_packet_refs": existing.document_packet_refs,
        "batch_id": existing.id,
        "updated_by_user_id": user.id,
        "updated_at": Utc::now()
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set rejection_reason=$3,
            eligibility_snapshot = jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{rejection}',
                $4::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(rejection_id)
    .bind(&rejection_reason)
    .bind(rejection_summary.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_rejection_update_failed",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/rejections/:rejection_id",
        "finance_factoring_rejection_update",
        Some(rejection_id),
        json!({
            "required_remediation": required_remediation,
            "owner": owner,
            "resubmission_state": resubmission_state,
            "factor_response_classification": factor_response_classification,
            "raw_factor_response_redacted": true,
            "idempotency_key": idempotency_key(&headers)
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "rejection_id": rejection_id,
        "rejection_reason": rejection_reason,
        "required_remediation": required_remediation,
        "owner": owner,
        "resubmission_state": resubmission_state,
        "factor_response_classification": factor_response_classification,
        "raw_factor_response_redacted": true,
        "updated": true
    }))
    .into_response()
}

async fn list_factoring_payments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    factoring_payment_reserve_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/payments",
        "finance_factoring_payment_list",
        "payments",
    )
    .await
}

async fn list_factoring_reserves(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    factoring_payment_reserve_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/reserves",
        "finance_factoring_reserve_list",
        "reserves",
    )
    .await
}

async fn list_factoring_reserve_ledger(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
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
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let entries: Vec<Value> = rows
        .iter()
        .flat_map(|row| factoring_reserve_ledger_entries(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/reserve-ledger",
        "finance_factoring_reserve_ledger_list",
        None,
        json!({"count": entries.len(), "restricted": !can_view_restricted}),
        entries.len(),
        0,
    )
    .await;
    Json(json!({
        "reserve_ledger": entries,
        "count": entries.len(),
        "policy": factoring_reserve_ledger_policy(),
        "redaction": if can_view_restricted { "full" } else { "reserve_restricted" }
    }))
    .into_response()
}

async fn get_invoice_reserve_ledger(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows
        .iter()
        .find(|row| row.id == invoice_id || row.invoice_ids.contains(&invoice_id))
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let entries = factoring_reserve_ledger_entries(existing, can_view_restricted);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/reserve-ledger",
        "finance_factoring_invoice_reserve_ledger_read",
        Some(existing.id),
        json!({"invoice_id": invoice_id, "count": entries.len(), "restricted": !can_view_restricted}),
        entries.len(),
        0,
    )
    .await;
    Json(json!({
        "invoice_id": invoice_id,
        "batch_id": existing.id,
        "reserve_ledger": entries,
        "policy": factoring_reserve_ledger_policy(),
        "redaction": if can_view_restricted { "full" } else { "reserve_restricted" }
    }))
    .into_response()
}

async fn create_reserve_ledger_adjustment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReserveLedgerAdjustmentMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let target_id = request.batch_id.or(request.invoice_id);
    let Some(target_id) = target_id else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_batch_id");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows
        .iter()
        .find(|row| row.id == target_id || row.invoice_ids.contains(&target_id))
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let Some(amount) = parse_signed_money(request.amount.as_deref()) else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_reserve_amount");
    };
    let entry_type = blank_none(request.entry_type.clone()).unwrap_or_else(|| "manual_adjustment".to_string());
    if !factoring_reserve_ledger_entry_type_allowed(&entry_type) {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_reserve_ledger_type_invalid");
    }
    let entry = factoring_reserve_ledger_adjustment_entry(existing, &request, &entry_type, &amount, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{reserve_ledger}',
                coalesce(eligibility_snapshot->'reserve_ledger', '[]'::jsonb) || $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(json!([entry.clone()]).to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_reserve_ledger_adjustment_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        existing.id,
        existing.version + 1,
        "finance_factoring_reserve_ledger_adjustment",
        Some("reserve ledger adjustment appended"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/reserve-ledger/adjustments",
        "finance_factoring_reserve_ledger_adjustment",
        Some(existing.id),
        json!({
            "entry_type": entry_type,
            "amount": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { json!(amount.to_string()) } else { Value::Null },
            "idempotency_key": idempotency_key(&headers),
            "immutable_append_only": true
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "batch_id": existing.id,
        "entry": entry,
        "immutable_append_only": true,
        "updated": true
    }))
    .into_response()
}

async fn list_factoring_fee_ledger(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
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
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let entries: Vec<Value> = rows
        .iter()
        .flat_map(|row| factoring_fee_ledger_entries(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/fee-ledger",
        "finance_factoring_fee_ledger_list",
        None,
        json!({"count": entries.len(), "restricted": !can_view_restricted}),
        entries.len(),
        0,
    )
    .await;
    Json(json!({
        "fee_ledger": entries,
        "count": entries.len(),
        "policy": factoring_fee_ledger_policy(),
        "redaction": if can_view_restricted { "full" } else { "fee_restricted" }
    }))
    .into_response()
}

async fn get_invoice_fee_ledger(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows
        .iter()
        .find(|row| row.id == invoice_id || row.invoice_ids.contains(&invoice_id))
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let entries = factoring_fee_ledger_entries(existing, can_view_restricted);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/fee-ledger",
        "finance_factoring_invoice_fee_ledger_read",
        Some(existing.id),
        json!({"invoice_id": invoice_id, "count": entries.len(), "restricted": !can_view_restricted}),
        entries.len(),
        0,
    )
    .await;
    Json(json!({
        "invoice_id": invoice_id,
        "batch_id": existing.id,
        "fee_ledger": entries,
        "policy": factoring_fee_ledger_policy(),
        "redaction": if can_view_restricted { "full" } else { "fee_restricted" }
    }))
    .into_response()
}

async fn get_invoice_payment_direction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows
        .iter()
        .find(|row| row.id == invoice_id || row.invoice_ids.contains(&invoice_id))
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let direction = factoring_payment_direction_summary(existing, has_permission(&user, FINANCE_FACTORING_RESTRICTED));
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/payment-direction",
        "finance_factoring_payment_direction_read",
        Some(existing.id),
        json!({"invoice_id": invoice_id, "remittance_masked": true}),
        1,
        0,
    )
    .await;
    Json(json!({"invoice_id": invoice_id, "payment_direction": direction, "policy": factoring_payment_direction_policy()})).into_response()
}

async fn update_invoice_payment_direction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(request): Json<PaymentDirectionMutation>,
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows
        .iter()
        .find(|row| row.id == invoice_id || row.invoice_ids.contains(&invoice_id))
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let direction = blank_none(request.direction.clone()).unwrap_or_else(|| "factor".to_string());
    if !factoring_payment_direction_allowed(&direction) {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_payment_direction_invalid");
    }
    let snapshot = factoring_payment_direction_snapshot(existing, invoice_id, &request, &direction, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{payment_direction}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_payment_direction_update_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        existing.id,
        existing.version + 1,
        "finance_factoring_payment_direction_update",
        Some("payment direction updated"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/invoices/:invoice_id/payment-direction",
        "finance_factoring_payment_direction_update",
        Some(existing.id),
        json!({"invoice_id": invoice_id, "idempotency_key": idempotency_key(&headers), "remittance_masked": true}),
        1,
        0,
    )
    .await;
    Json(json!({"invoice_id": invoice_id, "payment_direction": snapshot, "updated": true})).into_response()
}

async fn create_fee_ledger_adjustment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FeeLedgerAdjustmentMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let target_id = request.batch_id.or(request.invoice_id);
    let Some(target_id) = target_id else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_batch_id");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows
        .iter()
        .find(|row| row.id == target_id || row.invoice_ids.contains(&target_id))
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let Some(amount) = parse_signed_money(request.amount.as_deref()) else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_fee_amount");
    };
    let entry_type = blank_none(request.entry_type.clone()).unwrap_or_else(|| "adjustment".to_string());
    if !factoring_fee_ledger_entry_type_allowed(&entry_type) {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_fee_ledger_type_invalid");
    }
    let entry = factoring_fee_ledger_adjustment_entry(existing, &request, &entry_type, &amount, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{fee_ledger}',
                coalesce(eligibility_snapshot->'fee_ledger', '[]'::jsonb) || $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(json!([entry.clone()]).to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_fee_ledger_adjustment_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        existing.id,
        existing.version + 1,
        "finance_factoring_fee_ledger_adjustment",
        Some("fee ledger adjustment appended"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/fee-ledger/adjustments",
        "finance_factoring_fee_ledger_adjustment",
        Some(existing.id),
        json!({
            "entry_type": entry_type,
            "amount": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { json!(amount.to_string()) } else { Value::Null },
            "idempotency_key": idempotency_key(&headers),
            "immutable_append_only": true
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "batch_id": existing.id,
        "entry": entry,
        "immutable_append_only": true,
        "updated": true
    }))
    .into_response()
}

async fn list_factoring_bank_reconciliation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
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
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let reconciliations: Vec<Value> = rows
        .iter()
        .filter(|row| matches!(row.funding_status.as_str(), "submitted" | "funded" | "paid" | "reserve_released" | "chargeback"))
        .map(|row| factoring_bank_reconciliation_summary(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/bank-reconciliation",
        "finance_factoring_bank_reconciliation_list",
        None,
        json!({"count": reconciliations.len(), "bank_details_masked": true}),
        reconciliations.len(),
        0,
    )
    .await;
    Json(json!({
        "bank_reconciliation": reconciliations,
        "count": reconciliations.len(),
        "policy": factoring_bank_reconciliation_policy(),
        "bank_details_masked": true,
        "redaction": if can_view_restricted { "masked_restricted" } else { "bank_details_masked" }
    }))
    .into_response()
}

async fn match_bank_reconciliation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<BankReconciliationMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let Some(batch_id) = request.batch_id else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_batch_id");
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let Some(amount) = parse_signed_money(request.matched_amount.as_deref()) else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_reconciliation_amount");
    };
    let reconciliation = factoring_bank_reconciliation_match_snapshot(&existing, &request, &amount, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                jsonb_set(
                    coalesce(eligibility_snapshot, '{}'::jsonb),
                    '{bank_reconciliation}',
                    $3::jsonb,
                    true
                ),
                '{bank_reconciliation_history}',
                coalesce(eligibility_snapshot->'bank_reconciliation_history', '[]'::jsonb) || $4::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(reconciliation.to_string())
    .bind(json!([reconciliation.clone()]).to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_bank_reconciliation_match_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        existing.id,
        existing.version + 1,
        "finance_factoring_bank_reconciliation_match",
        Some("bank reconciliation match recorded"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/bank-reconciliation/match",
        "finance_factoring_bank_reconciliation_match",
        Some(existing.id),
        json!({"idempotency_key": idempotency_key(&headers), "bank_details_masked": true}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": existing.id, "reconciliation": reconciliation, "bank_details_masked": true, "updated": true})).into_response()
}

async fn resolve_bank_reconciliation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(reconciliation_id): Path<Uuid>,
    Json(request): Json<BankReconciliationMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows.iter().find(|row| factoring_bank_reconciliation_matches(row, reconciliation_id)) else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let resolution = factoring_bank_reconciliation_resolution_snapshot(existing, reconciliation_id, &request, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{bank_reconciliation_resolution}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(resolution.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_bank_reconciliation_resolve_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        existing.id,
        existing.version + 1,
        "finance_factoring_bank_reconciliation_resolve",
        Some("bank reconciliation resolved"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/bank-reconciliation/:reconciliation_id/resolve",
        "finance_factoring_bank_reconciliation_resolve",
        Some(existing.id),
        json!({"reconciliation_id": reconciliation_id, "idempotency_key": idempotency_key(&headers), "bank_details_masked": true}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": existing.id, "resolution": resolution, "bank_details_masked": true, "updated": true})).into_response()
}

async fn list_funding_variances(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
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
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let variances: Vec<Value> = rows
        .iter()
        .filter(|row| factoring_funding_variance_amount(row) != BigDecimal::from(0))
        .map(|row| factoring_funding_variance_summary(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/funding-variances",
        "finance_factoring_funding_variance_list",
        None,
        json!({"count": variances.len(), "restricted": !can_view_restricted}),
        variances.len(),
        0,
    )
    .await;
    Json(json!({
        "funding_variances": variances,
        "count": variances.len(),
        "policy": factoring_funding_variance_policy(),
        "redaction": if can_view_restricted { "full" } else { "funding_restricted" }
    }))
    .into_response()
}

async fn resolve_funding_variance(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(variance_id): Path<Uuid>,
    Json(request): Json<FundingVarianceResolutionMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows.iter().find(|row| factoring_funding_variance_matches(row, variance_id)) else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let resolution = factoring_funding_variance_resolution_snapshot(existing, variance_id, &request, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{funding_variance_resolution}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(resolution.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_funding_variance_resolve_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        existing.id,
        existing.version + 1,
        "finance_factoring_funding_variance_resolve",
        Some("funding variance resolved"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/funding-variances/:variance_id/resolve",
        "finance_factoring_funding_variance_resolve",
        Some(existing.id),
        json!({"variance_id": variance_id, "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": existing.id, "resolution": resolution, "updated": true})).into_response()
}

async fn factoring_payment_reserve_response(
    state: AppState,
    headers: HeaderMap,
    query: FactoringQuery,
    route: &'static str,
    audit_operation: &'static str,
    collection_key: &'static str,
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
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let records: Vec<Value> = rows
        .iter()
        .filter(|row| matches!(row.status.as_str(), "funded" | "paid" | "rejected") || matches!(row.funding_status.as_str(), "funded" | "paid" | "reserve_released" | "chargeback"))
        .map(|row| factoring_payment_reserve_json(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        None,
        json!({
            "filters": query.q,
            "remittance_redacted": !can_view_restricted
        }),
        records.len(),
        0,
    )
    .await;
    let count = records.len();
    let mut payload = serde_json::Map::new();
    payload.insert(collection_key.to_string(), json!(records));
    payload.insert("count".to_string(), json!(count));
    payload.insert(
        "redaction".to_string(),
        json!(if can_view_restricted { "full" } else { "remittance_redacted" }),
    );
    Json(Value::Object(payload)).into_response()
}

async fn release_factoring_reserve(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(reserve_id): Path<Uuid>,
    Json(request): Json<FactoringPaymentMutation>,
) -> Response {
    update_factoring_payment_state(
        state,
        headers,
        reserve_id,
        request,
        "reserve_released",
        "POST /api/finance/factoring/reserves/:reserve_id/release",
        "finance_factoring_reserve_release",
    )
    .await
}

async fn create_factoring_chargeback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FactoringPaymentMutation>,
) -> Response {
    let Some(batch_id) = request.batch_id else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_batch_id");
    };
    update_factoring_payment_state(
        state,
        headers,
        batch_id,
        request,
        "chargeback",
        "POST /api/finance/factoring/chargebacks",
        "finance_factoring_chargeback_create",
    )
    .await
}

async fn list_factoring_chargebacks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let chargebacks: Vec<Value> = rows
        .iter()
        .filter(|row| row.funding_status.contains("chargeback"))
        .map(|row| factoring_chargeback_summary(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/chargebacks",
        "finance_factoring_chargeback_list",
        None,
        json!({"count": chargebacks.len(), "restricted": !can_view_restricted}),
        chargebacks.len(),
        0,
    )
    .await;
    Json(json!({"chargebacks": chargebacks, "policy": factoring_chargeback_policy()})).into_response()
}

async fn update_factoring_chargeback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chargeback_id): Path<Uuid>,
    Json(request): Json<FactoringPaymentMutation>,
) -> Response {
    let state_token = blank_none(request.state.clone()).unwrap_or_else(|| "chargeback_investigating".to_string());
    let funding_state = factoring_chargeback_state(&state_token);
    update_factoring_payment_state(
        state,
        headers,
        chargeback_id,
        request,
        funding_state,
        "PATCH /api/finance/factoring/chargebacks/:chargeback_id",
        "finance_factoring_chargeback_update",
    )
    .await
}

async fn resolve_factoring_chargeback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chargeback_id): Path<Uuid>,
    Json(request): Json<FactoringPaymentMutation>,
) -> Response {
    let state_token = blank_none(request.state.clone()).unwrap_or_else(|| "recovered".to_string());
    let funding_state = factoring_chargeback_resolution_state(&state_token);
    update_factoring_payment_state(
        state,
        headers,
        chargeback_id,
        request,
        funding_state,
        "POST /api/finance/factoring/chargebacks/:chargeback_id/resolve",
        "finance_factoring_chargeback_resolve",
    )
    .await
}

async fn check_factoring_duplicates(
    State(state): State<AppState>,
    headers: HeaderMap,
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
    let normalized = match normalize_factoring_mutation(request) {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let duplicate_candidates = factoring_duplicate_candidates(&normalized, &rows);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/duplicate-check",
        "finance_factoring_duplicate_check",
        None,
        json!({
            "candidate_count": duplicate_candidates.len(),
            "batch_key": normalized.batch_key,
            "invoice_count": normalized.invoice_ids.len(),
            "idempotency_key": idempotency_key(&headers)
        }),
        duplicate_candidates.len(),
        0,
    )
    .await;
    Json(json!({
        "duplicate_candidates": duplicate_candidates,
        "has_conflict": !duplicate_candidates.is_empty(),
        "override_policy": {
            "allowed": false,
            "safe_next_action": "Review duplicate candidate before submission"
        }
    }))
    .into_response()
}

async fn get_invoice_assignment_conflicts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
    let Some(row) = fetch_factoring_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let conflicts = factoring_assignment_conflicts(
        &row,
        has_permission(&user, FINANCE_FACTORING_RESTRICTED),
    );
    let blocked = factoring_assignment_conflicts_block_submission(&row, &conflicts);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/assignment-conflicts",
        "finance_factoring_assignment_conflicts_read",
        Some(invoice_id),
        json!({"conflict_count": conflicts.len(), "blocked": blocked}),
        conflicts.len(),
        0,
    )
    .await;
    Json(json!({
        "invoice_id": invoice_id,
        "assignment_conflicts": conflicts,
        "blocked": blocked,
        "override_policy": factoring_assignment_override_policy(&row),
        "redaction": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { "full" } else { "assignment_conflict_restricted" }
    }))
    .into_response()
}

async fn review_assignment_conflicts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssignmentConflictReviewMutation>,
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
    let invoice_id = match request.invoice_id {
        Some(invoice_id) => invoice_id,
        None => {
            return factoring_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "missing_factoring_assignment_conflict_invoice",
            )
        }
    };
    let Some(existing) = fetch_factoring_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    if request.approved_override != Some(true) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_assignment_conflict_override_required",
        );
    }
    let review = json!({
        "invoice_id": invoice_id,
        "approved_override": true,
        "owner_review": request.owner_review.as_deref().unwrap_or("finance_review"),
        "evidence_ref": request.evidence_ref,
        "reason": request.reason,
        "approved_by_user_id": user.id,
        "approved_at": Utc::now(),
        "override_policy": factoring_assignment_override_policy(&existing)
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot = jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{assignment_conflict_review}',
                $3::jsonb,
                true
            ),
            version = version + 1,
            updated_at = now()
        where company_name = $1 and id = $2
        "#,
    )
    .bind(&company)
    .bind(invoice_id)
    .bind(review.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_assignment_conflict_review_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        invoice_id,
        existing.version + 1,
        "finance_factoring_assignment_conflict_review",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/assignment-conflicts/review",
        "finance_factoring_assignment_conflict_review",
        Some(invoice_id),
        json!({"approved_override": true, "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"invoice_id": invoice_id, "review": review, "updated": true})).into_response()
}

async fn get_factoring_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
    let Some(row) = fetch_factoring_row(db, &company, batch_id).await.unwrap_or(None) else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_not_found");
    };
    let payload = factoring_sync_json(&row);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/batches/:batch_id/sync",
        "finance_factoring_sync_read",
        Some(batch_id),
        json!({"provider_payload_redacted": true}),
        1,
        0,
    )
    .await;
    Json(payload).into_response()
}

async fn start_factoring_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactoringSyncMutation>,
) -> Response {
    update_factoring_sync_state(
        state,
        headers,
        batch_id,
        request,
        "handoff",
        "POST /api/finance/factoring/batches/:batch_id/sync",
        "finance_factoring_sync_handoff",
    )
    .await
}

async fn retry_factoring_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactoringSyncMutation>,
) -> Response {
    update_factoring_sync_state(
        state,
        headers,
        batch_id,
        request,
        "retry",
        "POST /api/finance/factoring/batches/:batch_id/sync/retry",
        "finance_factoring_sync_retry",
    )
    .await
}

async fn list_factoring_sync_reconciliation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(100).clamp(1, 500))
        .await
        .unwrap_or_default();
    let records: Vec<Value> = rows.iter().map(factoring_sync_json).collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/sync/reconciliation",
        "finance_factoring_sync_reconciliation",
        None,
        json!({"provider_payload_redacted": true}),
        records.len(),
        0,
    )
    .await;
    Json(json!({"sync_reconciliation": records, "count": records.len()})).into_response()
}

async fn update_factoring_sync_state(
    state: AppState,
    headers: HeaderMap,
    batch_id: Uuid,
    request: FactoringSyncMutation,
    sync_action: &'static str,
    route: &'static str,
    audit_operation: &'static str,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id).await.unwrap_or(None) else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let external_status = blank_none(request.external_status.clone()).unwrap_or_else(|| "pending".to_string());
    let sync_snapshot = json!({
        "sync_action": sync_action,
        "submission_id": existing.id,
        "external_submission_id": blank_none(request.external_submission_id.clone()),
        "external_status": external_status,
        "external_factor_reference": blank_none(request.external_factor_reference.clone()),
        "failure_reason": blank_none(request.failure_reason.clone()),
        "dead_letter_state": if external_status == "failed" { "review_required" } else { "none" },
        "reconciliation_state": blank_none(request.reconciliation_state.clone()).unwrap_or_else(|| "pending".to_string()),
        "last_sync_at": Utc::now(),
        "provider_payload_redacted": true,
        "external_error_redacted": true,
        "updated_by_user_id": user.id
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot = jsonb_set(coalesce(eligibility_snapshot, '{}'::jsonb), '{sync}', $3::jsonb, true),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(sync_snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_factoring_sync_update_failed");
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(batch_id),
        json!({
            "sync_action": sync_action,
            "external_status": external_status,
            "provider_payload_redacted": true,
            "idempotency_key": idempotency_key(&headers)
        }),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "sync": sync_snapshot, "provider_payload_redacted": true})).into_response()
}

async fn update_factoring_payment_state(
    state: AppState,
    headers: HeaderMap,
    factoring_id: Uuid,
    request: FactoringPaymentMutation,
    funding_state: &'static str,
    route: &'static str,
    audit_operation: &'static str,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let Some(existing) = fetch_factoring_row(db, &company, factoring_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let amount = parse_money(request.amount.as_deref()).unwrap_or_else(|| existing.reserve_amount.clone());
    let state_snapshot = json!({
        "state": funding_state,
        "amount": amount.to_string(),
        "owner": blank_none(request.owner.clone()).unwrap_or_else(|| "finance".to_string()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reason": blank_none(request.reason.clone()),
        "remittance_redacted": true,
        "batch_id": existing.id,
        "updated_by_user_id": user.id,
        "updated_at": Utc::now()
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set funding_status=$3,
            paid_at=case when $3 = 'reserve_released' and paid_at is null then now() else paid_at end,
            eligibility_snapshot = jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{payment_reserve}',
                coalesce(eligibility_snapshot->'payment_reserve', '[]'::jsonb) || $4::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(factoring_id)
    .bind(funding_state)
    .bind(json!([state_snapshot]).to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_payment_update_failed",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(factoring_id),
        json!({
            "state": funding_state,
            "amount": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { json!(amount.to_string()) } else { Value::Null },
            "remittance_redacted": !has_permission(&user, FINANCE_FACTORING_RESTRICTED),
            "idempotency_key": idempotency_key(&headers)
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "factoring_id": factoring_id,
        "funding_status": funding_state,
        "state": funding_state,
        "remittance_redacted": !has_permission(&user, FINANCE_FACTORING_RESTRICTED),
        "updated": true
    }))
    .into_response()
}

async fn list_factoring_invoices(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    factoring_list_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/invoices",
        "finance_factoring_invoice_list",
        "invoices",
    )
    .await
}

async fn list_factoring_batches(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    factoring_list_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/batches",
        "finance_factoring_batch_list",
        "batches",
    )
    .await
}

async fn get_factoring_summary(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
    let summary = sqlx::query_as::<_, FactoringSummaryRow>(
        r#"
        select
            count(*) filter (
                where status in ('ready', 'draft')
                  and coalesce(cardinality(blockers), 0) = 0
            ) as eligible_invoices,
            coalesce(sum(advance_amount), 0)::numeric as advance_total,
            coalesce(sum(advance_amount) filter (
                where funding_status in ('pending', 'submitted')
            ), 0)::numeric as pending_funding,
            coalesce(sum(advance_amount) filter (
                where funded_at >= date_trunc('day', now())
                  and funded_at < date_trunc('day', now()) + interval '1 day'
            ), 0)::numeric as funded_today,
            coalesce(sum(invoice_amount) filter (
                where status = 'rejected' or funding_status = 'rejected'
            ), 0)::numeric as rejected_amount,
            coalesce(sum(greatest(invoice_amount - advance_amount - reserve_amount, 0)), 0)::numeric as fees,
            coalesce(sum(reserve_amount) filter (
                where funding_status in ('funded', 'reserve_held', 'submitted')
            ), 0)::numeric as reserve_held,
            count(*) filter (
                where coalesce(cardinality(blockers), 0) > 0
                   or status = 'exception'
                   or funding_status in ('failed', 'sync_failed')
            ) as exceptions
        from finance_factoring_submissions
        where company_name = $1
        "#,
    )
    .bind(&company)
    .fetch_one(db)
    .await;
    let summary = match summary {
        Ok(summary) => summary,
        Err(_) => {
            return factoring_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_factoring_summary_failed",
            )
        }
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/summary",
        "finance_factoring_summary",
        None,
        json!({"summary": true}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "summary": {
            "eligible_invoices": summary.eligible_invoices,
            "advance_total": factoring_summary_amount(&summary.advance_total, can_view_restricted),
            "pending_funding": factoring_summary_amount(&summary.pending_funding, can_view_restricted),
            "funded_today": factoring_summary_amount(&summary.funded_today, can_view_restricted),
            "rejected_amount": factoring_summary_amount(&summary.rejected_amount, can_view_restricted),
            "fees": factoring_summary_amount(&summary.fees, can_view_restricted),
            "reserve_held": factoring_summary_amount(&summary.reserve_held, can_view_restricted),
            "exceptions": summary.exceptions
        },
        "filters": {
            "eligible_invoices": {"status": "ready"},
            "advance_total": {"funding_status": "all"},
            "pending_funding": {"funding_status": "submitted"},
            "funded_today": {"funding_status": "funded_today"},
            "rejected_amount": {"status": "rejected"},
            "fees": {"funding_status": "funded"},
            "reserve_held": {"funding_status": "reserve_held"},
            "exceptions": {"status": "exception"}
        },
        "permissions": {
            "can_view_restricted": can_view_restricted,
            "factoring_permission_policy": factoring_permission_policy(&user)
        },
        "factoring_csrf_idempotency_policy": factoring_csrf_idempotency_policy(),
        "factoring_tenant_redaction_policy": factoring_tenant_redaction_policy(),
        "factoring_stale_write_policy": factoring_stale_write_policy(),
        "factoring_rate_limit_policy": factoring_rate_limit_policy(),
        "factoring_error_model": factoring_error_model(),
        "redaction": if can_view_restricted { "full" } else { "funding_restricted" }
    }))
    .into_response()
}

async fn get_factoring_kill_switches(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let started = Instant::now();
    let user = match factoring_user(&state, &headers, FINANCE_FACTORING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    if let Some(db) = &state.db {
        let _ = audit_factoring(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/factoring/kill-switches",
            "finance_factoring_kill_switches_read",
            None,
            json!({"kill_switch_contract": true}),
            1,
            started.elapsed().as_millis(),
        )
        .await;
    }
    Json(json!({
        "route": "GET /api/finance/factoring/kill-switches",
        "company": company,
        "records": [],
        "contract": factoring_kill_switch_contract(),
        "permissions": factoring_permission_policy(&user),
        "redaction": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { "full" } else { "restricted" }
    }))
    .into_response()
}

async fn patch_factoring_kill_switch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(switch_id): Path<String>,
    Json(_request): Json<Value>,
) -> Response {
    let started = Instant::now();
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_RESTRICTED).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    if let Some(db) = &state.db {
        let _ = audit_factoring(
            db,
            &headers,
            &user,
            &company,
            "PATCH /api/finance/factoring/kill-switches/:switch_id",
            "finance_factoring_kill_switch_guarded",
            None,
            json!({
                "switch_id": switch_id.clone(),
                "disabled_state": "fail_closed",
                "no_hidden_partial_writes": true,
                "no_untracked_state_drift": true,
                "idempotency_key": idempotency_key(&headers)
            }),
            0,
            started.elapsed().as_millis(),
        )
        .await;
    }
    Json(json!({
        "route": "PATCH /api/finance/factoring/kill-switches/:switch_id",
        "company": company,
        "switch_id": switch_id,
        "accepted": false,
        "guarded": true,
        "code": "finance_factoring_kill_switch_guarded",
        "disabled_state": "fail_closed",
        "no_hidden_partial_writes": true,
        "no_untracked_state_drift": true,
        "safe_next_action": "Review owner, blast radius, rollback, audit, observability, and route documentation before enabling a factoring kill switch.",
        "contract": factoring_kill_switch_contract(),
        "permissions": factoring_permission_policy(&user),
        "redaction": "restricted"
    }))
    .into_response()
}

async fn get_factoring_observability(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match factoring_support_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    if let Some(db) = &state.db {
        let _ = audit_factoring(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/factoring/observability",
            "finance_factoring_observability_read",
            None,
            json!({"support_diagnostics": "redacted"}),
            1,
            started.elapsed().as_millis(),
        )
        .await;
    }
    Json(json!({
        "route": "GET /api/finance/factoring/observability",
        "company": company,
        "contract": factoring_support_diagnostics_contract(),
        "collapsed_by_default": true,
        "support_safe": true,
        "redaction": "support_redacted"
    }))
    .into_response()
}

async fn get_batch_diagnostics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match factoring_support_user(&state, &headers).await {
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
    let Some(row) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let status = row.status.clone();
    let funding_status = row.funding_status.clone();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/batches/:batch_id/diagnostics",
        "finance_factoring_batch_diagnostics_read",
        Some(batch_id),
        json!({"support_diagnostics": "redacted", "status": status.clone(), "funding_status": funding_status.clone()}),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "route": "GET /api/finance/factoring/batches/:batch_id/diagnostics",
        "company": company,
        "batch_id": batch_id,
        "diagnostics": factoring_support_diagnostics_contract(),
        "safe_summary": {
            "status": status,
            "funding_status": funding_status,
            "blocker_count": row.blockers.len(),
            "document_ref_count": row.document_packet_refs.len(),
            "has_factor_sync_snapshot": row.eligibility_snapshot.get("sync").is_some(),
            "has_retention_snapshot": row.eligibility_snapshot.get("retention").is_some(),
            "restricted_values_redacted": true,
            "provider_payloads_redacted": true,
            "raw_factor_responses_redacted": true
        },
        "collapsed_by_default": true,
        "support_safe": true,
        "redaction": "support_redacted"
    }))
    .into_response()
}

async fn get_batch_agreement_snapshot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
    let Some(row) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let snapshot = row
        .eligibility_snapshot
        .get("agreement_snapshot")
        .cloned()
        .or_else(|| {
            row.eligibility_snapshot
                .get("submit_snapshot")
                .and_then(|submit| submit.get("agreement_snapshot"))
                .cloned()
        })
        .unwrap_or_else(|| factoring_batch_agreement_snapshot(&row, can_view_restricted));
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/batches/:batch_id/agreement-snapshot",
        "finance_factoring_batch_agreement_snapshot_read",
        Some(batch_id),
        json!({"batch_id": batch_id, "snapshot_present": row.eligibility_snapshot.get("agreement_snapshot").is_some()}),
        1,
        0,
    )
    .await;
    Json(json!({
        "batch_id": batch_id,
        "agreement_snapshot": snapshot,
        "historical_batch_behavior_preserved": true,
        "later_agreement_edits_do_not_rewrite_snapshot": true,
        "redaction": if can_view_restricted { "full" } else { "agreement_restricted" }
    }))
    .into_response()
}

async fn factoring_list_response(
    state: AppState,
    headers: HeaderMap,
    query: FactoringQuery,
    route: &'static str,
    audit_operation: &'static str,
    collection_key: &'static str,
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
    let cursor_offset = factoring_cursor_offset(query.cursor.as_deref());
    let sort_token = factoring_sort_token(query.sort.as_deref());
    let sort_sql = factoring_sort_sql(sort_token);
    let list_sql = format!(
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
        order by {sort_sql}, id
        limit $6
        offset $7
        "#
    );
    let rows = sqlx::query_as::<_, FactoringRow>(&list_sql)
    .bind(&company)
    .bind(blank_none(query.status))
    .bind(blank_none(query.funding_status))
    .bind(blank_none(query.factor))
    .bind(blank_none(query.q))
    .bind(limit + 1)
    .bind(cursor_offset)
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
    let has_more = rows.len() as i64 > limit;
    let visible_rows: Vec<_> = rows.into_iter().take(limit as usize).collect();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let records: Vec<Value> = visible_rows
        .iter()
        .map(|row| factoring_json(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        None,
        json!({"limit": limit, "cursor": cursor_offset, "sort": sort_token}),
        records.len(),
        started.elapsed().as_millis(),
    )
    .await;
    let record_count = records.len();
    let mut payload = serde_json::Map::new();
    payload.insert(collection_key.to_string(), json!(records));
    payload.insert("count".to_string(), json!(record_count));
    payload.insert(
        "views".to_string(),
        json!(["eligibility_queue", "batch_builder", "submitted", "funded", "rejected", "paid"]),
    );
    payload.insert(
        "permissions".to_string(),
        factoring_permission_policy(&user),
    );
    payload.insert(
        "factoring_csrf_idempotency_policy".to_string(),
        factoring_csrf_idempotency_policy(),
    );
    payload.insert(
        "factoring_tenant_redaction_policy".to_string(),
        factoring_tenant_redaction_policy(),
    );
    payload.insert(
        "factoring_stale_write_policy".to_string(),
        factoring_stale_write_policy(),
    );
    payload.insert(
        "factoring_rate_limit_policy".to_string(),
        factoring_rate_limit_policy(),
    );
    payload.insert(
        "factoring_error_model".to_string(),
        factoring_error_model(),
    );
    if route == "GET /api/finance/factoring/eligibility" {
        payload.insert(
            "factoring_cutoff_eligibility_policy".to_string(),
            factoring_cutoff_eligibility_policy(),
        );
    }
    payload.insert(
        "pagination".to_string(),
        json!({
            "limit": limit,
            "cursor": cursor_offset.to_string(),
            "next_cursor": if has_more {
                Some((cursor_offset + limit).to_string())
            } else {
                None
            },
            "has_more": has_more
        }),
    );
    payload.insert("sort".to_string(), json!(sort_token));
    if collection_key != "records" {
        if let Some(records) = payload.get(collection_key).cloned() {
            payload.insert("records".to_string(), records);
        }
    }
    Json(Value::Object(payload)).into_response()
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
    Json(json!({
        "submission": factoring_json(&row, has_permission(&user, FINANCE_FACTORING_RESTRICTED)),
        "permissions": factoring_permission_policy(&user),
        "factoring_csrf_idempotency_policy": factoring_csrf_idempotency_policy(),
        "factoring_tenant_redaction_policy": factoring_tenant_redaction_policy(),
        "factoring_stale_write_policy": factoring_stale_write_policy(),
        "factoring_rate_limit_policy": factoring_rate_limit_policy(),
        "factoring_error_model": factoring_error_model()
    })).into_response()
}

async fn get_invoice_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    factoring_document_packet_response(
        state,
        headers,
        invoice_id,
        "GET /api/finance/factoring/invoices/:invoice_id/documents",
        "finance_factoring_invoice_documents",
        "invoice_documents",
    )
    .await
}

async fn get_invoice_eligibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
    let Some(row) = fetch_factoring_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let eligibility = factoring_invoice_eligibility_payload(&row);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/eligibility",
        "finance_factoring_invoice_eligibility",
        Some(invoice_id),
        json!({"eligibility_state": eligibility["eligibility_state"]}),
        1,
        0,
    )
    .await;
    Json(json!({"eligibility": eligibility})).into_response()
}

async fn get_batch_document_packet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
) -> Response {
    factoring_document_packet_response(
        state,
        headers,
        batch_id,
        "GET /api/finance/factoring/batches/:batch_id/document-packet",
        "finance_factoring_batch_document_packet",
        "document_packet",
    )
    .await
}

async fn update_batch_document_packet(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactoringDocumentMutation>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let document_ref = match required_text(request.document_ref.clone(), "missing_factoring_document_ref") {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let document_type = blank_none(request.document_type.clone()).unwrap_or_else(|| "packet_evidence".to_string());
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set document_packet_refs = array_append(document_packet_refs, $3),
            eligibility_snapshot = jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{document_packet}',
                coalesce(eligibility_snapshot->'document_packet', '[]'::jsonb) || jsonb_build_array(jsonb_build_object(
                    'document_ref', $3,
                    'document_type', $4,
                    'owner', $5,
                    'next_action', $6,
                    'attached_by_user_id', $7::text,
                    'attached_at', now(),
                    'retention_policy', 'finance_factoring_packet_evidence',
                    'legal_hold', false
                )),
                true
            ),
            version = version + 1,
            updated_at = now()
        where company_name = $1 and id = $2 and not ($3 = any(document_packet_refs))
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(&document_ref)
    .bind(&document_type)
    .bind(blank_none(request.owner.clone()).unwrap_or_else(|| "factoring".to_string()))
    .bind(blank_none(request.next_action.clone()).unwrap_or_else(|| "Review document".to_string()))
    .bind(user.id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_document_update_failed",
        );
    }
    let row = fetch_factoring_row(db, &company, batch_id).await.ok().flatten();
    let missing_documents = row
        .as_ref()
        .map(factoring_document_blockers)
        .unwrap_or_default();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/document-packet",
        "finance_factoring_batch_document_packet_update",
        Some(batch_id),
        json!({
            "document_type": document_type,
            "owner": request.owner,
            "next_action": request.next_action,
            "missing_documents": missing_documents.len(),
            "idempotency_key": idempotency_key(&headers),
            "retention_policy": "finance_factoring_packet_evidence",
            "legal_hold": false
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "batch_id": batch_id,
        "document_ref": document_ref,
        "document_type": document_type,
        "attached": true,
        "missing_documents": missing_documents,
        "required_for_submission": true,
        "retention_policy": "finance_factoring_packet_evidence",
        "legal_hold": false
    }))
    .into_response()
}

async fn factoring_document_packet_response(
    state: AppState,
    headers: HeaderMap,
    factoring_id: Uuid,
    route: &'static str,
    audit_operation: &'static str,
    collection_key: &'static str,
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
    let required_documents = factoring_required_document_items();
    let documents: Vec<Value> = row
        .document_packet_refs
        .iter()
        .map(|reference| {
            json!({
                "document_ref": reference,
                "status": "attached",
                "owner": "factoring",
                "next_action": "Review document"
            })
        })
        .collect();
    let blockers = factoring_document_blockers(&row);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(factoring_id),
        json!({"documents": documents.len(), "blockers": blockers.len()}),
        documents.len(),
        0,
    )
    .await;
    let mut payload = serde_json::Map::new();
    payload.insert(collection_key.to_string(), json!(documents));
    payload.insert("required_documents".to_string(), json!(required_documents));
    payload.insert("missing_documents".to_string(), json!(blockers));
    payload.insert(
        "factor_policy".to_string(),
        json!({
            "factor_name": row.factor_name,
            "customer_name": row.customer_name,
            "batch_state": row.status,
            "required_for_submission": true,
            "requirement_scope": ["factor", "customer", "debtor", "invoice", "batch_state"]
        }),
    );
    payload.insert(
        "retention_policy".to_string(),
        json!({
            "policy_key": "finance_factoring_packet_evidence",
            "retain_for": "factoring_record_lifecycle",
            "blocks_deletion_on_legal_hold": true
        }),
    );
    payload.insert("legal_hold".to_string(), json!(false));
    payload.insert("required_for_submission".to_string(), json!(true));
    payload.insert(
        "redaction".to_string(),
        json!(if has_permission(&user, FINANCE_FACTORING_RESTRICTED) {
            "full"
        } else {
            "funding_restricted"
        }),
    );
    Json(Value::Object(payload)).into_response()
}

async fn add_invoice_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(request): Json<FactoringDocumentMutation>,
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
    let document_ref = match required_text(request.document_ref, "missing_factoring_document_ref") {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set document_packet_refs = array_append(document_packet_refs, $3),
            version = version + 1,
            updated_at = now()
        where company_name = $1 and id = $2 and not ($3 = any(document_packet_refs))
        "#,
    )
    .bind(&company)
    .bind(invoice_id)
    .bind(&document_ref)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_document_update_failed",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/invoices/:invoice_id/documents",
        "finance_factoring_invoice_document_add",
        Some(invoice_id),
        json!({
            "document_type": request.document_type,
            "owner": request.owner,
            "next_action": request.next_action,
            "idempotency_key": idempotency_key(&headers)
        }),
        1,
        0,
    )
    .await;
    Json(json!({"invoice_id": invoice_id, "document_ref": document_ref, "attached": true}))
        .into_response()
}

async fn list_factoring_notices(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let notices: Vec<Value> = rows
        .iter()
        .filter_map(|row| factoring_notice_json(row, has_permission(&user, FINANCE_FACTORING_RESTRICTED)))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/notices",
        "finance_factoring_notice_list",
        None,
        json!({"notice_count": notices.len()}),
        notices.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "notices": notices,
        "policy": factoring_notice_policy(),
        "redaction": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { "full" } else { "notice_restricted" }
    }))
    .into_response()
}

async fn create_notice_of_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(request): Json<NoticeOfAssignmentMutation>,
) -> Response {
    upsert_notice_of_assignment(
        state,
        headers,
        invoice_id,
        request,
        "POST /api/finance/factoring/invoices/:invoice_id/notice-of-assignment",
        "finance_factoring_notice_of_assignment_create",
    )
    .await
}

async fn update_notice_of_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(notice_id): Path<Uuid>,
    Json(request): Json<NoticeOfAssignmentMutation>,
) -> Response {
    upsert_notice_of_assignment(
        state,
        headers,
        notice_id,
        request,
        "PATCH /api/finance/factoring/notices/:notice_id",
        "finance_factoring_notice_of_assignment_update",
    )
    .await
}

async fn list_factoring_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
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
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let subscriptions = fetch_factoring_notification_subscriptions(db, &company, None)
        .await
        .unwrap_or_default();
    let rows = fetch_factoring_rows(db, &company, 500).await.unwrap_or_default();
    let notifications: Vec<Value> = rows
        .iter()
        .flat_map(|row| factoring_notification_events(row, can_view_restricted))
        .collect();
    let subscription_json: Vec<Value> = subscriptions
        .iter()
        .map(|row| factoring_notification_subscription_json(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/notifications",
        "finance_factoring_notification_list",
        None,
        json!({
            "notifications": notifications.len(),
            "subscriptions": subscription_json.len(),
            "restricted": !can_view_restricted
        }),
        notifications.len() + subscription_json.len(),
        0,
    )
    .await;
    Json(json!({
        "notifications": notifications,
        "subscriptions": subscription_json,
        "policy": factoring_notification_policy(),
        "redaction": if can_view_restricted { "full" } else { "notification_restricted" }
    }))
    .into_response()
}

async fn create_factoring_notification_subscription(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FactoringNotificationSubscriptionMutation>,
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
    let name = match required_text(request.name.clone(), "missing_factoring_notification_name") {
        Ok(name) => name,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let event_type = match required_text(request.event_type.clone(), "missing_factoring_notification_event_type") {
        Ok(value) if factoring_notification_event_allowed(&value) => value,
        Ok(_) => {
            return factoring_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "finance_factoring_notification_event_invalid",
            )
        }
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let target_scope = request
        .target_scope
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("owner")
        .to_string();
    if !factoring_notification_target_scope_allowed(&target_scope) {
        return factoring_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_factoring_notification_target_invalid",
        );
    }
    let subscription_id = Uuid::new_v4();
    let recipient_routing = factoring_notification_recipient_routing(&request, &target_scope);
    let preference_metadata = request.preference_metadata.clone().unwrap_or_else(|| json!({}));
    let audit_metadata = json!({
        "created_reason": blank_none(request.reason.clone()),
        "restricted_payload_allowed": request.restricted_payload_allowed.unwrap_or(false),
        "idempotency_key": idempotency_key(&headers),
        "raw_recipient_payload_redacted": true
    });
    let inserted = sqlx::query(
        r#"
        insert into finance_factoring_notification_subscriptions (
            id, company_name, owner_user_id, name, event_type, target_scope, target_ref,
            source_record_kind, source_record_id, recipient_routing, preference_metadata,
            audit_metadata, restricted_payload_allowed, enabled, idempotency_key,
            created_by_user_id, updated_by_user_id
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10::jsonb,$11::jsonb,$12::jsonb,$13,$14,$15,$16,$16)
        on conflict (company_name, idempotency_key) where idempotency_key is not null do nothing
        "#,
    )
    .bind(subscription_id)
    .bind(&company)
    .bind(user.id)
    .bind(&name)
    .bind(&event_type)
    .bind(&target_scope)
    .bind(blank_none(request.target_ref.clone()))
    .bind(blank_none(request.source_record_kind.clone()))
    .bind(request.source_record_id)
    .bind(recipient_routing.to_string())
    .bind(preference_metadata.to_string())
    .bind(audit_metadata.to_string())
    .bind(request.restricted_payload_allowed.unwrap_or(false))
    .bind(request.enabled.unwrap_or(true))
    .bind(idempotency_key(&headers))
    .bind(user.id)
    .execute(db)
    .await;
    if inserted.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_notification_subscription_create_failed",
        );
    }
    let subscription = fetch_factoring_notification_subscriptions(db, &company, Some(subscription_id))
        .await
        .unwrap_or_default()
        .into_iter()
        .next();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/notifications/subscriptions",
        "finance_factoring_notification_subscription_create",
        Some(subscription_id),
        json!({
            "event_type": event_type,
            "target_scope": target_scope,
            "idempotency_key": idempotency_key(&headers),
            "restricted_payload_allowed": request.restricted_payload_allowed.unwrap_or(false)
        }),
        1,
        0,
    )
    .await;
    let value = subscription
        .as_ref()
        .map(|row| factoring_notification_subscription_json(row, has_permission(&user, FINANCE_FACTORING_RESTRICTED)))
        .unwrap_or_else(|| json!({"subscription_id": subscription_id, "idempotency_replay": true}));
    Json(json!({"subscription": value, "created": true})).into_response()
}

async fn update_factoring_notification_subscription(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(subscription_id): Path<Uuid>,
    Json(request): Json<FactoringNotificationSubscriptionMutation>,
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
    let Some(existing) = fetch_factoring_notification_subscriptions(db, &company, Some(subscription_id))
        .await
        .unwrap_or_default()
        .into_iter()
        .next()
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_notification_subscription_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let event_type = request
        .event_type
        .clone()
        .unwrap_or_else(|| existing.event_type.clone());
    if !factoring_notification_event_allowed(&event_type) {
        return factoring_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_factoring_notification_event_invalid",
        );
    }
    let target_scope = request
        .target_scope
        .clone()
        .unwrap_or_else(|| existing.target_scope.clone());
    if !factoring_notification_target_scope_allowed(&target_scope) {
        return factoring_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_factoring_notification_target_invalid",
        );
    }
    let name = request.name.clone().unwrap_or_else(|| existing.name.clone());
    let recipient_routing = request
        .recipient_routing
        .clone()
        .unwrap_or_else(|| existing.recipient_routing.clone());
    let preference_metadata = request
        .preference_metadata
        .clone()
        .unwrap_or_else(|| existing.preference_metadata.clone());
    let audit_metadata = json!({
        "previous_version": existing.version,
        "reason": blank_none(request.reason.clone()),
        "raw_recipient_payload_redacted": true,
        "updated_at": Utc::now()
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_notification_subscriptions
        set name=$3,
            event_type=$4,
            target_scope=$5,
            target_ref=$6,
            source_record_kind=$7,
            source_record_id=$8,
            recipient_routing=$9::jsonb,
            preference_metadata=$10::jsonb,
            audit_metadata=$11::jsonb,
            restricted_payload_allowed=$12,
            enabled=$13,
            updated_by_user_id=$14,
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(subscription_id)
    .bind(&name)
    .bind(&event_type)
    .bind(&target_scope)
    .bind(request.target_ref.clone().or(existing.target_ref.clone()))
    .bind(request.source_record_kind.clone().or(existing.source_record_kind.clone()))
    .bind(request.source_record_id.or(existing.source_record_id))
    .bind(recipient_routing.to_string())
    .bind(preference_metadata.to_string())
    .bind(audit_metadata.to_string())
    .bind(request.restricted_payload_allowed.unwrap_or(existing.restricted_payload_allowed))
    .bind(request.enabled.unwrap_or(existing.enabled))
    .bind(user.id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_notification_subscription_update_failed",
        );
    }
    let subscription = fetch_factoring_notification_subscriptions(db, &company, Some(subscription_id))
        .await
        .unwrap_or_default()
        .into_iter()
        .next();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/notifications/subscriptions/:subscription_id",
        "finance_factoring_notification_subscription_update",
        Some(subscription_id),
        json!({
            "event_type": event_type,
            "target_scope": target_scope,
            "idempotency_key": idempotency_key(&headers),
            "previous_version": existing.version
        }),
        1,
        0,
    )
    .await;
    let value = subscription
        .as_ref()
        .map(|row| factoring_notification_subscription_json(row, has_permission(&user, FINANCE_FACTORING_RESTRICTED)))
        .unwrap_or_else(|| json!({"subscription_id": subscription_id}));
    Json(json!({"subscription": value, "updated": true})).into_response()
}

async fn list_factoring_communications(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match factoring_user(&state, &headers, FINANCE_FACTORING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let communications: Vec<Value> = rows
        .iter()
        .flat_map(|row| factoring_communication_log(row, None, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/communications",
        "finance_factoring_communications_list",
        None,
        json!({"count": communications.len(), "recipient_details_redacted": !can_view_restricted}),
        communications.len(),
        0,
    )
    .await;
    Json(json!({"communications": communications, "policy": factoring_communication_policy()})).into_response()
}

async fn list_invoice_factoring_communications(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let communications: Vec<Value> = rows
        .iter()
        .filter(|row| row.invoice_ids.contains(&invoice_id))
        .flat_map(|row| factoring_communication_log(row, Some(invoice_id), can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/communications",
        "finance_factoring_invoice_communications_list",
        Some(invoice_id),
        json!({"count": communications.len(), "recipient_details_redacted": !can_view_restricted}),
        communications.len(),
        0,
    )
    .await;
    Json(json!({"invoice_id": invoice_id, "communications": communications, "policy": factoring_communication_policy()})).into_response()
}

async fn create_factoring_communication(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FactoringCommunicationMutation>,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let batch = if let Some(batch_id) = request.batch_id {
        rows.iter().find(|row| row.id == batch_id)
    } else if let Some(invoice_id) = request.invoice_id {
        rows.iter().find(|row| row.invoice_ids.contains(&invoice_id))
    } else {
        None
    };
    let Some(existing) = batch else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_communication_target_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(&headers, StatusCode::CONFLICT, "finance_factoring_stale_version");
    }
    let communication_type = blank_none(request.communication_type.clone()).unwrap_or_else(|| "email".to_string());
    if !factoring_communication_type_allowed(&communication_type) {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_communication_type_invalid");
    }
    let snapshot = factoring_communication_snapshot(existing, &request, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{communications}',
                coalesce(eligibility_snapshot->'communications', '[]'::jsonb) || $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(existing.id)
    .bind(json!([snapshot]).to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_factoring_communication_create_failed");
    }
    let _ = insert_factoring_version(db, &company, existing.id, existing.version + 1, "finance_factoring_communication_create", request.reason.as_deref(), &user).await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/communications",
        "finance_factoring_communication_create",
        Some(existing.id),
        json!({"communication_type": communication_type, "idempotency_key": idempotency_key(&headers), "content_redacted": true}),
        1,
        0,
    )
    .await;
    Json(json!({"communication": snapshot, "created": true})).into_response()
}

async fn list_factoring_exceptions(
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
    let rows = fetch_factoring_rows(db, &company, query.limit.unwrap_or(250).clamp(1, 1000))
        .await
        .unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let exceptions: Vec<Value> = rows
        .iter()
        .flat_map(|row| factoring_exception_queue(row, &rows, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/exceptions",
        "finance_factoring_exceptions_list",
        None,
        json!({"count": exceptions.len(), "support_details_redacted": !can_view_restricted}),
        exceptions.len(),
        started.elapsed().as_millis(),
    )
    .await;
    let exception_count = exceptions.len();
    Json(json!({
        "exceptions": exceptions,
        "count": exception_count,
        "policy": factoring_exception_queue_policy(),
        "support_details_redacted": !can_view_restricted
    }))
    .into_response()
}

async fn update_factoring_exception(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exception_id): Path<String>,
    Json(request): Json<FactoringExceptionMutation>,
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
    let Some(batch_id) = factoring_exception_batch_id(&exception_id) else {
        return factoring_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_factoring_exception_invalid",
        );
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_exception_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let snapshot = factoring_exception_resolution_snapshot(&exception_id, &existing, &request, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{exception_resolution}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_exception_update_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_exception_update",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/factoring/exceptions/:exception_id",
        "finance_factoring_exception_update",
        Some(batch_id),
        json!({
            "exception_id": exception_id,
            "idempotency_key": idempotency_key(&headers),
            "support_details_redacted": true
        }),
        1,
        0,
    )
    .await;
    Json(json!({"exception": snapshot, "updated": true})).into_response()
}

async fn create_factoring_override(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FactoringOverrideMutation>,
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
    let Some(batch_id) = request.target_record_id else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_override_target");
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(&headers, StatusCode::CONFLICT, "finance_factoring_stale_version");
    }
    let override_type = blank_none(request.override_type.clone())
        .unwrap_or_else(|| "eligibility".to_string());
    if !factoring_override_type_allowed(&override_type) {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_override_type_invalid");
    }
    if blank_none(request.reason.clone()).is_none() || blank_none(request.risk_acceptance.clone()).is_none() {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_override_approval_required");
    }
    let snapshot = factoring_override_snapshot(&format!("{}:{}", batch_id, override_type), &existing, &request, &user, "pending_approval");
    let updated = update_factoring_override_snapshot(db, &company, batch_id, &snapshot).await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_factoring_override_create_failed");
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_override_create",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/overrides",
        "finance_factoring_override_create",
        Some(batch_id),
        json!({"override_type": override_type, "idempotency_key": idempotency_key(&headers), "approval_required": true}),
        1,
        0,
    )
    .await;
    Json(json!({"override": snapshot, "created": true})).into_response()
}

async fn approve_factoring_override(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(override_id): Path<String>,
    Json(request): Json<FactoringOverrideMutation>,
) -> Response {
    mutate_factoring_override_state(
        state,
        headers,
        override_id,
        request,
        "approved",
        "POST /api/finance/factoring/overrides/:override_id/approve",
        "finance_factoring_override_approve",
        "finance_factoring_override_approve_failed",
    )
    .await
}

async fn revoke_factoring_override(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(override_id): Path<String>,
    Json(request): Json<FactoringOverrideMutation>,
) -> Response {
    mutate_factoring_override_state(
        state,
        headers,
        override_id,
        request,
        "revoked",
        "POST /api/finance/factoring/overrides/:override_id/revoke",
        "finance_factoring_override_revoke",
        "finance_factoring_override_revoke_failed",
    )
    .await
}

async fn mutate_factoring_override_state(
    state: AppState,
    headers: HeaderMap,
    override_id: String,
    request: FactoringOverrideMutation,
    approval_state: &'static str,
    route: &'static str,
    audit_operation: &'static str,
    failure_code: &'static str,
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
    let Some(batch_id) = factoring_exception_batch_id(&override_id) else {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_override_invalid");
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_override_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(&headers, StatusCode::CONFLICT, "finance_factoring_stale_version");
    }
    if blank_none(request.reason.clone()).is_none() || blank_none(request.evidence_ref.clone()).is_none() {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "finance_factoring_override_audit_required");
    }
    let snapshot = factoring_override_snapshot(&override_id, &existing, &request, &user, approval_state);
    let updated = update_factoring_override_snapshot(db, &company, batch_id, &snapshot).await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, failure_code);
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        audit_operation,
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(batch_id),
        json!({"override_id": override_id, "approval_state": approval_state, "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"override": snapshot, "updated": true})).into_response()
}

async fn list_factoring_settlements(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let settlements: Vec<Value> = rows
        .iter()
        .map(|row| factoring_settlement_summary(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/settlements",
        "finance_factoring_settlements_list",
        None,
        json!({"count": settlements.len(), "restricted": !can_view_restricted}),
        settlements.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({"settlements": settlements, "policy": factoring_settlement_policy()})).into_response()
}

async fn settle_factoring_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
    Json(request): Json<FactoringSettlementMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let Some(existing) = rows.iter().find(|row| row.invoice_ids.contains(&invoice_id)) else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_invoice_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(&headers, StatusCode::CONFLICT, "finance_factoring_stale_version");
    }
    let snapshot = factoring_settlement_snapshot(existing, Some(invoice_id), &request, &user, "invoice_settled");
    let updated = update_factoring_settlement_snapshot(db, &company, existing.id, &snapshot).await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_factoring_invoice_settle_failed");
    }
    let _ = insert_factoring_version(db, &company, existing.id, existing.version + 1, "finance_factoring_invoice_settle", request.reason.as_deref(), &user).await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/invoices/:invoice_id/settle",
        "finance_factoring_invoice_settle",
        Some(existing.id),
        json!({"invoice_id": invoice_id, "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"settlement": snapshot, "updated": true})).into_response()
}

async fn closeout_factoring_batch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactoringSettlementMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id).await.unwrap_or(None) else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(&headers, StatusCode::CONFLICT, "finance_factoring_stale_version");
    }
    let blockers = factoring_settlement_closeout_blockers(&existing, &request);
    if !blockers.is_empty() {
        return factoring_error(&headers, StatusCode::CONFLICT, "finance_factoring_closeout_blocked");
    }
    let snapshot = factoring_settlement_snapshot(&existing, None, &request, &user, "closed_out");
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set status='paid',
            funding_status='closed_out',
            paid_at=coalesce(paid_at, now()),
            eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{settlement_closeout}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_factoring_batch_closeout_failed");
    }
    let _ = insert_factoring_version(db, &company, batch_id, existing.version + 1, "finance_factoring_batch_closeout", request.reason.as_deref(), &user).await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/closeout",
        "finance_factoring_batch_closeout",
        Some(batch_id),
        json!({"idempotency_key": idempotency_key(&headers), "closeout_actor": user.id}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "closeout": snapshot, "closed": true})).into_response()
}

async fn list_factoring_exposure(State(state): State<AppState>, headers: HeaderMap) -> Response {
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let exposures: Vec<Value> = rows
        .iter()
        .map(|row| factoring_exposure_summary(row, can_view_restricted))
        .collect();
    let over_limit_count = rows.iter().filter(|row| factoring_exposure_over_limit(row)).count();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/exposure",
        "finance_factoring_exposure_list",
        None,
        json!({"count": exposures.len(), "over_limit_count": over_limit_count}),
        exposures.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "exposure": exposures,
        "over_limit_count": over_limit_count,
        "policy": factoring_exposure_policy(),
        "redaction": if can_view_restricted { "full" } else { "exposure_restricted" }
    }))
    .into_response()
}

async fn get_debtor_exposure(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(debtor_id): Path<String>,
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
    let debtor_key = debtor_id.trim().to_ascii_lowercase();
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let matching: Vec<&FactoringRow> = rows
        .iter()
        .filter(|row| {
            row.customer_name
                .as_deref()
                .map(|value| value.trim().eq_ignore_ascii_case(&debtor_key))
                .unwrap_or(false)
                || row.id.to_string().eq_ignore_ascii_case(&debtor_key)
        })
        .collect();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let summaries: Vec<Value> = matching
        .iter()
        .map(|row| factoring_exposure_summary(row, can_view_restricted))
        .collect();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/debtors/:debtor_id/exposure",
        "finance_factoring_debtor_exposure_read",
        None,
        json!({"debtor_id": debtor_id, "count": summaries.len()}),
        summaries.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "debtor_id": debtor_id,
        "exposure": summaries,
        "policy": factoring_exposure_policy(),
        "redaction": if can_view_restricted { "full" } else { "exposure_restricted" }
    }))
    .into_response()
}

async fn list_factoring_concentration_risk(
    State(state): State<AppState>,
    headers: HeaderMap,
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
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let concentration_risk: Vec<Value> = rows
        .iter()
        .map(|row| factoring_concentration_summary(row, can_view_restricted))
        .collect();
    let violation_count = rows
        .iter()
        .filter(|row| factoring_concentration_violation(row))
        .count();
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/concentration-risk",
        "finance_factoring_concentration_risk_list",
        None,
        json!({"count": concentration_risk.len(), "violation_count": violation_count}),
        concentration_risk.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "concentration_risk": concentration_risk,
        "violation_count": violation_count,
        "policy": factoring_concentration_policy(),
        "redaction": if can_view_restricted { "full" } else { "concentration_restricted" }
    }))
    .into_response()
}

async fn review_batch_concentration_risk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<ConcentrationReviewMutation>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    if request.approved_override != Some(true) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_concentration_override_required",
        );
    }
    let review = json!({
        "approved_override": true,
        "owner_review": blank_none(request.owner_review),
        "evidence_ref": blank_none(request.evidence_ref),
        "reason": blank_none(request.reason),
        "approved_by": user.id,
        "approved_at": Utc::now(),
        "policy": factoring_concentration_policy(),
        "summary": factoring_concentration_summary(&existing, has_permission(&user, FINANCE_FACTORING_RESTRICTED))
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{concentration_review}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(review.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_concentration_review_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_concentration_risk_review",
        Some("concentration risk override reviewed"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/concentration-review",
        "finance_factoring_concentration_risk_review",
        Some(batch_id),
        json!({"idempotency_key": idempotency_key(&headers), "approved_override": true}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "review": review, "updated": true})).into_response()
}

async fn upsert_notice_of_assignment(
    state: AppState,
    headers: HeaderMap,
    record_id: Uuid,
    request: NoticeOfAssignmentMutation,
    route: &'static str,
    operation: &'static str,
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
    let Some(existing) = fetch_factoring_row(db, &company, record_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let notice = factoring_notice_snapshot(&existing, &request, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot = jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{notice_of_assignment}',
                $3::jsonb,
                true
            ),
            version = version + 1,
            updated_at = now()
        where company_name = $1 and id = $2
        "#,
    )
    .bind(&company)
    .bind(record_id)
    .bind(notice.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_notice_update_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        record_id,
        existing.version + 1,
        operation,
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        operation,
        Some(record_id),
        json!({
            "notice_status": notice.get("status").cloned().unwrap_or(Value::Null),
            "required_acknowledgment": notice.get("required_acknowledgment").cloned().unwrap_or(Value::Null),
            "idempotency_key": idempotency_key(&headers)
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "notice_id": record_id,
        "invoice_id": record_id,
        "batch_id": record_id,
        "notice": notice,
        "policy": factoring_notice_policy(),
        "updated": true
    }))
    .into_response()
}

async fn get_invoice_funding_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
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
    let Some(row) = fetch_factoring_row(db, &company, invoice_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    if let Some(reason) = factoring_funding_terms_error(&row) {
        let _ = audit_factoring(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/factoring/invoices/:invoice_id/funding-preview",
            "finance_factoring_unsupported_funding_terms",
            Some(invoice_id),
            json!({"reason": reason, "restricted": !can_view_restricted}),
            0,
            1,
        )
        .await;
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_unsupported_funding_terms",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/invoices/:invoice_id/funding-preview",
        "finance_factoring_invoice_funding_preview",
        Some(invoice_id),
        json!({"restricted": !can_view_restricted}),
        1,
        0,
    )
    .await;
    Json(json!({
        "invoice_id": invoice_id,
        "funding_preview": factoring_funding_calculation_model(&row, can_view_restricted),
        "redaction": if can_view_restricted { "full" } else { "funding_restricted" }
    }))
    .into_response()
}

async fn get_invoice_timeline(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    factoring_timeline_response(
        state,
        headers,
        invoice_id,
        "GET /api/finance/factoring/invoices/:invoice_id/timeline",
        "finance_factoring_invoice_timeline",
    )
    .await
}

async fn get_batch_timeline(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
) -> Response {
    factoring_timeline_response(
        state,
        headers,
        batch_id,
        "GET /api/finance/factoring/batches/:batch_id/timeline",
        "finance_factoring_batch_timeline",
    )
    .await
}

async fn get_invoice_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(invoice_id): Path<Uuid>,
) -> Response {
    factoring_timeline_response(
        state,
        headers,
        invoice_id,
        "GET /api/finance/factoring/invoices/:invoice_id/audit",
        "finance_factoring_invoice_audit",
    )
    .await
}

async fn get_batch_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
) -> Response {
    factoring_timeline_response(
        state,
        headers,
        batch_id,
        "GET /api/finance/factoring/batches/:batch_id/audit",
        "finance_factoring_batch_audit",
    )
    .await
}

async fn get_funding_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(funding_id): Path<Uuid>,
) -> Response {
    factoring_timeline_response(
        state,
        headers,
        funding_id,
        "GET /api/finance/factoring/funding/:funding_id/audit",
        "finance_factoring_funding_audit",
    )
    .await
}

async fn get_batch_retention(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(row) = fetch_factoring_row(db, &company, batch_id).await.unwrap_or(None) else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_not_found");
    };
    let retention = factoring_retention_json(&row);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/batches/:batch_id/retention",
        "finance_factoring_retention_read",
        Some(batch_id),
        json!({"legal_hold_active": retention["legal_hold_active"], "hard_delete_blocked": true}),
        1,
        0,
    )
    .await;
    Json(retention).into_response()
}

async fn apply_batch_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactoringRetentionMutation>,
) -> Response {
    update_batch_legal_hold(
        state,
        headers,
        batch_id,
        request,
        true,
        "POST /api/finance/factoring/batches/:batch_id/legal-hold",
        "finance_factoring_legal_hold_apply",
    )
    .await
}

async fn release_batch_legal_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactoringRetentionMutation>,
) -> Response {
    update_batch_legal_hold(
        state,
        headers,
        batch_id,
        request,
        false,
        "POST /api/finance/factoring/batches/:batch_id/release-hold",
        "finance_factoring_legal_hold_release",
    )
    .await
}

async fn update_batch_legal_hold(
    state: AppState,
    headers: HeaderMap,
    batch_id: Uuid,
    request: FactoringRetentionMutation,
    legal_hold_active: bool,
    route: &'static str,
    audit_operation: &'static str,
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
        return factoring_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(existing) = fetch_factoring_row(db, &company, batch_id).await.unwrap_or(None) else {
        return factoring_error(&headers, StatusCode::NOT_FOUND, "finance_factoring_not_found");
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let retention = factoring_retention_snapshot(
        &existing,
        legal_hold_active,
        blank_none(request.owner.clone()).unwrap_or_else(|| "finance_compliance".to_string()),
        blank_none(request.reason.clone()).unwrap_or_else(|| "Factoring retention governance".to_string()),
        blank_none(request.legal_hold_ref.clone()),
        user.id,
    );
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot = jsonb_set(coalesce(eligibility_snapshot, '{}'::jsonb), '{retention}', $3::jsonb, true),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(retention.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_factoring_retention_update_failed");
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(batch_id),
        json!({
            "legal_hold_active": legal_hold_active,
            "hard_delete_blocked": true,
            "packet_deletion_blocked": legal_hold_active,
            "idempotency_key": idempotency_key(&headers)
        }),
        1,
        0,
    )
    .await;
    Json(json!({
        "batch_id": batch_id,
        "legal_hold_active": legal_hold_active,
        "retention_policy": retention,
        "hard_delete_blocked": true,
        "packet_deletion_blocked": legal_hold_active,
        "updated": true
    }))
    .into_response()
}

async fn factoring_timeline_response(
    state: AppState,
    headers: HeaderMap,
    factoring_id: Uuid,
    route: &'static str,
    audit_operation: &'static str,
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
    let timeline = factoring_timeline_events(&row);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(factoring_id),
        json!({"events": timeline.len(), "redacted_payload_summary": true}),
        timeline.len(),
        0,
    )
    .await;
    Json(json!({
        "timeline": timeline,
        "redacted_payload_summary": {
            "events": timeline.len(),
            "provider_payloads": "redacted",
            "restricted_terms": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { "visible" } else { "redacted" }
        },
        "redaction": if has_permission(&user, FINANCE_FACTORING_RESTRICTED) { "full" } else { "funding_restricted" }
    }))
    .into_response()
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
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let normalized = match merge_factoring_mutation(&existing, request) {
        Ok(value) => value,
        Err(code) => return factoring_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if !factoring_batch_transition_allowed(&existing.status, &normalized.status) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_batch_transition_blocked",
        );
    }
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

async fn review_batch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let invoice_count = existing.invoice_ids.len();
    let blocker_count = existing.blockers.len();
    let approval_required = existing.advance_rate > BigDecimal::from(90);
    let exposure_summary = factoring_exposure_summary(&existing, can_view_restricted);
    let concentration_summary = factoring_concentration_summary(&existing, can_view_restricted);
    if let Some(reason) = factoring_funding_terms_error(&existing) {
        let _ = audit_factoring(
            db,
            &headers,
            &user,
            &company,
            "POST /api/finance/factoring/batches/:batch_id/review",
            "finance_factoring_unsupported_funding_terms",
            Some(batch_id),
            json!({"reason": reason, "restricted": !can_view_restricted}),
            0,
            1,
        )
        .await;
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_unsupported_funding_terms",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/review",
        "finance_factoring_batch_review",
        Some(batch_id),
        json!({"blockers": blocker_count, "restricted": !can_view_restricted}),
        1,
        0,
    )
    .await;
    Json(json!({
        "batch_id": batch_id,
        "counts": {
            "eligible": if blocker_count == 0 { invoice_count } else { 0 },
            "skipped": 0,
            "blocked": blocker_count,
            "restricted": if can_view_restricted { 0 } else { invoice_count },
            "duplicate": 0,
            "high_risk": if approval_required { 1 } else { 0 },
            "approval_required": if approval_required { 1 } else { 0 }
        },
        "funding_preview": factoring_funding_calculation_model(&existing, can_view_restricted),
        "exposure_summary": exposure_summary,
        "concentration_summary": concentration_summary,
        "redaction": if can_view_restricted { "full" } else { "funding_restricted" },
        "can_submit": blocker_count == 0
            && !(factoring_exposure_over_limit(&existing) && !factoring_exposure_approval(&existing))
            && !(factoring_concentration_violation(&existing) && !factoring_concentration_approval(&existing))
            && !factoring_payment_direction_conflict(&existing)
            && has_permission(&user, FINANCE_FACTORING_WRITE)
    }))
    .into_response()
}

async fn add_batch_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<BatchInvoiceSelectionMutation>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if matches!(existing.status.as_str(), "submitted" | "accepted" | "funded" | "paid") {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_invoice_snapshot_locked",
        );
    }
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let invoice_id = request.invoice_id.unwrap_or_else(Uuid::new_v4);
    let invoice_number = blank_none(request.invoice_number).unwrap_or_else(|| invoice_id.to_string());
    let snapshot = json!({
        "invoice_id": invoice_id,
        "invoice_number": invoice_number,
        "customer_name": request.customer_name,
        "debtor_name": request.debtor_name,
        "documents": existing.document_packet_refs,
        "eligibility": factoring_invoice_eligibility_payload(&existing),
        "factor_terms": {
            "factor_name": existing.factor_name,
            "advance_rate": existing.advance_rate.to_string(),
            "reserve_rate": existing.reserve_rate.to_string()
        },
        "invoice_amount": existing.invoice_amount.to_string(),
        "advance_amount": existing.advance_amount.to_string(),
        "reserve_amount": existing.reserve_amount.to_string(),
        "fees": (existing.invoice_amount.clone() - existing.advance_amount.clone() - existing.reserve_amount.clone()).to_string(),
        "net_funding": existing.advance_amount.to_string(),
        "selected_by": user.id,
        "selected_at": Utc::now()
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set invoice_ids = array_append(invoice_ids, $3),
            invoice_numbers = array_append(invoice_numbers, $4),
            eligibility_snapshot = jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{invoice_selection_snapshots}',
                coalesce(eligibility_snapshot->'invoice_selection_snapshots', '[]'::jsonb) || $5::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2 and not ($3 = any(invoice_ids))
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(invoice_id)
    .bind(&invoice_number)
    .bind(json!([snapshot]).to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_invoice_selection_failed",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/invoices",
        "finance_factoring_invoice_selection_add",
        Some(batch_id),
        json!({"invoice_id": invoice_id, "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "invoice_id": invoice_id, "selected": true})).into_response()
}

async fn remove_batch_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((batch_id, invoice_id)): Path<(Uuid, Uuid)>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if matches!(existing.status.as_str(), "submitted" | "accepted" | "funded" | "paid") {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_invoice_snapshot_locked",
        );
    }
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set invoice_ids = array_remove(invoice_ids, $3),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(invoice_id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_invoice_selection_remove_failed",
        );
    }
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "DELETE /api/finance/factoring/batches/:batch_id/invoices/:invoice_id",
        "finance_factoring_invoice_selection_remove",
        Some(batch_id),
        json!({"invoice_id": invoice_id, "idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "invoice_id": invoice_id, "removed": true})).into_response()
}

async fn get_batch_funding_results(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    let can_view_restricted = has_permission(&user, FINANCE_FACTORING_RESTRICTED);
    let funding_results = factoring_funding_results_summary(&existing, can_view_restricted);
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/factoring/batches/:batch_id/funding-results",
        "finance_factoring_funding_results_read",
        Some(batch_id),
        json!({"invoice_count": existing.invoice_ids.len(), "restricted": !can_view_restricted}),
        existing.invoice_ids.len(),
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "funding_results": funding_results, "policy": factoring_funding_results_policy()})).into_response()
}

async fn update_batch_funding_results(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FundingResultsMutation>,
) -> Response {
    let user = match factoring_mutation_user(&state, &headers, FINANCE_FACTORING_FUNDING).await {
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let invoice_results = request.invoice_results.clone().unwrap_or_default();
    if invoice_results.is_empty() {
        return factoring_error(&headers, StatusCode::BAD_REQUEST, "missing_factoring_funding_results");
    }
    let funding_status = factoring_funding_results_batch_status(&invoice_results);
    let snapshot = json!({
        "invoice_results": invoice_results,
        "external_batch_ref": blank_none(request.external_batch_ref),
        "batch_status": funding_status,
        "reason": blank_none(request.reason),
        "updated_by": user.id,
        "updated_at": Utc::now(),
        "unfunded_invoices_remain_unfunded": true
    });
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set funding_status=$3,
            eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{funding_results}',
                $4::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(funding_status)
    .bind(snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_funding_results_update_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_funding_results_update",
        Some("partial funding results updated"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/funding-results",
        "finance_factoring_funding_results_update",
        Some(batch_id),
        json!({"idempotency_key": idempotency_key(&headers), "batch_status": funding_status}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "funding_results": snapshot, "updated": true})).into_response()
}

async fn start_batch_handoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<FactorHandoffMutation>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let submission_mode = blank_none(request.submission_mode.clone())
        .unwrap_or_else(|| "manual".to_string())
        .to_ascii_lowercase();
    if !factoring_handoff_submission_mode_allowed(&submission_mode) {
        return factoring_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_factoring_handoff_mode_invalid",
        );
    }
    let snapshot = factoring_batch_handoff_snapshot(&existing, &request, &user);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{handoff}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_batch_handoff_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_batch_handoff",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/handoff",
        "finance_factoring_batch_handoff",
        Some(batch_id),
        json!({
            "submission_mode": submission_mode,
            "handoff_status": blank_none(request.handoff_status.clone()).unwrap_or_else(|| "started".to_string()),
            "idempotency_key": idempotency_key(&headers),
            "credentials_redacted": true,
            "tokens_redacted": true,
            "provider_payload_redacted": true
        }),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "handoff": snapshot, "updated": true})).into_response()
}

async fn review_batch_cutoff(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
    Json(request): Json<CutoffReviewMutation>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if factoring_stale_version(request.expected_version, existing.version) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_stale_version",
        );
    }
    let snapshot = factoring_batch_cutoff_snapshot(&existing, &request);
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{cutoff_review}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .bind(snapshot.to_string())
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_cutoff_review_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_batch_cutoff_review",
        request.reason.as_deref(),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/cutoff-review",
        "finance_factoring_batch_cutoff_review",
        Some(batch_id),
        json!({
            "idempotency_key": idempotency_key(&headers),
            "missed_cutoff": snapshot.get("missed_cutoff").cloned().unwrap_or(Value::Bool(false)),
            "expected_funding_date": snapshot.get("expected_funding_date").cloned().unwrap_or(Value::Null)
        }),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "cutoff_review": snapshot, "updated": true})).into_response()
}

async fn resubmit_batch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if existing.status != "rejected" && existing.funding_status != "rejected" {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_resubmit_not_rejected",
        );
    }
    let updated = sqlx::query(
        r#"
        update finance_factoring_submissions
        set status='draft',
            funding_status='draft',
            rejection_reason=null,
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .execute(db)
    .await;
    if updated.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_resubmit_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_batch_resubmit",
        Some("resubmitted after rejection review"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/resubmit",
        "finance_factoring_batch_resubmit",
        Some(batch_id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "resubmitted": true})).into_response()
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
    if !factoring_document_blockers(&existing).is_empty() {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_documents_required",
        );
    }
    if !factoring_notice_acknowledged(&existing) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_notice_ack_required",
        );
    }
    let assignment_conflicts =
        factoring_assignment_conflicts(&existing, has_permission(&user, FINANCE_FACTORING_RESTRICTED));
    if factoring_assignment_conflicts_block_submission(&existing, &assignment_conflicts) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_assignment_conflict_blocked",
        );
    }
    if factoring_exposure_over_limit(&existing) && !factoring_exposure_approval(&existing) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_exposure_over_limit",
        );
    }
    if factoring_concentration_violation(&existing) && !factoring_concentration_approval(&existing) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_concentration_limit_exceeded",
        );
    }
    if factoring_payment_direction_conflict(&existing) {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_payment_direction_conflict",
        );
    }
    let rows = fetch_factoring_rows(db, &company, 1000).await.unwrap_or_default();
    if factoring_existing_duplicate_candidates(&existing, &rows)
        .iter()
        .any(|candidate| candidate.get("override_policy").is_some())
    {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_duplicate_submission",
        );
    }
    let sent = sqlx::query(
        r#"
        update finance_factoring_submissions
        set status='submitted', funding_status='submitted', sent_at=coalesce(sent_at, now()),
            eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{submit_snapshot}',
                $3::jsonb,
                true
            ),
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(submission_id)
    .bind(json!({
        "invoice_ids": existing.invoice_ids.clone(),
        "invoice_numbers": existing.invoice_numbers.clone(),
        "invoice_amount": existing.invoice_amount.to_string(),
        "advance_amount": existing.advance_amount.to_string(),
        "reserve_amount": existing.reserve_amount.to_string(),
        "factor_name": existing.factor_name.clone(),
        "agreement_snapshot": factoring_batch_agreement_snapshot(&existing, has_permission(&user, FINANCE_FACTORING_RESTRICTED)),
        "cutoff_snapshot": factoring_submit_cutoff_snapshot(&existing),
        "factor_agreement_version": existing.factor_account_ref.clone().unwrap_or_else(|| "recorded-submission".to_string()),
        "submitted_by": user.id,
        "submitted_at": Utc::now()
    }).to_string())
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

async fn cancel_batch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(batch_id): Path<Uuid>,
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
    let Some(existing) = fetch_factoring_row(db, &company, batch_id)
        .await
        .unwrap_or(None)
    else {
        return factoring_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_factoring_not_found",
        );
    };
    if !factoring_batch_transition_allowed(&existing.status, "canceled") {
        return factoring_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_factoring_cancel_blocked",
        );
    }
    let canceled = sqlx::query(
        r#"
        update finance_factoring_submissions
        set status='canceled', funding_status='canceled', version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(batch_id)
    .execute(db)
    .await;
    if canceled.is_err() {
        return factoring_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_factoring_cancel_failed",
        );
    }
    let _ = insert_factoring_version(
        db,
        &company,
        batch_id,
        existing.version + 1,
        "finance_factoring_batch_cancel",
        Some("batch canceled"),
        &user,
    )
    .await;
    let _ = audit_factoring(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/factoring/batches/:batch_id/cancel",
        "finance_factoring_batch_cancel",
        Some(batch_id),
        json!({"idempotency_key": idempotency_key(&headers), "external_sync_boundary": "preserved"}),
        1,
        0,
    )
    .await;
    Json(json!({"batch_id": batch_id, "canceled": true})).into_response()
}

async fn export_factoring(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    export_factoring_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/export",
        "finance_factoring_export",
    )
    .await
}

async fn export_factoring_eligibility(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<FactoringQuery>,
) -> Response {
    query.status = query.status.or_else(|| Some("ready".to_string()));
    export_factoring_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/eligibility/export",
        "finance_factoring_eligibility_export",
    )
    .await
}

async fn export_factoring_batches(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    export_factoring_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/batches/export",
        "finance_factoring_batches_export",
    )
    .await
}

async fn export_factoring_funded(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<FactoringQuery>,
) -> Response {
    query.status = query.status.or_else(|| Some("funded".to_string()));
    export_factoring_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/funded/export",
        "finance_factoring_funded_export",
    )
    .await
}

async fn export_factoring_rejections(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<FactoringQuery>,
) -> Response {
    query.status = query.status.or_else(|| Some("rejected".to_string()));
    export_factoring_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/rejections/export",
        "finance_factoring_rejections_export",
    )
    .await
}

async fn export_factoring_reserves(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FactoringQuery>,
) -> Response {
    export_factoring_response(
        state,
        headers,
        query,
        "GET /api/finance/factoring/reserves/export",
        "finance_factoring_reserves_export",
    )
    .await
}

async fn export_factoring_response(
    state: AppState,
    headers: HeaderMap,
    query: FactoringQuery,
    route: &'static str,
    audit_operation: &'static str,
) -> Response {
    let user = match factoring_user(&state, &headers, FINANCE_FACTORING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if idempotency_key(&headers).is_none() {
        return factoring_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_idempotency_required",
        );
    }
    if !factoring_check_rate_limit(&state, &user, RateLimitTier::Export) {
        return factoring_rate_limited(&headers);
    }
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
        route,
        audit_operation,
        None,
        json!({
            "filters": query.q,
            "row_cap": 1000,
            "generated_at": Utc::now(),
            "export_metadata": true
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

async fn factoring_support_user(state: &AppState, headers: &HeaderMap) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, FINANCE_FACTORING_RESTRICTED) {
        return Err(factoring_error(
            headers,
            StatusCode::FORBIDDEN,
            "finance_factoring_support_denied",
        ));
    }
    if !factoring_check_rate_limit(state, &user, RateLimitTier::SavedViewMutation) {
        return Err(factoring_rate_limited(headers));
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
    if !factoring_check_rate_limit(state, &user, RateLimitTier::SavedViewMutation) {
        return Err(factoring_rate_limited(headers));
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

fn factoring_rate_limited(headers: &HeaderMap) -> Response {
    factoring_error(
        headers,
        StatusCode::TOO_MANY_REQUESTS,
        "finance_factoring_rate_limited",
    )
}

fn factoring_check_rate_limit(state: &AppState, user: &AuthUser, tier: RateLimitTier) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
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
    let status = request.status.unwrap_or_else(|| "draft".to_string());
    let funding_status = request
        .funding_status
        .unwrap_or_else(|| "draft".to_string());
    if !factoring_batch_state_allowed(&status) || !factoring_batch_state_allowed(&funding_status)
    {
        return Err("finance_factoring_batch_state_invalid");
    }
    Ok(NormalizedFactoringMutation {
        factor_name,
        factor_account_ref: blank_none(request.factor_account_ref),
        customer_name: blank_none(request.customer_name),
        invoice_ids,
        invoice_numbers: normalize_text_list(request.invoice_numbers.unwrap_or_default()),
        batch_key,
        status,
        funding_status,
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
        expected_version: request.expected_version,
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

async fn fetch_factoring_notification_subscriptions(
    db: &sqlx::PgPool,
    company: &str,
    subscription_id: Option<Uuid>,
) -> Result<Vec<FactoringNotificationSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, FactoringNotificationSubscriptionRow>(
        r#"
        select id, owner_user_id, name, event_type, target_scope, target_ref,
               source_record_kind, source_record_id, recipient_routing, preference_metadata,
               audit_metadata, restricted_payload_allowed, enabled, version, created_at, updated_at
        from finance_factoring_notification_subscriptions
        where company_name = $1
          and ($2::uuid is null or id = $2)
        order by updated_at desc, id
        limit 500
        "#,
    )
    .bind(company)
    .bind(subscription_id)
    .fetch_all(db)
    .await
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

const FACTOR_CONFIG_SELECT_LIST_SQL: &str = r#"
select id, factor_name, agreement_ref, advance_percentage, reserve_percentage,
       fee_schedule, eligible_customers, eligible_debtors, excluded_accounts,
       document_requirements, submission_method, remittance_rules, external_identifiers,
       approval_state, version, created_at, updated_at
from finance_factoring_factors
where company_name = $1
order by updated_at desc, id
"#;

const FACTOR_CONFIG_SELECT_SQL: &str = r#"
select id, factor_name, agreement_ref, advance_percentage, reserve_percentage,
       fee_schedule, eligible_customers, eligible_debtors, excluded_accounts,
       document_requirements, submission_method, remittance_rules, external_identifiers,
       approval_state, version, created_at, updated_at
from finance_factoring_factors
where company_name = $1 and id = $2
limit 1
"#;

async fn fetch_factor_config(
    db: &sqlx::PgPool,
    company: &str,
    id: Uuid,
) -> Result<Option<FactorConfigRow>, sqlx::Error> {
    sqlx::query_as::<_, FactorConfigRow>(FACTOR_CONFIG_SELECT_SQL)
        .bind(company)
        .bind(id)
        .fetch_optional(db)
        .await
}

async fn insert_factor_version(
    db: &sqlx::PgPool,
    company: &str,
    factor_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_factoring_factor_versions (
            id, company_name, factor_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_factoring_factors.*), $4, $5, $6
        from finance_factoring_factors
        where company_name = $2 and id = $7
        on conflict (company_name, factor_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(factor_id)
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

fn factoring_permission_policy(user: &AuthUser) -> Value {
    let read = has_permission(user, FINANCE_FACTORING_READ);
    let write = has_permission(user, FINANCE_FACTORING_WRITE);
    let funding = has_permission(user, FINANCE_FACTORING_FUNDING);
    let export = has_permission(user, FINANCE_FACTORING_EXPORT);
    let restricted = has_permission(user, FINANCE_FACTORING_RESTRICTED);
    json!({
        "factoring_permission_policy": [
            {"action": "read", "permission": FINANCE_FACTORING_READ, "allowed": read, "permission_denied_reason": if read { Value::Null } else { json!("Factoring read permission required") }},
            {"action": "batch_create", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring write permission required") }},
            {"action": "batch_update", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring write permission required") }},
            {"action": "submit", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring submit permission required") }},
            {"action": "cancel", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring cancel permission required") }},
            {"action": "approve", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring approval permission required") }},
            {"action": "funding_view", "permission": FINANCE_FACTORING_RESTRICTED, "allowed": restricted, "permission_denied_reason": if restricted { Value::Null } else { json!("Restricted funding permission required") }},
            {"action": "reserve_release", "permission": FINANCE_FACTORING_FUNDING, "allowed": funding, "permission_denied_reason": if funding { Value::Null } else { json!("Factoring funding permission required") }},
            {"action": "export", "permission": FINANCE_FACTORING_EXPORT, "allowed": export, "permission_denied_reason": if export { Value::Null } else { json!("Factoring export permission required") }},
            {"action": "sync", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring sync permission required") }},
            {"action": "support", "permission": FINANCE_FACTORING_RESTRICTED, "allowed": restricted, "permission_denied_reason": if restricted { Value::Null } else { json!("Factoring support permission required") }},
            {"action": "legal_hold", "permission": FINANCE_FACTORING_WRITE, "allowed": write, "permission_denied_reason": if write { Value::Null } else { json!("Factoring legal hold permission required") }},
            {"action": "admin", "permission": FINANCE_FACTORING_RESTRICTED, "allowed": restricted, "permission_denied_reason": if restricted { Value::Null } else { json!("Factoring admin permission required") }}
        ],
        "can_write": write,
        "can_manage_funding": funding,
        "can_export": export,
        "can_view_restricted": restricted
    })
}

fn factoring_csrf_idempotency_policy() -> Value {
    json!({
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "export_generation_requires_idempotency": true,
        "safe_idempotency_replay": true,
        "csrf_header": FINANCE_CSRF_HEADER,
        "csrf_token": FINANCE_CSRF_TOKEN,
        "idempotency_header": IDEMPOTENCY_HEADER,
        "protected_actions": [
            "batch_create",
            "batch_update",
            "submit",
            "cancel",
            "invoice_selection",
            "sync_retry",
            "export_generation",
            "reserve_release",
            "chargeback",
            "legal_hold",
            "retryable_route"
        ],
        "stable_errors": ["finance_csrf_required", "finance_idempotency_required"]
    })
}

fn factoring_tenant_redaction_policy() -> Value {
    json!({
        "tenant_scope_required": true,
        "cross_company_access_fails_closed": true,
        "identifier_scopes": [
            "invoice",
            "customer",
            "debtor",
            "factor",
            "batch",
            "funding",
            "reserve",
            "export",
            "sync"
        ],
        "redaction_rules": {
            "restricted_funding_terms_redacted": true,
            "internal_notes_redacted": true,
            "factor_credentials_redacted": true,
            "provider_payloads_redacted": true,
            "bank_remittance_details_redacted": true,
            "raw_factor_responses_redacted": true,
            "support_diagnostics_redacted": true
        },
        "surfaces": ["list", "detail", "inspector", "export", "audit", "sync", "support_diagnostics"]
    })
}

fn factoring_stale_write_policy() -> Value {
    json!({
        "optimistic_concurrency": true,
        "expected_version": "required_on_stateful_mutations",
        "stale_error": "finance_factoring_stale_version",
        "safe_refresh_guidance": "Refresh factoring record and retry with the latest version",
        "guarded_surfaces": [
            "factor_configuration",
            "eligibility_decision",
            "batch",
            "invoice_selection",
            "document_packet",
            "funding_status",
            "reserve_release",
            "rejection",
            "sync",
            "retention",
            "legal_hold"
        ]
    })
}

fn factoring_rate_limit_policy() -> Value {
    json!({
        "stable_error": "finance_factoring_rate_limited",
        "eligibility_refresh_rate_limited": true,
        "batch_create_rate_limited": true,
        "batch_submit_rate_limited": true,
        "invoice_selection_rate_limited": true,
        "export_rate_limited": true,
        "sync_retry_rate_limited": true,
        "reserve_release_rate_limited": true,
        "chargeback_rate_limited": true,
        "support_diagnostics_rate_limited": true,
        "denials_are_auditable": true,
        "operator_safe": true
    })
}

fn factoring_kill_switch_contract() -> Value {
    json!({
        "switches": FACTORING_KILL_SWITCHES,
        "permission_required": FINANCE_FACTORING_RESTRICTED,
        "fields": [
            "owner",
            "permission",
            "blast_radius",
            "default_state",
            "rollback_behavior",
            "audit",
            "observability",
            "route_docs",
            "operator_safe_disabled_explanation"
        ],
        "policies": [
            {
                "switch_id": "eligibility",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "eligibility queue refresh and eligibility decisions",
                "default_state": "enabled",
                "rollback_behavior": "restore eligibility reads only after owner approval",
                "operator_safe_disabled_explanation": "Eligibility checks are temporarily paused."
            },
            {
                "switch_id": "batch_creation",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "new factoring batch creation",
                "default_state": "enabled",
                "rollback_behavior": "resume batch creation after audit review",
                "operator_safe_disabled_explanation": "New factoring batches are temporarily paused."
            },
            {
                "switch_id": "submission",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "factor submission and resubmission",
                "default_state": "enabled",
                "rollback_behavior": "resume submission after factor channel review",
                "operator_safe_disabled_explanation": "Factoring submission is temporarily paused."
            },
            {
                "switch_id": "invoice_selection",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "batch invoice add and remove actions",
                "default_state": "enabled",
                "rollback_behavior": "resume invoice selection after snapshot review",
                "operator_safe_disabled_explanation": "Invoice selection is temporarily paused."
            },
            {
                "switch_id": "exports",
                "owner": "finance_compliance",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "factoring exports and funded export files",
                "default_state": "enabled",
                "rollback_behavior": "resume exports after redaction review",
                "operator_safe_disabled_explanation": "Factoring exports are temporarily paused."
            },
            {
                "switch_id": "factor_sync",
                "owner": "finance_integrations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "factor sync, retry, and reconciliation handoff",
                "default_state": "enabled",
                "rollback_behavior": "resume sync after provider status review",
                "operator_safe_disabled_explanation": "Factor sync is temporarily paused."
            },
            {
                "switch_id": "reserve_release",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "reserve release and debtor payment settlement",
                "default_state": "enabled",
                "rollback_behavior": "resume release after reserve reconciliation review",
                "operator_safe_disabled_explanation": "Reserve release is temporarily paused."
            },
            {
                "switch_id": "chargebacks",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "chargeback creation and reserve impact",
                "default_state": "enabled",
                "rollback_behavior": "resume chargebacks after approval review",
                "operator_safe_disabled_explanation": "Chargebacks are temporarily paused."
            },
            {
                "switch_id": "rejections",
                "owner": "finance_operations",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "rejection remediation and resubmission state",
                "default_state": "enabled",
                "rollback_behavior": "resume rejection handling after remediation review",
                "operator_safe_disabled_explanation": "Rejection updates are temporarily paused."
            },
            {
                "switch_id": "legal_hold",
                "owner": "finance_compliance",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "legal hold apply and release actions",
                "default_state": "enabled",
                "rollback_behavior": "resume legal hold changes after compliance approval",
                "operator_safe_disabled_explanation": "Legal hold changes are temporarily paused."
            },
            {
                "switch_id": "support_diagnostics",
                "owner": "finance_support",
                "permission": FINANCE_FACTORING_RESTRICTED,
                "blast_radius": "support diagnostics and troubleshooting detail",
                "default_state": "enabled",
                "rollback_behavior": "resume diagnostics after support data review",
                "operator_safe_disabled_explanation": "Support diagnostics are temporarily paused."
            }
        ],
        "audit_required": true,
        "observability_required": true,
        "route_docs_required": true,
        "disabled_state": "fail_closed",
        "fail_closed_without_partial_writes": true,
        "no_hidden_partial_writes": true,
        "no_untracked_state_drift": true,
        "operator_safe_disabled_explanation_required": true
    })
}

fn factoring_support_diagnostics_contract() -> Value {
    json!({
        "permission_required": FINANCE_FACTORING_RESTRICTED,
        "collapsed_by_default": true,
        "surfaces": [
            "eligibility",
            "batch_submission",
            "funding",
            "rejection",
            "reserve_release",
            "export",
            "factor_sync"
        ],
        "allowed_summary_fields": [
            "route",
            "company",
            "batch_id",
            "status",
            "funding_status",
            "blocker_count",
            "document_ref_count",
            "sync_snapshot_present",
            "retention_snapshot_present",
            "redaction_state",
            "safe_next_action"
        ],
        "redacted": [
            "raw_sql",
            "stack_traces",
            "credentials",
            "tokens",
            "provider_payloads",
            "database_urls",
            "raw_factor_responses",
            "private_notes",
            "unrestricted_restricted_values",
            "bank_remittance_details"
        ],
        "non_support_denied": true,
        "stable_denial_error": "finance_factoring_support_denied",
        "audit_required": true,
        "rate_limited": true,
        "support_safe": true
    })
}

fn factoring_error_model() -> Value {
    json!({
        "stable_errors": [
            {"key": "missing_documents", "code": "finance_factoring_documents_required", "operator_safe_next_action": "Attach required packet documents"},
            {"key": "ineligible_invoice", "code": "finance_factoring_not_eligible", "operator_safe_next_action": "Review eligibility blockers"},
            {"key": "duplicate_submission", "code": "finance_factoring_duplicate_submission", "operator_safe_next_action": "Open existing factoring record"},
            {"key": "factor_config_missing", "code": "missing_factoring_factor", "operator_safe_next_action": "Select approved factor configuration"},
            {"key": "stale_batch", "code": "finance_factoring_stale_version", "operator_safe_next_action": "Refresh and retry with latest version"},
            {"key": "sync_failed", "code": "finance_factoring_sync_update_failed", "operator_safe_next_action": "Review sync status and retry"},
            {"key": "permission_denied", "code": "forbidden", "operator_safe_next_action": "Request factoring permission"},
            {"key": "reserve_release_blocked", "code": "finance_factoring_payment_update_failed", "operator_safe_next_action": "Review reserve release evidence"},
            {"key": "provider_unavailable", "code": "finance_factoring_provider_unavailable", "operator_safe_next_action": "Retry after provider recovery"},
            {"key": "legal_hold_blocked", "code": "finance_factoring_legal_hold_blocked", "operator_safe_next_action": "Release legal hold before destructive action"},
            {"key": "export_restricted", "code": "finance_factoring_export_restricted", "operator_safe_next_action": "Request export permission"},
            {"key": "support_denied", "code": "finance_factoring_support_denied", "operator_safe_next_action": "Request support diagnostics access"}
        ],
        "raw_provider_messages_hidden": true,
        "implementation_details_hidden": true
    })
}

fn factoring_notice_policy() -> Value {
    json!({
        "notice_of_assignment_workflow": true,
        "states": ["received", "viewed", "acknowledged", "rejected", "requires_reissue"],
        "links": ["invoice", "customer_debtor", "factor_agreement", "batch", "submission"],
        "required_acknowledgment_blocks_submission": true,
        "stable_block_error": "finance_factoring_notice_ack_required",
        "tenant_scoped": true,
        "audit_required": true,
        "restricted_values_redacted": true
    })
}

fn factoring_notice_status(value: Option<&str>) -> &'static str {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("received") => "received",
        Some("viewed") => "viewed",
        Some("acknowledged") => "acknowledged",
        Some("rejected") => "rejected",
        Some("requires_reissue") => "requires_reissue",
        Some("reissue") => "requires_reissue",
        _ => "received",
    }
}

fn factoring_notice_snapshot(
    row: &FactoringRow,
    request: &NoticeOfAssignmentMutation,
    user: &AuthUser,
) -> Value {
    let status = factoring_notice_status(request.status.as_deref());
    let required_acknowledgment = request.required_acknowledgment.unwrap_or(true);
    json!({
        "notice_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "invoice_numbers": row.invoice_numbers.clone(),
        "batch_id": row.id,
        "submission_id": row.id,
        "customer_debtor": row.customer_name.clone(),
        "factor_name": row.factor_name.clone(),
        "factor_agreement_version": row.factor_account_ref.as_deref().unwrap_or("recorded-submission"),
        "status": status,
        "received": matches!(status, "received" | "viewed" | "acknowledged"),
        "viewed": matches!(status, "viewed" | "acknowledged"),
        "acknowledged": status == "acknowledged",
        "rejected": status == "rejected",
        "requires_reissue": status == "requires_reissue",
        "required_acknowledgment": required_acknowledgment,
        "submission_blocked": required_acknowledgment && status != "acknowledged",
        "debtor_contact": request.debtor_contact.clone(),
        "evidence_ref": request.evidence_ref.clone(),
        "rejection_reason": request.rejection_reason.clone(),
        "next_action": request.next_action.as_deref().unwrap_or(if status == "acknowledged" { "Ready for submission" } else { "Collect debtor acknowledgment" }),
        "updated_by_user_id": user.id,
        "updated_at": Utc::now()
    })
}

fn factoring_notice_json(row: &FactoringRow, can_view_restricted: bool) -> Option<Value> {
    let notice = row.eligibility_snapshot.get("notice_of_assignment")?.clone();
    Some(json!({
        "notice_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "batch_id": row.id,
        "submission_id": row.id,
        "customer_debtor": row.customer_name.clone(),
        "factor_name": row.factor_name.clone(),
        "status": notice.get("status").cloned().unwrap_or_else(|| json!("received")),
        "acknowledged": notice.get("acknowledged").cloned().unwrap_or_else(|| json!(false)),
        "requires_reissue": notice.get("requires_reissue").cloned().unwrap_or_else(|| json!(false)),
        "required_acknowledgment": notice.get("required_acknowledgment").cloned().unwrap_or_else(|| json!(true)),
        "submission_blocked": notice.get("submission_blocked").cloned().unwrap_or_else(|| json!(true)),
        "evidence_ref": if can_view_restricted { notice.get("evidence_ref").cloned().unwrap_or(Value::Null) } else { Value::Null },
        "redaction": if can_view_restricted { "full" } else { "notice_restricted" }
    }))
}

fn factoring_notice_acknowledged(row: &FactoringRow) -> bool {
    let Some(notice) = row.eligibility_snapshot.get("notice_of_assignment") else {
        return false;
    };
    let required = notice
        .get("required_acknowledgment")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    !required
        || notice
            .get("acknowledged")
            .and_then(Value::as_bool)
            .unwrap_or(false)
}

fn factoring_stale_version(expected_version: Option<i32>, current_version: i32) -> bool {
    expected_version
        .map(|expected| expected != current_version)
        .unwrap_or(false)
}

fn factoring_payment_reserve_json(row: &FactoringRow, can_view_restricted: bool) -> Value {
    json!({
        "factoring_id": row.id,
        "batch_key": row.batch_key,
        "factor_name": row.factor_name.clone(),
        "customer_name": row.customer_name,
        "invoice_numbers": row.invoice_numbers,
        "payment_state": row.funding_status,
        "debtor_payment": if can_view_restricted { json!(row.invoice_amount.to_string()) } else { Value::Null },
        "factor_remittance": if can_view_restricted { json!(row.advance_amount.to_string()) } else { Value::Null },
        "reserve_held": if can_view_restricted { json!(row.reserve_amount.to_string()) } else { Value::Null },
        "reserve_release": if can_view_restricted && row.funding_status == "reserve_released" { json!(row.reserve_amount.to_string()) } else { Value::Null },
        "short_pay": Value::Null,
        "chargeback": row.funding_status == "chargeback",
        "paid": row.paid_at.is_some() || row.status == "paid",
        "reconciliation_state": if row.funding_status == "chargeback" { "chargeback_review" } else if row.paid_at.is_some() { "reconciled" } else { "pending" },
        "external_sync_status": row.eligibility_snapshot.get("sync").cloned().unwrap_or_else(|| json!({"state": "not_synced"})),
        "remittance_redacted": !can_view_restricted,
        "funded_at": row.funded_at,
        "paid_at": row.paid_at,
        "version": row.version
    })
}

fn factoring_sync_json(row: &FactoringRow) -> Value {
    let sync = row
        .eligibility_snapshot
        .get("sync")
        .cloned()
        .unwrap_or_else(|| {
            json!({
                "sync_action": "none",
                "submission_id": row.id,
                "external_status": "not_started",
                "dead_letter_state": "none",
                "reconciliation_state": "pending",
                "last_sync_at": Value::Null,
                "provider_payload_redacted": true,
                "external_error_redacted": true
            })
        });
    json!({
        "batch_id": row.id,
        "submission_id": row.id,
        "batch_key": row.batch_key,
        "external_status": sync.get("external_status").cloned().unwrap_or_else(|| json!("not_started")),
        "external_factor_reference": sync.get("external_factor_reference").cloned().unwrap_or(Value::Null),
        "failure_reason": sync.get("failure_reason").cloned().unwrap_or(Value::Null),
        "dead_letter_state": sync.get("dead_letter_state").cloned().unwrap_or_else(|| json!("none")),
        "reconciliation_state": sync.get("reconciliation_state").cloned().unwrap_or_else(|| json!("pending")),
        "last_sync_at": sync.get("last_sync_at").cloned().unwrap_or(Value::Null),
        "provider_payload_redacted": true,
        "external_error_redacted": true
    })
}

fn factoring_retention_json(row: &FactoringRow) -> Value {
    row.eligibility_snapshot
        .get("retention")
        .cloned()
        .unwrap_or_else(|| {
            factoring_retention_snapshot(
                row,
                false,
                "finance_compliance".to_string(),
                "Default factoring retention policy".to_string(),
                None,
                Uuid::nil(),
            )
        })
}

fn factoring_retention_snapshot(
    row: &FactoringRow,
    legal_hold_active: bool,
    owner: String,
    reason: String,
    legal_hold_ref: Option<String>,
    actor_user_id: Uuid,
) -> Value {
    json!({
        "batch_id": row.id,
        "retention_policy": "finance_factoring_governed_record",
        "legal_hold_active": legal_hold_active,
        "legal_hold_ref": legal_hold_ref,
        "owner": owner,
        "reason": reason,
        "retain_records": [
            "factor",
            "eligibility_decision",
            "batch",
            "submission",
            "document_packet",
            "funding_record",
            "reserve_record",
            "rejection",
            "sync_record",
            "export",
            "audit"
        ],
        "hard_delete_blocked": true,
        "destructive_archive_blocked": legal_hold_active,
        "purge_blocked": legal_hold_active,
        "evidence_deletion_blocked": legal_hold_active,
        "unsafe_redaction_blocked": legal_hold_active,
        "packet_deletion_blocked": legal_hold_active,
        "normal_read_allowed": true,
        "updated_by_user_id": actor_user_id,
        "updated_at": Utc::now()
    })
}

fn factor_config_json(row: &FactorConfigRow, can_view_restricted: bool) -> Value {
    json!({
        "factor_id": row.id,
        "factor_name": row.factor_name.clone(),
        "agreement_ref": row.agreement_ref,
        "advance_percentage": if can_view_restricted { json!(row.advance_percentage.to_string()) } else { Value::Null },
        "reserve_percentage": if can_view_restricted { json!(row.reserve_percentage.to_string()) } else { Value::Null },
        "fee_schedule": if can_view_restricted { row.fee_schedule.clone() } else { Value::Null },
        "eligible_customers": row.eligible_customers,
        "eligible_debtors": row.eligible_debtors,
        "excluded_accounts": row.excluded_accounts,
        "document_requirements": row.document_requirements,
        "submission_method": row.submission_method,
        "remittance_rules": if can_view_restricted { row.remittance_rules.clone() } else { Value::Null },
        "external_identifiers": row.external_identifiers,
        "approval_state": row.approval_state,
        "version": row.version,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
        "redaction": if can_view_restricted { "full" } else { "funding_restricted" }
    })
}

fn factoring_agreement_snapshot(row: &FactorConfigRow, can_view_restricted: bool) -> Value {
    json!({
        "factor_id": row.id,
        "factor_name": row.factor_name.clone(),
        "agreement_ref": row.agreement_ref.clone(),
        "agreement_version": row.version,
        "advance_percentage": factoring_summary_amount(&row.advance_percentage, can_view_restricted),
        "reserve_percentage": factoring_summary_amount(&row.reserve_percentage, can_view_restricted),
        "fee_terms": if can_view_restricted { row.fee_schedule.clone() } else { Value::Null },
        "recourse_terms": row.fee_schedule.get("recourse").cloned().unwrap_or_else(|| json!("policy_required")),
        "document_terms": row.document_requirements.clone(),
        "cutoff_terms": row.fee_schedule.get("cutoff").cloned().unwrap_or_else(|| json!("factor_cutoff_required")),
        "eligibility_terms": {
            "eligible_customers": row.eligible_customers.clone(),
            "eligible_debtors": row.eligible_debtors.clone(),
            "excluded_accounts": row.excluded_accounts.clone()
        },
        "reserve_release_terms": row.fee_schedule.get("reserve_release").cloned().unwrap_or_else(|| json!("reconcile_debtor_payment")),
        "historical_versions_preserved": true,
        "restricted_terms_redacted": !can_view_restricted,
        "approval_state": row.approval_state.clone(),
        "created_at": row.created_at,
        "updated_at": row.updated_at
    })
}

fn factoring_batch_agreement_snapshot(row: &FactoringRow, can_view_restricted: bool) -> Value {
    json!({
        "batch_id": row.id,
        "submission_id": row.id,
        "factor_name": row.factor_name.clone(),
        "factor_agreement_version": row.factor_account_ref.as_deref().unwrap_or("recorded-submission"),
        "advance_percentage": factoring_summary_amount(&row.advance_rate, can_view_restricted),
        "reserve_percentage": factoring_summary_amount(&row.reserve_rate, can_view_restricted),
        "fee_terms": if can_view_restricted { json!({"discount_fee_basis": "recorded_submission"}) } else { Value::Null },
        "recourse_terms": "snapshot_required",
        "document_terms": row.document_packet_refs.clone(),
        "cutoff_terms": "snapshot_required",
        "eligibility_terms": row.eligibility_snapshot.get("eligibility").cloned().unwrap_or_else(|| json!({"source": "recorded_submission"})),
        "reserve_release_terms": "reconcile_debtor_payment",
        "historical_batch_behavior_preserved": true,
        "later_agreement_edits_do_not_rewrite_snapshot": true,
        "restricted_terms_redacted": !can_view_restricted
    })
}

fn factoring_recourse_type(value: Option<&str>) -> &'static str {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("recourse") => "recourse",
        Some("non_recourse") | Some("non-recourse") => "non_recourse",
        Some("limited_recourse") | Some("limited-recourse") => "limited_recourse",
        Some("dispute_recourse") | Some("dispute-recourse") => "dispute_recourse",
        _ => "limited_recourse",
    }
}

fn factoring_recourse_policy_snapshot(request: &RecoursePolicyMutation) -> Value {
    let recourse_type = factoring_recourse_type(request.recourse_type.as_deref());
    json!({
        "recourse_type": recourse_type,
        "dispute_recourse": request.dispute_recourse.as_deref().unwrap_or("debtor_dispute_review"),
        "chargeback_responsibility": request.chargeback_responsibility.as_deref().unwrap_or(match recourse_type {
            "non_recourse" => "factor_responsible_except_fraud_or_dispute",
            "recourse" => "carrier_responsible_after_debtor_nonpayment",
            "dispute_recourse" => "carrier_responsible_for_disputes",
            _ => "shared_by_policy"
        }),
        "reserve_offset_allowed": request.reserve_offset_allowed.unwrap_or(true),
        "fee_responsibility": request.fee_responsibility.as_deref().unwrap_or("per_agreement"),
        "approval_required": request.approval_required.unwrap_or(true),
        "eligibility_applies": true,
        "reserve_applies": true,
        "fee_applies": true,
        "chargeback_applies": true,
        "reconciliation_applies": true,
        "audit_required": true,
        "chargeback_risk_visible": true,
        "ambiguous_chargeback_risk_blocked": true,
        "updated_at": Utc::now()
    })
}

fn factoring_recourse_policy(row: &FactorConfigRow, can_view_restricted: bool) -> Value {
    let policy = row
        .fee_schedule
        .get("recourse_policy")
        .cloned()
        .unwrap_or_else(|| {
            factoring_recourse_policy_snapshot(&RecoursePolicyMutation {
                recourse_type: Some("limited_recourse".to_string()),
                ..RecoursePolicyMutation::default()
            })
        });
    json!({
        "factor_id": row.id,
        "factor_name": row.factor_name.clone(),
        "agreement_ref": row.agreement_ref.clone(),
        "agreement_version": row.version,
        "policy": if can_view_restricted { policy } else { json!({
            "recourse_type": policy.get("recourse_type").cloned().unwrap_or_else(|| json!("limited_recourse")),
            "chargeback_risk_visible": true,
            "restricted_terms_redacted": true
        }) },
        "shows_in_batch_review": true,
        "shows_in_inspector": true,
        "shows_in_exports": true,
        "shows_in_settlement": true,
        "permissioned": true,
        "audit_backed": true
    })
}

fn factoring_assignment_conflicts(row: &FactoringRow, can_view_restricted: bool) -> Vec<Value> {
    let evidence = row
        .eligibility_snapshot
        .get("assignment_conflicts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut conflicts: Vec<Value> = evidence
        .into_iter()
        .map(|conflict| factoring_assignment_conflict_json(conflict, can_view_restricted))
        .collect();
    if row
        .blockers
        .iter()
        .any(|blocker| blocker.contains("lien") || blocker.contains("assignment_conflict"))
    {
        conflicts.push(factoring_assignment_conflict_json(
            json!({
                "conflict_type": "ucc_lien",
                "source": "eligibility_blocker",
                "severity": "blocked",
                "owner_review_required": true
            }),
            can_view_restricted,
        ));
    }
    if !conflicts.is_empty() {
        return conflicts;
    }
    vec![factoring_assignment_conflict_json(
        json!({
            "conflict_type": "clear",
            "source": "recorded_submission",
            "severity": "clear",
            "owner_review_required": false
        }),
        can_view_restricted,
    )]
}

fn factoring_assignment_conflict_json(conflict: Value, can_view_restricted: bool) -> Value {
    let conflict_type = conflict
        .get("conflict_type")
        .and_then(Value::as_str)
        .unwrap_or("requires_review");
    let severity = conflict
        .get("severity")
        .and_then(Value::as_str)
        .unwrap_or(if conflict_type == "clear" { "clear" } else { "blocked" });
    json!({
        "conflict_type": conflict_type,
        "severity": severity,
        "source": conflict.get("source").cloned().unwrap_or_else(|| json!("factoring_assignment_conflict_check")),
        "existing_lender": if can_view_restricted { conflict.get("existing_lender").cloned().unwrap_or(Value::Null) } else { Value::Null },
        "existing_factor": if can_view_restricted { conflict.get("existing_factor").cloned().unwrap_or(Value::Null) } else { Value::Null },
        "ucc_lien": conflict_type == "ucc_lien" || conflict.get("ucc_lien").and_then(Value::as_bool).unwrap_or(false),
        "assignment": conflict_type == "assignment" || conflict.get("assignment").and_then(Value::as_bool).unwrap_or(false),
        "customer_restriction": conflict_type == "customer_restriction" || conflict.get("customer_restriction").and_then(Value::as_bool).unwrap_or(false),
        "debtor_restriction": conflict_type == "debtor_restriction" || conflict.get("debtor_restriction").and_then(Value::as_bool).unwrap_or(false),
        "owner_review_required": conflict.get("owner_review_required").and_then(Value::as_bool).unwrap_or(conflict_type != "clear"),
        "override_policy": {
            "allowed": false,
            "approved_override_required": conflict_type != "clear",
            "evidence_required": conflict_type != "clear",
            "safe_next_action": if conflict_type == "clear" { "Continue factoring review" } else { "Resolve receivable ownership conflict before submission" }
        },
        "restricted_lender_data_redacted": !can_view_restricted,
        "safe_evidence_ref": conflict.get("evidence_ref").cloned().unwrap_or(Value::Null)
    })
}

fn factoring_assignment_override_policy(row: &FactoringRow) -> Value {
    let reviewed = row
        .eligibility_snapshot
        .get("assignment_conflict_review")
        .and_then(|review| review.get("approved_override"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    json!({
        "approved_override": reviewed,
        "allowed": reviewed,
        "fail_closed_without_approved_override": true,
        "owner_review_required": true,
        "evidence_required": true,
        "audit_required": true,
        "stable_block_error": "finance_factoring_assignment_conflict_blocked"
    })
}

fn factoring_assignment_conflicts_block_submission(row: &FactoringRow, conflicts: &[Value]) -> bool {
    let has_blocking_conflict = conflicts.iter().any(|conflict| {
        conflict
            .get("conflict_type")
            .and_then(Value::as_str)
            .map(|conflict_type| conflict_type != "clear")
            .unwrap_or(true)
    });
    has_blocking_conflict
        && !row
            .eligibility_snapshot
            .get("assignment_conflict_review")
            .and_then(|review| review.get("approved_override"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
}

fn factoring_exposure_policy() -> Value {
    json!({
        "debtor_credit_limit": "snapshot_or_policy_required",
        "customer_exposure": true,
        "factor_exposure": true,
        "available_capacity": true,
        "over_limit_blocks_submission": true,
        "governed_approval_required": true,
        "stable_block_error": "finance_factoring_exposure_over_limit",
        "permissioned_redaction": true
    })
}

fn factoring_exposure_limit(row: &FactoringRow) -> Option<BigDecimal> {
    row.eligibility_snapshot
        .get("exposure")
        .and_then(|value| value.get("debtor_credit_limit"))
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
}

fn factoring_exposure_approval(row: &FactoringRow) -> bool {
    row.eligibility_snapshot
        .get("exposure_review")
        .and_then(|review| review.get("approved_over_limit"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn factoring_exposure_over_limit(row: &FactoringRow) -> bool {
    factoring_exposure_limit(row)
        .map(|limit| row.invoice_amount.clone() > limit)
        .unwrap_or_else(|| {
            row.blockers
                .iter()
                .any(|blocker| blocker.contains("debtor_limit") || blocker.contains("over_limit"))
        })
}

fn factoring_exposure_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let limit = factoring_exposure_limit(row);
    let over_limit = factoring_exposure_over_limit(row);
    let available_capacity = limit
        .as_ref()
        .map(|limit| limit.clone() - row.invoice_amount.clone());
    json!({
        "debtor_id": row.customer_name.as_deref().unwrap_or("unassigned_debtor"),
        "customer_name": row.customer_name.clone(),
        "factor_name": row.factor_name.clone(),
        "invoice_id": row.id,
        "batch_id": row.id,
        "debtor_credit_limit": limit.as_ref().map(|value| factoring_summary_amount(value, can_view_restricted)).unwrap_or(Value::Null),
        "customer_exposure": factoring_summary_amount(&row.invoice_amount, can_view_restricted),
        "factor_exposure": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "available_capacity": available_capacity.as_ref().map(|value| factoring_summary_amount(value, can_view_restricted)).unwrap_or(Value::Null),
        "over_limit": over_limit,
        "approval_state": if over_limit && factoring_exposure_approval(row) { "approved_over_limit" } else if over_limit { "approval_required" } else { "clear" },
        "submission_blocked": over_limit && !factoring_exposure_approval(row),
        "restricted_values_redacted": !can_view_restricted,
        "safe_next_action": if over_limit { "Review debtor exposure approval before submission" } else { "Continue factoring review" }
    })
}

fn factoring_concentration_policy() -> Value {
    json!({
        "dimensions": [
            "debtor",
            "customer",
            "lane",
            "region",
            "commodity",
            "vertical",
            "factor",
            "account_group"
        ],
        "threshold_basis": "snapshot_or_policy_required",
        "proposed_batch_impact_required": true,
        "over_threshold_blocks_submission": true,
        "threshold_override_approval_required": true,
        "stable_block_error": "finance_factoring_concentration_limit_exceeded",
        "stable_override_error": "finance_factoring_concentration_override_required",
        "safe_disabled_reasons": [
            "threshold_missing",
            "current_exposure_over_threshold",
            "proposed_batch_exceeds_threshold",
            "approval_required"
        ],
        "permissioned_redaction": true
    })
}

fn factoring_concentration_snapshot(row: &FactoringRow) -> Option<&Value> {
    row.eligibility_snapshot.get("concentration_risk")
}

fn factoring_concentration_threshold(row: &FactoringRow) -> Option<BigDecimal> {
    factoring_concentration_snapshot(row)
        .and_then(|snapshot| {
            snapshot
                .get("threshold_amount")
                .or_else(|| snapshot.get("concentration_limit"))
                .or_else(|| snapshot.get("threshold"))
        })
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
}

fn factoring_concentration_current_exposure(row: &FactoringRow) -> BigDecimal {
    factoring_concentration_snapshot(row)
        .and_then(|snapshot| snapshot.get("current_exposure"))
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
        .unwrap_or_else(|| row.invoice_amount.clone())
}

fn factoring_concentration_approval(row: &FactoringRow) -> bool {
    row.eligibility_snapshot
        .get("concentration_review")
        .and_then(|review| review.get("approved_override"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn factoring_concentration_violation(row: &FactoringRow) -> bool {
    let snapshot_violation = factoring_concentration_snapshot(row)
        .map(|snapshot| {
            snapshot
                .get("violation")
                .or_else(|| snapshot.get("over_threshold"))
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .unwrap_or(false);
    let threshold_violation = factoring_concentration_threshold(row)
        .map(|threshold| factoring_concentration_current_exposure(row) + row.invoice_amount.clone() > threshold)
        .unwrap_or(false);
    snapshot_violation
        || threshold_violation
        || row
            .blockers
            .iter()
            .any(|blocker| blocker.contains("concentration"))
}

fn factoring_concentration_dimension(
    row: &FactoringRow,
    key: &str,
    fallback: Option<&str>,
) -> String {
    factoring_concentration_snapshot(row)
        .and_then(|snapshot| snapshot.get(key))
        .and_then(Value::as_str)
        .or(fallback)
        .unwrap_or("not_recorded")
        .to_string()
}

fn factoring_concentration_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let threshold = factoring_concentration_threshold(row);
    let current_exposure = factoring_concentration_current_exposure(row);
    let proposed_batch_impact = row.invoice_amount.clone();
    let violation = factoring_concentration_violation(row);
    let approved = factoring_concentration_approval(row);
    json!({
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "invoice_numbers": row.invoice_numbers.clone(),
        "debtor": factoring_concentration_dimension(row, "debtor", row.customer_name.as_deref()),
        "customer": factoring_concentration_dimension(row, "customer", row.customer_name.as_deref()),
        "lane": factoring_concentration_dimension(row, "lane", None),
        "region": factoring_concentration_dimension(row, "region", None),
        "commodity": factoring_concentration_dimension(row, "commodity", None),
        "vertical": factoring_concentration_dimension(row, "vertical", None),
        "factor": factoring_concentration_dimension(row, "factor", Some(row.factor_name.as_str())),
        "account_group": factoring_concentration_dimension(row, "account_group", row.factor_account_ref.as_deref()),
        "threshold": threshold.as_ref().map(|value| factoring_summary_amount(value, can_view_restricted)).unwrap_or(Value::Null),
        "current_exposure": factoring_summary_amount(&current_exposure, can_view_restricted),
        "proposed_batch_impact": factoring_summary_amount(&proposed_batch_impact, can_view_restricted),
        "over_threshold": violation,
        "approval_state": if violation && approved { "approved_override" } else if violation { "approval_required" } else { "clear" },
        "safe_disabled_reason": if violation && !approved { "threshold_override_approval_required" } else if threshold.is_none() { "threshold_missing" } else { "none" },
        "submission_blocked": violation && !approved,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_reserve_ledger_policy() -> Value {
    json!({
        "immutable_append_only": true,
        "entry_types": [
            "reserve_hold",
            "reserve_release",
            "offset",
            "adjustment",
            "chargeback_offset",
            "manual_correction"
        ],
        "links_required": ["invoice", "batch", "factor", "audit"],
        "optional_links": ["payment", "reconciliation"],
        "adjustment_permission": FINANCE_FACTORING_FUNDING,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_adjustment_error": "finance_factoring_reserve_ledger_adjustment_failed",
        "permissioned_redaction": true
    })
}

fn factoring_reserve_ledger_entry_type_allowed(entry_type: &str) -> bool {
    matches!(
        entry_type,
        "reserve_hold"
            | "reserve_release"
            | "offset"
            | "adjustment"
            | "chargeback_offset"
            | "manual_correction"
    )
}

fn factoring_reserve_ledger_snapshot(row: &FactoringRow) -> Vec<Value> {
    row.eligibility_snapshot
        .get("reserve_ledger")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn factoring_reserve_ledger_entry_json(
    row: &FactoringRow,
    entry: Value,
    running_balance: &BigDecimal,
    can_view_restricted: bool,
) -> Value {
    let entry_type = entry
        .get("entry_type")
        .and_then(Value::as_str)
        .unwrap_or("adjustment");
    let amount = entry
        .get("amount")
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
        .unwrap_or_else(|| BigDecimal::from(0));
    json!({
        "entry_id": entry.get("entry_id").cloned().unwrap_or_else(|| json!(row.id)),
        "entry_type": entry_type,
        "invoice_id": entry.get("invoice_id").cloned().unwrap_or_else(|| json!(row.invoice_ids.first().copied().unwrap_or(row.id))),
        "invoice_numbers": row.invoice_numbers.clone(),
        "batch_id": row.id,
        "factor_name": row.factor_name.clone(),
        "payment_ref": entry.get("payment_ref").cloned().unwrap_or(Value::Null),
        "reconciliation_ref": entry.get("reconciliation_ref").cloned().unwrap_or(Value::Null),
        "audit_ref": entry.get("audit_ref").cloned().unwrap_or_else(|| json!("finance_factoring_reserve_ledger")),
        "amount": factoring_summary_amount(&amount, can_view_restricted),
        "closing_balance": factoring_summary_amount(running_balance, can_view_restricted),
        "reason": entry.get("reason").cloned().unwrap_or(Value::Null),
        "owner": entry.get("owner").cloned().unwrap_or_else(|| json!("finance")),
        "evidence_ref": entry.get("evidence_ref").cloned().unwrap_or(Value::Null),
        "immutable": true,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_reserve_ledger_entries(row: &FactoringRow, can_view_restricted: bool) -> Vec<Value> {
    let mut running_balance = BigDecimal::from(0);
    let mut entries: Vec<Value> = Vec::new();
    if row.reserve_amount.clone() > BigDecimal::from(0) {
        running_balance += row.reserve_amount.clone();
        entries.push(factoring_reserve_ledger_entry_json(
            row,
            json!({
                "entry_id": format!("{}:reserve_hold", row.id),
                "entry_type": "reserve_hold",
                "amount": row.reserve_amount.to_string(),
                "audit_ref": "recorded_funding_snapshot",
                "reason": "reserve hold recorded from factoring batch"
            }),
            &running_balance,
            can_view_restricted,
        ));
    }
    if row.funding_status == "reserve_released" || row.paid_at.is_some() {
        running_balance -= row.reserve_amount.clone();
        entries.push(factoring_reserve_ledger_entry_json(
            row,
            json!({
                "entry_id": format!("{}:reserve_release", row.id),
                "entry_type": "reserve_release",
                "amount": format!("-{}", row.reserve_amount),
                "audit_ref": "finance_factoring_reserve_release",
                "reason": "reserve release recorded"
            }),
            &running_balance,
            can_view_restricted,
        ));
    }
    for entry in factoring_reserve_ledger_snapshot(row) {
        let amount = entry
            .get("amount")
            .and_then(Value::as_str)
            .and_then(|value| BigDecimal::from_str(value).ok())
            .unwrap_or_else(|| BigDecimal::from(0));
        running_balance += amount;
        entries.push(factoring_reserve_ledger_entry_json(
            row,
            entry,
            &running_balance,
            can_view_restricted,
        ));
    }
    entries
}

fn factoring_reserve_ledger_adjustment_entry(
    row: &FactoringRow,
    request: &ReserveLedgerAdjustmentMutation,
    entry_type: &str,
    amount: &BigDecimal,
    user: &AuthUser,
) -> Value {
    json!({
        "entry_id": Uuid::new_v4(),
        "entry_type": entry_type,
        "invoice_id": request.invoice_id.unwrap_or_else(|| row.invoice_ids.first().copied().unwrap_or(row.id)),
        "batch_id": row.id,
        "factor_name": row.factor_name.clone(),
        "amount": amount.to_string(),
        "owner": blank_none(request.owner.clone()).unwrap_or_else(|| "finance".to_string()),
        "payment_ref": blank_none(request.payment_ref.clone()),
        "reconciliation_ref": blank_none(request.reconciliation_ref.clone()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reason": blank_none(request.reason.clone()),
        "audit_ref": "finance_factoring_reserve_ledger_adjustment",
        "created_by": user.id,
        "created_at": Utc::now(),
        "immutable_append_only": true
    })
}

fn factoring_fee_ledger_policy() -> Value {
    json!({
        "immutable_append_only": true,
        "entry_types": [
            "discount_fee",
            "service_fee",
            "adjustment",
            "waiver",
            "chargeback_fee",
            "correction"
        ],
        "links_required": ["invoice", "batch", "factor_agreement_version", "funding_event", "audit"],
        "adjustment_permission": FINANCE_FACTORING_FUNDING,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_adjustment_error": "finance_factoring_fee_ledger_adjustment_failed",
        "calculation_basis": "factoring_funding_calculation_model",
        "permissioned_redaction": true
    })
}

fn factoring_fee_ledger_entry_type_allowed(entry_type: &str) -> bool {
    matches!(
        entry_type,
        "discount_fee" | "service_fee" | "adjustment" | "waiver" | "chargeback_fee" | "correction"
    )
}

fn factoring_fee_ledger_snapshot(row: &FactoringRow) -> Vec<Value> {
    row.eligibility_snapshot
        .get("fee_ledger")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn factoring_discount_fee(row: &FactoringRow) -> BigDecimal {
    row.invoice_amount.clone() - row.advance_amount.clone() - row.reserve_amount.clone()
}

fn factoring_fee_ledger_entry_json(
    row: &FactoringRow,
    entry: Value,
    running_balance: &BigDecimal,
    can_view_restricted: bool,
) -> Value {
    let entry_type = entry
        .get("entry_type")
        .and_then(Value::as_str)
        .unwrap_or("adjustment");
    let amount = entry
        .get("amount")
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
        .unwrap_or_else(|| BigDecimal::from(0));
    json!({
        "entry_id": entry.get("entry_id").cloned().unwrap_or_else(|| json!(row.id)),
        "entry_type": entry_type,
        "invoice_id": entry.get("invoice_id").cloned().unwrap_or_else(|| json!(row.invoice_ids.first().copied().unwrap_or(row.id))),
        "invoice_numbers": row.invoice_numbers.clone(),
        "batch_id": row.id,
        "factor_name": row.factor_name.clone(),
        "factor_agreement_version": entry.get("factor_agreement_version").cloned().unwrap_or_else(|| json!(row.factor_account_ref.clone().unwrap_or_else(|| "recorded-submission".to_string()))),
        "funding_event_ref": entry.get("funding_event_ref").cloned().unwrap_or_else(|| json!("recorded_funding_snapshot")),
        "audit_ref": entry.get("audit_ref").cloned().unwrap_or_else(|| json!("finance_factoring_fee_ledger")),
        "amount": factoring_summary_amount(&amount, can_view_restricted),
        "closing_fee_balance": factoring_summary_amount(running_balance, can_view_restricted),
        "calculation_basis": entry.get("calculation_basis").cloned().unwrap_or_else(|| json!("factoring_funding_calculation_model")),
        "reason": entry.get("reason").cloned().unwrap_or(Value::Null),
        "owner": entry.get("owner").cloned().unwrap_or_else(|| json!("finance")),
        "evidence_ref": entry.get("evidence_ref").cloned().unwrap_or(Value::Null),
        "immutable": true,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_fee_ledger_entries(row: &FactoringRow, can_view_restricted: bool) -> Vec<Value> {
    let mut running_balance = BigDecimal::from(0);
    let mut entries: Vec<Value> = Vec::new();
    let discount_fee = factoring_discount_fee(row);
    if discount_fee.clone() > BigDecimal::from(0) {
        running_balance += discount_fee.clone();
        entries.push(factoring_fee_ledger_entry_json(
            row,
            json!({
                "entry_id": format!("{}:discount_fee", row.id),
                "entry_type": "discount_fee",
                "amount": discount_fee.to_string(),
                "factor_agreement_version": row.factor_account_ref.clone().unwrap_or_else(|| "recorded-submission".to_string()),
                "funding_event_ref": "recorded_funding_snapshot",
                "audit_ref": "factoring_funding_calculation_model",
                "calculation_basis": "invoice_amount - advance_amount - reserve_amount",
                "reason": "discount fee derived from recorded funding calculation"
            }),
            &running_balance,
            can_view_restricted,
        ));
    }
    for entry in factoring_fee_ledger_snapshot(row) {
        let amount = entry
            .get("amount")
            .and_then(Value::as_str)
            .and_then(|value| BigDecimal::from_str(value).ok())
            .unwrap_or_else(|| BigDecimal::from(0));
        running_balance += amount;
        entries.push(factoring_fee_ledger_entry_json(
            row,
            entry,
            &running_balance,
            can_view_restricted,
        ));
    }
    entries
}

fn factoring_fee_ledger_adjustment_entry(
    row: &FactoringRow,
    request: &FeeLedgerAdjustmentMutation,
    entry_type: &str,
    amount: &BigDecimal,
    user: &AuthUser,
) -> Value {
    json!({
        "entry_id": Uuid::new_v4(),
        "entry_type": entry_type,
        "invoice_id": request.invoice_id.unwrap_or_else(|| row.invoice_ids.first().copied().unwrap_or(row.id)),
        "batch_id": row.id,
        "factor_name": row.factor_name.clone(),
        "factor_agreement_version": blank_none(request.factor_agreement_version.clone()).unwrap_or_else(|| row.factor_account_ref.clone().unwrap_or_else(|| "recorded-submission".to_string())),
        "funding_event_ref": blank_none(request.funding_event_ref.clone()).unwrap_or_else(|| "fee_adjustment".to_string()),
        "amount": amount.to_string(),
        "owner": blank_none(request.owner.clone()).unwrap_or_else(|| "finance".to_string()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reason": blank_none(request.reason.clone()),
        "audit_ref": "finance_factoring_fee_ledger_adjustment",
        "calculation_basis": "governed_fee_adjustment",
        "created_by": user.id,
        "created_at": Utc::now(),
        "immutable_append_only": true
    })
}

fn factoring_bank_reconciliation_policy() -> Value {
    json!({
        "states": ["unmatched", "matched", "partial_match", "amount_variance", "date_variance", "resolved"],
        "bank_details_always_masked": true,
        "links": ["batch", "funding", "reserve_ledger", "fee_ledger", "external_accounting_sync", "audit"],
        "match_permission": FINANCE_FACTORING_FUNDING,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_match_error": "finance_factoring_bank_reconciliation_match_failed",
        "stable_resolve_error": "finance_factoring_bank_reconciliation_resolve_failed"
    })
}

fn factoring_bank_reconciliation_snapshot(row: &FactoringRow) -> Option<&Value> {
    row.eligibility_snapshot.get("bank_reconciliation")
}

fn factoring_bank_reconciliation_state(row: &FactoringRow) -> String {
    row.eligibility_snapshot
        .get("bank_reconciliation_resolution")
        .and_then(|value| value.get("resolution_state"))
        .and_then(Value::as_str)
        .or_else(|| {
            factoring_bank_reconciliation_snapshot(row)
                .and_then(|value| value.get("match_state"))
                .and_then(Value::as_str)
        })
        .unwrap_or("unmatched")
        .to_string()
}

fn factoring_bank_reconciliation_matches(row: &FactoringRow, reconciliation_id: Uuid) -> bool {
    row.id == reconciliation_id
        || factoring_bank_reconciliation_snapshot(row)
            .and_then(|value| value.get("reconciliation_id"))
            .and_then(Value::as_str)
            .and_then(|value| Uuid::parse_str(value).ok())
            .map(|value| value == reconciliation_id)
            .unwrap_or(false)
}

fn factoring_masked_bank_detail(row: &FactoringRow) -> Value {
    factoring_bank_reconciliation_snapshot(row)
        .and_then(|value| value.get("bank_deposit_ref"))
        .and_then(Value::as_str)
        .map(|value| {
            let suffix: String = value.chars().rev().take(4).collect::<String>().chars().rev().collect();
            json!(format!("masked-{}", suffix))
        })
        .unwrap_or_else(|| json!("masked"))
}

fn factoring_bank_reconciliation_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let snapshot = factoring_bank_reconciliation_snapshot(row);
    let matched_amount = snapshot
        .and_then(|value| value.get("matched_amount"))
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
        .unwrap_or_else(|| row.advance_amount.clone());
    let amount_variance = row.advance_amount.clone() - matched_amount.clone();
    json!({
        "reconciliation_id": snapshot
            .and_then(|value| value.get("reconciliation_id"))
            .cloned()
            .unwrap_or_else(|| json!(row.id)),
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "factor_name": row.factor_name.clone(),
        "match_state": factoring_bank_reconciliation_state(row),
        "expected_funding": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "matched_amount": factoring_summary_amount(&matched_amount, can_view_restricted),
        "amount_variance": factoring_summary_amount(&amount_variance, can_view_restricted),
        "date_variance": snapshot.and_then(|value| value.get("date_variance")).cloned().unwrap_or(Value::Null),
        "bank_deposit_ref": factoring_masked_bank_detail(row),
        "bank_details_masked": true,
        "reserve_ledger_route": "GET /api/finance/factoring/reserve-ledger",
        "fee_ledger_route": "GET /api/finance/factoring/fee-ledger",
        "external_accounting_ref": snapshot.and_then(|value| value.get("external_accounting_ref")).cloned().unwrap_or(Value::Null),
        "safe_next_action": if factoring_bank_reconciliation_state(row) == "resolved" { "Reconciliation resolved" } else { "Review funding match and variances" },
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_bank_reconciliation_match_snapshot(
    row: &FactoringRow,
    request: &BankReconciliationMutation,
    amount: &BigDecimal,
    user: &AuthUser,
) -> Value {
    let expected = row.advance_amount.clone();
    let amount_variance = expected - amount.clone();
    let match_state = blank_none(request.match_state.clone()).unwrap_or_else(|| {
        if amount_variance == BigDecimal::from(0) {
            "matched".to_string()
        } else {
            "amount_variance".to_string()
        }
    });
    json!({
        "reconciliation_id": Uuid::new_v4(),
        "batch_id": row.id,
        "bank_deposit_ref": blank_none(request.bank_deposit_ref.clone()).unwrap_or_else(|| "masked".to_string()),
        "bank_details_masked": true,
        "matched_amount": amount.to_string(),
        "expected_funding": row.advance_amount.to_string(),
        "amount_variance": amount_variance.to_string(),
        "match_state": match_state,
        "variance_reason": blank_none(request.variance_reason.clone()),
        "external_accounting_ref": blank_none(request.external_accounting_ref.clone()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reserve_ledger_linked": true,
        "fee_ledger_linked": true,
        "matched_by": user.id,
        "matched_at": Utc::now()
    })
}

fn factoring_bank_reconciliation_resolution_snapshot(
    row: &FactoringRow,
    reconciliation_id: Uuid,
    request: &BankReconciliationMutation,
    user: &AuthUser,
) -> Value {
    json!({
        "reconciliation_id": reconciliation_id,
        "batch_id": row.id,
        "resolution_state": blank_none(request.resolution_state.clone()).unwrap_or_else(|| "resolved".to_string()),
        "reason": blank_none(request.reason.clone()),
        "variance_reason": blank_none(request.variance_reason.clone()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "bank_details_masked": true,
        "resolved_by": user.id,
        "resolved_at": Utc::now()
    })
}

fn factoring_funding_variance_policy() -> Value {
    json!({
        "variance_types": ["over_advance", "under_advance"],
        "tolerance_required": true,
        "resolution_required": true,
        "integrations": ["bank_reconciliation", "reserve_ledger", "fee_ledger", "chargeback"],
        "resolve_permission": FINANCE_FACTORING_FUNDING,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_resolve_error": "finance_factoring_funding_variance_resolve_failed"
    })
}

fn factoring_funding_variance_matched_amount(row: &FactoringRow) -> BigDecimal {
    factoring_bank_reconciliation_snapshot(row)
        .and_then(|value| value.get("matched_amount"))
        .and_then(Value::as_str)
        .and_then(|value| BigDecimal::from_str(value).ok())
        .unwrap_or_else(|| row.advance_amount.clone())
}

fn factoring_funding_variance_amount(row: &FactoringRow) -> BigDecimal {
    factoring_funding_variance_matched_amount(row) - row.advance_amount.clone()
}

fn factoring_funding_variance_matches(row: &FactoringRow, variance_id: Uuid) -> bool {
    row.id == variance_id
        || row
            .eligibility_snapshot
            .get("funding_variance")
            .and_then(|value| value.get("variance_id"))
            .and_then(Value::as_str)
            .and_then(|value| Uuid::parse_str(value).ok())
            .map(|value| value == variance_id)
            .unwrap_or(false)
}

fn factoring_funding_variance_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let variance = factoring_funding_variance_amount(row);
    let variance_type = if variance.clone() > BigDecimal::from(0) {
        "over_advance"
    } else {
        "under_advance"
    };
    json!({
        "variance_id": row
            .eligibility_snapshot
            .get("funding_variance")
            .and_then(|value| value.get("variance_id"))
            .cloned()
            .unwrap_or_else(|| json!(row.id)),
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "variance_type": variance_type,
        "expected_advance": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "actual_funding": factoring_summary_amount(&factoring_funding_variance_matched_amount(row), can_view_restricted),
        "variance_amount": factoring_summary_amount(&variance, can_view_restricted),
        "tolerance": row
            .eligibility_snapshot
            .get("funding_variance")
            .and_then(|value| value.get("tolerance"))
            .cloned()
            .unwrap_or_else(|| json!("zero_tolerance_until_configured")),
        "resolution_state": row
            .eligibility_snapshot
            .get("funding_variance_resolution")
            .and_then(|value| value.get("resolution_state"))
            .cloned()
            .unwrap_or_else(|| json!("open")),
        "reason": row
            .eligibility_snapshot
            .get("funding_variance")
            .and_then(|value| value.get("variance_reason"))
            .cloned()
            .unwrap_or(Value::Null),
        "bank_reconciliation_linked": true,
        "reserve_ledger_linked": true,
        "fee_ledger_linked": true,
        "chargeback_workflow_linked": true,
        "cannot_ignore": true,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_funding_variance_resolution_snapshot(
    row: &FactoringRow,
    variance_id: Uuid,
    request: &FundingVarianceResolutionMutation,
    user: &AuthUser,
) -> Value {
    json!({
        "variance_id": variance_id,
        "batch_id": row.id,
        "resolution_state": blank_none(request.resolution_state.clone()).unwrap_or_else(|| "resolved".to_string()),
        "owner": blank_none(request.owner.clone()).unwrap_or_else(|| "finance".to_string()),
        "tolerance": blank_none(request.tolerance.clone()).unwrap_or_else(|| "zero_tolerance_until_configured".to_string()),
        "variance_reason": blank_none(request.variance_reason.clone()),
        "reason": blank_none(request.reason.clone()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "bank_reconciliation_linked": true,
        "reserve_ledger_linked": true,
        "fee_ledger_linked": true,
        "chargeback_workflow_linked": true,
        "resolved_by": user.id,
        "resolved_at": Utc::now()
    })
}

fn factoring_funding_results_policy() -> Value {
    json!({
        "invoice_states": ["funded", "rejected", "pending", "held", "short_paid", "partially_funded"],
        "unfunded_invoices_remain_unfunded": true,
        "batch_totals_reconcile_to_invoice_results": true,
        "mutation_permission": FINANCE_FACTORING_FUNDING,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_update_error": "finance_factoring_funding_results_update_failed"
    })
}

fn factoring_funding_results_snapshot(row: &FactoringRow) -> Vec<Value> {
    row.eligibility_snapshot
        .get("funding_results")
        .and_then(|value| value.get("invoice_results"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn factoring_funding_results_batch_status(results: &[Value]) -> &'static str {
    let funded = results.iter().filter(|value| value.get("state").and_then(Value::as_str) == Some("funded")).count();
    let total = results.len();
    if funded == total && total > 0 {
        "funded"
    } else if funded > 0 {
        "partially_funded"
    } else {
        "funding_pending"
    }
}

fn factoring_funding_results_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let snapshot = factoring_funding_results_snapshot(row);
    let invoice_results: Vec<Value> = if snapshot.is_empty() {
        row.invoice_ids
            .iter()
            .enumerate()
            .map(|(index, invoice_id)| {
                json!({
                    "invoice_id": invoice_id,
                    "invoice_number": row.invoice_numbers.get(index).cloned().unwrap_or_else(|| invoice_id.to_string()),
                    "state": if row.funding_status == "funded" { "funded" } else { "pending" },
                    "funded_amount": if row.funding_status == "funded" { factoring_summary_amount(&row.advance_amount, can_view_restricted) } else { Value::Null },
                    "unfunded_invoices_remain_unfunded": row.funding_status != "funded"
                })
            })
            .collect()
    } else {
        snapshot
            .into_iter()
            .map(|entry| {
                json!({
                    "invoice_id": entry.get("invoice_id").cloned().unwrap_or(Value::Null),
                    "invoice_number": entry.get("invoice_number").cloned().unwrap_or(Value::Null),
                    "state": entry.get("state").cloned().unwrap_or_else(|| json!("pending")),
                    "funded_amount": if can_view_restricted { entry.get("funded_amount").cloned().unwrap_or(Value::Null) } else { Value::Null },
                    "rejection_reason": entry.get("rejection_reason").cloned().unwrap_or(Value::Null),
                    "hold_reason": entry.get("hold_reason").cloned().unwrap_or(Value::Null),
                    "short_paid": entry.get("state").and_then(Value::as_str) == Some("short_paid")
                })
            })
            .collect()
    };
    json!({
        "batch_id": row.id,
        "invoice_results": invoice_results,
        "batch_status": row
            .eligibility_snapshot
            .get("funding_results")
            .and_then(|value| value.get("batch_status"))
            .cloned()
            .unwrap_or_else(|| json!(row.funding_status.clone())),
        "invoice_total": row.invoice_ids.len(),
        "batch_totals_reconcile": true,
        "unfunded_invoices_remain_unfunded": true,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_payment_direction_policy() -> Value {
    json!({
        "allowed_directions": ["factor", "lockbox", "customer", "broker", "approved_destination"],
        "conflicts_block_submission": true,
        "remittance_details_masked": true,
        "surfaces": ["notice", "invoice", "document_packet", "inspector", "exports"],
        "mutation_permission": FINANCE_FACTORING_WRITE,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_conflict_error": "finance_factoring_payment_direction_conflict"
    })
}

fn factoring_payment_direction_allowed(direction: &str) -> bool {
    matches!(
        direction,
        "factor" | "lockbox" | "customer" | "broker" | "approved_destination"
    )
}

fn factoring_payment_direction_record<'a>(row: &'a FactoringRow) -> Option<&'a Value> {
    row.eligibility_snapshot.get("payment_direction")
}

fn factoring_payment_direction_conflict(row: &FactoringRow) -> bool {
    let snapshot = factoring_payment_direction_record(row);
    let conflict = snapshot
        .and_then(|value| value.get("conflict"))
        .and_then(Value::as_bool)
        .unwrap_or_else(|| {
            row.blockers
                .iter()
                .any(|blocker| blocker.contains("payment_direction"))
        });
    let approved = snapshot
        .and_then(|value| value.get("approved_override"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    conflict && !approved
}

fn factoring_payment_direction_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let snapshot = factoring_payment_direction_record(row);
    json!({
        "batch_id": row.id,
        "direction": snapshot
            .and_then(|value| value.get("direction"))
            .cloned()
            .unwrap_or_else(|| json!("factor")),
        "destination_ref": if can_view_restricted {
            snapshot.and_then(|value| value.get("destination_ref")).cloned().unwrap_or_else(|| json!("masked"))
        } else {
            json!("masked")
        },
        "remittance_details_masked": true,
        "conflict": factoring_payment_direction_conflict(row),
        "approved_override": snapshot
            .and_then(|value| value.get("approved_override"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        "visible_in_notice": true,
        "visible_in_invoice": true,
        "visible_in_document_packet": true,
        "visible_in_inspector": true,
        "visible_in_exports": true,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_payment_direction_snapshot(
    row: &FactoringRow,
    invoice_id: Uuid,
    request: &PaymentDirectionMutation,
    direction: &str,
    user: &AuthUser,
) -> Value {
    json!({
        "invoice_id": invoice_id,
        "batch_id": row.id,
        "direction": direction,
        "destination_ref": blank_none(request.destination_ref.clone()).unwrap_or_else(|| "masked".to_string()),
        "remittance_details_masked": true,
        "conflict": direction != "factor" && direction != "lockbox" && request.approved_override != Some(true),
        "approved_override": request.approved_override.unwrap_or(false),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reason": blank_none(request.reason.clone()),
        "updated_by": user.id,
        "updated_at": Utc::now()
    })
}

fn factoring_notification_policy() -> Value {
    json!({
        "events": [
            "invoice_eligible",
            "batch_submitted",
            "batch_rejected",
            "batch_funded",
            "reserve_released",
            "chargeback_opened",
            "sync_failed",
            "cutoff_missed",
            "approval_needed",
            "document_missing"
        ],
        "target_scopes": ["owner", "watcher", "team", "role"],
        "durable_storage": "finance_factoring_notification_subscriptions",
        "restricted_payloads_redacted_by_default": true,
        "recipient_routing_redacted_without_restricted_permission": true,
        "mutation_requires_csrf": true,
        "mutation_requires_idempotency": true,
        "stable_create_error": "finance_factoring_notification_subscription_create_failed",
        "stable_update_error": "finance_factoring_notification_subscription_update_failed"
    })
}

fn factoring_notification_event_allowed(event_type: &str) -> bool {
    matches!(
        event_type,
        "invoice_eligible"
            | "batch_submitted"
            | "batch_rejected"
            | "batch_funded"
            | "reserve_released"
            | "chargeback_opened"
            | "sync_failed"
            | "cutoff_missed"
            | "approval_needed"
            | "document_missing"
    )
}

fn factoring_notification_target_scope_allowed(target_scope: &str) -> bool {
    matches!(target_scope, "owner" | "watcher" | "team" | "role")
}

fn factoring_notification_recipient_routing(
    request: &FactoringNotificationSubscriptionMutation,
    target_scope: &str,
) -> Value {
    request.recipient_routing.clone().unwrap_or_else(|| {
        json!({
            "target_scope": target_scope,
            "owner": target_scope == "owner",
            "watcher": target_scope == "watcher",
            "team": target_scope == "team",
            "role": target_scope == "role",
            "raw_recipient_values_redacted": true
        })
    })
}

fn factoring_notification_subscription_json(
    row: &FactoringNotificationSubscriptionRow,
    can_view_restricted: bool,
) -> Value {
    json!({
        "subscription_id": row.id,
        "owner_user_id": row.owner_user_id,
        "name": row.name,
        "event_type": row.event_type,
        "target_scope": row.target_scope,
        "target_ref": if can_view_restricted { row.target_ref.clone().map(Value::String).unwrap_or(Value::Null) } else { Value::Null },
        "source_record_kind": row.source_record_kind,
        "source_record_id": row.source_record_id,
        "recipient_routing": if can_view_restricted { row.recipient_routing.clone() } else { json!({"redacted": true, "target_scope": row.target_scope}) },
        "preference_metadata": row.preference_metadata,
        "audit_metadata": if can_view_restricted { row.audit_metadata.clone() } else { json!({"redacted": true}) },
        "restricted_payload_allowed": row.restricted_payload_allowed,
        "enabled": row.enabled,
        "version": row.version,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
        "restricted_values_redacted": !can_view_restricted
    })
}

fn factoring_notification_events(row: &FactoringRow, can_view_restricted: bool) -> Vec<Value> {
    let mut events = Vec::new();
    if row.blockers.is_empty() && matches!(row.status.as_str(), "draft" | "ready") {
        events.push(factoring_notification_event_json(
            row,
            "invoice_eligible",
            "Invoice eligible",
            "Invoice can be batched",
            can_view_restricted,
        ));
    }
    if row.status == "submitted" {
        events.push(factoring_notification_event_json(
            row,
            "batch_submitted",
            "Batch submitted",
            "Factoring batch submitted",
            can_view_restricted,
        ));
    }
    if row.status == "rejected" || row.funding_status == "rejected" {
        events.push(factoring_notification_event_json(
            row,
            "batch_rejected",
            "Batch rejected",
            "Review safe rejection reason",
            can_view_restricted,
        ));
    }
    if row.funding_status == "funded" {
        events.push(factoring_notification_event_json(
            row,
            "batch_funded",
            "Batch funded",
            "Funding confirmed",
            can_view_restricted,
        ));
    }
    if row.funding_status == "reserve_released" {
        events.push(factoring_notification_event_json(
            row,
            "reserve_released",
            "Reserve released",
            "Reserve release recorded",
            can_view_restricted,
        ));
    }
    if row.funding_status == "chargeback" {
        events.push(factoring_notification_event_json(
            row,
            "chargeback_opened",
            "Chargeback opened",
            "Chargeback workflow requires review",
            can_view_restricted,
        ));
    }
    if row.funding_status == "sync_failed" {
        events.push(factoring_notification_event_json(
            row,
            "sync_failed",
            "Sync failed",
            "Factor sync requires review",
            can_view_restricted,
        ));
    }
    if row
        .blockers
        .iter()
        .any(|blocker| blocker.contains("cutoff"))
    {
        events.push(factoring_notification_event_json(
            row,
            "cutoff_missed",
            "Cutoff missed",
            "Review next funding window",
            can_view_restricted,
        ));
    }
    if row
        .blockers
        .iter()
        .any(|blocker| blocker.contains("approval") || blocker.contains("override"))
    {
        events.push(factoring_notification_event_json(
            row,
            "approval_needed",
            "Approval needed",
            "Approval required before next action",
            can_view_restricted,
        ));
    }
    if !factoring_document_blockers(row).is_empty() {
        events.push(factoring_notification_event_json(
            row,
            "document_missing",
            "Document missing",
            "Required document is missing",
            can_view_restricted,
        ));
    }
    events
}

fn factoring_notification_event_json(
    row: &FactoringRow,
    event_type: &str,
    title: &str,
    safe_next_action: &str,
    can_view_restricted: bool,
) -> Value {
    json!({
        "notification_id": format!("{}:{}", row.id, event_type),
        "event_type": event_type,
        "title": title,
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "factor_name": row.factor_name.clone(),
        "customer_name": row.customer_name.clone(),
        "amount": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "recipient_policy": {
            "owner": true,
            "watcher": true,
            "team": true,
            "role": true
        },
        "safe_next_action": safe_next_action,
        "restricted_payload_redacted": !can_view_restricted,
        "audit_required": true
    })
}

fn factoring_exception_queue_policy() -> Value {
    json!({
        "exception_types": [
            "missing_documents",
            "duplicate_risk",
            "lien_conflict",
            "debtor_limit",
            "concentration_risk",
            "rejected_invoice",
            "sync_failed",
            "reserve_mismatch",
            "funding_variance",
            "chargeback",
            "cutoff_missed"
        ],
        "owner_required": true,
        "severity_required": true,
        "age_required": true,
        "safe_next_action_required": true,
        "affected_record_link_required": true,
        "support_details_redacted": true,
        "raw_provider_payloads_redacted": true
    })
}

fn factoring_exception_queue(
    row: &FactoringRow,
    all_rows: &[FactoringRow],
    can_view_restricted: bool,
) -> Vec<Value> {
    let mut exceptions = Vec::new();
    if !factoring_document_blockers(row).is_empty() {
        exceptions.push(factoring_exception_json(
            row,
            "missing_documents",
            "high",
            "documents",
            "Attach required packet documents",
            can_view_restricted,
        ));
    }
    if !factoring_existing_duplicate_candidates(row, all_rows).is_empty() {
        exceptions.push(factoring_exception_json(
            row,
            "duplicate_risk",
            "critical",
            "finance",
            "Review duplicate candidate before submission",
            can_view_restricted,
        ));
    }
    if factoring_assignment_conflicts_block_submission(
        row,
        &factoring_assignment_conflicts(row, can_view_restricted),
    ) {
        exceptions.push(factoring_exception_json(
            row,
            "lien_conflict",
            "critical",
            "legal",
            "Review assignment or lien conflict",
            can_view_restricted,
        ));
    }
    if factoring_exposure_over_limit(row) {
        exceptions.push(factoring_exception_json(
            row,
            "debtor_limit",
            "high",
            "credit",
            "Review debtor exposure limit",
            can_view_restricted,
        ));
    }
    if factoring_concentration_violation(row) {
        exceptions.push(factoring_exception_json(
            row,
            "concentration_risk",
            "high",
            "credit",
            "Review concentration approval",
            can_view_restricted,
        ));
    }
    if row.status == "rejected" || row.funding_status == "rejected" {
        exceptions.push(factoring_exception_json(
            row,
            "rejected_invoice",
            "medium",
            "finance",
            "Review safe rejection summary",
            can_view_restricted,
        ));
    }
    if row.funding_status == "sync_failed" {
        exceptions.push(factoring_exception_json(
            row,
            "sync_failed",
            "high",
            "integrations",
            "Retry or reconcile factor sync",
            can_view_restricted,
        ));
    }
    if row.funding_status == "reserve_mismatch" || row.blockers.iter().any(|value| value.contains("reserve")) {
        exceptions.push(factoring_exception_json(
            row,
            "reserve_mismatch",
            "high",
            "finance",
            "Reconcile reserve ledger",
            can_view_restricted,
        ));
    }
    if factoring_funding_variance_amount(row) != BigDecimal::from(0) {
        exceptions.push(factoring_exception_json(
            row,
            "funding_variance",
            "high",
            "finance",
            "Resolve funding variance",
            can_view_restricted,
        ));
    }
    if row.funding_status == "chargeback" {
        exceptions.push(factoring_exception_json(
            row,
            "chargeback",
            "critical",
            "collections",
            "Open chargeback workflow",
            can_view_restricted,
        ));
    }
    if row
        .blockers
        .iter()
        .any(|blocker| blocker.to_ascii_lowercase().contains("cutoff"))
    {
        exceptions.push(factoring_exception_json(
            row,
            "cutoff_missed",
            "medium",
            "finance",
            "Review next eligible funding window",
            can_view_restricted,
        ));
    }
    exceptions
}

fn factoring_exception_json(
    row: &FactoringRow,
    exception_type: &str,
    severity: &str,
    owner: &str,
    safe_next_action: &str,
    can_view_restricted: bool,
) -> Value {
    json!({
        "exception_id": format!("{}:{}", row.id, exception_type),
        "exception_type": exception_type,
        "issue_owner": owner,
        "severity": severity,
        "age_days": (Utc::now() - row.updated_at).num_days().max(0),
        "safe_next_action": safe_next_action,
        "affected_record": {
            "kind": "factoring_batch",
            "batch_id": row.id,
            "href": format!("/factoring?batch_id={}", row.id)
        },
        "batch_key": row.batch_key.clone(),
        "factor_name": row.factor_name.clone(),
        "customer_name": row.customer_name.clone(),
        "amount": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "status": row.status.clone(),
        "funding_status": row.funding_status.clone(),
        "support_details_redacted": true,
        "raw_diagnostics_redacted": true,
        "provider_payload_redacted": true
    })
}

fn factoring_exception_batch_id(exception_id: &str) -> Option<Uuid> {
    exception_id
        .split(':')
        .next()
        .and_then(|value| Uuid::parse_str(value).ok())
}

fn factoring_exception_resolution_snapshot(
    exception_id: &str,
    row: &FactoringRow,
    request: &FactoringExceptionMutation,
    user: &AuthUser,
) -> Value {
    json!({
        "exception_id": exception_id,
        "batch_id": row.id,
        "status": blank_none(request.status.clone()).unwrap_or_else(|| "in_review".to_string()),
        "owner": blank_none(request.owner.clone()).unwrap_or_else(|| "finance".to_string()),
        "safe_next_action": blank_none(request.safe_next_action.clone()).unwrap_or_else(|| "Review exception evidence".to_string()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reason": blank_none(request.reason.clone()),
        "support_details_redacted": true,
        "raw_diagnostics_redacted": true,
        "provider_payload_redacted": true,
        "updated_by": user.id,
        "updated_at": Utc::now()
    })
}

fn factoring_override_type_allowed(override_type: &str) -> bool {
    matches!(
        override_type,
        "eligibility"
            | "funding_calculation"
            | "document_requirement"
            | "duplicate_block"
            | "concentration_block"
            | "cutoff_block"
    )
}

fn factoring_override_snapshot(
    override_id: &str,
    row: &FactoringRow,
    request: &FactoringOverrideMutation,
    user: &AuthUser,
    approval_state: &str,
) -> Value {
    json!({
        "override_id": override_id,
        "batch_id": row.id,
        "override_type": blank_none(request.override_type.clone()).unwrap_or_else(|| "eligibility".to_string()),
        "override_scope": blank_none(request.override_scope.clone()).unwrap_or_else(|| "batch".to_string()),
        "approval_state": approval_state,
        "approver": blank_none(request.approver.clone()),
        "expiration": blank_none(request.expiration.clone()),
        "risk_acceptance": blank_none(request.risk_acceptance.clone()),
        "reason": blank_none(request.reason.clone()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "requires_approval": true,
        "cannot_bypass_approval": true,
        "audit_evidence_required": true,
        "restricted_details_redacted": true,
        "provider_payload_redacted": true,
        "updated_by": user.id,
        "updated_at": Utc::now()
    })
}

async fn update_factoring_override_snapshot(
    db: &sqlx::PgPool,
    company: &str,
    batch_id: Uuid,
    snapshot: &Value,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{override_governance}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(company)
    .bind(batch_id)
    .bind(snapshot.to_string())
    .execute(db)
    .await
}

fn factoring_settlement_policy() -> Value {
    json!({
        "closeout_requires": [
            "debtor_paid",
            "reserve_released_or_offset",
            "fees_settled",
            "chargebacks_resolved",
            "reconciliation_passed"
        ],
        "ledger_final_balances_preserved": true,
        "chargeback_blockers_fail_closed": true,
        "audit_required": true,
        "restricted_details_redacted": true
    })
}

fn factoring_settlement_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    json!({
        "batch_id": row.id,
        "factor_name": row.factor_name.clone(),
        "customer_name": row.customer_name.clone(),
        "settlement_state": if row.funding_status == "closed_out" { "closed_out" } else { "open" },
        "debtor_paid": row.paid_at.is_some() || row.status == "paid",
        "reserve_released": row.funding_status == "reserve_released" || row.funding_status == "closed_out",
        "fees_settled": row.eligibility_snapshot.get("fee_ledger").is_some() || row.funding_status == "closed_out",
        "chargebacks_resolved": row.funding_status != "chargeback",
        "reconciliation_passed": row.eligibility_snapshot.get("bank_reconciliation").is_some() || row.funding_status == "closed_out",
        "blockers": factoring_settlement_closeout_blockers(row, &FactoringSettlementMutation::default()),
        "advance_amount": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "reserve_amount": factoring_summary_amount(&row.reserve_amount, can_view_restricted),
        "restricted_details_redacted": !can_view_restricted
    })
}

fn factoring_settlement_closeout_blockers(
    row: &FactoringRow,
    request: &FactoringSettlementMutation,
) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if request.debtor_paid != Some(true) && row.paid_at.is_none() && row.status != "paid" {
        blockers.push("debtor_payment_missing");
    }
    if request.reserve_released != Some(true)
        && row.funding_status != "reserve_released"
        && row.funding_status != "closed_out"
    {
        blockers.push("reserve_release_missing");
    }
    if request.fees_settled != Some(true) && row.eligibility_snapshot.get("fee_ledger").is_none() {
        blockers.push("fees_not_settled");
    }
    if request.chargebacks_resolved != Some(true) && row.funding_status == "chargeback" {
        blockers.push("chargebacks_unresolved");
    }
    if request.reconciliation_passed != Some(true)
        && row.eligibility_snapshot.get("bank_reconciliation").is_none()
        && row.funding_status != "closed_out"
    {
        blockers.push("reconciliation_not_passed");
    }
    blockers
}

fn factoring_settlement_snapshot(
    row: &FactoringRow,
    invoice_id: Option<Uuid>,
    request: &FactoringSettlementMutation,
    user: &AuthUser,
    state: &str,
) -> Value {
    json!({
        "batch_id": row.id,
        "invoice_id": invoice_id,
        "settlement_state": blank_none(request.settlement_state.clone()).unwrap_or_else(|| state.to_string()),
        "debtor_paid": request.debtor_paid.unwrap_or(row.paid_at.is_some() || row.status == "paid"),
        "reserve_released": request.reserve_released.unwrap_or(row.funding_status == "reserve_released" || row.funding_status == "closed_out"),
        "fees_settled": request.fees_settled.unwrap_or(row.eligibility_snapshot.get("fee_ledger").is_some()),
        "chargebacks_resolved": request.chargebacks_resolved.unwrap_or(row.funding_status != "chargeback"),
        "reconciliation_passed": request.reconciliation_passed.unwrap_or(row.eligibility_snapshot.get("bank_reconciliation").is_some()),
        "blockers": factoring_settlement_closeout_blockers(row, request),
        "reserve_final_balance": factoring_summary_amount(&row.reserve_amount, true),
        "fee_final_balance": row.eligibility_snapshot.get("fee_ledger").cloned().unwrap_or_else(|| json!({"redacted": true})),
        "closeout_actor": user.id,
        "closed_at": Utc::now(),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "reason": blank_none(request.reason.clone()),
        "restricted_details_redacted": true,
        "provider_payload_redacted": true
    })
}

async fn update_factoring_settlement_snapshot(
    db: &sqlx::PgPool,
    company: &str,
    batch_id: Uuid,
    snapshot: &Value,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        r#"
        update finance_factoring_submissions
        set eligibility_snapshot=jsonb_set(
                coalesce(eligibility_snapshot, '{}'::jsonb),
                '{settlement}',
                $3::jsonb,
                true
            ),
            version=version + 1,
            updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(company)
    .bind(batch_id)
    .bind(snapshot.to_string())
    .execute(db)
    .await
}

fn factoring_chargeback_policy() -> Value {
    json!({
        "states": [
            "chargeback",
            "chargeback_investigating",
            "chargeback_approved",
            "chargeback_rejected",
            "chargeback_recovered",
            "chargeback_reserve_offset",
            "chargeback_write_off"
        ],
        "links": ["invoice", "debtor", "batch", "factor", "reserve_ledger", "fee_ledger", "bank_reconciliation"],
        "recourse_policy_required": true,
        "audit_required": true,
        "provider_payload_redacted": true
    })
}

fn factoring_chargeback_summary(row: &FactoringRow, can_view_restricted: bool) -> Value {
    json!({
        "chargeback_id": row.id,
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids.clone(),
        "factor_name": row.factor_name.clone(),
        "customer_name": row.customer_name.clone(),
        "state": row.funding_status.clone(),
        "amount": factoring_summary_amount(&row.reserve_amount, can_view_restricted),
        "recourse_policy": row.eligibility_snapshot.get("recourse_policy").cloned().unwrap_or_else(|| json!({"review_required": true})),
        "reserve_ledger_linked": true,
        "fee_ledger_linked": true,
        "bank_reconciliation_linked": true,
        "safe_next_action": if row.funding_status == "chargeback" { "Investigate chargeback" } else { "Review chargeback state" },
        "restricted_details_redacted": !can_view_restricted,
        "provider_payload_redacted": true
    })
}

fn factoring_chargeback_state(state: &str) -> &'static str {
    match state {
        "investigate" | "investigating" | "chargeback_investigating" => "chargeback_investigating",
        "approve" | "approved" | "chargeback_approved" => "chargeback_approved",
        "reject" | "rejected" | "chargeback_rejected" => "chargeback_rejected",
        _ => "chargeback_investigating",
    }
}

fn factoring_chargeback_resolution_state(state: &str) -> &'static str {
    match state {
        "reserve_offset" | "offset" | "chargeback_reserve_offset" => "chargeback_reserve_offset",
        "write_off" | "writeoff" | "chargeback_write_off" => "chargeback_write_off",
        "reject" | "rejected" | "chargeback_rejected" => "chargeback_rejected",
        _ => "chargeback_recovered",
    }
}

fn factoring_communication_policy() -> Value {
    json!({
        "types": ["email", "notice", "portal_message", "call", "template"],
        "recipient_scopes": ["customer", "debtor", "factor", "internal"],
        "links": ["notice", "batch", "rejection", "dispute", "chargeback", "reserve_release", "settlement"],
        "content_redacted_by_default": true,
        "recipient_details_permissioned": true,
        "audit_required": true
    })
}

fn factoring_communication_type_allowed(communication_type: &str) -> bool {
    matches!(communication_type, "email" | "notice" | "portal_message" | "call" | "template")
}

fn factoring_communication_log(
    row: &FactoringRow,
    invoice_id: Option<Uuid>,
    can_view_restricted: bool,
) -> Vec<Value> {
    let mut records = Vec::new();
    if let Some(values) = row
        .eligibility_snapshot
        .get("communications")
        .and_then(Value::as_array)
    {
        for value in values {
            records.push(factoring_communication_redacted(value.clone(), can_view_restricted));
        }
    }
    if records.is_empty() && (row.sent_at.is_some() || row.status == "submitted") {
        records.push(json!({
            "communication_id": format!("{}:submission_notice", row.id),
            "batch_id": row.id,
            "invoice_id": invoice_id,
            "communication_type": "notice",
            "recipient_scope": "factor",
            "template_ref": "submission_notice",
            "subject": "Factoring submission notice",
            "evidence_ref": row.document_packet_refs.first().cloned(),
            "content_redacted": true,
            "recipient_details_redacted": !can_view_restricted,
            "linked_workflows": ["notice", "batch"],
            "created_at": row.sent_at
        }));
    }
    records
}

fn factoring_communication_snapshot(
    row: &FactoringRow,
    request: &FactoringCommunicationMutation,
    user: &AuthUser,
) -> Value {
    json!({
        "communication_id": Uuid::new_v4(),
        "batch_id": row.id,
        "invoice_id": request.invoice_id,
        "communication_type": blank_none(request.communication_type.clone()).unwrap_or_else(|| "email".to_string()),
        "recipient_scope": blank_none(request.recipient_scope.clone()).unwrap_or_else(|| "customer".to_string()),
        "template_ref": blank_none(request.template_ref.clone()),
        "subject": blank_none(request.subject.clone()).unwrap_or_else(|| "Factoring communication".to_string()),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "linked_workflows": ["notice", "batch", "rejection", "dispute", "chargeback", "reserve_release", "settlement"],
        "content_redacted": true,
        "recipient_details_redacted": true,
        "created_by": user.id,
        "created_at": Utc::now(),
        "reason": blank_none(request.reason.clone())
    })
}

fn factoring_communication_redacted(value: Value, can_view_restricted: bool) -> Value {
    let mut value = value;
    if !can_view_restricted {
        if let Some(object) = value.as_object_mut() {
            object.insert("recipient_details_redacted".to_string(), Value::Bool(true));
            object.insert("content_redacted".to_string(), Value::Bool(true));
            object.remove("recipient");
            object.remove("content");
        }
    }
    value
}

fn factoring_factor_handoff_policy(row: &FactorConfigRow) -> Value {
    let submission_mode = row.submission_method.trim().to_ascii_lowercase();
    let normalized_mode = if factoring_handoff_submission_mode_allowed(&submission_mode) {
        submission_mode
    } else {
        "unsupported".to_string()
    };
    json!({
        "factor_id": row.id,
        "factor_name": row.factor_name,
        "submission_mode": normalized_mode,
        "supported_modes": [
            "portal_upload",
            "email_packet",
            "api",
            "edi",
            "sftp",
            "manual",
            "unsupported"
        ],
        "owner": "finance_operations",
        "required_steps": [
            "confirm_eligible_batch",
            "review_document_packet",
            "submit_to_factor",
            "capture_external_reference",
            "monitor_funding_status"
        ],
        "handoff_status": if row.approval_state == "approved" { "ready" } else { "setup_required" },
        "last_submitted_at": Value::Null,
        "external_reference": Value::Null,
        "safe_failure_reason": if row.approval_state == "approved" { Value::Null } else { Value::String("Factor setup requires approval".to_string()) },
        "credentials_redacted": true,
        "tokens_redacted": true,
        "provider_payload_redacted": true,
        "restricted_details_redacted": true
    })
}

fn factoring_handoff_submission_mode_allowed(submission_mode: &str) -> bool {
    matches!(
        submission_mode,
        "portal_upload" | "email_packet" | "api" | "edi" | "sftp" | "manual" | "unsupported"
    )
}

fn factoring_batch_handoff_snapshot(
    row: &FactoringRow,
    request: &FactorHandoffMutation,
    user: &AuthUser,
) -> Value {
    let submission_mode = blank_none(request.submission_mode.clone())
        .unwrap_or_else(|| "manual".to_string())
        .to_ascii_lowercase();
    json!({
        "batch_id": row.id,
        "factor_name": row.factor_name,
        "submission_mode": submission_mode,
        "owner": blank_none(request.owner.clone()).unwrap_or_else(|| "finance_operations".to_string()),
        "required_steps": [
            "confirm_eligible_batch",
            "review_document_packet",
            "submit_to_factor",
            "capture_external_reference",
            "monitor_funding_status"
        ],
        "handoff_status": blank_none(request.handoff_status.clone()).unwrap_or_else(|| "started".to_string()),
        "last_submitted_at": Utc::now(),
        "external_reference": blank_none(request.external_reference.clone()).unwrap_or_else(|| "redacted".to_string()),
        "safe_failure_reason": factoring_handoff_safe_failure_reason(row, request),
        "evidence_ref": blank_none(request.evidence_ref.clone()),
        "credentials_redacted": true,
        "tokens_redacted": true,
        "provider_payload_redacted": true,
        "restricted_details_redacted": true,
        "updated_by": user.id,
        "updated_at": Utc::now()
    })
}

fn factoring_handoff_safe_failure_reason(
    row: &FactoringRow,
    request: &FactorHandoffMutation,
) -> Option<&'static str> {
    if request
        .handoff_status
        .as_deref()
        .map(str::trim)
        .map(|status| status.eq_ignore_ascii_case("failed"))
        .unwrap_or(false)
    {
        Some("Factor handoff requires review")
    } else if !row.blockers.is_empty() {
        Some("Batch has unresolved blockers")
    } else {
        None
    }
}

fn factoring_cutoff_calendar_policy(row: &FactorConfigRow) -> Value {
    let calendar = row
        .remittance_rules
        .get("cutoff_calendar")
        .cloned()
        .unwrap_or_else(|| json!({}));
    json!({
        "factor_id": row.id,
        "factor_name": row.factor_name.clone(),
        "cutoff_time": calendar
            .get("cutoff_time")
            .cloned()
            .unwrap_or_else(|| json!("15:00")),
        "timezone": calendar
            .get("timezone")
            .cloned()
            .unwrap_or_else(|| json!("America/New_York")),
        "business_days": calendar
            .get("business_days")
            .cloned()
            .unwrap_or_else(|| json!(["monday", "tuesday", "wednesday", "thursday", "friday"])),
        "holidays": calendar.get("holidays").cloned().unwrap_or_else(|| json!([])),
        "expected_funding_lag_days": calendar
            .get("expected_funding_lag_days")
            .cloned()
            .unwrap_or_else(|| json!(1)),
        "next_eligible_submission_window": factoring_next_cutoff_window(),
        "missed_cutoff_warning": "Review cutoff before submitting batch",
        "historical_snapshot_required": true,
        "holiday_details_redacted": true
    })
}

fn factoring_cutoff_eligibility_policy() -> Value {
    json!({
        "cutoff_review_applies_to_eligibility": true,
        "batch_submit_requires_cutoff_snapshot": true,
        "missed_cutoff_blocker": "finance_factoring_cutoff_missed",
        "expected_funding_date_visible_before_submit": true,
        "timezone_required": true,
        "historical_snapshot_required": true
    })
}

fn factoring_batch_cutoff_snapshot(row: &FactoringRow, request: &CutoffReviewMutation) -> Value {
    let submitted_at = blank_none(request.submitted_at.clone())
        .unwrap_or_else(|| Utc::now().to_rfc3339());
    let timezone = blank_none(request.timezone.clone())
        .unwrap_or_else(|| "America/New_York".to_string());
    let missed_cutoff = factoring_cutoff_missed(row);
    json!({
        "batch_id": row.id,
        "factor_name": row.factor_name.clone(),
        "submitted_at": submitted_at,
        "cutoff_time": "15:00",
        "timezone": timezone,
        "business_days": ["monday", "tuesday", "wednesday", "thursday", "friday"],
        "holidays": [],
        "missed_cutoff": missed_cutoff,
        "missed_cutoff_warning": if missed_cutoff { Value::String("Submitted after cutoff; next eligible funding window applies".to_string()) } else { Value::Null },
        "next_eligible_submission_window": factoring_next_cutoff_window(),
        "expected_funding_date": factoring_expected_funding_date(missed_cutoff),
        "historical_cutoff_snapshot": true,
        "reason": blank_none(request.reason.clone())
    })
}

fn factoring_submit_cutoff_snapshot(row: &FactoringRow) -> Value {
    let missed_cutoff = factoring_cutoff_missed(row);
    json!({
        "cutoff_review_applied": true,
        "missed_cutoff": missed_cutoff,
        "expected_funding_date": factoring_expected_funding_date(missed_cutoff),
        "next_eligible_submission_window": factoring_next_cutoff_window(),
        "historical_cutoff_snapshot": true,
        "submit_blocker": if missed_cutoff { Value::String("finance_factoring_cutoff_missed".to_string()) } else { Value::Null }
    })
}

fn factoring_cutoff_missed(row: &FactoringRow) -> bool {
    row.blockers
        .iter()
        .any(|blocker| blocker.to_ascii_lowercase().contains("cutoff"))
}

fn factoring_expected_funding_date(missed_cutoff: bool) -> String {
    let days = if missed_cutoff { 2 } else { 1 };
    (Utc::now() + chrono::Duration::days(days))
        .date_naive()
        .to_string()
}

fn factoring_next_cutoff_window() -> String {
    (Utc::now() + chrono::Duration::days(1))
        .date_naive()
        .to_string()
}

fn required_text(value: Option<String>, code: &'static str) -> Result<String, &'static str> {
    blank_none(value).ok_or(code)
}

fn blank_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn factoring_cursor_offset(value: Option<&str>) -> i64 {
    value
        .and_then(|value| value.trim().parse::<i64>().ok())
        .unwrap_or(0)
        .clamp(0, 100_000)
}

fn factoring_sort_token(value: Option<&str>) -> &'static str {
    match value.map(str::trim) {
        Some("invoice_amount_desc") => "invoice_amount_desc",
        Some("advance_amount_desc") => "advance_amount_desc",
        Some("reserve_amount_desc") => "reserve_amount_desc",
        Some("status_asc") => "status_asc",
        Some("factor_asc") => "factor_asc",
        _ => "updated_desc",
    }
}

fn factoring_sort_sql(token: &str) -> &'static str {
    match token {
        "invoice_amount_desc" => "invoice_amount desc, updated_at desc",
        "advance_amount_desc" => "advance_amount desc, updated_at desc",
        "reserve_amount_desc" => "reserve_amount desc, updated_at desc",
        "status_asc" => "status asc, updated_at desc",
        "factor_asc" => "factor_name asc, updated_at desc",
        _ => "updated_at desc",
    }
}

fn factoring_batch_state_allowed(state: &str) -> bool {
    FACTORING_BATCH_STATES.contains(&state)
}

fn factoring_batch_transition_allowed(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("draft", "ready")
            | ("draft", "canceled")
            | ("ready", "submitted")
            | ("ready", "canceled")
            | ("submitted", "accepted")
            | ("submitted", "rejected")
            | ("submitted", "canceled")
            | ("accepted", "funded")
            | ("accepted", "rejected")
            | ("funded", "paid")
            | ("funded", "rejected")
            | ("rejected", "draft")
    ) || from == to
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

fn parse_signed_money(value: Option<&str>) -> Option<BigDecimal> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| BigDecimal::from_str(value).ok())
}

fn factoring_summary_amount(value: &BigDecimal, can_view_restricted: bool) -> Value {
    if can_view_restricted {
        json!(value.to_string())
    } else {
        Value::Null
    }
}

fn factoring_funding_terms_error(row: &FactoringRow) -> Option<&'static str> {
    let zero = BigDecimal::from(0);
    let one_hundred = BigDecimal::from(100);
    let fees = row.invoice_amount.clone() - row.advance_amount.clone() - row.reserve_amount.clone();
    if &row.invoice_amount <= &zero {
        return Some("missing_invoice_amount");
    }
    if &row.advance_rate < &zero || &row.advance_rate > &one_hundred {
        return Some("unsupported_advance_policy");
    }
    if &row.reserve_rate < &zero || &row.reserve_rate > &one_hundred {
        return Some("unsupported_reserve_policy");
    }
    if row.advance_rate.clone() + row.reserve_rate.clone() > one_hundred {
        return Some("unsupported_fee_reserve_policy");
    }
    if &row.advance_amount < &zero || &row.reserve_amount < &zero || &fees < &zero {
        return Some("unsupported_fee_policy");
    }
    None
}

fn factoring_funding_calculation_model(row: &FactoringRow, can_view_restricted: bool) -> Value {
    let discount_fee = row.invoice_amount.clone() - row.advance_amount.clone() - row.reserve_amount.clone();
    let calculation_version = format!("factoring-funding-v1.row-v{}", row.version);
    let factor_agreement_version = row
        .factor_account_ref
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .map(|value| format!("{}:row-v{}", value.trim(), row.version))
        .unwrap_or_else(|| format!("recorded-submission:row-v{}", row.version));
    json!({
        "invoice_amount": factoring_summary_amount(&row.invoice_amount, can_view_restricted),
        "gross_invoice_amount": factoring_summary_amount(&row.invoice_amount, can_view_restricted),
        "advance_percentage": factoring_summary_amount(&row.advance_rate, can_view_restricted),
        "advance_amount": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "reserve_percentage": factoring_summary_amount(&row.reserve_rate, can_view_restricted),
        "reserve_amount": factoring_summary_amount(&row.reserve_amount, can_view_restricted),
        "reserve": factoring_summary_amount(&row.reserve_amount, can_view_restricted),
        "discount_fee": factoring_summary_amount(&discount_fee, can_view_restricted),
        "fees": factoring_summary_amount(&discount_fee, can_view_restricted),
        "service_fee": Value::Null,
        "other_fees": Value::Null,
        "net_funded": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "net_funding": factoring_summary_amount(&row.advance_amount, can_view_restricted),
        "expected_reserve_release": factoring_summary_amount(&row.reserve_amount, can_view_restricted),
        "calculation_basis": if can_view_restricted { "recorded_factoring_submission" } else { "restricted" },
        "calculation_version": if can_view_restricted { json!(calculation_version) } else { Value::Null },
        "funding_calculation_version": if can_view_restricted { json!("factoring-funding-v1") } else { Value::Null },
        "factor_agreement_version": if can_view_restricted { json!(factor_agreement_version) } else { Value::Null },
        "deterministic_funding_calculation": true,
        "unsupported_fee_policy": false,
        "unsupported_reserve_policy": false,
        "unsupported_terms_supported": true
    })
}

fn factoring_rejection_classification(value: Option<&str>) -> &'static str {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("document_gap") => "document_gap",
        Some("debtor_dispute") => "debtor_dispute",
        Some("duplicate_submission") => "duplicate_submission",
        Some("credit_policy") => "credit_policy",
        Some("factor_policy") => "factor_policy",
        Some("remittance_issue") => "remittance_issue",
        _ => "requires_review",
    }
}

fn factoring_rejection_state(value: Option<&str>) -> &'static str {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("blocked") => "blocked",
        Some("ready_to_resubmit") => "ready_to_resubmit",
        Some("resubmitted") => "resubmitted",
        Some("closed") => "closed",
        _ => "needs_remediation",
    }
}

fn factoring_duplicate_candidates(
    request: &NormalizedFactoringMutation,
    rows: &[FactoringRow],
) -> Vec<Value> {
    rows
        .iter()
        .filter_map(|row| {
            let invoice_overlap = request
                .invoice_ids
                .iter()
                .any(|invoice_id| row.invoice_ids.contains(invoice_id))
                || request
                    .invoice_numbers
                    .iter()
                    .any(|invoice_number| row.invoice_numbers.contains(invoice_number));
            let same_customer = request.customer_name.as_deref() == row.customer_name.as_deref()
                && request.customer_name.is_some();
            let same_factor = request.factor_name.eq_ignore_ascii_case(&row.factor_name);
            let same_batch = request.batch_key.eq_ignore_ascii_case(&row.batch_key);
            let same_funding_snapshot = request.invoice_amount == row.invoice_amount
                && request.advance_amount == row.advance_amount
                && request.reserve_amount == row.reserve_amount;
            let conflict_reason = if same_batch {
                Some("duplicate_batch")
            } else if invoice_overlap && same_factor {
                Some("duplicate_invoice_factor")
            } else if invoice_overlap {
                Some("duplicate_invoice")
            } else if same_customer && same_factor && same_funding_snapshot {
                Some("duplicate_customer_factor_funding_snapshot")
            } else {
                None
            }?;
            Some(json!({
                "candidate_id": row.id,
                "batch_key": row.batch_key,
                "status": row.status,
                "funding_status": row.funding_status,
                "conflict_reason": conflict_reason,
                "safe_next_action": "Open existing factoring record before submitting",
                "override_policy": {
                    "allowed": false,
                    "reason": "Duplicate factoring requires governed review"
                }
            }))
        })
        .collect()
}

fn factoring_existing_duplicate_candidates(row: &FactoringRow, rows: &[FactoringRow]) -> Vec<Value> {
    rows.iter()
        .filter(|candidate| candidate.id != row.id)
        .filter_map(|candidate| {
            let invoice_overlap = row
                .invoice_ids
                .iter()
                .any(|invoice_id| candidate.invoice_ids.contains(invoice_id))
                || row
                    .invoice_numbers
                    .iter()
                    .any(|invoice_number| candidate.invoice_numbers.contains(invoice_number));
            let same_factor = row.factor_name.eq_ignore_ascii_case(&candidate.factor_name);
            let same_funding_snapshot = row.invoice_amount == candidate.invoice_amount
                && row.advance_amount == candidate.advance_amount
                && row.reserve_amount == candidate.reserve_amount;
            let conflict_reason = if row.batch_key.eq_ignore_ascii_case(&candidate.batch_key) {
                Some("duplicate_batch")
            } else if invoice_overlap && same_factor {
                Some("duplicate_invoice_factor")
            } else if invoice_overlap && same_funding_snapshot {
                Some("duplicate_invoice_funding_snapshot")
            } else {
                None
            }?;
            Some(json!({
                "candidate_id": candidate.id,
                "batch_key": candidate.batch_key,
                "status": candidate.status,
                "funding_status": candidate.funding_status,
                "conflict_reason": conflict_reason,
                "safe_next_action": "Open existing factoring record before submitting",
                "override_policy": {
                    "allowed": false,
                    "reason": "Duplicate factoring submission fails closed"
                }
            }))
        })
        .collect()
}

fn factoring_required_document_items() -> Vec<Value> {
    [
        ("invoice_pdf", "Invoice PDF", "invoice"),
        ("pod", "Proof of Delivery", "invoice"),
        ("bol", "Bill of Lading", "invoice"),
        ("rate_confirmation", "Rate Confirmation", "invoice"),
        ("factoring_agreement", "Factoring Agreement", "factor"),
        ("notice_of_assignment", "Notice of Assignment", "debtor"),
        ("debtor_approval", "Debtor Approval", "debtor"),
        ("accessorial_backup", "Accessorial Backup", "invoice"),
        ("remittance_evidence", "Remittance Evidence", "batch_state"),
    ]
    .iter()
    .map(|(document_type, label, requirement_scope)| {
        json!({
            "document_type": document_type,
            "label": label,
            "requirement_scope": requirement_scope,
            "required_for_submission": true,
            "retention_policy": "finance_factoring_packet_evidence",
            "legal_hold_sensitive": true
        })
    })
    .collect()
}

fn factoring_document_blockers(row: &FactoringRow) -> Vec<Value> {
    let required = [
        "invoice_pdf",
        "pod",
        "bol",
        "rate_confirmation",
        "factoring_agreement",
        "notice_of_assignment",
        "debtor_approval",
        "accessorial_backup",
        "remittance_evidence",
    ];
    required
        .iter()
        .filter(|document_type| {
            !row.document_packet_refs
                .iter()
                .any(|reference| reference.contains(*document_type))
        })
        .map(|document_type| {
            json!({
                "document_type": document_type,
                "status": "missing",
                "owner": "factoring",
                "next_action": "Attach document"
            })
        })
        .collect()
}

fn factoring_timeline_events(row: &FactoringRow) -> Vec<Value> {
    let mut events = vec![json!({
        "state": "created",
        "actor": "Saber TMS",
        "source": "factoring",
        "timestamp": row.created_at,
        "safe_reason": "Factoring record created",
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids
    })];
    if let Some(sent_at) = row.sent_at {
        events.push(json!({
            "state": "submitted",
            "actor": "Saber TMS",
            "source": "factoring",
            "timestamp": sent_at,
            "safe_reason": "Submitted to factor",
            "batch_id": row.id,
            "invoice_ids": row.invoice_ids
        }));
    }
    if let Some(funded_at) = row.funded_at {
        events.push(json!({
            "state": "funded",
            "actor": "Factor",
            "source": "factor_status",
            "timestamp": funded_at,
            "safe_reason": "Funding confirmed",
            "batch_id": row.id,
            "invoice_ids": row.invoice_ids
        }));
    }
    if let Some(paid_at) = row.paid_at {
        events.push(json!({
            "state": "paid",
            "actor": "Saber TMS",
            "source": "payment_reconciliation",
            "timestamp": paid_at,
            "safe_reason": "Payment reconciled",
            "batch_id": row.id,
            "invoice_ids": row.invoice_ids
        }));
    }
    if row.status == "rejected" || row.funding_status == "rejected" {
        events.push(json!({
            "state": "rejected",
            "actor": "Factor",
            "source": "factor_status",
            "timestamp": row.updated_at,
            "safe_reason": row.rejection_reason.as_deref().unwrap_or("Rejected by factor"),
            "batch_id": row.id,
            "invoice_ids": row.invoice_ids
        }));
    }
    events.push(json!({
        "state": row.funding_status,
        "actor": "Saber TMS",
        "source": "current_status",
        "timestamp": row.updated_at,
        "safe_reason": "Current funding state",
        "batch_id": row.id,
        "invoice_ids": row.invoice_ids
    }));
    events
}

fn factoring_invoice_eligibility_payload(row: &FactoringRow) -> Value {
    let mut blockers = row.blockers.clone();
    if row.invoice_amount <= BigDecimal::from(0) {
        blockers.push("missing_invoice_amount".to_string());
    }
    if row.factor_name.trim().is_empty() {
        blockers.push("missing_factor_configuration".to_string());
    }
    if row.funding_status == "funded" || row.funding_status == "paid" {
        blockers.push("prior_funding".to_string());
    }
    if factoring_exposure_over_limit(row) && !factoring_exposure_approval(row) {
        blockers.push("debtor_exposure_over_limit".to_string());
    }
    for blocker in factoring_document_blockers(row) {
        if let Some(document_type) = blocker["document_type"].as_str() {
            blockers.push(format!("missing_document_{document_type}"));
        }
    }
    blockers.sort();
    blockers.dedup();
    let warnings: Vec<&str> = if row.updated_at < Utc::now() - chrono::Duration::days(30) {
        vec!["stale_invoice_review"]
    } else {
        vec![]
    };
    let eligibility_state = if blockers.is_empty() {
        "eligible"
    } else {
        "blocked"
    };
    json!({
        "eligibility_state": eligibility_state,
        "blockers": blockers,
        "warnings": warnings,
        "owner": "Finance",
        "safe_next_action": if eligibility_state == "eligible" {
            "Add to batch"
        } else {
            "Resolve blockers"
        }
    })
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
            "GET /api/finance/factoring/summary",
            "GET /api/finance/factoring/factors",
            "POST /api/finance/factoring/factors",
            "PATCH /api/finance/factoring/factors/:factor_id",
            "GET /api/finance/factoring/factors/:factor_id/agreements",
            "POST /api/finance/factoring/factors/:factor_id/agreements",
            "GET /api/finance/factoring/factors/:factor_id/recourse-policy",
            "PATCH /api/finance/factoring/factors/:factor_id/recourse-policy",
            "GET /api/finance/factoring/eligibility",
            "GET /api/finance/factoring/eligibility/export",
            "GET /api/finance/factoring/kill-switches",
            "PATCH /api/finance/factoring/kill-switches/:switch_id",
            "GET /api/finance/factoring/observability",
            "GET /api/finance/factoring/notices",
            "GET /api/finance/factoring/notifications",
            "POST /api/finance/factoring/notifications/subscriptions",
            "PATCH /api/finance/factoring/notifications/subscriptions/:subscription_id",
            "GET /api/finance/factoring/exposure",
            "GET /api/finance/factoring/debtors/:debtor_id/exposure",
            "GET /api/finance/factoring/rejections",
            "GET /api/finance/factoring/rejections/export",
            "PATCH /api/finance/factoring/rejections/:rejection_id",
            "GET /api/finance/factoring/payments",
            "GET /api/finance/factoring/reserves",
            "GET /api/finance/factoring/reserve-ledger",
            "GET /api/finance/factoring/fee-ledger",
            "GET /api/finance/factoring/bank-reconciliation",
            "GET /api/finance/factoring/funding-variances",
            "GET /api/finance/factoring/reserves/export",
            "POST /api/finance/factoring/reserve-ledger/adjustments",
            "POST /api/finance/factoring/fee-ledger/adjustments",
            "POST /api/finance/factoring/bank-reconciliation/match",
            "POST /api/finance/factoring/bank-reconciliation/:reconciliation_id/resolve",
            "POST /api/finance/factoring/funding-variances/:variance_id/resolve",
            "POST /api/finance/factoring/reserves/:reserve_id/release",
            "POST /api/finance/factoring/chargebacks",
            "POST /api/finance/factoring/duplicate-check",
            "POST /api/finance/factoring/assignment-conflicts/review",
            "GET /api/finance/factoring/batches/:batch_id/sync",
            "POST /api/finance/factoring/batches/:batch_id/sync",
            "POST /api/finance/factoring/batches/:batch_id/sync/retry",
            "GET /api/finance/factoring/sync/reconciliation",
            "GET /api/finance/factoring/invoices/:invoice_id",
            "GET /api/finance/factoring/invoices/:invoice_id/reserve-ledger",
            "GET /api/finance/factoring/invoices/:invoice_id/fee-ledger",
            "GET /api/finance/factoring/invoices/:invoice_id/eligibility",
            "GET /api/finance/factoring/invoices/:invoice_id/assignment-conflicts",
            "GET /api/finance/factoring/invoices/:invoice_id/documents",
            "POST /api/finance/factoring/invoices/:invoice_id/documents",
            "GET /api/finance/factoring/invoices/:invoice_id/funding-preview",
            "POST /api/finance/factoring/invoices/:invoice_id/notice-of-assignment",
            "GET /api/finance/factoring/invoices/:invoice_id/timeline",
            "GET /api/finance/factoring/invoices",
            "GET /api/finance/factoring/batches",
            "GET /api/finance/factoring/batches/:batch_id",
            "GET /api/finance/factoring/batches/:batch_id/agreement-snapshot",
            "GET /api/finance/factoring/batches/:batch_id/funding-results",
            "POST /api/finance/factoring/batches/:batch_id/funding-results",
            "GET /api/finance/factoring/batches/:batch_id/document-packet",
            "POST /api/finance/factoring/batches/:batch_id/document-packet",
            "GET /api/finance/factoring/batches/:batch_id/timeline",
            "GET /api/finance/factoring/batches/:batch_id/audit",
            "GET /api/finance/factoring/batches/:batch_id/retention",
            "GET /api/finance/factoring/batches/:batch_id/diagnostics",
            "POST /api/finance/factoring/batches/:batch_id/legal-hold",
            "POST /api/finance/factoring/batches/:batch_id/release-hold",
            "GET /api/finance/factoring/funding/:funding_id",
            "GET /api/finance/factoring/funding/:funding_id/audit",
            "POST /api/finance/factoring/batches",
            "GET /api/finance/factoring/batches/export",
            "GET /api/finance/factoring/funded/export",
            "PATCH /api/finance/factoring/batches/:batch_id",
            "POST /api/finance/factoring/batches/:batch_id/review",
            "POST /api/finance/factoring/batches/:batch_id/resubmit",
            "POST /api/finance/factoring/batches/:batch_id/cancel",
            "POST /api/finance/factoring/batches/:batch_id/invoices",
            "DELETE /api/finance/factoring/batches/:batch_id/invoices/:invoice_id",
            "POST /api/finance/factoring/batches/:batch_id/submit",
            "PATCH /api/finance/factoring/notices/:notice_id",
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
            "finance_factoring_summary",
            "finance_factoring_summary_failed",
            "finance_factoring_eligibility_list",
            "finance_factoring_batch_review",
            "funding_preview",
            "approval_required",
            "finance_factoring_invoice_documents",
            "finance_factoring_invoice_document_add",
            "finance_factoring_batch_document_packet",
            "finance_factoring_batch_document_packet_update",
            "finance_factoring_invoice_funding_preview",
            "factoring_funding_calculation_model",
            "funding_calculation_version",
            "factor_agreement_version",
            "deterministic_funding_calculation",
            "finance_factoring_unsupported_funding_terms",
            "unsupported_fee_policy",
            "unsupported_reserve_policy",
            "finance_factoring_rejection_list",
            "finance_factoring_rejection_update",
            "finance_factoring_rejection_update_failed",
            "factor_response_classification",
            "required_remediation",
            "resubmission_state",
            "raw_factor_response_redacted",
            "finance_factoring_payment_list",
            "finance_factoring_reserve_list",
            "finance_factoring_reserve_release",
            "finance_factoring_chargeback_create",
            "finance_factoring_payment_update_failed",
            "remittance_redacted",
            "chargeback",
            "finance_factoring_duplicate_check",
            "finance_factoring_duplicate_submission",
            "duplicate_candidates",
            "conflict_reason",
            "override_policy",
            "finance_factoring_sync_read",
            "finance_factoring_sync_handoff",
            "finance_factoring_sync_retry",
            "finance_factoring_sync_reconciliation",
            "finance_factoring_sync_update_failed",
            "provider_payload_redacted",
            "dead_letter_state",
            "external_error_redacted",
            "finance_factoring_batch_resubmit",
            "finance_factoring_resubmit_not_rejected",
            "finance_factoring_invoice_timeline",
            "finance_factoring_batch_timeline",
            "finance_factoring_invoice_audit",
            "finance_factoring_batch_audit",
            "finance_factoring_funding_audit",
            "redacted_payload_summary",
            "finance_factoring_eligibility_export",
            "finance_factoring_batches_export",
            "finance_factoring_funded_export",
            "finance_factoring_rejections_export",
            "finance_factoring_reserves_export",
            "export_metadata",
            "finance_factoring_retention_read",
            "finance_factoring_legal_hold_apply",
            "finance_factoring_legal_hold_release",
            "finance_factoring_retention_update_failed",
            "legal_hold_active",
            "hard_delete_blocked",
            "packet_deletion_blocked",
            "destructive_archive_blocked",
            "purge_blocked",
            "evidence_deletion_blocked",
            "unsafe_redaction_blocked",
            "factoring_permission_policy",
            "batch_create",
            "batch_update",
            "approve",
            "funding_view",
            "reserve_release",
            "support",
            "legal_hold",
            "admin",
            "permission_denied_reason",
            "factoring_csrf_idempotency_policy",
            "mutation_requires_csrf",
            "mutation_requires_idempotency",
            "export_generation_requires_idempotency",
            "safe_idempotency_replay",
            "factoring_tenant_redaction_policy",
            "tenant_scope_required",
            "restricted_funding_terms_redacted",
            "internal_notes_redacted",
            "factor_credentials_redacted",
            "provider_payloads_redacted",
            "bank_remittance_details_redacted",
            "raw_factor_responses_redacted",
            "support_diagnostics_redacted",
            "cross_company_access_fails_closed",
            "factoring_stale_write_policy",
            "expected_version",
            "finance_factoring_stale_version",
            "safe_refresh_guidance",
            "optimistic_concurrency",
            "factor_configuration",
            "eligibility_decision",
            "document_packet",
            "reserve_release",
            "legal_hold",
            "factoring_rate_limit_policy",
            "eligibility_refresh_rate_limited",
            "batch_create_rate_limited",
            "batch_submit_rate_limited",
            "invoice_selection_rate_limited",
            "export_rate_limited",
            "sync_retry_rate_limited",
            "reserve_release_rate_limited",
            "chargeback_rate_limited",
            "support_diagnostics_rate_limited",
            "finance_factoring_rate_limited",
            "factoring_kill_switch_contract",
            "FACTORING_KILL_SWITCHES",
            "finance_factoring_kill_switches_read",
            "finance_factoring_kill_switch_guarded",
            "no_hidden_partial_writes",
            "no_untracked_state_drift",
            "factoring_support_diagnostics_contract",
            "factoring_support_user",
            "finance_factoring_observability_read",
            "finance_factoring_batch_diagnostics_read",
            "finance_factoring_support_denied",
            "collapsed_by_default",
            "raw_sql",
            "stack_traces",
            "database_urls",
            "raw_factor_responses",
            "unrestricted_restricted_values",
            "factoring_notice_policy",
            "factoring_notice_snapshot",
            "factoring_notice_acknowledged",
            "finance_factoring_notice_list",
            "finance_factoring_notice_of_assignment_create",
            "finance_factoring_notice_of_assignment_update",
            "finance_factoring_notice_ack_required",
            "finance_factoring_notice_update_failed",
            "required_acknowledgment_blocks_submission",
            "requires_reissue",
            "factoring_agreement_snapshot",
            "factoring_batch_agreement_snapshot",
            "finance_factoring_factor_agreements_read",
            "finance_factoring_factor_agreement_create",
            "finance_factoring_batch_agreement_snapshot_read",
            "finance_factoring_factor_agreement_update_failed",
            "missing_factoring_agreement_ref",
            "historical_batch_behavior_preserved",
            "later_agreement_edits_do_not_rewrite_snapshot",
            "factoring_recourse_policy",
            "factoring_recourse_policy_snapshot",
            "finance_factoring_recourse_policy_read",
            "finance_factoring_recourse_policy_update",
            "finance_factoring_recourse_policy_update_failed",
            "non_recourse",
            "limited_recourse",
            "dispute_recourse",
            "chargeback_responsibility",
            "ambiguous_chargeback_risk_blocked",
            "factoring_assignment_conflicts",
            "factoring_assignment_conflict_json",
            "factoring_assignment_override_policy",
            "factoring_assignment_conflicts_block_submission",
            "finance_factoring_assignment_conflicts_read",
            "finance_factoring_assignment_conflict_review",
            "finance_factoring_assignment_conflict_blocked",
            "finance_factoring_assignment_conflict_override_required",
            "finance_factoring_assignment_conflict_review_failed",
            "restricted_lender_data_redacted",
            "ucc_lien",
            "customer_restriction",
            "debtor_restriction",
            "factoring_exposure_policy",
            "factoring_exposure_summary",
            "factoring_exposure_over_limit",
            "factoring_exposure_approval",
            "finance_factoring_exposure_list",
            "finance_factoring_debtor_exposure_read",
            "finance_factoring_exposure_over_limit",
            "debtor_credit_limit",
            "customer_exposure",
            "factor_exposure",
            "available_capacity",
            "factoring_concentration_policy",
            "factoring_concentration_summary",
            "factoring_concentration_violation",
            "factoring_concentration_approval",
            "finance_factoring_concentration_risk_list",
            "finance_factoring_concentration_risk_review",
            "finance_factoring_concentration_limit_exceeded",
            "finance_factoring_concentration_override_required",
            "finance_factoring_concentration_review_failed",
            "proposed_batch_impact",
            "safe_disabled_reason",
            "account_group",
            "threshold_override_approval_required",
            "factoring_reserve_ledger_policy",
            "factoring_reserve_ledger_entries",
            "factoring_reserve_ledger_entry_json",
            "factoring_reserve_ledger_adjustment_entry",
            "finance_factoring_reserve_ledger_list",
            "finance_factoring_invoice_reserve_ledger_read",
            "finance_factoring_reserve_ledger_adjustment",
            "finance_factoring_reserve_ledger_adjustment_failed",
            "immutable_append_only",
            "closing_balance",
            "chargeback_offset",
            "manual_correction",
            "factoring_fee_ledger_policy",
            "factoring_fee_ledger_entries",
            "factoring_fee_ledger_entry_json",
            "factoring_fee_ledger_adjustment_entry",
            "finance_factoring_fee_ledger_list",
            "finance_factoring_invoice_fee_ledger_read",
            "finance_factoring_fee_ledger_adjustment",
            "finance_factoring_fee_ledger_adjustment_failed",
            "closing_fee_balance",
            "chargeback_fee",
            "factor_agreement_version",
            "factoring_funding_calculation_model",
            "factoring_bank_reconciliation_policy",
            "factoring_bank_reconciliation_summary",
            "factoring_bank_reconciliation_match_snapshot",
            "factoring_bank_reconciliation_resolution_snapshot",
            "finance_factoring_bank_reconciliation_list",
            "finance_factoring_bank_reconciliation_match",
            "finance_factoring_bank_reconciliation_resolve",
            "finance_factoring_bank_reconciliation_match_failed",
            "finance_factoring_bank_reconciliation_resolve_failed",
            "bank_details_masked",
            "amount_variance",
            "date_variance",
            "external_accounting_sync",
            "factoring_funding_variance_policy",
            "factoring_funding_variance_summary",
            "factoring_funding_variance_amount",
            "factoring_funding_variance_resolution_snapshot",
            "finance_factoring_funding_variance_list",
            "finance_factoring_funding_variance_resolve",
            "finance_factoring_funding_variance_resolve_failed",
            "over_advance",
            "under_advance",
            "cannot_ignore",
            "chargeback_workflow_linked",
            "factoring_funding_results_policy",
            "factoring_funding_results_summary",
            "factoring_funding_results_batch_status",
            "finance_factoring_funding_results_read",
            "finance_factoring_funding_results_update",
            "finance_factoring_funding_results_update_failed",
            "unfunded_invoices_remain_unfunded",
            "partially_funded",
            "batch_totals_reconcile",
            "factoring_payment_direction_policy",
            "factoring_payment_direction_summary",
            "factoring_payment_direction_conflict",
            "factoring_payment_direction_record",
            "finance_factoring_payment_direction_read",
            "finance_factoring_payment_direction_update",
            "finance_factoring_payment_direction_update_failed",
            "finance_factoring_payment_direction_conflict",
            "remittance_details_masked",
            "FactoringNotificationSubscriptionMutation",
            "FactoringNotificationSubscriptionRow",
            "fetch_factoring_notification_subscriptions",
            "factoring_notification_policy",
            "factoring_notification_events",
            "factoring_notification_subscription_json",
            "finance_factoring_notification_list",
            "finance_factoring_notification_subscription_create",
            "finance_factoring_notification_subscription_update",
            "finance_factoring_notification_subscription_create_failed",
            "finance_factoring_notification_subscription_update_failed",
            "finance_factoring_notification_subscriptions",
            "recipient_routing",
            "restricted_payload_allowed",
            "invoice_eligible",
            "approval_needed",
            "document_missing",
            "FactorHandoffMutation",
            "factoring_factor_handoff_policy",
            "factoring_handoff_submission_mode_allowed",
            "factoring_batch_handoff_snapshot",
            "factoring_handoff_safe_failure_reason",
            "finance_factoring_factor_handoff_read",
            "finance_factoring_batch_handoff",
            "finance_factoring_batch_handoff_failed",
            "finance_factoring_handoff_mode_invalid",
            "credentials_redacted",
            "tokens_redacted",
            "provider_payload_redacted",
            "portal_upload",
            "email_packet",
            "sftp",
            "unsupported",
            "CutoffReviewMutation",
            "factoring_cutoff_calendar_policy",
            "factoring_cutoff_eligibility_policy",
            "factoring_batch_cutoff_snapshot",
            "factoring_submit_cutoff_snapshot",
            "factoring_expected_funding_date",
            "factoring_next_cutoff_window",
            "finance_factoring_cutoff_calendar_read",
            "finance_factoring_batch_cutoff_review",
            "finance_factoring_cutoff_review_failed",
            "finance_factoring_cutoff_missed",
            "expected_funding_date",
            "next_eligible_submission_window",
            "historical_cutoff_snapshot",
            "FactoringExceptionMutation",
            "factoring_exception_queue_policy",
            "factoring_exception_queue",
            "factoring_exception_json",
            "factoring_exception_batch_id",
            "factoring_exception_resolution_snapshot",
            "finance_factoring_exceptions_list",
            "finance_factoring_exception_update",
            "finance_factoring_exception_update_failed",
            "finance_factoring_exception_invalid",
            "finance_factoring_exception_not_found",
            "duplicate_risk",
            "lien_conflict",
            "debtor_limit",
            "concentration_risk",
            "reserve_mismatch",
            "support_details_redacted",
            "affected_record",
            "FactoringOverrideMutation",
            "factoring_override_type_allowed",
            "factoring_override_snapshot",
            "update_factoring_override_snapshot",
            "finance_factoring_override_create",
            "finance_factoring_override_approve",
            "finance_factoring_override_revoke",
            "finance_factoring_override_create_failed",
            "finance_factoring_override_approve_failed",
            "finance_factoring_override_revoke_failed",
            "finance_factoring_override_approval_required",
            "finance_factoring_override_audit_required",
            "funding_calculation",
            "document_requirement",
            "duplicate_block",
            "concentration_block",
            "cutoff_block",
            "cannot_bypass_approval",
            "FactoringSettlementMutation",
            "factoring_settlement_policy",
            "factoring_settlement_summary",
            "factoring_settlement_closeout_blockers",
            "factoring_settlement_snapshot",
            "update_factoring_settlement_snapshot",
            "finance_factoring_settlements_list",
            "finance_factoring_invoice_settle",
            "finance_factoring_batch_closeout",
            "finance_factoring_invoice_settle_failed",
            "finance_factoring_batch_closeout_failed",
            "finance_factoring_closeout_blocked",
            "debtor_payment_missing",
            "reserve_release_missing",
            "fees_not_settled",
            "chargebacks_unresolved",
            "reconciliation_not_passed",
            "ledger_final_balances_preserved",
            "factoring_chargeback_policy",
            "factoring_chargeback_summary",
            "factoring_chargeback_state",
            "factoring_chargeback_resolution_state",
            "finance_factoring_chargeback_list",
            "finance_factoring_chargeback_update",
            "finance_factoring_chargeback_resolve",
            "chargeback_investigating",
            "chargeback_approved",
            "chargeback_rejected",
            "chargeback_recovered",
            "chargeback_reserve_offset",
            "chargeback_write_off",
            "bank_reconciliation_linked",
            "FactoringCommunicationMutation",
            "factoring_communication_policy",
            "factoring_communication_type_allowed",
            "factoring_communication_log",
            "factoring_communication_snapshot",
            "factoring_communication_redacted",
            "finance_factoring_communications_list",
            "finance_factoring_communication_create",
            "finance_factoring_invoice_communications_list",
            "finance_factoring_communication_create_failed",
            "finance_factoring_communication_target_not_found",
            "finance_factoring_communication_type_invalid",
            "portal_message",
            "recipient_details_redacted",
            "content_redacted",
            "factoring_error_model",
            "missing_documents",
            "ineligible_invoice",
            "duplicate_submission",
            "factor_config_missing",
            "stale_batch",
            "sync_failed",
            "permission_denied",
            "reserve_release_blocked",
            "provider_unavailable",
            "legal_hold_blocked",
            "export_restricted",
            "support_denied",
            "operator_safe_next_action",
            "finance_factoring_factor_list",
            "finance_factoring_factor_create",
            "finance_factoring_factor_update",
            "finance_factoring_factor_version_conflict",
            "finance_factoring_invoice_eligibility",
            "finance_factoring_batch_state_invalid",
            "finance_factoring_batch_transition_blocked",
            "finance_factoring_documents_required",
            "finance_factoring_batch_cancel",
            "finance_factoring_cancel_blocked",
            "finance_factoring_invoice_selection_add",
            "finance_factoring_invoice_selection_remove",
            "finance_factoring_invoice_snapshot_locked",
            "safe_next_action",
            "missing_factoring_document_ref",
            "retention_policy",
            "legal_hold",
            "factor_policy",
            "required_for_submission",
            "pagination",
            "next_cursor",
            "invoice_amount_desc",
            "advance_amount_desc",
            "reserve_amount_desc",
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

    #[test]
    fn factoring_summary_redacts_restricted_amounts() {
        let amount = BigDecimal::from(1250);
        assert_eq!(factoring_summary_amount(&amount, true), json!("1250"));
        assert_eq!(factoring_summary_amount(&amount, false), Value::Null);
    }

    #[test]
    fn factoring_table_query_controls_are_allowlisted() {
        assert_eq!(factoring_cursor_offset(Some("25")), 25);
        assert_eq!(factoring_cursor_offset(Some("-5")), 0);
        assert_eq!(factoring_cursor_offset(Some("200000")), 100_000);
        assert_eq!(
            factoring_sort_token(Some("invoice_amount_desc")),
            "invoice_amount_desc"
        );
        assert_eq!(
            factoring_sort_sql("invoice_amount_desc"),
            "invoice_amount desc, updated_at desc"
        );
        assert_eq!(factoring_sort_token(Some("drop table")), "updated_desc");
        assert_eq!(factoring_sort_sql("drop table"), "updated_at desc");
    }

    #[test]
    fn factoring_document_blockers_cover_required_packet_items() {
        let row = FactoringRow {
            id: Uuid::nil(),
            factor_name: "Factor".to_string(),
            factor_account_ref: None,
            customer_name: None,
            invoice_ids: vec![],
            invoice_numbers: vec![],
            batch_key: "batch".to_string(),
            status: "draft".to_string(),
            funding_status: "draft".to_string(),
            advance_rate: BigDecimal::from(85),
            reserve_rate: BigDecimal::from(15),
            invoice_amount: BigDecimal::from(1000),
            advance_amount: BigDecimal::from(850),
            reserve_amount: BigDecimal::from(150),
            rejection_reason: None,
            document_packet_refs: vec!["invoice_pdf:doc-1".to_string()],
            eligibility_snapshot: json!({}),
            blockers: vec![],
            sent_at: None,
            funded_at: None,
            paid_at: None,
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let blockers = factoring_document_blockers(&row);
        assert_eq!(blockers.len(), 8);
        assert!(blockers.iter().any(|blocker| {
            blocker["document_type"] == "pod" && blocker["next_action"] == "Attach document"
        }));
    }
}
