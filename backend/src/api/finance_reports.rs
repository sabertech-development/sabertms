use std::time::Instant;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use bigdecimal::BigDecimal;
use chrono::{Datelike, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use tokio::time::{timeout, Duration as TokioDuration};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, api_error_with_correlation, require_user, AuthUser},
        permissions::{
            has_permission, FINANCE_REPORTING_EXPORT, FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RESTRICTED, FINANCE_REPORTING_RUN,
        },
    },
    domain::reporting::{
        finance_report_run_is_expired_for_export, finance_report_run_purge_blockers,
        report_requires_restricted_permission, validate_report_date_range,
        FINANCE_REPORT_RETENTION_CLASS, FINANCE_REPORT_RETENTION_DAYS,
    },
    middleware::rate_limit::RateLimitTier,
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";
const MAX_REPORT_DAYS: i64 = 366;
const DEFAULT_RUN_HISTORY_LIMIT: i64 = 25;
const MAX_RUN_HISTORY_LIMIT: i64 = 100;
const REPORTING_OUTPUT_ROW_LIMIT: usize = 5000;
const REPORTING_SOURCE_ROW_LIMIT: i64 = 250_000;
const REPORTING_RUN_TIMEOUT_MS: u64 = 15_000;
const REPORTING_SLOW_ROUTE_ALERT_MS: u128 = 2_000;
const REPORTING_RUN_SLOW_ALERT_MS: u128 = 10_000;
const REPORTING_TIMEZONE: &str = "UTC";
const REPORTING_CURRENCY: &str = "USD";
const REPORTING_DEFAULT_EXPORT_FORMAT: &str = "csv";
const REPORT_EXPORT_FORMATS: &[&str] = &["csv", "xlsx", "pdf"];
const REPORT_REDACTED_FIELDS: &[&str] = &[
    "revenue_amount",
    "cost_amount",
    "margin_amount",
    "margin_percent",
    "fuel_amount",
    "ifta_tax_due",
    "filters",
];

pub fn finance_report_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_finance_reports))
        .route("/presets", get(list_finance_report_presets).post(create_finance_report_preset))
        .route(
            "/presets/:preset_id",
            patch(update_finance_report_preset).delete(delete_finance_report_preset),
        )
        .route("/schedules", get(list_finance_report_schedules).post(create_finance_report_schedule))
        .route(
            "/schedules/:schedule_id",
            patch(update_finance_report_schedule).delete(delete_finance_report_schedule),
        )
        .route("/subscriptions", get(list_finance_report_subscriptions).post(create_finance_report_subscription))
        .route(
            "/subscriptions/:subscription_id",
            patch(update_finance_report_subscription).delete(delete_finance_report_subscription),
        )
        .route("/shares", get(list_finance_report_shares).post(create_finance_report_share))
        .route(
            "/shares/:share_id",
            patch(update_finance_report_share).delete(delete_finance_report_share),
        )
        .route("/reconciliation", get(get_finance_report_reconciliation))
        .route(
            "/:report_key",
            get(get_finance_report).post(run_finance_report),
        )
        .route("/:report_key/run", post(run_finance_report))
        .route("/runs/:run_id/retry", post(retry_finance_report_run))
        .route("/runs/:run_id/rerun", post(rerun_finance_report_run))
        .route("/runs/:run_id/cancel", post(cancel_finance_report_run))
        .route("/runs/:run_id/export-review", post(create_finance_report_export_review))
        .route("/runs/:run_id/export-review/:review_id/approve", post(approve_finance_report_export_review))
        .route("/runs/:run_id/export-review/:review_id/reject", post(reject_finance_report_export_review))
        .route("/runs/:run_id/audit", get(get_finance_report_run_audit))
        .route("/runs/:run_id/error-summary", get(get_finance_report_run_error_summary))
        .route("/runs/:run_id", get(get_finance_report_run))
        .route("/runs/:run_id/export", get(export_finance_report_run))
        .route("/exports", get(list_finance_report_exports))
        .route("/exports/:export_id/download", get(download_finance_report_export))
        .route("/exports/:export_id/revoke", post(revoke_finance_report_export))
        .route("/exports/:export_id/regenerate", post(regenerate_finance_report_export))
        .route("/:report_key/versions", get(get_finance_report_versions))
        .route("/:report_key/metrics", get(get_finance_report_metrics))
}

#[derive(Clone, Copy, Debug)]
struct ReportDefinition {
    key: &'static str,
    title: &'static str,
    description: &'static str,
    source_summary: &'static str,
    restricted: bool,
    formats: &'static [&'static str],
}

const REPORTS: &[ReportDefinition] = &[
    ReportDefinition {
        key: "load_revenue",
        title: "Load Revenue",
        description: "Revenue, cost, margin, and load count by completed local load records.",
        source_summary: "loads and accounting-ready fields",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "carrier_cost",
        title: "Carrier Cost",
        description: "Carrier payment exposure from local load and payables records.",
        source_summary: "loads and carrier payments",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "margin_summary",
        title: "Margin Summary",
        description: "Margin snapshot across rates, loads, accounting, and carrier cost evidence.",
        source_summary: "loads, finance rates, accounting, and carrier payments",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "fuel_ifta",
        title: "Fuel and IFTA",
        description: "Fuel, jurisdiction, and IFTA handoff summary.",
        source_summary: "fuel, IFTA periods, loads, and audit evidence",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "document_billing",
        title: "Document Billing Readiness",
        description: "Documents, invoice packet readiness, holds, and billing blockers.",
        source_summary: "documents, accounting, loads, and audit snapshots",
        restricted: false,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "credit_memo_workflow",
        title: "Credit Memo Workflow",
        description: "Credit memo create, approval, application, void, audit, AR aging, dispute, payment, and statement coverage.",
        source_summary: "finance accounting credit memo routes, invoices, customers, disputes, payments, AR aging, statements, and closed-period policy",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "customer_statement_workflow",
        title: "Customer Statement Workflow",
        description: "Customer statement generation by customer and date range with invoices, payments, credits, aging, disputes, balance, actor, PDF, export, and retention coverage.",
        source_summary: "finance accounting statement routes, AR aging, invoices, payments, credits, disputes, customers, PDFs, exports, and retention policy",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "collections_cadence_workflow",
        title: "Collections Cadence Workflow",
        description: "Dunning and collections cadence visibility for reminders, templates, promised-pay, escalation, pause rules, and customer contact history.",
        source_summary: "finance accounting collections routes, AR aging, overdue reports, customers, communication history, and permissioned notes",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "tax_fee_governance_workflow",
        title: "Tax And Fee Governance",
        description: "Tax and fee governance visibility for unsupported, exempt, taxable, fee-included, fee-excluded, jurisdiction, and fail-closed states.",
        source_summary: "finance accounting tax-fee policy route, invoice line items, AR, revenue, statements, exports, PDFs, and sync policy",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "currency_policy_workflow",
        title: "Multi-Currency Accounting Policy",
        description: "Currency policy visibility for USD-only, supported multi-currency, unsupported-currency, FX source, FX timestamp, conversion, rounding, and historical rate snapshots.",
        source_summary: "finance accounting currency policy route, invoices, payments, statements, exports, PDFs, accounting sync reports, and FX evidence",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "revenue_recognition_workflow",
        title: "Revenue Recognition And Accrual Boundary",
        description: "Revenue recognition policy visibility for invoice, service, ship, delivery, closeout, accounting period, accrual boundary, and historical rerun context.",
        source_summary: "finance accounting revenue recognition policy route, AR, revenue, invoices, closeout, accounting periods, exports, and historical rerun snapshots",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "gl_mapping_workflow",
        title: "GL Coding And Account Mapping",
        description: "Permissioned GL account, department, cost center, entity, location, product/service code, and external accounting code mapping visibility.",
        source_summary: "finance accounting GL mapping route, invoice line items, adjustments, credits, payments, write-offs, exports, and sync reconciliation",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "invoice_numbering_workflow",
        title: "Invoice Numbering Policy",
        description: "Company-scoped invoice numbering visibility for prefixes, gaps, manual overrides, collisions, voided invoice behavior, external numbering, and audit state.",
        source_summary: "finance accounting invoice numbering policy route, invoices, duplicate checks, data quality, audit evidence, exports, and external numbering state",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "customer_billing_profile_workflow",
        title: "Customer Billing Profile",
        description: "Customer billing profile visibility for terms, billing contact, delivery method, invoice format, PO requirements, documents, dispute contact, credit hold, and portal visibility.",
        source_summary: "finance accounting customer billing profile route, billing readiness, data quality, invoices, customers, documents, exports, and permissioned contacts",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "remittance_policy_workflow",
        title: "Remittance And Payment Instructions",
        description: "Remittance visibility policy for ACH, wire, check, lockbox, remittance email, masked bank detail, PDFs, statements, exports, and portal reports.",
        source_summary: "finance accounting remittance policy route, invoice PDFs, statements, exports, portal reports, payment instructions, and redaction evidence",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "adjustment_approval_workflow",
        title: "Adjustment Approval Workflow",
        description: "Adjustment approval visibility for write-offs, discounts, rebills, corrections, tax changes, closed-period changes, and manual line item edits.",
        source_summary: "finance accounting adjustments route, invoice line items, credit memos, closed-period policy, audit evidence, queues, history, and exports",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "invoice_revision_workflow",
        title: "Rebill And Revised Invoice Flow",
        description: "Rebill and revised invoice visibility for void-and-reissue, corrected invoice, revision history, customer communication, sync reversal, and lineage.",
        source_summary: "finance accounting invoice revisions route, invoices, AR, customers, disputes, audit evidence, sync reversal, and deduplicated revision lineage",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "refund_workflow",
        title: "Refund Workflow",
        description: "Refund visibility for customer overpayment, unapplied cash, approval, method, status, GL impact, audit, AR, payment, statement, and reconciliation state.",
        source_summary: "finance accounting refunds routes, payments, customers, AR, statements, GL mapping, reconciliation reports, and audit evidence",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "customer_portal_exposure_workflow",
        title: "Customer Portal Exposure",
        description: "Customer portal exposure visibility for invoice list, PDF download, payment status, disputes, statement download, restricted fields, and access audit.",
        source_summary: "finance accounting customer portal exposure route, invoices, PDFs, payments, disputes, statements, restricted field rules, and portal access audit",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "accounting_dashboard_workflow",
        title: "Accounting Dashboard",
        description: "Accounting dashboard reporting for AR summary, aging totals, overdue trend, dispute exposure, cash applied today, billing blockers, sync failures, collections queue, and high-risk exports.",
        source_summary: "finance accounting dashboard route, AR, aging, payments, disputes, billing readiness, sync reconciliation, collections, exports, and source report reconciliation",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "accounting_data_quality_workflow",
        title: "Accounting Data Quality Queue",
        description: "Accounting data quality reporting for missing customer terms, contacts, invalid addresses, missing documents, mismatched totals, duplicates, failed sync, stale invoices, and closed-period conflicts.",
        source_summary: "finance accounting data-quality route, invoices, documents, duplicate checks, sync, periods, readiness, safe next actions, and redacted diagnostics",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "load_closeout_dependency_workflow",
        title: "Load Closeout Dependency",
        description: "Load closeout dependency visibility for invoice readiness, closeout state, blockers, required documents, rating snapshot, accounting period, and safe next action.",
        source_summary: "finance accounting load billing-readiness route, loads, documents, rating snapshots, accounting periods, blockers, and invoice readiness policy",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "accounting_reconciliation_workflow",
        title: "Reconciliation Workspace",
        description: "Reconciliation visibility for TMS invoice/payment data compared to external accounting records, mismatches, sync state, variances, and retry/reconcile links.",
        source_summary: "finance accounting sync reconciliation route, invoices, payments, external accounting IDs, sync state, variance detection, retry links, and audit evidence",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "accounting_notification_workflow",
        title: "Accounting Notification Center",
        description: "Accounting notification reporting for billing ready, invoice sent, payment applied, dispute opened, sync failed, overdue, promised-pay missed, approval needed, and export-ready events.",
        source_summary: "finance accounting notifications route, notification owner, route, state, delivery channel, audit state, tenant scope, recipient redaction, and preferences policy",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "role_based_accounting_views_workflow",
        title: "Role-Based Accounting Views",
        description: "Role-based accounting reporting for AR clerk, billing specialist, accounting manager, collections, controller, support, and read-only executive views.",
        source_summary: "finance accounting role-views route, backend permissions, role metrics, actions, restricted fields, exports, diagnostics, dashboards, and redaction policy",
        restricted: true,
        formats: REPORT_EXPORT_FORMATS,
    },
    ReportDefinition {
        key: "audit_activity",
        title: "Audit Activity",
        description: "Route-owned audit activity by module and result state.",
        source_summary: "search_audit_log",
        restricted: false,
        formats: REPORT_EXPORT_FORMATS,
    },
];

#[derive(Debug, Deserialize, Serialize)]
struct ReportRunRequest {
    date_from: String,
    date_to: String,
    filters: Option<Value>,
    format: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportCatalogQuery {
    include_runs: Option<bool>,
    limit: Option<i64>,
    cursor: Option<String>,
    status: Option<String>,
    report_key: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportRunHistoryQuery {
    limit: Option<i64>,
    cursor: Option<String>,
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportExportQuery {
    format: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportPresetRequest {
    name: Option<String>,
    report_key: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    filters: Option<Value>,
    format: Option<String>,
    shared: Option<bool>,
}

#[derive(Debug, Serialize, FromRow)]
struct ReportPresetRow {
    id: Uuid,
    owner_user_id: Uuid,
    name: String,
    report_key: String,
    filters: Value,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
    format: String,
    shared: bool,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
    last_used_at: Option<chrono::DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct ReportScheduleRequest {
    name: Option<String>,
    report_key: Option<String>,
    filters: Option<Value>,
    recurrence: Option<String>,
    timezone: Option<String>,
    recipients: Option<Value>,
    format: Option<String>,
    paused: Option<bool>,
}

#[derive(Debug, Serialize, FromRow)]
struct ReportScheduleRow {
    id: Uuid,
    owner_user_id: Uuid,
    name: String,
    report_key: String,
    filters: Value,
    recurrence: String,
    timezone: String,
    recipients: Value,
    format: String,
    paused: bool,
    next_run_at: Option<chrono::DateTime<Utc>>,
    last_run_at: Option<chrono::DateTime<Utc>>,
    last_failure_code: Option<String>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct ReportSubscriptionRequest {
    name: Option<String>,
    report_key: Option<String>,
    event_type: Option<String>,
    threshold: Option<Value>,
    target_scope: Option<String>,
    enabled: Option<bool>,
}

#[derive(Debug, Serialize, FromRow)]
struct ReportSubscriptionRow {
    id: Uuid,
    owner_user_id: Uuid,
    name: String,
    report_key: Option<String>,
    event_type: String,
    threshold: Value,
    target_scope: String,
    enabled: bool,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug)]
struct ValidatedReportPreset {
    name: Option<String>,
    report_key: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
    filters: Option<Value>,
    format: Option<String>,
    shared: Option<bool>,
}

#[derive(Debug)]
struct ValidatedReportSchedule {
    name: Option<String>,
    report_key: Option<String>,
    filters: Option<Value>,
    recurrence: Option<String>,
    timezone: Option<String>,
    recipients: Option<Value>,
    format: Option<String>,
    paused: Option<bool>,
}

#[derive(Debug)]
struct ValidatedReportSubscription {
    name: Option<String>,
    report_key: Option<String>,
    event_type: Option<String>,
    threshold: Option<Value>,
    target_scope: Option<String>,
    enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct ReportExportReviewRequest {
    reason: Option<String>,
    external_recipients: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct ReportExportReviewDecisionRequest {
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportShareRequest {
    resource_kind: Option<String>,
    resource_id: Option<Uuid>,
    target_scope: Option<String>,
    target_ref: Option<String>,
    permission_level: Option<String>,
    expires_at: Option<chrono::DateTime<Utc>>,
    access_review_state: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct ReportShareRow {
    id: Uuid,
    owner_user_id: Uuid,
    resource_kind: String,
    resource_id: Uuid,
    target_scope: String,
    target_ref: String,
    permission_level: String,
    expires_at: Option<chrono::DateTime<Utc>>,
    access_review_state: String,
    revoked_at: Option<chrono::DateTime<Utc>>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug)]
struct ValidatedReportShare {
    resource_kind: Option<String>,
    resource_id: Option<Uuid>,
    target_scope: Option<String>,
    target_ref: Option<String>,
    permission_level: Option<String>,
    expires_at: Option<chrono::DateTime<Utc>>,
    access_review_state: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct ReportRunRow {
    id: Uuid,
    report_key: String,
    report_title: String,
    status: String,
    date_from: NaiveDate,
    date_to: NaiveDate,
    filters: Value,
    result_snapshot: Value,
    row_count: i32,
    redaction_state: String,
    export_formats: Vec<String>,
    export_ready: bool,
    error_code: Option<String>,
    request_hash: Option<String>,
    correlation_id: Option<String>,
    queued_at: Option<chrono::DateTime<Utc>>,
    started_at: Option<chrono::DateTime<Utc>>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
    completed_at: Option<chrono::DateTime<Utc>>,
    failed_at: Option<chrono::DateTime<Utc>>,
    expires_at: Option<chrono::DateTime<Utc>>,
    failure_code: Option<String>,
    failure_message_redacted: Option<String>,
    created_by_user_id: Option<Uuid>,
    cancelled_by_user_id: Option<Uuid>,
    retention_class: String,
    purge_eligible_after: Option<chrono::DateTime<Utc>>,
    legal_hold_active: bool,
    legal_hold_reason: Option<String>,
    legal_hold_placed_at: Option<chrono::DateTime<Utc>>,
    legal_hold_placed_by_user_id: Option<Uuid>,
    legal_hold_released_at: Option<chrono::DateTime<Utc>>,
    legal_hold_released_by_user_id: Option<Uuid>,
    expired_by_policy: bool,
}

#[derive(Debug)]
struct RunHistoryParams {
    limit: i64,
    offset: i64,
    status: Option<String>,
}

#[derive(Debug)]
struct ReportRunPage {
    runs: Vec<ReportRunRow>,
    next_cursor: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct ReportSourceMetrics {
    load_count: i64,
    document_count: i64,
    audit_event_count: i64,
    invoice_count: i64,
    billing_ready_invoice_count: i64,
    billing_hold_invoice_count: i64,
    carrier_payment_count: i64,
    fuel_transaction_count: i64,
    ifta_period_count: i64,
    revenue_amount: BigDecimal,
    accessorial_amount: BigDecimal,
    carrier_cost_amount: BigDecimal,
    carrier_deduction_amount: BigDecimal,
    fuel_amount: BigDecimal,
    fuel_gallons: BigDecimal,
    ifta_tax_due: BigDecimal,
    ifta_miles: BigDecimal,
    ifta_gallons: BigDecimal,
}

async fn list_finance_reports(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ReportCatalogQuery>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
    let catalog: Vec<Value> = REPORTS
        .iter()
        .map(|definition| report_definition_json(*definition, can_view_restricted))
        .collect();

    let history_params =
        match parse_run_history_query(query.limit, query.cursor.as_deref(), query.status.as_deref())
        {
            Ok(params) => params,
            Err(code) => return finance_report_error(&headers, StatusCode::BAD_REQUEST, code),
        };
    let recent_page = if query.include_runs.unwrap_or(true) {
        fetch_report_runs_page(
            db,
            &company,
            query.report_key.as_deref(),
            history_params.status.as_deref(),
            history_params.limit,
            history_params.offset,
        )
        .await
        .unwrap_or_else(|_| ReportRunPage {
            runs: Vec::new(),
            next_cursor: None,
        })
    } else {
        ReportRunPage {
            runs: Vec::new(),
            next_cursor: None,
        }
    };
    let recent_runs = recent_page
        .runs
        .iter()
        .map(|run| report_run_json(run, can_view_restricted))
        .collect::<Vec<_>>();

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports",
        "finance_report_catalog_read",
        None,
        json!({
            "include_runs": query.include_runs,
            "limit": history_params.limit,
            "cursor": query.cursor,
            "status": history_params.status,
            "report_key": query.report_key,
            "observability": reporting_route_observability(
                "GET /api/finance/reports",
                started,
                catalog.len(),
                "ok"
            )
        }),
        catalog.len(),
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "reports": catalog,
        "recent_runs": recent_runs.clone(),
        "run_history": {
            "runs": recent_runs,
            "next_cursor": recent_page.next_cursor,
            "limit": history_params.limit,
            "status": history_params.status,
            "report_key": query.report_key
        },
        "permissions": {
            "can_run": has_permission(&user, FINANCE_REPORTING_RUN),
            "can_export": has_permission(&user, FINANCE_REPORTING_EXPORT),
            "can_view_restricted": can_view_restricted
        },
        "observability": reporting_route_observability(
            "GET /api/finance/reports",
            started,
            catalog.len(),
            "ok"
        )
    }))
    .into_response()
}

async fn list_finance_report_presets(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let presets = match sqlx::query_as::<_, ReportPresetRow>(
        r#"
        select id, owner_user_id, name, report_key, filters, date_from, date_to,
               format, shared, created_at, updated_at, last_used_at
        from finance_report_presets
        where company_name = $1 and (owner_user_id = $2 or shared = true)
        order by updated_at desc, name asc
        limit 100
        "#,
    )
    .bind(&company)
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(presets) => presets,
        Err(_) => {
            return finance_report_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_report_preset_unavailable",
            )
        }
    };

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/presets",
        "finance_report_presets_read",
        None,
        json!({ "preset_count": presets.len() }),
        presets.len(),
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "presets": presets.iter().map(|preset| report_preset_json(preset, user.id)).collect::<Vec<_>>(),
        "observability": reporting_route_observability(
            "GET /api/finance/reports/presets",
            started,
            presets.len(),
            "ok"
        )
    }))
    .into_response()
}

async fn create_finance_report_preset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReportPresetRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let preset = match validated_preset_request(&request, true) {
        Ok(preset) => preset,
        Err(code) => return finance_report_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let report_key = preset.report_key.clone().unwrap_or_default();
    let Some(definition) = report_definition(&report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }

    let preset_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ReportPresetRow>(
        r#"
        insert into finance_report_presets (
            id, company_name, owner_user_id, name, report_key, filters,
            date_from, date_to, format, shared, created_at, updated_at
        )
        values ($1,$2,$3,$4,$5,$6::jsonb,$7,$8,$9,$10,now(),now())
        returning id, owner_user_id, name, report_key, filters, date_from, date_to,
                  format, shared, created_at, updated_at, last_used_at
        "#,
    )
    .bind(preset_id)
    .bind(&company)
    .bind(user.id)
    .bind(preset.name.as_deref().unwrap_or_default())
    .bind(&report_key)
    .bind(preset.filters.unwrap_or_else(|| json!({})).to_string())
    .bind(preset.date_from)
    .bind(preset.date_to)
    .bind(preset.format.as_deref().unwrap_or(REPORTING_DEFAULT_EXPORT_FORMAT))
    .bind(preset.shared.unwrap_or(false))
    .fetch_one(db)
    .await;

    let preset = match inserted {
        Ok(preset) => preset,
        Err(_) => {
            return finance_report_error(
                &headers,
                StatusCode::CONFLICT,
                "finance_report_preset_conflict",
            )
        }
    };

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/presets",
        "finance_report_preset_created",
        Some(preset.id),
        json!({ "report_key": preset.report_key, "shared": preset.shared }),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({ "preset": report_preset_json(&preset, user.id) })).into_response()
}

async fn update_finance_report_preset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(preset_id): Path<Uuid>,
    Json(request): Json<ReportPresetRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let preset = match validated_preset_request(&request, false) {
        Ok(preset) => preset,
        Err(code) => return finance_report_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if let Some(report_key) = preset.report_key.as_deref() {
        let Some(definition) = report_definition(report_key) else {
            return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
        };
        if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
            return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
        }
    }

    let updated = sqlx::query_as::<_, ReportPresetRow>(
        r#"
        update finance_report_presets
        set name = coalesce($4, name),
            report_key = coalesce($5, report_key),
            filters = coalesce($6::jsonb, filters),
            date_from = coalesce($7, date_from),
            date_to = coalesce($8, date_to),
            format = coalesce($9, format),
            shared = coalesce($10, shared),
            updated_at = now(),
            last_used_at = now()
        where id = $1 and company_name = $2 and owner_user_id = $3
        returning id, owner_user_id, name, report_key, filters, date_from, date_to,
                  format, shared, created_at, updated_at, last_used_at
        "#,
    )
    .bind(preset_id)
    .bind(&company)
    .bind(user.id)
    .bind(preset.name)
    .bind(preset.report_key)
    .bind(preset.filters.map(|filters| filters.to_string()))
    .bind(preset.date_from)
    .bind(preset.date_to)
    .bind(preset.format)
    .bind(preset.shared)
    .fetch_optional(db)
    .await;

    let Some(preset) = (match updated {
        Ok(preset) => preset,
        Err(_) => {
            return finance_report_error(
                &headers,
                StatusCode::CONFLICT,
                "finance_report_preset_conflict",
            )
        }
    }) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_preset_not_found");
    };

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/reports/presets/:preset_id",
        "finance_report_preset_updated",
        Some(preset.id),
        json!({ "report_key": preset.report_key, "shared": preset.shared }),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({ "preset": report_preset_json(&preset, user.id) })).into_response()
}

async fn delete_finance_report_preset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(preset_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let deleted = sqlx::query(
        "delete from finance_report_presets where id = $1 and company_name = $2 and owner_user_id = $3",
    )
    .bind(preset_id)
    .bind(&company)
    .bind(user.id)
    .execute(db)
    .await;

    match deleted {
        Ok(result) if result.rows_affected() == 1 => {
            let _ = audit_report(
                db,
                &headers,
                &user,
                &company,
                "DELETE /api/finance/reports/presets/:preset_id",
                "finance_report_preset_deleted",
                Some(preset_id),
                json!({}),
                1,
                started.elapsed().as_millis(),
            )
            .await;
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(_) => finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_preset_not_found"),
        Err(_) => finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_preset_unavailable"),
    }
}

async fn list_finance_report_schedules(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let schedules = match sqlx::query_as::<_, ReportScheduleRow>(
        r#"
        select id, owner_user_id, name, report_key, filters, recurrence, timezone,
               recipients, format, paused, next_run_at, last_run_at, last_failure_code,
               created_at, updated_at
        from finance_report_schedules
        where company_name = $1 and owner_user_id = $2
        order by updated_at desc, name asc
        limit 100
        "#,
    )
    .bind(&company)
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(schedules) => schedules,
        Err(_) => return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_schedule_unavailable"),
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/schedules",
        "finance_report_schedules_read",
        None,
        json!({ "schedule_count": schedules.len() }),
        schedules.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "schedules": schedules.iter().map(report_schedule_json).collect::<Vec<_>>() })).into_response()
}

async fn create_finance_report_schedule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReportScheduleRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Ok(schedule) = validated_schedule_request(&request, true) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_report_schedule_invalid");
    };
    let report_key = schedule.report_key.clone().unwrap_or_default();
    let Some(definition) = report_definition(&report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    let schedule_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ReportScheduleRow>(
        r#"
        insert into finance_report_schedules (
            id, company_name, owner_user_id, name, report_key, filters, recurrence,
            timezone, recipients, format, paused, created_at, updated_at
        )
        values ($1,$2,$3,$4,$5,$6::jsonb,$7,$8,$9::jsonb,$10,$11,now(),now())
        returning id, owner_user_id, name, report_key, filters, recurrence, timezone,
                  recipients, format, paused, next_run_at, last_run_at, last_failure_code,
                  created_at, updated_at
        "#,
    )
    .bind(schedule_id)
    .bind(&company)
    .bind(user.id)
    .bind(schedule.name.as_deref().unwrap_or_default())
    .bind(&report_key)
    .bind(schedule.filters.unwrap_or_else(|| json!({})).to_string())
    .bind(schedule.recurrence.as_deref().unwrap_or("monthly"))
    .bind(schedule.timezone.as_deref().unwrap_or(REPORTING_TIMEZONE))
    .bind(schedule.recipients.unwrap_or_else(|| json!([])).to_string())
    .bind(schedule.format.as_deref().unwrap_or(REPORTING_DEFAULT_EXPORT_FORMAT))
    .bind(schedule.paused.unwrap_or(false))
    .fetch_one(db)
    .await;
    let schedule = match inserted {
        Ok(schedule) => schedule,
        Err(_) => return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_schedule_conflict"),
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/schedules",
        "finance_report_schedule_created",
        Some(schedule.id),
        json!({ "report_key": schedule.report_key, "recurrence": schedule.recurrence }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "schedule": report_schedule_json(&schedule) })).into_response()
}

async fn update_finance_report_schedule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(schedule_id): Path<Uuid>,
    Json(request): Json<ReportScheduleRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Ok(schedule) = validated_schedule_request(&request, false) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_report_schedule_invalid");
    };
    let updated = sqlx::query_as::<_, ReportScheduleRow>(
        r#"
        update finance_report_schedules
        set name = coalesce($4, name),
            report_key = coalesce($5, report_key),
            filters = coalesce($6::jsonb, filters),
            recurrence = coalesce($7, recurrence),
            timezone = coalesce($8, timezone),
            recipients = coalesce($9::jsonb, recipients),
            format = coalesce($10, format),
            paused = coalesce($11, paused),
            updated_at = now()
        where id = $1 and company_name = $2 and owner_user_id = $3
        returning id, owner_user_id, name, report_key, filters, recurrence, timezone,
                  recipients, format, paused, next_run_at, last_run_at, last_failure_code,
                  created_at, updated_at
        "#,
    )
    .bind(schedule_id)
    .bind(&company)
    .bind(user.id)
    .bind(schedule.name)
    .bind(schedule.report_key)
    .bind(schedule.filters.map(|value| value.to_string()))
    .bind(schedule.recurrence)
    .bind(schedule.timezone)
    .bind(schedule.recipients.map(|value| value.to_string()))
    .bind(schedule.format)
    .bind(schedule.paused)
    .fetch_optional(db)
    .await;
    let Some(schedule) = (match updated {
        Ok(schedule) => schedule,
        Err(_) => return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_schedule_conflict"),
    }) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_schedule_not_found");
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/reports/schedules/:schedule_id",
        "finance_report_schedule_updated",
        Some(schedule.id),
        json!({ "report_key": schedule.report_key, "paused": schedule.paused }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "schedule": report_schedule_json(&schedule) })).into_response()
}

async fn delete_finance_report_schedule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(schedule_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let deleted = sqlx::query(
        "delete from finance_report_schedules where id = $1 and company_name = $2 and owner_user_id = $3",
    )
    .bind(schedule_id)
    .bind(&company)
    .bind(user.id)
    .execute(db)
    .await;
    match deleted {
        Ok(result) if result.rows_affected() == 1 => {
            let _ = audit_report(
                db,
                &headers,
                &user,
                &company,
                "DELETE /api/finance/reports/schedules/:schedule_id",
                "finance_report_schedule_deleted",
                Some(schedule_id),
                json!({}),
                1,
                started.elapsed().as_millis(),
            )
            .await;
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(_) => finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_schedule_not_found"),
        Err(_) => finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_schedule_unavailable"),
    }
}

async fn list_finance_report_subscriptions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let subscriptions = match sqlx::query_as::<_, ReportSubscriptionRow>(
        r#"
        select id, owner_user_id, name, report_key, event_type, threshold,
               target_scope, enabled, created_at, updated_at
        from finance_report_subscriptions
        where company_name = $1 and owner_user_id = $2
        order by updated_at desc, name asc
        limit 100
        "#,
    )
    .bind(&company)
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(subscriptions) => subscriptions,
        Err(_) => return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_subscription_unavailable"),
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/subscriptions",
        "finance_report_subscriptions_read",
        None,
        json!({ "subscription_count": subscriptions.len() }),
        subscriptions.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "subscriptions": subscriptions.iter().map(report_subscription_json).collect::<Vec<_>>() })).into_response()
}

async fn create_finance_report_subscription(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReportSubscriptionRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Ok(subscription) = validated_subscription_request(&request, true) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_report_subscription_invalid");
    };
    if let Some(report_key) = subscription.report_key.as_deref() {
        let Some(definition) = report_definition(report_key) else {
            return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
        };
        if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
            return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
        }
    }
    let subscription_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ReportSubscriptionRow>(
        r#"
        insert into finance_report_subscriptions (
            id, company_name, owner_user_id, name, report_key, event_type,
            threshold, target_scope, enabled, created_at, updated_at
        )
        values ($1,$2,$3,$4,$5,$6,$7::jsonb,$8,$9,now(),now())
        returning id, owner_user_id, name, report_key, event_type, threshold,
                  target_scope, enabled, created_at, updated_at
        "#,
    )
    .bind(subscription_id)
    .bind(&company)
    .bind(user.id)
    .bind(subscription.name.as_deref().unwrap_or_default())
    .bind(subscription.report_key)
    .bind(subscription.event_type.as_deref().unwrap_or("failed"))
    .bind(subscription.threshold.unwrap_or_else(|| json!({})).to_string())
    .bind(subscription.target_scope.as_deref().unwrap_or("user"))
    .bind(subscription.enabled.unwrap_or(true))
    .fetch_one(db)
    .await;
    let subscription = match inserted {
        Ok(subscription) => subscription,
        Err(_) => return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_subscription_conflict"),
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/subscriptions",
        "finance_report_subscription_created",
        Some(subscription.id),
        json!({
            "report_key": subscription.report_key,
            "event_type": subscription.event_type,
            "target_scope": subscription.target_scope,
            "enabled": subscription.enabled
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "subscription": report_subscription_json(&subscription) })).into_response()
}

async fn update_finance_report_subscription(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(subscription_id): Path<Uuid>,
    Json(request): Json<ReportSubscriptionRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Ok(subscription) = validated_subscription_request(&request, false) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_report_subscription_invalid");
    };
    if let Some(report_key) = subscription.report_key.as_deref() {
        let Some(definition) = report_definition(report_key) else {
            return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
        };
        if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
            return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
        }
    }
    let updated = sqlx::query_as::<_, ReportSubscriptionRow>(
        r#"
        update finance_report_subscriptions
        set name = coalesce($4, name),
            report_key = coalesce($5, report_key),
            event_type = coalesce($6, event_type),
            threshold = coalesce($7::jsonb, threshold),
            target_scope = coalesce($8, target_scope),
            enabled = coalesce($9, enabled),
            updated_at = now()
        where id = $1 and company_name = $2 and owner_user_id = $3
        returning id, owner_user_id, name, report_key, event_type, threshold,
                  target_scope, enabled, created_at, updated_at
        "#,
    )
    .bind(subscription_id)
    .bind(&company)
    .bind(user.id)
    .bind(subscription.name)
    .bind(subscription.report_key)
    .bind(subscription.event_type)
    .bind(subscription.threshold.map(|value| value.to_string()))
    .bind(subscription.target_scope)
    .bind(subscription.enabled)
    .fetch_optional(db)
    .await;
    let Some(subscription) = (match updated {
        Ok(subscription) => subscription,
        Err(_) => return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_subscription_conflict"),
    }) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_subscription_not_found");
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/reports/subscriptions/:subscription_id",
        "finance_report_subscription_updated",
        Some(subscription.id),
        json!({
            "report_key": subscription.report_key,
            "event_type": subscription.event_type,
            "target_scope": subscription.target_scope,
            "enabled": subscription.enabled
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "subscription": report_subscription_json(&subscription) })).into_response()
}

async fn delete_finance_report_subscription(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(subscription_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let deleted = sqlx::query(
        "delete from finance_report_subscriptions where id = $1 and company_name = $2 and owner_user_id = $3",
    )
    .bind(subscription_id)
    .bind(&company)
    .bind(user.id)
    .execute(db)
    .await;
    match deleted {
        Ok(result) if result.rows_affected() == 1 => {
            let _ = audit_report(
                db,
                &headers,
                &user,
                &company,
                "DELETE /api/finance/reports/subscriptions/:subscription_id",
                "finance_report_subscription_deleted",
                Some(subscription_id),
                json!({}),
                1,
                started.elapsed().as_millis(),
            )
            .await;
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(_) => finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_subscription_not_found"),
        Err(_) => finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_subscription_unavailable"),
    }
}

async fn list_finance_report_shares(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let shares = match sqlx::query_as::<_, ReportShareRow>(
        r#"
        select id, owner_user_id, resource_kind, resource_id, target_scope, target_ref,
               permission_level, expires_at, access_review_state, revoked_at, created_at, updated_at
        from finance_report_shares
        where company_name = $1 and owner_user_id = $2
        order by updated_at desc
        limit 100
        "#,
    )
    .bind(&company)
    .bind(user.id)
    .fetch_all(db)
    .await
    {
        Ok(shares) => shares,
        Err(_) => return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_share_unavailable"),
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/shares",
        "finance_report_shares_read",
        None,
        json!({ "share_count": shares.len() }),
        shares.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "shares": shares.iter().map(report_share_json).collect::<Vec<_>>() })).into_response()
}

async fn create_finance_report_share(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ReportShareRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Ok(share) = validated_share_request(&request, true) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_report_share_invalid");
    };
    if let Err(response) = authorize_share_resource(db, &headers, &user, &company, share.resource_kind.as_deref().unwrap_or("run"), share.resource_id.unwrap()).await {
        return response;
    }
    let share_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ReportShareRow>(
        r#"
        insert into finance_report_shares (
            id, company_name, owner_user_id, resource_kind, resource_id, target_scope,
            target_ref, permission_level, expires_at, access_review_state, created_at, updated_at
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,now(),now())
        returning id, owner_user_id, resource_kind, resource_id, target_scope, target_ref,
                  permission_level, expires_at, access_review_state, revoked_at, created_at, updated_at
        "#,
    )
    .bind(share_id)
    .bind(&company)
    .bind(user.id)
    .bind(share.resource_kind.as_deref().unwrap_or("run"))
    .bind(share.resource_id.unwrap())
    .bind(share.target_scope.as_deref().unwrap_or("user"))
    .bind(share.target_ref.as_deref().unwrap_or_default())
    .bind(share.permission_level.as_deref().unwrap_or("view"))
    .bind(share.expires_at)
    .bind(share.access_review_state.as_deref().unwrap_or("pending"))
    .fetch_one(db)
    .await;
    let share = match inserted {
        Ok(share) => share,
        Err(_) => return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_share_conflict"),
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/shares",
        "finance_report_share_created",
        Some(share.id),
        json!({ "resource_kind": share.resource_kind, "target_scope": share.target_scope, "permission_level": share.permission_level }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "share": report_share_json(&share) })).into_response()
}

async fn update_finance_report_share(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(share_id): Path<Uuid>,
    Json(request): Json<ReportShareRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Ok(share) = validated_share_request(&request, false) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_report_share_invalid");
    };
    let updated = sqlx::query_as::<_, ReportShareRow>(
        r#"
        update finance_report_shares
        set target_scope = coalesce($4, target_scope),
            target_ref = coalesce($5, target_ref),
            permission_level = coalesce($6, permission_level),
            expires_at = coalesce($7, expires_at),
            access_review_state = coalesce($8, access_review_state),
            updated_at = now()
        where id = $1 and company_name = $2 and owner_user_id = $3 and revoked_at is null
        returning id, owner_user_id, resource_kind, resource_id, target_scope, target_ref,
                  permission_level, expires_at, access_review_state, revoked_at, created_at, updated_at
        "#,
    )
    .bind(share_id)
    .bind(&company)
    .bind(user.id)
    .bind(share.target_scope)
    .bind(share.target_ref)
    .bind(share.permission_level)
    .bind(share.expires_at)
    .bind(share.access_review_state)
    .fetch_optional(db)
    .await;
    let Some(share) = (match updated {
        Ok(share) => share,
        Err(_) => return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_share_conflict"),
    }) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_share_not_found");
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/reports/shares/:share_id",
        "finance_report_share_updated",
        Some(share.id),
        json!({ "access_review_state": share.access_review_state, "permission_level": share.permission_level }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "share": report_share_json(&share) })).into_response()
}

async fn delete_finance_report_share(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(share_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let updated = sqlx::query_as::<_, ReportShareRow>(
        r#"
        update finance_report_shares
        set revoked_at = now(),
            access_review_state = 'revoked',
            updated_at = now()
        where id = $1 and company_name = $2 and owner_user_id = $3 and revoked_at is null
        returning id, owner_user_id, resource_kind, resource_id, target_scope, target_ref,
                  permission_level, expires_at, access_review_state, revoked_at, created_at, updated_at
        "#,
    )
    .bind(share_id)
    .bind(&company)
    .bind(user.id)
    .fetch_optional(db)
    .await;
    match updated {
        Ok(Some(share)) => {
            let _ = audit_report(
                db,
                &headers,
                &user,
                &company,
                "DELETE /api/finance/reports/shares/:share_id",
                "finance_report_share_revoked",
                Some(share.id),
                json!({ "resource_kind": share.resource_kind, "target_scope": share.target_scope }),
                1,
                started.elapsed().as_millis(),
            )
            .await;
            Json(json!({ "share": report_share_json(&share) })).into_response()
        }
        Ok(None) => finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_share_not_found"),
        Err(_) => finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_share_unavailable"),
    }
}

async fn get_finance_report_metrics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(report_key): Path<String>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(definition) = report_definition(&report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    let metrics = report_metric_definitions(definition.key);
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/:report_key/metrics",
        "finance_report_metrics_read",
        None,
        json!({ "report_key": definition.key, "metric_count": metrics.len() }),
        metrics.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "report_key": definition.key,
        "report_title": definition.title,
        "metrics": metrics,
        "source_lineage": {
            "source_summary": definition.source_summary,
            "freshness": "Generated at run time from company-scoped reporting sources",
            "owner": "Finance Reporting",
            "caveats": "Definitions are business-safe and omit raw SQL, query plans, and restricted internals"
        }
    }))
    .into_response()
}

async fn get_finance_report_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(report_key): Path<String>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(definition) = report_definition(&report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    let versions = report_version_history_json(definition);
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/:report_key/versions",
        "finance_report_versions_read",
        None,
        json!({ "report_key": definition.key, "version_count": versions.as_array().map(|items| items.len()).unwrap_or(0) }),
        versions.as_array().map(|items| items.len()).unwrap_or(0),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "report_key": definition.key,
        "report_title": definition.title,
        "current_version": report_current_version(definition),
        "versions": versions,
        "versioning_policy": report_versioning_policy_json(definition)
    }))
    .into_response()
}

async fn get_finance_report_reconciliation(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let page = fetch_report_runs_page(db, &company, None, None, 50, 0)
        .await
        .unwrap_or_else(|_| ReportRunPage {
            runs: Vec::new(),
            next_cursor: None,
        });
    let reconciliation = report_reconciliation_json(&page.runs);
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/reconciliation",
        "finance_report_reconciliation_read",
        None,
        json!({ "run_count": page.runs.len(), "confidence_state": reconciliation.get("confidence_state") }),
        page.runs.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "reconciliation": reconciliation })).into_response()
}

async fn get_finance_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(report_key): Path<String>,
    Query(query): Query<ReportRunHistoryQuery>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(definition) = report_definition(&report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };

    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }

    let history_params =
        match parse_run_history_query(query.limit, query.cursor.as_deref(), query.status.as_deref())
        {
            Ok(params) => params,
            Err(code) => return finance_report_error(&headers, StatusCode::BAD_REQUEST, code),
        };
    let page = fetch_report_runs_page(
        db,
        &company,
        Some(definition.key),
        history_params.status.as_deref(),
        history_params.limit,
        history_params.offset,
    )
    .await
    .unwrap_or_else(|_| ReportRunPage {
        runs: Vec::new(),
        next_cursor: None,
    });
    let runs = page
        .runs
        .iter()
        .map(|run| report_run_json(run, has_permission(&user, FINANCE_REPORTING_RESTRICTED)))
        .collect::<Vec<_>>();

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/:report_key",
        "finance_report_detail_read",
        None,
        json!({
            "report_key": definition.key,
            "limit": history_params.limit,
            "cursor": query.cursor,
            "status": history_params.status,
            "observability": reporting_route_observability(
                "GET /api/finance/reports/:report_key",
                started,
                runs.len(),
                "ok"
            )
        }),
        runs.len(),
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "report": report_definition_json(definition, has_permission(&user, FINANCE_REPORTING_RESTRICTED)),
        "run_history": runs.clone(),
        "run_history_page": {
            "runs": runs,
            "next_cursor": page.next_cursor,
            "limit": history_params.limit,
            "status": history_params.status,
            "report_key": definition.key
        },
        "observability": reporting_route_observability(
            "GET /api/finance/reports/:report_key",
            started,
            page.runs.len(),
            "ok"
        )
    }))
    .into_response()
}

async fn run_finance_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(report_key): Path<String>,
    Json(request): Json<ReportRunRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if !reporting_rate_limit_guard(&state, &user, &company, RateLimitTier::ReportingRun) {
        return finance_report_error(
            &headers,
            StatusCode::TOO_MANY_REQUESTS,
            "finance_report_rate_limited",
        );
    }
    let Some(definition) = report_definition(&report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    if let Err(code) =
        validate_report_date_range(&request.date_from, &request.date_to, MAX_REPORT_DAYS)
    {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, code);
    }
    let date_from = parse_date(&request.date_from).expect("validated date_from");
    let date_to = parse_date(&request.date_to).expect("validated date_to");
    if report_crosses_incomplete_source_boundary(date_to) {
        return finance_report_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_report_incomplete_source_boundary",
        );
    }
    let Some(idempotency_key) = idempotency_key(&headers) else {
        return finance_report_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_idempotency_required",
        );
    };

    let current_request_hash =
        request_hash(&json!({"report_key": definition.key, "request": &request}).to_string());
    if let Ok(Some(existing)) =
        fetch_idempotent_run(db, &company, definition.key, &idempotency_key).await
    {
        if existing
            .request_hash
            .as_deref()
            .is_some_and(|stored_hash| stored_hash != current_request_hash.as_str())
        {
            return finance_report_error(
                &headers,
                StatusCode::CONFLICT,
                "finance_report_idempotency_conflict",
            );
        }
        let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
        return Json(json!({"run": report_run_json(&existing, can_view_restricted), "replayed": true}))
            .into_response();
    }

    let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
    let snapshot = timeout(
        TokioDuration::from_millis(REPORTING_RUN_TIMEOUT_MS),
        build_report_snapshot(
            db,
            &company,
            definition,
            date_from,
            date_to,
            request.filters.clone(),
            can_view_restricted,
        ),
    )
    .await;
    let snapshot = match snapshot {
        Ok(Ok(snapshot)) => snapshot,
        Ok(Err(code)) => {
            return finance_report_error(
                &headers,
                reporting_error_status(code),
                code,
            )
        }
        Err(_) => {
            return finance_report_error(
                &headers,
                StatusCode::REQUEST_TIMEOUT,
                "finance_report_timeout",
            )
        }
    };
    let run_id = Uuid::new_v4();
    let export_formats: Vec<String> = definition
        .formats
        .iter()
        .map(|value| value.to_string())
        .collect();
    let redaction_state = if can_view_restricted {
        "full"
    } else {
        "financial_restricted"
    };

    let inserted = sqlx::query(
        r#"
        insert into finance_report_runs (
            id, company_name, report_key, report_title, status, date_from, date_to,
            filters, result_snapshot, row_count, redaction_state, export_formats,
            export_ready, run_by_user_id, idempotency_key, request_hash, correlation_id,
            queued_at, started_at, completed_at, expires_at, failure_code,
            failure_message_redacted, created_by_user_id, retention_class,
            purge_eligible_after, legal_hold_active, expired_by_policy
        )
        values (
            $1,$2,$3,$4,'completed',$5,$6,$7::jsonb,$8::jsonb,$9,$10,$11,
            true,$12,$13,$14,$15,now(),now(),now(),
            now() + ($16::text || ' days')::interval,null,null,$12,$17,
            now() + ($16::text || ' days')::interval,false,false
        )
        "#,
    )
    .bind(run_id)
    .bind(&company)
    .bind(definition.key)
    .bind(definition.title)
    .bind(date_from)
    .bind(date_to)
    .bind(request.filters.clone().unwrap_or_else(|| json!({})).to_string())
    .bind(snapshot.to_string())
    .bind(snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0) as i32)
    .bind(redaction_state)
    .bind(&export_formats)
    .bind(user.id)
    .bind(&idempotency_key)
    .bind(&current_request_hash)
    .bind(correlation_id_from_headers(&headers))
    .bind(FINANCE_REPORT_RETENTION_DAYS.to_string())
    .bind(FINANCE_REPORT_RETENTION_CLASS)
    .execute(db)
    .await;

    if inserted.is_err() {
        return finance_report_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_report_run_failed",
        );
    }

    if audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/:report_key/run",
        "finance_report_run",
        Some(run_id),
        json!({
            "report_key": definition.key,
            "date_from": request.date_from,
            "date_to": request.date_to,
            "observability": reporting_route_observability(
                "POST /api/finance/reports/:report_key/run",
                started,
                snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0),
                "ok"
            )
        }),
        snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0),
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_audit_failed");
    }

    let run = fetch_run(db, &company, run_id).await.ok().flatten();
    Json(json!({
        "run": run.map(|run| report_run_json(&run, can_view_restricted)),
        "replayed": false,
        "observability": reporting_route_observability(
            "POST /api/finance/reports/:report_key/run",
            started,
            snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0),
            "ok"
        )
    })).into_response()
}

async fn get_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_report_run_not_found",
        );
    };
    if report_requires_restricted_permission(&run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/runs/:run_id",
        "finance_report_detail_read",
        Some(run_id),
        json!({
            "run_id": run_id,
            "report_key": run.report_key.clone(),
            "observability": reporting_route_observability(
                "GET /api/finance/reports/runs/:run_id",
                started,
                1,
                "ok"
            )
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "run": report_run_json(&run, has_permission(&user, FINANCE_REPORTING_RESTRICTED)),
        "observability": reporting_route_observability(
            "GET /api/finance/reports/runs/:run_id",
            started,
            1,
            "ok"
        )
    }))
        .into_response()
}

async fn get_finance_report_run_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_run_not_found");
    };
    if report_requires_restricted_permission(&run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    let events = report_run_audit_timeline_json(&run);
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/runs/:run_id/audit",
        "finance_report_run_audit_read",
        Some(run_id),
        json!({ "event_count": events.len(), "report_key": run.report_key }),
        events.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "run_id": run_id,
        "events": events,
        "redaction_state": if has_permission(&user, FINANCE_REPORTING_RESTRICTED) { run.redaction_state } else { "financial_restricted".to_string() }
    }))
    .into_response()
}

async fn get_finance_report_run_error_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_run_not_found");
    };
    if report_requires_restricted_permission(&run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    if !report_run_has_failure(&run) {
        return finance_report_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_report_error_summary_unavailable",
        );
    }

    let summary = report_run_error_summary_json(&run);
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/runs/:run_id/error-summary",
        "finance_report_error_summary_read",
        Some(run_id),
        json!({
            "report_key": run.report_key.clone(),
            "support_id": report_support_id(&run),
            "safe": true
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "summary": summary,
        "redaction_state": "operator_safe"
    }))
    .into_response()
}

async fn cancel_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(source_run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_report_run_not_found",
        );
    };
    if report_requires_restricted_permission(&source_run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }

    let cancellable = matches!(source_run.status.as_str(), "queued" | "running");
    let previous_status = source_run.status.clone();
    let updated = if cancellable {
        sqlx::query_as::<_, ReportRunRow>(
            r#"
            update finance_report_runs
            set status = 'cancelled',
                export_ready = false,
                completed_at = now(),
                cancelled_by_user_id = $4,
                failure_code = 'cancelled_by_user',
                failure_message_redacted = 'Report run was cancelled before delivery.'
            where id = $1 and company_name = $2 and report_key = $3
            returning id, report_key, report_title, status, date_from, date_to, filters,
                      result_snapshot, row_count, redaction_state, export_formats, export_ready,
                      error_code, queued_at, started_at, completed_at, failed_at, expires_at,
                      failure_code, failure_message_redacted, created_by_user_id, cancelled_by_user_id,
                      created_at, updated_at, run_by_user_id, idempotency_key, request_hash,
                      correlation_id, retention_class, purge_eligible_after, legal_hold_active,
                      legal_hold_reason, legal_hold_placed_at, legal_hold_placed_by_user_id,
                      legal_hold_released_at, legal_hold_released_by_user_id, expired_by_policy
            "#,
        )
        .bind(run_id)
        .bind(&company)
        .bind(&source_run.report_key)
        .bind(user.id)
        .fetch_optional(db)
        .await
    } else {
        Ok(Some(source_run))
    };

    let Some(run) = (match updated {
        Ok(run) => run,
        Err(_) => return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_cancel_failed"),
    }) else {
        return finance_report_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_report_run_not_found",
        );
    };

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/runs/:run_id/cancel",
        "finance_report_cancel",
        Some(run_id),
        json!({
            "report_key": run.report_key,
            "previous_status": previous_status,
            "status": run.status,
            "cancelled": cancellable,
            "observability": reporting_route_observability(
                "POST /api/finance/reports/runs/:run_id/cancel",
                started,
                1,
                "ok"
            )
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "run": report_run_json(&run, has_permission(&user, FINANCE_REPORTING_RESTRICTED)),
        "cancelled": cancellable
    }))
    .into_response()
}

async fn retry_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(idempotency_key) = idempotency_key(&headers) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_idempotency_required");
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(source_run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_report_run_not_found",
        );
    };
    if !report_run_retry_allowed(&source_run) {
        return finance_report_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_report_retry_not_allowed",
        );
    }
    let Some(definition) = report_definition(&source_run.report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }

    let retry_key = format!("retry-{run_id}-{idempotency_key}");
    let current_request_hash = request_hash(
        &json!({
            "recovery_action": "retry",
            "report_key": definition.key,
            "date_from": source_run.date_from,
            "date_to": source_run.date_to,
            "filters": source_run.filters
        })
        .to_string(),
    );
    let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
    if let Ok(Some(existing)) = fetch_idempotent_run(db, &company, definition.key, &retry_key).await {
        if existing.request_hash != Some(current_request_hash) {
            return finance_report_error(
                &headers,
                StatusCode::CONFLICT,
                "finance_report_idempotency_conflict",
            );
        }
        return Json(json!({
            "run": report_run_json(&existing, can_view_restricted),
            "replayed": true,
        }))
        .into_response();
    }

    let snapshot = timeout(
        TokioDuration::from_millis(REPORTING_RUN_TIMEOUT_MS),
        build_report_snapshot(
            db,
            &company,
            definition,
            source_run.date_from,
            source_run.date_to,
            Some(source_run.filters.clone()),
            can_view_restricted,
        ),
    )
    .await;
    let snapshot = match snapshot {
        Ok(Ok(snapshot)) => snapshot,
        Ok(Err(code)) => return finance_report_error(&headers, reporting_error_status(code), code),
        Err(_) => return finance_report_error(&headers, StatusCode::REQUEST_TIMEOUT, "finance_report_timeout"),
    };

    let new_run_id = Uuid::new_v4();
    let export_formats: Vec<String> = definition.formats.iter().map(|value| value.to_string()).collect();
    let redaction_state = if can_view_restricted { "full" } else { "financial_restricted" };
    let row_count = snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0);
    let inserted = sqlx::query(
        r#"
        insert into finance_report_runs (
            id, company_name, report_key, report_title, status, date_from, date_to,
            filters, result_snapshot, row_count, redaction_state, export_formats,
            export_ready, run_by_user_id, idempotency_key, request_hash, correlation_id,
            queued_at, started_at, completed_at, expires_at, failure_code,
            failure_message_redacted, created_by_user_id, retention_class,
            purge_eligible_after, legal_hold_active, expired_by_policy
        )
        values (
            $1,$2,$3,$4,'completed',$5,$6,$7::jsonb,$8::jsonb,$9,$10,$11,
            true,$12,$13,$14,$15,now(),now(),now(),
            now() + ($16::text || ' days')::interval,null,null,$12,$17,
            now() + ($16::text || ' days')::interval,false,false
        )
        "#,
    )
    .bind(new_run_id)
    .bind(&company)
    .bind(definition.key)
    .bind(definition.title)
    .bind(source_run.date_from)
    .bind(source_run.date_to)
    .bind(source_run.filters.to_string())
    .bind(snapshot.to_string())
    .bind(row_count as i32)
    .bind(redaction_state)
    .bind(&export_formats)
    .bind(user.id)
    .bind(&retry_key)
    .bind(&current_request_hash)
    .bind(correlation_id_from_headers(&headers))
    .bind(FINANCE_REPORT_RETENTION_DAYS.to_string())
    .bind(FINANCE_REPORT_RETENTION_CLASS)
    .execute(db)
    .await;

    if inserted.is_err() {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_run_failed");
    }

    if audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/runs/:run_id/retry",
        "finance_report_retry",
        Some(new_run_id),
        json!({ "source_run_id": run_id, "report_key": definition.key, "support_id": report_support_id(&source_run) }),
        row_count,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_audit_failed");
    }

    let run = fetch_run(db, &company, new_run_id).await.ok().flatten();
    Json(json!({
        "run": run.map(|run| report_run_json(&run, can_view_restricted)),
        "replayed": false,
    }))
    .into_response()
}

async fn rerun_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(idempotency_key) = idempotency_key(&headers) else {
        return finance_report_error(&headers, StatusCode::BAD_REQUEST, "finance_idempotency_required");
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(source_run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_report_run_not_found",
        );
    };
    let Some(definition) = report_definition(&source_run.report_key) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_not_found");
    };
    if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED) {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }

    let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
    let rerun_key = format!("rerun-{run_id}-{idempotency_key}");
    let current_request_hash = request_hash(
        &json!({
            "recovery_action": "rerun",
            "report_key": definition.key,
            "date_from": source_run.date_from,
            "date_to": source_run.date_to,
            "filters": source_run.filters
        })
        .to_string(),
    );
    if let Ok(Some(existing)) = fetch_idempotent_run(db, &company, definition.key, &rerun_key).await {
        if existing.request_hash != Some(current_request_hash) {
            return finance_report_error(
                &headers,
                StatusCode::CONFLICT,
                "finance_report_idempotency_conflict",
            );
        }
        return Json(json!({
            "run": report_run_json(&existing, can_view_restricted),
            "replayed": true,
        }))
        .into_response();
    }

    let snapshot = timeout(
        TokioDuration::from_millis(REPORTING_RUN_TIMEOUT_MS),
        build_report_snapshot(
            db,
            &company,
            definition,
            source_run.date_from,
            source_run.date_to,
            Some(source_run.filters.clone()),
            can_view_restricted,
        ),
    )
    .await;
    let snapshot = match snapshot {
        Ok(Ok(snapshot)) => snapshot,
        Ok(Err(code)) => return finance_report_error(&headers, reporting_error_status(code), code),
        Err(_) => return finance_report_error(&headers, StatusCode::REQUEST_TIMEOUT, "finance_report_timeout"),
    };

    let new_run_id = Uuid::new_v4();
    let export_formats: Vec<String> = definition
        .formats
        .iter()
        .map(|value| value.to_string())
        .collect();
    let redaction_state = if can_view_restricted {
        "full"
    } else {
        "financial_restricted"
    };

    let inserted = sqlx::query(
        r#"
        insert into finance_report_runs (
            id, company_name, report_key, report_title, status, date_from, date_to,
            filters, result_snapshot, row_count, redaction_state, export_formats,
            export_ready, run_by_user_id, idempotency_key, request_hash, correlation_id,
            queued_at, started_at, completed_at, expires_at, failure_code,
            failure_message_redacted, created_by_user_id, retention_class,
            purge_eligible_after, legal_hold_active, expired_by_policy
        )
        values (
            $1,$2,$3,$4,'completed',$5,$6,$7::jsonb,$8::jsonb,$9,$10,$11,
            true,$12,$13,$14,$15,now(),now(),now(),
            now() + ($16::text || ' days')::interval,null,null,$12,$17,
            now() + ($16::text || ' days')::interval,false,false
        )
        "#,
    )
    .bind(new_run_id)
    .bind(&company)
    .bind(definition.key)
    .bind(definition.title)
    .bind(source_run.date_from)
    .bind(source_run.date_to)
    .bind(source_run.filters.to_string())
    .bind(snapshot.to_string())
    .bind(snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0) as i32)
    .bind(redaction_state)
    .bind(&export_formats)
    .bind(user.id)
    .bind(&rerun_key)
    .bind(&current_request_hash)
    .bind(correlation_id_from_headers(&headers))
    .bind(FINANCE_REPORT_RETENTION_DAYS.to_string())
    .bind(FINANCE_REPORT_RETENTION_CLASS)
    .execute(db)
    .await;

    if inserted.is_err() {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_run_failed");
    }

    if audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/runs/:run_id/rerun",
        "finance_report_rerun",
        Some(new_run_id),
        json!({ "source_run_id": run_id, "report_key": definition.key }),
        snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0),
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_audit_failed");
    }

    let run = fetch_run(db, &company, new_run_id).await.ok().flatten();
    Json(json!({
        "run": run.map(|run| report_run_json(&run, can_view_restricted)),
        "replayed": false,
    }))
    .into_response()
}

async fn create_finance_report_export_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
    Json(request): Json<ReportExportReviewRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_run_not_found");
    };
    if report_requires_restricted_permission(&run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    if run.status != "completed" || !run.export_ready {
        return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_export_not_ready");
    }
    let review_id = Uuid::new_v4();
    let external_recipients = request.external_recipients.unwrap_or_default();
    let risk_reasons = export_review_risk_reasons(&run, external_recipients.len());
    let review = export_review_json(
        review_id,
        "pending",
        !risk_reasons.is_empty(),
        risk_reasons,
        Some(user.id),
        None,
        request.reason.as_deref(),
        None,
        None,
        external_recipients.len(),
    );
    let Some(updated) = update_run_export_review(db, &company, run_id, &review).await else {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_export_review_failed");
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/reports/runs/:run_id/export-review",
        "finance_report_export_review_requested",
        Some(run_id),
        json!({
            "review_id": review_id,
            "required": review.get("required"),
            "risk_reasons": review.get("risk_reasons"),
            "external_recipients_count": review.get("external_recipients_count")
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "review": review,
        "run": report_run_json(&updated, has_permission(&user, FINANCE_REPORTING_RESTRICTED))
    }))
    .into_response()
}

async fn approve_finance_report_export_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((run_id, review_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ReportExportReviewDecisionRequest>,
) -> Response {
    decide_finance_report_export_review(
        state,
        headers,
        run_id,
        review_id,
        request.reason,
        "approved",
        "finance_report_export_review_approved",
        "POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve",
    )
    .await
}

async fn reject_finance_report_export_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((run_id, review_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ReportExportReviewDecisionRequest>,
) -> Response {
    decide_finance_report_export_review(
        state,
        headers,
        run_id,
        review_id,
        request.reason,
        "rejected",
        "finance_report_export_review_rejected",
        "POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject",
    )
    .await
}

async fn decide_finance_report_export_review(
    state: AppState,
    headers: HeaderMap,
    run_id: Uuid,
    review_id: Uuid,
    reason: Option<String>,
    decision: &'static str,
    audit_operation: &'static str,
    route: &'static str,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_run_not_found");
    };
    if report_requires_restricted_permission(&run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    let Some(existing) = export_review_value(&run) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_export_review_not_found");
    };
    let review_id_matches = existing
        .get("review_id")
        .and_then(Value::as_str)
        .is_some_and(|value| value == review_id.to_string());
    if !review_id_matches {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_export_review_not_found");
    }
    let mut review = existing.clone();
    review["status"] = json!(decision);
    review["reviewer_user_id"] = json!(user.id);
    review["decision"] = json!(decision);
    review["decision_reason"] = json!(reason.unwrap_or_else(|| format!("Export review {decision}")));
    review["decided_at"] = json!(Utc::now());
    let Some(updated) = update_run_export_review(db, &company, run_id, &review).await else {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_export_review_failed");
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(run_id),
        json!({
            "review_id": review_id,
            "decision": decision,
            "risk_reasons": review.get("risk_reasons")
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({
        "review": review,
        "run": report_run_json(&updated, has_permission(&user, FINANCE_REPORTING_RESTRICTED))
    }))
    .into_response()
}

async fn export_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
    Query(query): Query<ReportExportQuery>,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if !reporting_rate_limit_guard(&state, &user, &company, RateLimitTier::ReportingExport) {
        return finance_report_error(
            &headers,
            StatusCode::TOO_MANY_REQUESTS,
            "finance_report_rate_limited",
        );
    }
    let Some(run) = fetch_run(db, &company, run_id).await.unwrap_or(None) else {
        return finance_report_error(
            &headers,
            StatusCode::NOT_FOUND,
            "finance_report_run_not_found",
        );
    };
    if report_requires_restricted_permission(&run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        if audit_report(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/reports/runs/:run_id/export",
            "finance_report_export_denied",
            Some(run_id),
            export_audit_filters(
                &run,
                query.format.as_deref().unwrap_or("csv").trim(),
                "financial_restricted",
                &user,
                &company,
                correlation_id_from_headers(&headers).as_deref(),
                "restricted_permission_required",
            ),
            0,
            started.elapsed().as_millis(),
        )
        .await
        .is_err()
        {
            return finance_report_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_report_audit_failed",
            );
        }
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    if finance_report_run_is_expired_for_export(
        &run.status,
        run.expired_by_policy,
        run.expires_at,
        Utc::now(),
    ) {
        if audit_report(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/reports/runs/:run_id/export",
            "finance_report_export_denied",
            Some(run_id),
            export_audit_filters(
                &run,
                query.format.as_deref().unwrap_or("csv").trim(),
                &export_redaction_state(
                    &run,
                    has_permission(&user, FINANCE_REPORTING_RESTRICTED),
                ),
                &user,
                &company,
                correlation_id_from_headers(&headers).as_deref(),
                "expired_by_policy",
            ),
            0,
            started.elapsed().as_millis(),
        )
        .await
        .is_err()
        {
            return finance_report_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_report_audit_failed",
            );
        }
        return finance_report_error(
            &headers,
            StatusCode::CONFLICT,
            "finance_report_expired_export_blocked",
        );
    }
    let format = query.format.as_deref().unwrap_or("csv").trim();
    if !export_format_supported(&run, format) {
        let redaction_state = export_redaction_state(
            &run,
            has_permission(&user, FINANCE_REPORTING_RESTRICTED),
        );
        if audit_report(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/reports/runs/:run_id/export",
            "finance_report_export_denied",
            Some(run_id),
            export_audit_filters(
                &run,
                format,
                &redaction_state,
                &user,
                &company,
                correlation_id_from_headers(&headers).as_deref(),
                "unsupported_format",
            ),
            0,
            started.elapsed().as_millis(),
        )
        .await
        .is_err()
        {
            return finance_report_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_report_audit_failed",
            );
        }
        return finance_report_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_report_export_format_unsupported",
        );
    }
    if export_review_required(&run) && !export_review_approved(&run) {
        let redaction_state = export_redaction_state(
            &run,
            has_permission(&user, FINANCE_REPORTING_RESTRICTED),
        );
        if audit_report(
            db,
            &headers,
            &user,
            &company,
            "GET /api/finance/reports/runs/:run_id/export",
            "finance_report_export_denied",
            Some(run_id),
            export_audit_filters(
                &run,
                format,
                &redaction_state,
                &user,
                &company,
                correlation_id_from_headers(&headers).as_deref(),
                "export_review_required",
            ),
            0,
            started.elapsed().as_millis(),
        )
        .await
        .is_err()
        {
            return finance_report_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_report_audit_failed",
            );
        }
        return finance_report_error(
            &headers,
            StatusCode::PRECONDITION_REQUIRED,
            if export_review_rejected(&run) {
                "finance_report_export_review_rejected"
            } else {
                "finance_report_export_review_required"
            },
        );
    }
    let body = export_body(
        &run,
        format,
        has_permission(&user, FINANCE_REPORTING_RESTRICTED),
    );
    let content_type = export_content_type(format).unwrap_or("text/csv; charset=utf-8");
    let content_disposition = export_content_disposition(&run, format);
    let redaction_state = export_redaction_state(
        &run,
        has_permission(&user, FINANCE_REPORTING_RESTRICTED),
    );
    if audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/runs/:run_id/export",
        "finance_report_export",
        Some(run_id),
        export_audit_filters(
            &run,
            format,
            &redaction_state,
            &user,
            &company,
            correlation_id_from_headers(&headers).as_deref(),
            "success",
        ),
        run.row_count as usize,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_report_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_report_audit_failed",
        );
    }

    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_str(content_type)
                    .unwrap_or_else(|_| HeaderValue::from_static("text/csv; charset=utf-8")),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_str(&content_disposition)
                    .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"finance-report.csv\"")),
            ),
            (
                HeaderName::from_static("x-sabertms-report-run-id"),
                HeaderValue::from_str(&run.id.to_string())
                    .unwrap_or_else(|_| HeaderValue::from_static("unknown")),
            ),
            (
                HeaderName::from_static("x-sabertms-report-key"),
                HeaderValue::from_str(&run.report_key)
                    .unwrap_or_else(|_| HeaderValue::from_static("unknown")),
            ),
            (
                HeaderName::from_static("x-sabertms-redaction-state"),
                HeaderValue::from_str(&redaction_state)
                    .unwrap_or_else(|_| HeaderValue::from_static("financial_restricted")),
            ),
        ],
        body,
    )
        .into_response()
}

async fn list_finance_report_exports(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_user(&state, &headers, FINANCE_REPORTING_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let page = fetch_report_runs_page(db, &company, None, Some("completed"), 100, 0)
        .await
        .unwrap_or_else(|_| ReportRunPage {
            runs: Vec::new(),
            next_cursor: None,
        });
    let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
    let exports = page
        .runs
        .iter()
        .filter(|run| !report_requires_restricted_permission(&run.report_key) || can_view_restricted)
        .map(|run| report_export_file_json(run, can_view_restricted))
        .collect::<Vec<_>>();
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/exports",
        "finance_report_exports_read",
        None,
        json!({ "export_count": exports.len() }),
        exports.len(),
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "exports": exports })).into_response()
}

async fn download_finance_report_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(export_id): Path<Uuid>,
    Query(query): Query<ReportExportQuery>,
) -> Response {
    export_finance_report_run(State(state), headers, Path(export_id), Query(query)).await
}

async fn revoke_finance_report_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(export_id): Path<Uuid>,
) -> Response {
    update_finance_report_export_state(
        state,
        headers,
        export_id,
        false,
        true,
        "finance_report_export_revoked",
        "POST /api/finance/reports/exports/:export_id/revoke",
    )
    .await
}

async fn regenerate_finance_report_export(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(export_id): Path<Uuid>,
) -> Response {
    update_finance_report_export_state(
        state,
        headers,
        export_id,
        true,
        false,
        "finance_report_export_regenerated",
        "POST /api/finance/reports/exports/:export_id/regenerate",
    )
    .await
}

async fn update_finance_report_export_state(
    state: AppState,
    headers: HeaderMap,
    export_id: Uuid,
    export_ready: bool,
    expired_by_policy: bool,
    audit_operation: &'static str,
    route: &'static str,
) -> Response {
    let started = Instant::now();
    let user = match finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_report_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let Some(source_run) = fetch_run(db, &company, export_id).await.unwrap_or(None) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_export_not_found");
    };
    if report_requires_restricted_permission(&source_run.report_key)
        && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)
    {
        return finance_report_error(&headers, StatusCode::FORBIDDEN, "finance_report_restricted");
    }
    if source_run.status != "completed" {
        return finance_report_error(&headers, StatusCode::CONFLICT, "finance_report_export_not_ready");
    }
    let updated = sqlx::query_as::<_, ReportRunRow>(
        r#"
        update finance_report_runs
        set export_ready = $4,
            expired_by_policy = $5,
            expires_at = case when $4 then now() + ($6::text || ' days')::interval else now() end,
            updated_at = now()
        where id = $1 and company_name = $2 and report_key = $3
        returning id, report_key, report_title, status, date_from, date_to, filters,
                  result_snapshot, row_count, redaction_state, export_formats, export_ready,
                  error_code, queued_at, started_at, completed_at, failed_at, expires_at,
                  failure_code, failure_message_redacted, created_by_user_id, cancelled_by_user_id,
                  created_at, updated_at, run_by_user_id, idempotency_key, request_hash,
                  correlation_id, retention_class, purge_eligible_after, legal_hold_active,
                  legal_hold_reason, legal_hold_placed_at, legal_hold_placed_by_user_id,
                  legal_hold_released_at, legal_hold_released_by_user_id, expired_by_policy
        "#,
    )
    .bind(export_id)
    .bind(&company)
    .bind(&source_run.report_key)
    .bind(export_ready)
    .bind(expired_by_policy)
    .bind(FINANCE_REPORT_RETENTION_DAYS.to_string())
    .fetch_optional(db)
    .await;
    let Some(run) = (match updated {
        Ok(run) => run,
        Err(_) => return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_export_management_failed"),
    }) else {
        return finance_report_error(&headers, StatusCode::NOT_FOUND, "finance_report_export_not_found");
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        route,
        audit_operation,
        Some(export_id),
        json!({
            "report_key": run.report_key,
            "export_ready": run.export_ready,
            "expired_by_policy": run.expired_by_policy
        }),
        1,
        started.elapsed().as_millis(),
    )
    .await;
    Json(json!({ "export": report_export_file_json(&run, has_permission(&user, FINANCE_REPORTING_RESTRICTED)) })).into_response()
}

fn report_definition(report_key: &str) -> Option<ReportDefinition> {
    REPORTS
        .iter()
        .copied()
        .find(|report| report.key == report_key.trim())
}

fn report_definition_json(definition: ReportDefinition, can_view_restricted: bool) -> Value {
    json!({
        "report_key": definition.key,
        "title": definition.title,
        "description": definition.description,
        "source_summary": definition.source_summary,
        "restricted": definition.restricted,
        "available": !definition.restricted || can_view_restricted,
        "required_filters": ["date_from", "date_to"],
        "supported_formats": definition.formats,
        "support_metadata": report_support_metadata_json(definition, can_view_restricted),
        "version_metadata": report_versioning_policy_json(definition),
        "run_route": format!("/api/finance/reports/{}/run", definition.key)
    })
}

fn report_support_metadata_json(definition: ReportDefinition, can_view_restricted: bool) -> Value {
    let (owner, steward, approver, sla, support_contact, escalation_path) = match definition.key {
        "load_revenue" => (
            "Finance Operations",
            "Revenue Accounting",
            "Controller",
            "1 business day",
            "finance-reporting@sabertms.example",
            "Revenue Accounting -> Controller -> VP Finance",
        ),
        "carrier_cost" => (
            "Carrier Finance",
            "Payables Operations",
            "Controller",
            "1 business day",
            "carrier-finance@sabertms.example",
            "Payables Operations -> Controller -> VP Finance",
        ),
        "margin_summary" => (
            "Finance Analytics",
            "FP&A",
            "VP Finance",
            "4 business hours",
            "finance-analytics@sabertms.example",
            "FP&A -> VP Finance -> CFO",
        ),
        "fuel_ifta" => (
            "Fuel Tax",
            "Compliance Operations",
            "Tax Manager",
            "2 business days",
            "fuel-tax@sabertms.example",
            "Compliance Operations -> Tax Manager -> Controller",
        ),
        "document_billing" => (
            "Billing Operations",
            "Document Control",
            "Billing Manager",
            "1 business day",
            "billing-ops@sabertms.example",
            "Document Control -> Billing Manager -> Controller",
        ),
        _ => (
            "Compliance",
            "Audit Operations",
            "Compliance Manager",
            "2 business days",
            "compliance@sabertms.example",
            "Audit Operations -> Compliance Manager -> General Counsel",
        ),
    };
    json!({
        "owner": owner,
        "steward": steward,
        "approver": approver,
        "sla": sla,
        "support_contact": support_contact,
        "escalation_path": escalation_path,
        "deprecation_policy": "Requires owner approval, replacement guidance, compatibility window, and route documentation before retirement.",
        "internal_support_notes": if can_view_restricted {
            Value::String("Restricted diagnostics require support case, audit correlation id, and finance.reporting.restricted approval.".to_string())
        } else {
            Value::String("[restricted]".to_string())
        }
    })
}

fn report_current_version(definition: ReportDefinition) -> &'static str {
    match definition.key {
        "audit_activity" => "2026.06-compliance-v1",
        "document_billing" => "2026.06-billing-v1",
        "fuel_ifta" => "2026.06-fuel-tax-v1",
        "carrier_cost" => "2026.06-payables-v1",
        "margin_summary" => "2026.06-fpa-v1",
        _ => "2026.06-finance-v1",
    }
}

fn report_versioning_policy_json(definition: ReportDefinition) -> Value {
    json!({
        "current_version": report_current_version(definition),
        "replacement_report": Value::Null,
        "migration_notes": "Current production version; historical runs preserve report key, filters, result snapshot, export formats, and generated timestamps from execution time.",
        "compatibility_window": "180 days after owner-approved replacement",
        "deprecation_warning": Value::Null,
        "retirement_state": "active",
        "breaking_change_control": "Owner, steward, approver, route documentation, migration notes, and compatibility window are required before breaking changes."
    })
}

fn report_version_history_json(definition: ReportDefinition) -> Value {
    json!([
        {
            "version": report_current_version(definition),
            "status": "active",
            "effective_from": "2026-06-01",
            "replacement_report": Value::Null,
            "migration_notes": "Initial governed production report version.",
            "compatibility_window": "180 days after owner-approved replacement",
            "owner_approved": true,
            "route_documented": true,
            "historical_run_behavior": "immutable_snapshot"
        }
    ])
}

fn report_metric_definitions(report_key: &str) -> Vec<Value> {
    match report_key {
        "load_revenue" => vec![
            metric_definition_json("load_count", "Load count", "Completed company loads included in the selected date range.", "Count completed loads after company and filter scope.", "loads", "Operations finance", "Revenue depends on completed load financial readiness."),
            metric_definition_json("revenue_amount", "Revenue amount", "Customer revenue represented by included loads.", "Sum customer-facing revenue for included loads.", "loads, finance_accounting_invoices", "Finance", "Restricted financial value."),
            metric_definition_json("margin_percent", "Margin percent", "Revenue less cost as a percentage of revenue.", "Margin amount divided by revenue amount.", "loads, finance_accounting_invoices, finance_carrier_payments", "Finance", "Restricted financial value."),
        ],
        "carrier_cost" => vec![
            metric_definition_json("carrier_payment_count", "Carrier payment count", "Carrier payment records in the selected reporting window.", "Count scoped carrier payment records.", "finance_carrier_payments", "Carrier finance", "Payment timing can differ from load completion."),
            metric_definition_json("cost_amount", "Carrier cost amount", "Carrier cost represented by included records.", "Sum company-scoped carrier costs.", "finance_carrier_payments", "Carrier finance", "Restricted financial value."),
        ],
        "fuel_ifta" => vec![
            metric_definition_json("fuel_amount", "Fuel amount", "Fuel spend for selected reporting period.", "Sum fuel transaction amounts.", "finance_fuel_transactions", "Fuel tax", "Restricted financial value."),
            metric_definition_json("ifta_tax_due", "IFTA tax due", "Estimated IFTA tax due for selected periods.", "Sum tax due from scoped IFTA periods.", "finance_ifta_periods", "Fuel tax", "Subject to reconciliation cutoff."),
        ],
        "document_billing" => vec![
            metric_definition_json("document_count", "Document count", "Billing-related document volume.", "Count scoped documents tied to billing workflows.", "documents", "Billing operations", "Document status depends on workflow readiness."),
            metric_definition_json("billing_ready_invoice_count", "Billing-ready invoices", "Invoices ready for billing evidence.", "Count invoices with required billing evidence.", "documents, finance_accounting_invoices", "Billing operations", "May lag behind document ingestion."),
        ],
        "credit_memo_workflow" => vec![
            metric_definition_json("credit_memo_workflow_state", "Credit memo workflow state", "Credit memo lifecycle visibility across create, approve, apply, void, and audit workflows.", "Route-backed workflow contract from finance accounting credit memo APIs.", "finance_accounting_credit_memos, finance_accounting_invoices, finance_accounting_disputes, finance_accounting_payments", "Billing operations", "Permissioned and closed-period aware."),
            metric_definition_json("credit_memo_ar_impact", "Credit memo AR impact", "Credit memo visibility in AR aging, customer statements, disputes, and payment application context.", "Link credit memo contract evidence to AR aging, statements, disputes, payments, and invoices.", "finance_accounting_credit_memos, finance_accounting_ar, finance_accounting_statements", "Billing operations", "Restricted financial values are redacted without permission."),
        ],
        "customer_statement_workflow" => vec![
            metric_definition_json("statement_balance", "Statement balance", "Customer statement balance across open invoices, payments, credits, aging, and disputes.", "Open invoice total minus payment and credit totals with dispute visibility.", "finance_accounting_statements, finance_accounting_invoices, finance_accounting_payments, finance_accounting_credit_memos", "Billing operations", "Reconciles to AR totals."),
            metric_definition_json("statement_generation", "Statement generation", "Generated timestamp, actor, customer, date range, PDF/download state, export visibility, and retention evidence.", "Route-backed statement generation and download contract.", "finance_accounting_statements", "Billing operations", "PDF/download metadata is audit safe."),
        ],
        "collections_cadence_workflow" => vec![
            metric_definition_json("collections_cadence_state", "Collections cadence state", "Automated reminder stage, dunning template, promised-pay, escalation, pause rule, and overdue status.", "Route-backed collections cadence contract by portfolio and customer.", "finance_accounting_collections, finance_accounting_invoices, customers", "Collections", "Permissioned notes and communication history are redacted."),
            metric_definition_json("customer_contact_history", "Customer contact history", "Customer communication history tied to AR, aging, overdue reports, and collections cadence.", "Summarize contact history presence without exposing restricted note bodies.", "finance_accounting_collections, customer_contacts", "Collections", "Communication bodies are restricted."),
        ],
        "tax_fee_governance_workflow" => vec![
            metric_definition_json("tax_fee_policy_state", "Tax and fee policy state", "Unsupported, exempt, taxable, fee-included, fee-excluded, jurisdiction-required, and ambiguous fail-closed tax/fee states.", "Route-backed tax-fee policy contract with fail-closed behavior for unsupported or ambiguous policy.", "finance_accounting_tax_fee_policy, finance_accounting_invoice_line_items, finance_accounting_invoices", "Accounting governance", "Unsupported or ambiguous tax/fee policy suppresses partial totals."),
            metric_definition_json("jurisdiction_state", "Jurisdiction state", "Jurisdiction evidence preserved where policy allows for invoice, AR, revenue, statement, export, PDF, and sync surfaces.", "Expose jurisdiction state and exemption state without leaking restricted tax identifiers.", "finance_accounting_tax_fee_policy, finance_accounting_invoices, finance_accounting_statements", "Accounting governance", "Restricted exemption certificates and tax identifiers are redacted."),
        ],
        "currency_policy_workflow" => vec![
            metric_definition_json("currency_policy_state", "Currency policy state", "USD-only, supported multi-currency, unsupported-currency, mixed-currency blocked, and FX snapshot-required states.", "Block silent currency mixing unless FX evidence includes source, timestamp, conversion policy, rounding policy, and historical rate snapshot.", "finance_accounting_currency_policy, finance_accounting_invoices, finance_accounting_payments, finance_accounting_statements", "Accounting governance", "Unsupported currency and missing FX evidence fail closed."),
            metric_definition_json("fx_evidence_state", "FX evidence state", "FX source, FX timestamp, conversion policy, rounding policy, historical rate snapshot, base currency, transaction currency, and converted amount evidence.", "Expose FX evidence in report output and exports only when policy allows.", "finance_accounting_currency_policy, finance_accounting_exports, finance_accounting_sync", "Accounting governance", "Reports do not mix currencies silently."),
        ],
        "revenue_recognition_workflow" => vec![
            metric_definition_json("revenue_date_basis", "Revenue date basis", "Invoice date, service date, ship date, delivery date, closeout date, and accounting period basis used by revenue and accrual reports.", "Expose the selected date basis and policy version in each run snapshot and export.", "finance_accounting_revenue_recognition_policy, finance_accounting_invoices, loads", "Accounting governance", "Historical reruns preserve the original date basis context."),
            metric_definition_json("accrual_period_assignment", "Accrual period assignment", "Open period, closed period, cross-boundary, period assignment, and historical rerun state for AR, revenue, invoice, and closeout reports.", "Preserve period assignment and closed-period behavior without silent reassignment.", "finance_accounting_revenue_recognition_policy, finance_accounting_periods, finance_accounting_invoices", "Accounting governance", "Closed-period reports are consistent across reruns."),
        ],
        "gl_mapping_workflow" => vec![
            metric_definition_json("gl_dimension_mapping", "GL dimension mapping", "GL account, department, cost center, entity, location, product/service code, and external accounting code visibility where permission allows.", "Map invoice line items, adjustments, credits, payments, and write-offs to accounting dimensions.", "finance_accounting_gl_mapping, finance_accounting_invoice_line_items, finance_accounting_credit_memos, finance_accounting_payments", "Accounting governance", "Internal mappings are redacted without restricted permission."),
            metric_definition_json("gl_export_reconciliation", "GL export reconciliation", "Mapping state reconciliation to exported accounting data and sync reconciliation evidence.", "Compare mapped and unmapped accounting dimensions against export-safe accounting output.", "finance_accounting_gl_mapping, finance_accounting_exports, finance_accounting_sync", "Accounting governance", "Export mismatches surface stable errors."),
        ],
        "invoice_numbering_workflow" => vec![
            metric_definition_json("invoice_numbering_state", "Invoice numbering state", "Company-scoped prefix, gap, manual override, collision, voided invoice behavior, external numbering, and audit state.", "Expose numbering policy and exception states without cross-company sequence data.", "finance_accounting_invoice_numbering_policy, finance_accounting_invoices", "Accounting governance", "Sequence internals are redacted without permission."),
            metric_definition_json("invoice_number_exception", "Invoice number exception", "Numbering exceptions surfaced in data quality and audit reports.", "Report gap, override, collision, voided-number, and external-number states with audit evidence.", "finance_accounting_invoice_numbering_policy, finance_accounting_audit, finance_accounting_invoices", "Accounting governance", "Cross-company sequences stay hidden."),
        ],
        "customer_billing_profile_workflow" => vec![
            metric_definition_json("billing_profile_state", "Billing profile state", "Customer terms, billing contact, delivery method, invoice format, PO requirements, required documents, dispute contact, credit hold, and portal visibility.", "Surface customer-specific profile requirements and validation state in readiness and data quality reports.", "finance_accounting_customer_billing_profiles, customers, finance_accounting_invoices", "Billing operations", "Restricted contacts and internal notes are permissioned."),
            metric_definition_json("billing_profile_blocker", "Billing profile blocker", "Missing or invalid billing profile fields explaining invoice blockers and customer-specific requirements.", "Expose blocker state, profile field, requirement, and permission state without restricted notes.", "finance_accounting_customer_billing_profiles, documents, finance_accounting_invoices", "Billing operations", "Private contact details are redacted."),
        ],
        "remittance_policy_workflow" => vec![
            metric_definition_json("remittance_visibility_state", "Remittance visibility state", "ACH, wire, check, lockbox, remittance email, masked bank detail, and visibility surface state.", "Apply approved remittance visibility rules across PDFs, statements, exports, portal reports, and invoices.", "finance_accounting_remittance_policy, finance_accounting_statements, finance_accounting_invoices", "Accounting governance", "Bank detail is masked and permissioned."),
            metric_definition_json("payment_instruction_masking", "Payment instruction masking", "Masked bank detail, approved instruction set, and permission state used by remittance reporting.", "Never export unmasked banking data to unauthorized users.", "finance_accounting_remittance_policy, finance_accounting_exports", "Accounting governance", "Unmasked bank data is not exportable."),
        ],
        "adjustment_approval_workflow" => vec![
            metric_definition_json("adjustment_approval_state", "Adjustment approval state", "Write-off, discount, rebill, correction, tax change, closed-period change, and manual line item edit approval state.", "Expose approval state, approver, reason, amount, source invoice, and audit evidence.", "finance_accounting_adjustments, finance_accounting_invoices, finance_accounting_invoice_line_items", "Accounting governance", "Pending and rejected governed changes cannot be hidden."),
            metric_definition_json("adjustment_history_export", "Adjustment history export", "Adjustment queue and history exportability where permission allows.", "Preserve pending, rejected, approved, applied, and closed-period blocked states in export-safe history.", "finance_accounting_adjustments, finance_accounting_exports, search_audit_log", "Accounting governance", "Restricted notes are redacted."),
        ],
        "invoice_revision_workflow" => vec![
            metric_definition_json("invoice_revision_lineage", "Invoice revision lineage", "Original invoice, replacement invoice, revision group, revision number, and superseded state.", "Preserve original invoice and revision lineage across invoice, AR, customer, dispute, and audit reports.", "finance_accounting_invoice_revisions, finance_accounting_invoices, finance_accounting_ar", "Billing operations", "Restricted communication bodies are redacted."),
            metric_definition_json("rebill_double_count_control", "Rebill double-count control", "Double-count prevention for void-and-reissue, corrected invoice, revised invoice, and sync reversal flows.", "Deduplicate original and replacement invoice totals by revision group and reversal state.", "finance_accounting_invoice_revisions, finance_accounting_sync, finance_accounting_disputes", "Billing operations", "Replacement invoices are counted once."),
        ],
        "refund_workflow" => vec![
            metric_definition_json("refund_state", "Refund state", "Customer overpayment, unapplied cash refund, approval, method, status, GL impact, and audit state.", "Connect refund state to payment, customer, AR, statement, and reconciliation reports.", "finance_accounting_refunds, finance_accounting_payments, finance_accounting_ar, finance_accounting_statements", "Billing operations", "Payment method details are redacted."),
            metric_definition_json("refund_reconciliation", "Refund reconciliation", "Refund AR impact, payment reconciliation, statement impact, GL impact, and audit evidence.", "Reconcile refund reporting to AR and payment state with permissioned method details.", "finance_accounting_refunds, finance_accounting_reconciliation, finance_accounting_gl_mapping", "Billing operations", "Restricted payment references are redacted."),
        ],
        "customer_portal_exposure_workflow" => vec![
            metric_definition_json("portal_visibility_state", "Portal visibility state", "Customer portal invoice list, PDF download, payment status, disputes, statement download, and restricted field visibility.", "Show what customers can and cannot see without exposing internal-only accounting fields.", "finance_accounting_customer_portal_exposure, finance_accounting_invoices, finance_accounting_statements", "Customer success", "Internal accounting fields are blocked."),
            metric_definition_json("portal_access_audit", "Portal access audit", "Portal visibility state and access audit for customer-facing accounting surfaces.", "Expose access audit decisions where available for portal invoice and report routes.", "finance_accounting_customer_portal_exposure, search_audit_log", "Customer success", "Portal user identifiers are permissioned."),
        ],
        "accounting_dashboard_workflow" => vec![
            metric_definition_json("accounting_dashboard_metric", "Accounting dashboard metric", "AR summary, aging totals, overdue trend, dispute exposure, cash applied today, billing blockers, sync failures, collections queue, and high-risk exports.", "Reconcile dashboard numbers to route-backed accounting reports.", "finance_accounting_dashboard, finance_accounting_invoices, finance_accounting_payments, finance_accounting_disputes", "Accounting operations", "Restricted financial values are redacted."),
            metric_definition_json("accounting_dashboard_drilldown", "Accounting dashboard drilldown", "Permitted drilldowns to underlying invoices, payments, disputes, sync failures, and collections.", "Expose drilldown routes and permission state for each dashboard metric.", "finance_accounting_dashboard, finance_accounting_collections, finance_accounting_sync", "Accounting operations", "Forbidden drilldowns fail closed."),
        ],
        "accounting_data_quality_workflow" => vec![
            metric_definition_json("accounting_data_quality_issue", "Accounting data quality issue", "Missing customer terms, missing billing contact, invalid invoice address, missing documents, mismatched totals, duplicate candidates, failed sync, stale invoices, and closed-period conflicts.", "Expose issue owner, severity, age, safe next action, and affected record route.", "finance_accounting_data_quality, finance_accounting_invoices, documents", "Accounting operations", "Support-only diagnostics are redacted."),
            metric_definition_json("accounting_data_quality_action", "Accounting data quality action", "Actionable next step and affected record route for accounting data quality queue issues.", "Block raw diagnostics while preserving safe next action and owner accountability.", "finance_accounting_data_quality, finance_accounting_sync, finance_accounting_periods", "Accounting operations", "Raw diagnostics are not exposed."),
        ],
        "load_closeout_dependency_workflow" => vec![
            metric_definition_json("load_closeout_invoice_readiness", "Load closeout invoice readiness", "Relationship between load closeout state and invoice readiness.", "Block or flag reports that treat non-closeout-ready loads as invoice-ready.", "finance_accounting_billing_readiness, loads, documents", "Billing operations", "Invoice readiness depends on closeout policy."),
            metric_definition_json("closeout_dependency_blocker", "Closeout dependency blocker", "Closeout state, blockers, required documents, rating snapshot, accounting period, and safe next action.", "Expose blocker state and required evidence from the load billing-readiness route.", "finance_accounting_billing_readiness, loads, rate_snapshots, finance_accounting_periods", "Billing operations", "Restricted support details are redacted."),
        ],
        "accounting_reconciliation_workflow" => vec![
            metric_definition_json("accounting_reconciliation_mismatch", "Accounting reconciliation mismatch", "TMS invoice/payment data compared to external accounting system records with missing external IDs, stale sync, failed sync, duplicates, amount variance, and status variance.", "Identify support-safe reconciliation mismatch states from the sync reconciliation route.", "finance_accounting_sync_reconciliation, finance_accounting_invoices, finance_accounting_payments", "Accounting operations", "Provider payloads are redacted."),
            metric_definition_json("accounting_reconciliation_action", "Accounting reconciliation action", "Retry and reconcile links where permission allows.", "Expose retry/reconcile action availability and audit state without leaking raw provider payloads.", "finance_accounting_sync_reconciliation, search_audit_log", "Accounting operations", "Actions are permissioned and audit-backed."),
        ],
        "accounting_notification_workflow" => vec![
            metric_definition_json("accounting_notification_state", "Accounting notification state", "Billing ready, invoice sent, payment applied, dispute opened, sync failed, overdue, promised-pay missed, approval needed, and export-ready notification state.", "Expose notification owner, route, state, delivery channel, audit state, and recipient visibility state.", "finance_accounting_notifications, finance_accounting_invoices, finance_accounting_payments", "Accounting operations", "Restricted recipients are redacted."),
            metric_definition_json("accounting_notification_recipient_policy", "Accounting notification recipient policy", "Tenant-scoped notification preferences and restricted recipients.", "Prevent unauthorized recipient disclosure while preserving delivery channel and state.", "finance_accounting_notifications, search_audit_log", "Accounting operations", "Notification preferences are permissioned."),
        ],
        "role_based_accounting_views_workflow" => vec![
            metric_definition_json("accounting_role_view_policy", "Accounting role view policy", "AR clerk, billing specialist, accounting manager, collections, controller, support, and read-only executive visible metrics, actions, restricted fields, exports, and diagnostics.", "Match reporting views and dashboards to backend accounting permissions and redaction policy.", "finance_accounting_role_views, finance_accounting_permissions", "Accounting operations", "Least-privilege defaults apply."),
            metric_definition_json("accounting_role_redaction", "Accounting role redaction", "Role-specific restricted field, export, and diagnostic visibility state.", "Preserve backend redaction policy for each role-based report and dashboard.", "finance_accounting_role_views, search_audit_log", "Accounting operations", "Permission mismatches fail closed."),
        ],
        "audit_activity" => vec![
            metric_definition_json("audit_event_count", "Audit event count", "Reporting-relevant audit activity.", "Count scoped audit events.", "search_audit_log", "Compliance", "Support-safe summary only."),
        ],
        _ => vec![
            metric_definition_json("load_count", "Load count", "Included company loads.", "Count scoped records in the report window.", "loads", "Finance Reporting", "Definition is report-specific."),
        ],
    }
}

fn metric_definition_json(
    metric_key: &str,
    label: &str,
    business_definition: &str,
    calculation_rule: &str,
    source_tables: &str,
    owner: &str,
    caveats: &str,
) -> Value {
    json!({
        "metric_key": metric_key,
        "label": label,
        "business_definition": business_definition,
        "calculation_rule": calculation_rule,
        "source_tables": source_tables,
        "freshness": "run-time snapshot",
        "owner": owner,
        "caveats": caveats,
        "raw_sql_exposed": false
    })
}

fn report_reconciliation_json(runs: &[ReportRunRow]) -> Value {
    let last_reconciled_at = runs
        .iter()
        .filter_map(|run| run.completed_at)
        .max();
    let total_rows: i64 = runs.iter().map(|run| run.row_count as i64).sum();
    let failed_runs = runs.iter().filter(|run| run.status == "failed").count();
    let stale = last_reconciled_at
        .map(|value| Utc::now().signed_duration_since(value).num_hours() > 24)
        .unwrap_or(true);
    let partial = runs.iter().any(|run| run.error_code.is_some() || run.failure_code.is_some());
    let mut warnings = Vec::new();
    if stale {
        warnings.push("stale_data".to_string());
    }
    if partial {
        warnings.push("partial_source_availability".to_string());
    }
    if failed_runs > 0 {
        warnings.push("reconciliation_drift".to_string());
    }
    let confidence_state = if failed_runs > 0 {
        "suspect"
    } else if partial {
        "partial"
    } else if stale {
        "stale"
    } else {
        "fresh"
    };
    json!({
        "last_reconciled_at": last_reconciled_at,
        "source_freshness": if stale { "stale" } else { "fresh" },
        "row_count": total_rows,
        "variance_warnings": warnings,
        "source_cutoff": last_reconciled_at,
        "confidence_state": confidence_state,
        "support_safe_details": {
            "run_count": runs.len(),
            "failed_run_count": failed_runs,
            "raw_sql_exposed": false,
            "provider_payloads_exposed": false
        }
    })
}

fn report_preset_json(preset: &ReportPresetRow, current_user_id: Uuid) -> Value {
    json!({
        "preset_id": preset.id,
        "name": preset.name,
        "report_key": preset.report_key,
        "filters": preset.filters,
        "date_from": preset.date_from.map(|date| date.to_string()),
        "date_to": preset.date_to.map(|date| date.to_string()),
        "format": preset.format,
        "shared": preset.shared,
        "owner_user_id": preset.owner_user_id,
        "owned_by_current_user": preset.owner_user_id == current_user_id,
        "created_at": preset.created_at,
        "updated_at": preset.updated_at,
        "last_used_at": preset.last_used_at,
    })
}

fn report_schedule_json(schedule: &ReportScheduleRow) -> Value {
    json!({
        "schedule_id": schedule.id,
        "owner_user_id": schedule.owner_user_id,
        "name": schedule.name,
        "report_key": schedule.report_key,
        "filters": schedule.filters,
        "recurrence": schedule.recurrence,
        "timezone": schedule.timezone,
        "recipients": schedule.recipients,
        "format": schedule.format,
        "paused": schedule.paused,
        "next_run_at": schedule.next_run_at,
        "last_run_at": schedule.last_run_at,
        "last_failure_code": schedule.last_failure_code,
        "created_at": schedule.created_at,
        "updated_at": schedule.updated_at,
    })
}

fn report_subscription_json(subscription: &ReportSubscriptionRow) -> Value {
    json!({
        "subscription_id": subscription.id,
        "owner_user_id": subscription.owner_user_id,
        "name": subscription.name,
        "report_key": subscription.report_key,
        "event_type": subscription.event_type,
        "threshold": subscription.threshold,
        "target_scope": subscription.target_scope,
        "enabled": subscription.enabled,
        "created_at": subscription.created_at,
        "updated_at": subscription.updated_at,
    })
}

fn report_share_json(share: &ReportShareRow) -> Value {
    json!({
        "share_id": share.id,
        "owner_user_id": share.owner_user_id,
        "resource_kind": share.resource_kind,
        "resource_id": share.resource_id,
        "target_scope": share.target_scope,
        "target_ref": share.target_ref,
        "permission_level": share.permission_level,
        "expires_at": share.expires_at,
        "access_review_state": share.access_review_state,
        "revoked": share.revoked_at.is_some(),
        "revoked_at": share.revoked_at,
        "created_at": share.created_at,
        "updated_at": share.updated_at,
    })
}

fn validated_preset_request(
    request: &ReportPresetRequest,
    require_required_fields: bool,
) -> Result<ValidatedReportPreset, &'static str> {
    let name = match request.name.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.len() <= 120 => Some(value.to_string()),
        Some(_) => return Err("finance_report_preset_invalid"),
        None if require_required_fields => return Err("finance_report_preset_invalid"),
        None => None,
    };
    let report_key = match request
        .report_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => Some(value.to_string()),
        None if require_required_fields => return Err("finance_report_preset_invalid"),
        None => None,
    };
    let date_from = parse_optional_report_date(request.date_from.as_deref())?;
    let date_to = parse_optional_report_date(request.date_to.as_deref())?;
    if let (Some(from), Some(to)) = (date_from, date_to) {
        if to < from {
            return Err("finance_report_invalid_date_range");
        }
    }
    let filters = match request.filters.clone() {
        Some(Value::Object(_)) => request.filters.clone(),
        Some(_) => return Err("finance_report_filter_invalid"),
        None => None,
    };
    let format = request
        .format
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(REPORTING_DEFAULT_EXPORT_FORMAT);
    if !REPORT_EXPORT_FORMATS.contains(&format) {
        return Err("finance_report_export_format_unsupported");
    }

    Ok(ValidatedReportPreset {
        name,
        report_key,
        date_from,
        date_to,
        filters,
        format: Some(format.to_string()),
        shared: request.shared,
    })
}

fn parse_optional_report_date(value: Option<&str>) -> Result<Option<NaiveDate>, &'static str> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .map_err(|_| "finance_report_invalid_date_range")
        })
        .transpose()
}

fn validated_schedule_request(
    request: &ReportScheduleRequest,
    require_required_fields: bool,
) -> Result<ValidatedReportSchedule, &'static str> {
    let name = match request.name.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.len() <= 120 => Some(value.to_string()),
        Some(_) => return Err("finance_report_schedule_invalid"),
        None if require_required_fields => return Err("finance_report_schedule_invalid"),
        None => None,
    };
    let report_key = match request.report_key.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Some(value.to_string()),
        None if require_required_fields => return Err("finance_report_schedule_invalid"),
        None => None,
    };
    let recurrence = match request.recurrence.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("daily" | "weekly" | "monthly")) => Some(value.to_string()),
        Some(_) => return Err("finance_report_schedule_invalid"),
        None if require_required_fields => return Err("finance_report_schedule_invalid"),
        None => None,
    };
    let recipients = match request.recipients.clone() {
        Some(Value::Array(_)) => request.recipients.clone(),
        Some(_) => return Err("finance_report_schedule_invalid"),
        None => None,
    };
    let filters = match request.filters.clone() {
        Some(Value::Object(_)) => request.filters.clone(),
        Some(_) => return Err("finance_report_filter_invalid"),
        None => None,
    };
    let format = request
        .format
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(REPORTING_DEFAULT_EXPORT_FORMAT);
    if !REPORT_EXPORT_FORMATS.contains(&format) {
        return Err("finance_report_export_format_unsupported");
    }

    Ok(ValidatedReportSchedule {
        name,
        report_key,
        filters,
        recurrence,
        timezone: request.timezone.as_deref().map(str::trim).filter(|value| !value.is_empty()).map(str::to_string),
        recipients,
        format: Some(format.to_string()),
        paused: request.paused,
    })
}

fn validated_subscription_request(
    request: &ReportSubscriptionRequest,
    require_required_fields: bool,
) -> Result<ValidatedReportSubscription, &'static str> {
    let name = match request.name.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.len() <= 120 => Some(value.to_string()),
        Some(_) => return Err("finance_report_subscription_invalid"),
        None if require_required_fields => return Err("finance_report_subscription_invalid"),
        None => None,
    };
    let report_key = request
        .report_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let event_type = match request.event_type.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("report_ready" | "failed" | "threshold_exceeded" | "anomaly" | "export_expiring")) => {
            Some(value.to_string())
        }
        Some(_) => return Err("finance_report_subscription_invalid"),
        None if require_required_fields => return Err("finance_report_subscription_invalid"),
        None => None,
    };
    let threshold = match request.threshold.clone() {
        Some(Value::Object(_)) => request.threshold.clone(),
        Some(_) => return Err("finance_report_subscription_invalid"),
        None => None,
    };
    let target_scope = match request.target_scope.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("user" | "team" | "role")) => Some(value.to_string()),
        Some(_) => return Err("finance_report_subscription_invalid"),
        None if require_required_fields => Some("user".to_string()),
        None => None,
    };

    Ok(ValidatedReportSubscription {
        name,
        report_key,
        event_type,
        threshold,
        target_scope,
        enabled: request.enabled,
    })
}

fn validated_share_request(
    request: &ReportShareRequest,
    require_required_fields: bool,
) -> Result<ValidatedReportShare, &'static str> {
    let resource_kind = match request.resource_kind.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("preset" | "run" | "export")) => Some(value.to_string()),
        Some(_) => return Err("finance_report_share_invalid"),
        None if require_required_fields => return Err("finance_report_share_invalid"),
        None => None,
    };
    let resource_id = match request.resource_id {
        Some(value) => Some(value),
        None if require_required_fields => return Err("finance_report_share_invalid"),
        None => None,
    };
    let target_scope = match request.target_scope.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("user" | "team" | "role")) => Some(value.to_string()),
        Some(_) => return Err("finance_report_share_invalid"),
        None if require_required_fields => return Err("finance_report_share_invalid"),
        None => None,
    };
    let target_ref = match request.target_ref.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if value.len() <= 160 => Some(value.to_string()),
        Some(_) => return Err("finance_report_share_invalid"),
        None if require_required_fields => return Err("finance_report_share_invalid"),
        None => None,
    };
    let permission_level = match request.permission_level.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("view" | "export")) => Some(value.to_string()),
        Some(_) => return Err("finance_report_share_invalid"),
        None if require_required_fields => Some("view".to_string()),
        None => None,
    };
    let access_review_state = match request.access_review_state.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(value @ ("pending" | "approved" | "rejected" | "expired" | "revoked")) => Some(value.to_string()),
        Some(_) => return Err("finance_report_share_invalid"),
        None if require_required_fields => Some("pending".to_string()),
        None => None,
    };
    Ok(ValidatedReportShare {
        resource_kind,
        resource_id,
        target_scope,
        target_ref,
        permission_level,
        expires_at: request.expires_at,
        access_review_state,
    })
}

async fn authorize_share_resource(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    company: &str,
    resource_kind: &str,
    resource_id: Uuid,
) -> Result<(), Response> {
    match resource_kind {
        "run" | "export" => {
            let Some(run) = fetch_run(db, company, resource_id).await.unwrap_or(None) else {
                return Err(finance_report_error(headers, StatusCode::NOT_FOUND, "finance_report_run_not_found"));
            };
            if report_requires_restricted_permission(&run.report_key)
                && !has_permission(user, FINANCE_REPORTING_RESTRICTED)
            {
                return Err(finance_report_error(headers, StatusCode::FORBIDDEN, "finance_report_restricted"));
            }
        }
        "preset" => {
            let exists = sqlx::query_scalar::<_, i64>(
                "select count(*) from finance_report_presets where id = $1 and company_name = $2 and owner_user_id = $3",
            )
            .bind(resource_id)
            .bind(company)
            .bind(user.id)
            .fetch_one(db)
            .await
            .unwrap_or(0);
            if exists == 0 {
                return Err(finance_report_error(headers, StatusCode::NOT_FOUND, "finance_report_preset_not_found"));
            }
        }
        _ => return Err(finance_report_error(headers, StatusCode::BAD_REQUEST, "finance_report_share_invalid")),
    }
    Ok(())
}

async fn finance_report_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(finance_report_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn finance_report_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = finance_report_user(state, headers, permission).await?;
    require_csrf(headers)?;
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
            finance_report_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required")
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

fn finance_report_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

fn reporting_error_status(code: &'static str) -> StatusCode {
    match code {
        "finance_report_row_limit_exceeded" | "finance_report_source_row_limit_exceeded" => {
            StatusCode::PAYLOAD_TOO_LARGE
        }
        "finance_report_timeout" => StatusCode::REQUEST_TIMEOUT,
        "finance_report_rate_limited" => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

fn reporting_rate_limit_guard(
    state: &AppState,
    user: &AuthUser,
    company: &str,
    tier: RateLimitTier,
) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state.search_rate_limiter.check_company_tier(tier, Some(company))
}

fn reporting_route_observability(
    route: &str,
    started: Instant,
    row_count: usize,
    outcome: &str,
) -> Value {
    let duration_ms = started.elapsed().as_millis();
    json!({
        "route": route,
        "duration_ms": duration_ms,
        "row_count": row_count,
        "outcome": outcome,
        "slow_route": duration_ms > REPORTING_SLOW_ROUTE_ALERT_MS,
        "alert": reporting_observability_alert(route, outcome, duration_ms)
    })
}

fn reporting_observability_alert(route: &str, outcome: &str, duration_ms: u128) -> &'static str {
    match outcome {
        "timeout" => "finance_report_timeout_failures",
        "audit_failed" => "finance_report_audit_failures",
        "redaction_denied" => "finance_report_redaction_denied_events",
        "export_failed" => "finance_report_export_failures",
        "run_failed" => "finance_report_run_failures",
        _ if route == "POST /api/finance/reports/:report_key/run"
            && duration_ms > REPORTING_RUN_SLOW_ALERT_MS =>
        {
            "finance_report_slow_runs"
        }
        _ if duration_ms > REPORTING_SLOW_ROUTE_ALERT_MS => "finance_report_slow_routes",
        _ => "none",
    }
}

async fn build_report_snapshot(
    db: &sqlx::PgPool,
    company: &str,
    definition: ReportDefinition,
    date_from: NaiveDate,
    date_to: NaiveDate,
    filters: Option<Value>,
    can_view_restricted: bool,
) -> Result<Value, &'static str> {
    let metrics = fetch_report_source_metrics(db, company, date_from, date_to)
        .await
        .map_err(|_| "finance_report_run_failed")?;
    if reporting_source_row_count(&metrics) > REPORTING_SOURCE_ROW_LIMIT {
        return Err("finance_report_source_row_limit_exceeded");
    }
    let report_metrics = metrics_for_report(definition.key, &metrics);
    if report_metrics.included_row_count as usize > REPORTING_OUTPUT_ROW_LIMIT {
        return Err("finance_report_row_limit_exceeded");
    }
    let revenue_amount = report_metrics.revenue_amount.clone();
    let cost_amount = report_metrics.cost_amount.clone();
    let margin_amount = revenue_amount.clone() - cost_amount.clone();
    let margin_percent = margin_percent(&revenue_amount, &margin_amount);
    let input_row_count = report_metrics.input_row_count;
    let included_row_count = report_metrics.included_row_count;
    let excluded_row_count = input_row_count.saturating_sub(included_row_count);
    let as_of_timestamp = Utc::now();
    let freshness = report_freshness_policy_json(date_from, date_to, as_of_timestamp);

    let mut row = json!({
        "label": definition.title,
        "load_count": report_metrics.load_count,
        "document_count": report_metrics.document_count,
        "audit_event_count": report_metrics.audit_event_count,
        "invoice_count": report_metrics.invoice_count,
        "billing_ready_invoice_count": report_metrics.billing_ready_invoice_count,
        "billing_hold_invoice_count": report_metrics.billing_hold_invoice_count,
        "carrier_payment_count": report_metrics.carrier_payment_count,
        "fuel_transaction_count": report_metrics.fuel_transaction_count,
        "ifta_period_count": report_metrics.ifta_period_count,
        "revenue_amount": revenue_amount.to_string(),
        "cost_amount": cost_amount.to_string(),
        "margin_amount": margin_amount.to_string(),
        "margin_percent": margin_percent.as_ref().map(ToString::to_string),
        "fuel_amount": report_metrics.fuel_amount.to_string(),
        "fuel_gallons": report_metrics.fuel_gallons.to_string(),
        "ifta_tax_due": report_metrics.ifta_tax_due.to_string(),
        "ifta_miles": report_metrics.ifta_miles.to_string(),
        "ifta_gallons": report_metrics.ifta_gallons.to_string(),
        "currency_code": REPORTING_CURRENCY,
        "input_row_count": input_row_count,
        "included_row_count": included_row_count,
        "excluded_row_count": excluded_row_count,
        "exclusion_reasons": report_metrics.exclusion_reasons.clone(),
        "redaction_state": "full"
    });
    if !can_view_restricted {
        if let Some(object) = row.as_object_mut() {
            redact_report_object(object);
            object.insert(
                "redaction_state".to_string(),
                Value::String("financial_restricted".to_string()),
            );
        }
    }

    Ok(json!({
        "report_key": definition.key,
        "generated_from": generated_from_summary(&metrics),
        "source_lineage": source_lineage(&metrics),
        "workflow_coverage": report_workflow_coverage_json(definition.key),
        "as_of_timestamp": as_of_timestamp,
        "timezone": REPORTING_TIMEZONE,
        "freshness": freshness,
        "currency_code": REPORTING_CURRENCY,
        "reconciliation": {
            "input_row_count": input_row_count,
            "included_row_count": included_row_count,
            "excluded_row_count": excluded_row_count,
            "exclusion_reasons": report_metrics.exclusion_reasons
        },
        "date_from": date_from,
        "date_to": date_to,
        "filters": filters.unwrap_or_else(|| json!({})),
        "rows": [row]
    }))
}

#[derive(Clone, Debug, PartialEq)]
struct ReportMetricsForKey {
    load_count: i64,
    document_count: i64,
    audit_event_count: i64,
    invoice_count: i64,
    billing_ready_invoice_count: i64,
    billing_hold_invoice_count: i64,
    carrier_payment_count: i64,
    fuel_transaction_count: i64,
    ifta_period_count: i64,
    revenue_amount: BigDecimal,
    cost_amount: BigDecimal,
    fuel_amount: BigDecimal,
    fuel_gallons: BigDecimal,
    ifta_tax_due: BigDecimal,
    ifta_miles: BigDecimal,
    ifta_gallons: BigDecimal,
    input_row_count: i64,
    included_row_count: i64,
    exclusion_reasons: Vec<String>,
}

fn reporting_source_row_count(metrics: &ReportSourceMetrics) -> i64 {
    metrics.load_count
        + metrics.document_count
        + metrics.audit_event_count
        + metrics.invoice_count
        + metrics.carrier_payment_count
        + metrics.fuel_transaction_count
        + metrics.ifta_period_count
}

async fn fetch_report_source_metrics(
    db: &sqlx::PgPool,
    company: &str,
    date_from: NaiveDate,
    date_to: NaiveDate,
) -> Result<ReportSourceMetrics, sqlx::Error> {
    let load_count = count_company_rows(
        db,
        "select count(*)::bigint from loads where company_name = $1 and created_at::date between $2 and $3",
        company,
        date_from,
        date_to,
    )
    .await?;
    let document_count = count_company_rows(
        db,
        "select count(*)::bigint from documents where company_name = $1 and created_at::date between $2 and $3",
        company,
        date_from,
        date_to,
    )
    .await?;
    let audit_event_count = count_company_rows(
        db,
        "select count(*)::bigint from search_audit_log where company_name = $1 and created_at::date between $2 and $3",
        company,
        date_from,
        date_to,
    )
    .await?;

    let (invoice_count, billing_ready_invoice_count, billing_hold_invoice_count, revenue_amount, accessorial_amount) =
        sqlx::query_as::<_, (i64, i64, i64, BigDecimal, BigDecimal)>(
            r#"
            select count(*)::bigint,
                   count(*) filter (where billing_state = 'billing_ready')::bigint,
                   count(*) filter (where billing_state = 'billing_hold')::bigint,
                   coalesce(sum(invoice_amount), 0)::numeric,
                   coalesce(sum(accessorial_amount), 0)::numeric
            from finance_accounting_invoices
            where company_name = $1 and created_at::date between $2 and $3
            "#,
        )
        .bind(company)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(db)
        .await?;

    let (carrier_payment_count, carrier_cost_amount, carrier_deduction_amount) =
        sqlx::query_as::<_, (i64, BigDecimal, BigDecimal)>(
            r#"
            select count(*)::bigint,
                   coalesce(sum(payment_amount), 0)::numeric,
                   coalesce(sum(deduction_amount), 0)::numeric
            from finance_carrier_payments
            where company_name = $1 and created_at::date between $2 and $3
            "#,
        )
        .bind(company)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(db)
        .await?;

    let (fuel_transaction_count, fuel_gallons, fuel_amount) =
        sqlx::query_as::<_, (i64, BigDecimal, BigDecimal)>(
            r#"
            select count(*)::bigint,
                   coalesce(sum(gallons), 0)::numeric,
                   coalesce(sum(total_amount), 0)::numeric
            from finance_fuel_transactions
            where company_name = $1
              and case
                    when transaction_date ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$'
                    then transaction_date::date
                    else created_at::date
                  end between $2 and $3
            "#,
        )
        .bind(company)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(db)
        .await?;

    let (ifta_period_count, ifta_tax_due, ifta_miles, ifta_gallons) =
        sqlx::query_as::<_, (i64, BigDecimal, BigDecimal, BigDecimal)>(
            r#"
            select count(*)::bigint,
                   coalesce(sum(tax_due), 0)::numeric,
                   coalesce(sum(total_miles), 0)::numeric,
                   coalesce(sum(total_fuel_gallons), 0)::numeric
            from finance_ifta_periods
            where company_name = $1
              and coalesce(
                    case
                      when date_start ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$'
                      then date_start::date
                    end,
                    created_at::date
                  ) between $2 and $3
            "#,
        )
        .bind(company)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(db)
        .await?;

    Ok(ReportSourceMetrics {
        load_count,
        document_count,
        audit_event_count,
        invoice_count,
        billing_ready_invoice_count,
        billing_hold_invoice_count,
        carrier_payment_count,
        fuel_transaction_count,
        ifta_period_count,
        revenue_amount,
        accessorial_amount,
        carrier_cost_amount,
        carrier_deduction_amount,
        fuel_amount,
        fuel_gallons,
        ifta_tax_due,
        ifta_miles,
        ifta_gallons,
    })
}

async fn count_company_rows(
    db: &sqlx::PgPool,
    sql: &str,
    company: &str,
    date_from: NaiveDate,
    date_to: NaiveDate,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(sql)
        .bind(company)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(db)
        .await
}

fn metrics_for_report(report_key: &str, metrics: &ReportSourceMetrics) -> ReportMetricsForKey {
    let accounting_revenue = metrics.revenue_amount.clone() + metrics.accessorial_amount.clone();
    let carrier_cost = metrics.carrier_cost_amount.clone() - metrics.carrier_deduction_amount.clone();

    match report_key {
        "load_revenue" => ReportMetricsForKey {
            load_count: metrics.load_count,
            document_count: 0,
            audit_event_count: 0,
            invoice_count: metrics.invoice_count,
            billing_ready_invoice_count: metrics.billing_ready_invoice_count,
            billing_hold_invoice_count: metrics.billing_hold_invoice_count,
            carrier_payment_count: 0,
            fuel_transaction_count: 0,
            ifta_period_count: 0,
            revenue_amount: accounting_revenue,
            cost_amount: BigDecimal::from(0),
            fuel_amount: BigDecimal::from(0),
            fuel_gallons: BigDecimal::from(0),
            ifta_tax_due: BigDecimal::from(0),
            ifta_miles: BigDecimal::from(0),
            ifta_gallons: BigDecimal::from(0),
            input_row_count: metrics.load_count + metrics.invoice_count,
            included_row_count: metrics.invoice_count,
            exclusion_reasons: reporting_exclusion_reasons(metrics.load_count, metrics.invoice_count, "loads_without_accounting_invoice"),
        },
        "carrier_cost" => ReportMetricsForKey {
            load_count: metrics.load_count,
            document_count: 0,
            audit_event_count: 0,
            invoice_count: 0,
            billing_ready_invoice_count: 0,
            billing_hold_invoice_count: 0,
            carrier_payment_count: metrics.carrier_payment_count,
            fuel_transaction_count: 0,
            ifta_period_count: 0,
            revenue_amount: BigDecimal::from(0),
            cost_amount: carrier_cost,
            fuel_amount: BigDecimal::from(0),
            fuel_gallons: BigDecimal::from(0),
            ifta_tax_due: BigDecimal::from(0),
            ifta_miles: BigDecimal::from(0),
            ifta_gallons: BigDecimal::from(0),
            input_row_count: metrics.load_count + metrics.carrier_payment_count,
            included_row_count: metrics.carrier_payment_count,
            exclusion_reasons: reporting_exclusion_reasons(metrics.load_count, metrics.carrier_payment_count, "loads_without_carrier_payment"),
        },
        "fuel_ifta" => ReportMetricsForKey {
            load_count: metrics.load_count,
            document_count: 0,
            audit_event_count: metrics.audit_event_count,
            invoice_count: 0,
            billing_ready_invoice_count: 0,
            billing_hold_invoice_count: 0,
            carrier_payment_count: 0,
            fuel_transaction_count: metrics.fuel_transaction_count,
            ifta_period_count: metrics.ifta_period_count,
            revenue_amount: BigDecimal::from(0),
            cost_amount: metrics.fuel_amount.clone() + metrics.ifta_tax_due.clone(),
            fuel_amount: metrics.fuel_amount.clone(),
            fuel_gallons: metrics.fuel_gallons.clone(),
            ifta_tax_due: metrics.ifta_tax_due.clone(),
            ifta_miles: metrics.ifta_miles.clone(),
            ifta_gallons: metrics.ifta_gallons.clone(),
            input_row_count: metrics.fuel_transaction_count + metrics.ifta_period_count,
            included_row_count: metrics.fuel_transaction_count + metrics.ifta_period_count,
            exclusion_reasons: Vec::new(),
        },
        "document_billing" => ReportMetricsForKey {
            load_count: metrics.load_count,
            document_count: metrics.document_count,
            audit_event_count: metrics.audit_event_count,
            invoice_count: metrics.invoice_count,
            billing_ready_invoice_count: metrics.billing_ready_invoice_count,
            billing_hold_invoice_count: metrics.billing_hold_invoice_count,
            carrier_payment_count: 0,
            fuel_transaction_count: 0,
            ifta_period_count: 0,
            revenue_amount: accounting_revenue,
            cost_amount: BigDecimal::from(0),
            fuel_amount: BigDecimal::from(0),
            fuel_gallons: BigDecimal::from(0),
            ifta_tax_due: BigDecimal::from(0),
            ifta_miles: BigDecimal::from(0),
            ifta_gallons: BigDecimal::from(0),
            input_row_count: metrics.document_count + metrics.invoice_count,
            included_row_count: metrics.document_count + metrics.invoice_count,
            exclusion_reasons: Vec::new(),
        },
        "audit_activity" => ReportMetricsForKey {
            load_count: 0,
            document_count: 0,
            audit_event_count: metrics.audit_event_count,
            invoice_count: 0,
            billing_ready_invoice_count: 0,
            billing_hold_invoice_count: 0,
            carrier_payment_count: 0,
            fuel_transaction_count: 0,
            ifta_period_count: 0,
            revenue_amount: BigDecimal::from(0),
            cost_amount: BigDecimal::from(0),
            fuel_amount: BigDecimal::from(0),
            fuel_gallons: BigDecimal::from(0),
            ifta_tax_due: BigDecimal::from(0),
            ifta_miles: BigDecimal::from(0),
            ifta_gallons: BigDecimal::from(0),
            input_row_count: metrics.audit_event_count,
            included_row_count: metrics.audit_event_count,
            exclusion_reasons: Vec::new(),
        },
        _ => ReportMetricsForKey {
            load_count: metrics.load_count,
            document_count: metrics.document_count,
            audit_event_count: metrics.audit_event_count,
            invoice_count: metrics.invoice_count,
            billing_ready_invoice_count: metrics.billing_ready_invoice_count,
            billing_hold_invoice_count: metrics.billing_hold_invoice_count,
            carrier_payment_count: metrics.carrier_payment_count,
            fuel_transaction_count: metrics.fuel_transaction_count,
            ifta_period_count: metrics.ifta_period_count,
            revenue_amount: accounting_revenue,
            cost_amount: carrier_cost,
            fuel_amount: metrics.fuel_amount.clone(),
            fuel_gallons: metrics.fuel_gallons.clone(),
            ifta_tax_due: metrics.ifta_tax_due.clone(),
            ifta_miles: metrics.ifta_miles.clone(),
            ifta_gallons: metrics.ifta_gallons.clone(),
            input_row_count: metrics.load_count
                + metrics.invoice_count
                + metrics.carrier_payment_count
                + metrics.fuel_transaction_count
                + metrics.ifta_period_count,
            included_row_count: metrics.invoice_count
                + metrics.carrier_payment_count
                + metrics.fuel_transaction_count
                + metrics.ifta_period_count,
            exclusion_reasons: reporting_exclusion_reasons(metrics.load_count, metrics.invoice_count, "loads_without_finance_evidence"),
        },
    }
}

fn margin_percent(revenue_amount: &BigDecimal, margin_amount: &BigDecimal) -> Option<BigDecimal> {
    if revenue_amount == &BigDecimal::from(0) {
        None
    } else {
        Some((margin_amount.clone() / revenue_amount.clone()) * BigDecimal::from(100))
    }
}

fn reporting_exclusion_reasons(input_count: i64, included_count: i64, reason: &str) -> Vec<String> {
    if input_count > included_count {
        vec![reason.to_string()]
    } else {
        Vec::new()
    }
}

fn generated_from_summary(metrics: &ReportSourceMetrics) -> Value {
    json!({
        "loads": metrics.load_count,
        "documents": metrics.document_count,
        "audit_events": metrics.audit_event_count,
        "accounting_invoices": metrics.invoice_count,
        "carrier_payments": metrics.carrier_payment_count,
        "fuel_transactions": metrics.fuel_transaction_count,
        "ifta_periods": metrics.ifta_period_count
    })
}

fn source_lineage(metrics: &ReportSourceMetrics) -> Value {
    json!({
        "loads": source_lineage_entry("loads", "created_at", "company_name", "loads.id", metrics.load_count),
        "documents": source_lineage_entry("documents", "created_at", "company_name", "documents.entity_id -> loads.id when entity_type=load", metrics.document_count),
        "accounting_invoices": source_lineage_entry("finance_accounting_invoices", "created_at", "company_name", "load_id/load_number", metrics.invoice_count),
        "carrier_payments": source_lineage_entry("finance_carrier_payments", "created_at", "company_name", "load_id/load_number", metrics.carrier_payment_count),
        "fuel_transactions": source_lineage_entry("finance_fuel_transactions", "transaction_date fallback created_at", "company_name", "load_id/load_number", metrics.fuel_transaction_count),
        "ifta_periods": source_lineage_entry("finance_ifta_periods", "date_start fallback created_at", "company_name", "fuel_purchase_ids/unit_ids/trip_evidence_refs", metrics.ifta_period_count),
        "search_audit_log": source_lineage_entry("search_audit_log", "created_at", "company_name", "record_id", metrics.audit_event_count)
    })
}

fn source_lineage_entry(
    table: &str,
    date_field: &str,
    company_scope_field: &str,
    join_keys: &str,
    source_row_count: i64,
) -> Value {
    json!({
        "table": table,
        "date_field": date_field,
        "company_scope_field": company_scope_field,
        "join_keys": join_keys,
        "source_row_count": source_row_count
    })
}

fn report_workflow_coverage_json(report_key: &str) -> Value {
    if report_key == "role_based_accounting_views_workflow" {
        return json!({
            "workflow": "role_based_accounting_views",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/role-views",
                "GET /api/finance/accounting/dashboard",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/disputes",
                "GET /api/finance/accounting/sync/reconciliation",
                "GET /api/finance/accounting/observability"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "role_views", "dashboards", "drilldowns"],
            "roles": ["ar_clerk", "billing_specialist", "accounting_manager", "collections", "controller", "support", "read_only_executive"],
            "matches_backend_permissions": true,
            "matches_redaction_policy": true,
            "least_privilege_defaults": true,
            "permission_mismatch_fails_closed": true
        });
    }
    if report_key == "accounting_notification_workflow" {
        return json!({
            "workflow": "accounting_notification",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/notifications",
                "GET /api/finance/accounting/invoices",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/disputes",
                "GET /api/finance/accounting/sync/reconciliation",
                "GET /api/finance/accounting/collections"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "notifications", "drilldowns"],
            "notification_types": ["billing_ready", "invoice_sent", "payment_applied", "dispute_opened", "sync_failed", "overdue", "promised_pay_missed", "approval_needed", "export_ready"],
            "tenant_scoped": true,
            "restricted_recipients_permissioned": true,
            "unauthorized_recipients_hidden": true,
            "audit_state_required": true
        });
    }
    if report_key == "accounting_reconciliation_workflow" {
        return json!({
            "workflow": "accounting_reconciliation",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/sync/reconciliation",
                "GET /api/finance/accounting/invoices/:invoice_id/sync",
                "POST /api/finance/accounting/invoices/:invoice_id/sync/retry",
                "POST /api/finance/accounting/sync/replay",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/invoices"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "reconciliation", "sync", "drilldowns"],
            "mismatch_types": ["missing_external_id", "stale_sync", "failed_sync", "duplicate_external_record", "amount_variance", "status_variance"],
            "retry_reconcile_links_permissioned": true,
            "support_safe": true,
            "permissioned": true,
            "audit_backed": true,
            "redacted": true
        });
    }
    if report_key == "load_closeout_dependency_workflow" {
        return json!({
            "workflow": "load_closeout_dependency",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/loads/:load_id/billing-readiness",
                "GET /api/finance/accounting/billing-readiness",
                "GET /api/finance/accounting/invoices",
                "GET /api/finance/accounting/periods"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "billing_readiness", "load_closeout", "invoice_readiness", "drilldowns"],
            "fields": ["closeout_state", "blockers", "required_documents", "rating_snapshot", "accounting_period", "safe_next_action"],
            "non_closeout_ready_loads_not_invoice_ready": true,
            "invoice_readiness_aligns_with_closeout_policy": true,
            "flags_non_closeout_ready_as_blocked": true,
            "redacted": true
        });
    }
    if report_key == "accounting_data_quality_workflow" {
        return json!({
            "workflow": "accounting_data_quality",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/data-quality",
                "GET /api/finance/accounting/invoices/:invoice_id",
                "GET /api/finance/accounting/invoices/:invoice_id/documents",
                "POST /api/finance/accounting/invoices/duplicate-check",
                "GET /api/finance/accounting/invoices/:invoice_id/sync",
                "GET /api/finance/accounting/periods"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "data_quality", "drilldowns"],
            "issue_types": ["missing_customer_terms", "missing_billing_contact", "invalid_invoice_address", "missing_documents", "mismatched_totals", "duplicate_candidates", "failed_sync", "stale_invoices", "closed_period_conflicts"],
            "actionable": true,
            "safe_next_action_required": true,
            "affected_record_route_required": true,
            "raw_diagnostics_exposed": false,
            "support_only_details_redacted": true
        });
    }
    if report_key == "accounting_dashboard_workflow" {
        return json!({
            "workflow": "accounting_dashboard",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/dashboard",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/aging",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/disputes",
                "GET /api/finance/accounting/sync/reconciliation",
                "GET /api/finance/accounting/collections"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "dashboard", "drilldowns"],
            "metrics": ["ar_summary", "aging_totals", "overdue_trend", "dispute_exposure", "cash_applied_today", "billing_blockers", "sync_failures", "collections_queue", "high_risk_exports"],
            "source_backed": true,
            "reconciles_to_route_backed_accounting_reports": true,
            "permissioned_drilldowns": true,
            "redacted": true
        });
    }
    if report_key == "customer_portal_exposure_workflow" {
        return json!({
            "workflow": "customer_portal_exposure",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/customer-portal-exposure",
                "GET /api/finance/accounting/invoices",
                "GET /api/finance/accounting/invoices/:invoice_id/pdf",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/disputes",
                "GET /api/finance/accounting/statements/:statement_id/download"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "portal", "invoice_list", "pdf_download", "payment_status", "disputes", "statements", "drilldowns"],
            "customer_can_see": ["invoice_number", "invoice_status", "due_date", "balance_due", "payment_status", "statement_available", "dispute_status", "pdf_available"],
            "internal_only_blocked": true,
            "portal_visibility_state": true,
            "access_audit_available": true,
            "redacted": true
        });
    }
    if report_key == "refund_workflow" {
        return json!({
            "workflow": "refund",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/refunds",
                "POST /api/finance/accounting/refunds",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/statements/:statement_id",
                "GET /api/finance/accounting/sync/reconciliation"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "payments", "customers", "ar", "statements", "reconciliation", "drilldowns"],
            "refund_sources": ["customer_overpayment", "unapplied_cash", "statement_credit", "payment_reversal"],
            "permissioned": true,
            "audited": true,
            "reconciles_to_ar_payment_state": true,
            "payment_method_details_redacted": true
        });
    }
    if report_key == "invoice_revision_workflow" {
        return json!({
            "workflow": "invoice_revision",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/invoices/:invoice_id/revisions",
                "GET /api/finance/accounting/invoices/:invoice_id",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/invoices/:invoice_id/disputes",
                "GET /api/finance/accounting/invoices/:invoice_id/audit",
                "GET /api/finance/accounting/invoices/:invoice_id/sync"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "invoice", "ar", "customer", "dispute", "audit", "drilldowns"],
            "revision_flows": ["void_and_reissue", "corrected_invoice", "revised_invoice", "revision_history", "customer_communication", "external_accounting_sync_reversal"],
            "lineage_preserved": true,
            "original_and_replacement_deduplicated": true,
            "sync_reversal_visible": true,
            "redacted": true
        });
    }
    if report_key == "adjustment_approval_workflow" {
        return json!({
            "workflow": "adjustment_approval",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/adjustments",
                "GET /api/finance/accounting/invoices/:invoice_id/line-items",
                "GET /api/finance/accounting/credit-memos",
                "GET /api/finance/accounting/periods",
                "GET /api/finance/accounting/invoices/:invoice_id/audit",
                "GET /api/finance/accounting/invoices/export"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "adjustment_queue", "adjustment_history", "audit", "drilldowns"],
            "adjustment_types": ["write_off", "discount", "rebill", "correction", "tax_change", "closed_period_change", "manual_line_item_edit"],
            "approval_states": ["pending_approval", "approved", "rejected", "applied", "closed_period_blocked"],
            "pending_and_rejected_visible": true,
            "audit_evidence_required": true,
            "permissioned": true,
            "redacted": true
        });
    }
    if report_key == "remittance_policy_workflow" {
        return json!({
            "workflow": "remittance_policy",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/remittance-policy",
                "GET /api/finance/accounting/statements/:statement_id",
                "GET /api/finance/accounting/statements/:statement_id/download",
                "GET /api/finance/accounting/invoices/:invoice_id/pdf",
                "GET /api/finance/accounting/invoices/export",
                "GET /api/finance/accounting/payments"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "pdfs", "statements", "portal_reports", "drilldowns"],
            "instruction_types": ["ach", "wire", "check", "lockbox", "remittance_email", "masked_bank_detail"],
            "approved_visibility_rules": true,
            "unmasked_bank_data_exportable": false,
            "bank_details_masked": true,
            "permissioned": true,
            "redacted": true
        });
    }
    if report_key == "customer_billing_profile_workflow" {
        return json!({
            "workflow": "customer_billing_profile",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/customers/:customer_id/billing-profile",
                "GET /api/finance/accounting/billing-readiness",
                "GET /api/finance/accounting/loads/:load_id/billing-readiness",
                "GET /api/finance/accounting/invoices",
                "GET /api/finance/accounting/invoices/:invoice_id/documents"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "billing_readiness", "data_quality", "customer", "drilldowns"],
            "profile_fields": ["customer_terms", "billing_contact", "delivery_method", "invoice_format", "po_requirements", "required_documents", "dispute_contact", "credit_hold", "portal_visibility"],
            "blocker_states": ["missing_terms", "missing_billing_contact", "invalid_delivery_method", "po_required_missing", "required_documents_missing", "credit_hold_active"],
            "explains_invoice_blockers": true,
            "customer_specific_requirements": true,
            "permissioned_contacts": true,
            "redacted": true
        });
    }
    if report_key == "invoice_numbering_workflow" {
        return json!({
            "workflow": "invoice_numbering",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/invoice-numbering-policy",
                "GET /api/finance/accounting/invoices",
                "POST /api/finance/accounting/invoices/duplicate-check",
                "GET /api/finance/accounting/invoices/:invoice_id/audit",
                "GET /api/finance/accounting/invoices/export"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "data_quality", "audit", "drilldowns"],
            "policy_fields": ["prefix", "gaps", "manual_overrides", "collision_handling", "voided_invoice_behavior", "external_numbering", "audit_state"],
            "exception_states": ["gap_detected", "manual_override", "collision_blocked", "voided_number_retained", "external_number_pending", "external_number_conflict"],
            "cross_company_sequence_hidden": true,
            "permissioned": true,
            "redacted": true,
            "auditable": true
        });
    }
    if report_key == "gl_mapping_workflow" {
        return json!({
            "workflow": "gl_mapping",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/gl-mapping",
                "GET /api/finance/accounting/invoices/:invoice_id/line-items",
                "GET /api/finance/accounting/credit-memos",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/invoices/export",
                "GET /api/finance/accounting/sync/reconciliation"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "sync", "drilldowns"],
            "dimensions": ["gl_account", "department", "cost_center", "entity", "location", "product_service_code", "external_accounting_code"],
            "mapped_records": ["invoice_line_items", "adjustments", "credits", "payments", "write_offs"],
            "permissioned": true,
            "redacted": true,
            "reconciles_to_exported_accounting_data": true,
            "export_governed": true
        });
    }
    if report_key == "revenue_recognition_workflow" {
        return json!({
            "workflow": "revenue_recognition",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/revenue-recognition-policy",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/invoices",
                "GET /api/finance/accounting/billing-readiness",
                "GET /api/finance/accounting/periods",
                "GET /api/finance/accounting/invoices/:invoice_id/audit"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "ar", "revenue", "invoice", "closeout", "drilldowns"],
            "date_basis_fields": ["invoice_date", "service_date", "ship_date", "delivery_date", "closeout_date", "accounting_period"],
            "period_policy_visible": true,
            "accrual_boundary_visible": true,
            "closed_period_behavior_consistent": true,
            "historical_rerun_context_preserved": true,
            "silent_period_reassignment_blocked": true,
            "auditable": true
        });
    }
    if report_key == "currency_policy_workflow" {
        return json!({
            "workflow": "currency_policy",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/currency-policy",
                "GET /api/finance/accounting/invoices",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/statements/:statement_id",
                "GET /api/finance/accounting/invoices/:invoice_id/pdf",
                "GET /api/finance/accounting/invoices/:invoice_id/sync",
                "GET /api/finance/accounting/sync/reconciliation"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "pdfs", "statements", "sync", "drilldowns"],
            "states": [
                "usd_only",
                "multi_currency_supported",
                "unsupported_currency",
                "mixed_currency_blocked",
                "fx_snapshot_required",
                "fx_source_missing",
                "historical_rate_snapshot_required"
            ],
            "fx_metadata": ["source", "timestamp", "conversion_policy", "rounding_policy", "historical_rate_snapshot"],
            "silent_mixing_blocked": true,
            "unsupported_currency_fail_closed": true,
            "export_safe": true,
            "auditable": true
        });
    }
    if report_key == "tax_fee_governance_workflow" {
        return json!({
            "workflow": "tax_fee_governance",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/tax-fee-policy",
                "GET /api/finance/accounting/invoices/:invoice_id/line-items",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/aging",
                "GET /api/finance/accounting/statements/:statement_id",
                "GET /api/finance/accounting/invoices/:invoice_id/pdf",
                "GET /api/finance/accounting/invoices/:invoice_id/sync"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "pdfs", "statements", "drilldowns"],
            "states": [
                "unsupported",
                "exempt",
                "taxable",
                "fee_included",
                "fee_excluded",
                "jurisdiction_required",
                "ambiguous_fail_closed"
            ],
            "fail_closed": ["unsupported", "ambiguous_fail_closed"],
            "partial_or_ambiguous_totals_blocked": true,
            "exemption_state_preserved": true,
            "jurisdiction_state_preserved": true,
            "redacted": true
        });
    }
    if report_key == "customer_statement_workflow" {
        return json!({
            "workflow": "customer_statement",
            "browser_route": "/reporting",
            "related_routes": [
                "POST /api/finance/accounting/statements",
                "GET /api/finance/accounting/statements/:statement_id",
                "GET /api/finance/accounting/statements/:statement_id/download",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/aging",
                "GET /api/finance/accounting/payments",
                "GET /api/finance/accounting/disputes"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "pdf_download", "drilldowns"],
            "reconciles_to_ar_totals": true,
            "retention_rules": true,
            "permissioned": true,
            "redacted": true
        });
    }
    if report_key == "collections_cadence_workflow" {
        return json!({
            "workflow": "collections_cadence",
            "browser_route": "/reporting",
            "related_routes": [
                "GET /api/finance/accounting/collections",
                "GET /api/finance/accounting/customers/:customer_id/collections",
                "GET /api/finance/accounting/ar",
                "GET /api/finance/accounting/aging"
            ],
            "visibility": ["catalog", "run_snapshot", "exports", "ar", "aging", "customer", "overdue_reports", "drilldowns"],
            "automated_reminder_stages": true,
            "templates": true,
            "promised_pay_tracking": true,
            "escalation": true,
            "pause_rules": true,
            "customer_contact_history": true,
            "permissioned_notes": true,
            "redacted": true
        });
    }
    if report_key != "credit_memo_workflow" {
        return json!({"workflow": "standard_finance_report"});
    }
    json!({
        "workflow": "credit_memo",
        "browser_route": "/reporting",
        "related_routes": [
            "GET /api/finance/accounting/credit-memos",
            "POST /api/finance/accounting/credit-memos",
            "POST /api/finance/accounting/credit-memos/:credit_memo_id/approve",
            "POST /api/finance/accounting/credit-memos/:credit_memo_id/apply",
            "POST /api/finance/accounting/credit-memos/:credit_memo_id/void",
            "GET /api/finance/accounting/credit-memos/:credit_memo_id/audit",
            "GET /api/finance/accounting/aging",
            "GET /api/finance/accounting/payments",
            "GET /api/finance/accounting/disputes"
        ],
        "visibility": ["catalog", "run_snapshot", "exports", "drilldowns"],
        "closed_period_control": true,
        "permissioned": true,
        "redacted": true
    })
}

async fn fetch_report_runs_page(
    db: &sqlx::PgPool,
    company: &str,
    report_key: Option<&str>,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<ReportRunPage, sqlx::Error> {
    let page_size = limit.clamp(1, MAX_RUN_HISTORY_LIMIT);
    let rows = sqlx::query_as::<_, ReportRunRow>(
        r#"
        select id, report_key, report_title, status, date_from, date_to, filters,
               result_snapshot, row_count, redaction_state, export_formats,
               export_ready, error_code, request_hash, queued_at, started_at, created_at,
               completed_at, failed_at, expires_at, failure_code,
               failure_message_redacted, created_by_user_id, cancelled_by_user_id,
               retention_class, purge_eligible_after, legal_hold_active, legal_hold_reason,
               legal_hold_placed_at, legal_hold_placed_by_user_id,
               legal_hold_released_at, legal_hold_released_by_user_id,
               expired_by_policy
        from finance_report_runs
        where company_name = $1
          and ($2::text is null or report_key = $2)
          and ($3::text is null or status = $3)
        order by created_at desc, id
        limit $4 offset $5
        "#,
    )
    .bind(company)
    .bind(report_key)
    .bind(status)
    .bind(page_size + 1)
    .bind(offset)
    .fetch_all(db)
    .await?;
    Ok(page_from_rows(rows, page_size, offset))
}

async fn fetch_run(
    db: &sqlx::PgPool,
    company: &str,
    run_id: Uuid,
) -> Result<Option<ReportRunRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRunRow>(
        r#"
        select id, report_key, report_title, status, date_from, date_to, filters,
               result_snapshot, row_count, redaction_state, export_formats,
               export_ready, error_code, request_hash, queued_at, started_at, created_at,
               completed_at, failed_at, expires_at, failure_code,
               failure_message_redacted, created_by_user_id, cancelled_by_user_id,
               retention_class, purge_eligible_after, legal_hold_active, legal_hold_reason,
               legal_hold_placed_at, legal_hold_placed_by_user_id,
               legal_hold_released_at, legal_hold_released_by_user_id,
               expired_by_policy
        from finance_report_runs
        where company_name = $1 and id = $2
        limit 1
        "#,
    )
    .bind(company)
    .bind(run_id)
    .fetch_optional(db)
    .await
}

async fn fetch_idempotent_run(
    db: &sqlx::PgPool,
    company: &str,
    report_key: &str,
    idempotency_key: &str,
) -> Result<Option<ReportRunRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRunRow>(
        r#"
        select id, report_key, report_title, status, date_from, date_to, filters,
               result_snapshot, row_count, redaction_state, export_formats,
               export_ready, error_code, request_hash, queued_at, started_at, created_at,
               completed_at, failed_at, expires_at, failure_code,
               failure_message_redacted, created_by_user_id, cancelled_by_user_id,
               retention_class, purge_eligible_after, legal_hold_active, legal_hold_reason,
               legal_hold_placed_at, legal_hold_placed_by_user_id,
               legal_hold_released_at, legal_hold_released_by_user_id,
               expired_by_policy
        from finance_report_runs
        where company_name = $1 and report_key = $2 and idempotency_key = $3
        limit 1
        "#,
    )
    .bind(company)
    .bind(report_key)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await
}

fn parse_run_history_query(
    limit: Option<i64>,
    cursor: Option<&str>,
    status: Option<&str>,
) -> Result<RunHistoryParams, &'static str> {
    let limit = match limit {
        Some(value) if value <= 0 => return Err("finance_report_limit_invalid"),
        Some(value) => value.min(MAX_RUN_HISTORY_LIMIT),
        None => DEFAULT_RUN_HISTORY_LIMIT,
    };
    let offset = match cursor.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value
            .parse::<i64>()
            .ok()
            .filter(|parsed| *parsed >= 0)
            .ok_or("finance_report_cursor_invalid")?,
        None => 0,
    };
    let status = match status.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if report_run_status_is_valid(value) => Some(value.to_string()),
        Some(_) => return Err("finance_report_status_invalid"),
        None => None,
    };

    Ok(RunHistoryParams {
        limit,
        offset,
        status,
    })
}

fn page_from_rows(mut rows: Vec<ReportRunRow>, limit: i64, offset: i64) -> ReportRunPage {
    let has_more = rows.len() > limit as usize;
    if has_more {
        rows.truncate(limit as usize);
    }
    ReportRunPage {
        runs: rows,
        next_cursor: has_more.then(|| (offset + limit).to_string()),
    }
}

fn report_run_status_is_valid(status: &str) -> bool {
    matches!(
        status,
        "queued" | "running" | "canceling" | "completed" | "failed" | "timed_out" | "expired" | "cancelled"
    )
}

fn report_run_json(run: &ReportRunRow, can_view_restricted: bool) -> Value {
    let snapshot = result_snapshot_for_access(&run.result_snapshot, can_view_restricted);
    let filters = filters_for_access(&run.filters, can_view_restricted);
    let redacted_fields = redacted_fields_for_access(can_view_restricted);
    let purge_blockers =
        finance_report_run_purge_blockers(run.legal_hold_active, run.purge_eligible_after, Utc::now());
    json!({
        "run_id": run.id,
        "report_key": run.report_key.clone(),
        "report_title": run.report_title,
        "status": run.status,
        "date_from": run.date_from,
        "date_to": run.date_to,
        "filters": filters,
        "result_snapshot": snapshot,
        "row_count": run.row_count,
        "redaction_state": if can_view_restricted { run.redaction_state.clone() } else { "financial_restricted".to_string() },
        "redacted_fields": redacted_fields,
        "export_formats": run.export_formats,
        "export_ready": run.export_ready,
        "error_code": run.error_code,
        "progress": report_run_progress_json(run),
        "export_review": export_review_policy_json(run),
        "trust": report_run_trust_json(run),
        "freshness": report_run_freshness_json(run),
        "support_id": report_support_id(run),
        "recovery": report_run_recovery_json(run),
        "lifecycle": {
            "queued_at": run.queued_at,
            "started_at": run.started_at,
            "completed_at": run.completed_at,
            "failed_at": run.failed_at,
            "expires_at": run.expires_at,
            "cancelled_by_user_id": run.cancelled_by_user_id,
            "expired_by_policy": run.expired_by_policy,
            "retention_class": run.retention_class,
            "purge_eligible_after": run.purge_eligible_after,
            "purge_eligible": purge_blockers.is_empty(),
            "purge_blockers": purge_blockers,
            "legal_hold": {
                "active": run.legal_hold_active,
                "reason": run.legal_hold_reason,
                "placed_at": run.legal_hold_placed_at,
                "placed_by_user_id": run.legal_hold_placed_by_user_id,
                "released_at": run.legal_hold_released_at,
                "released_by_user_id": run.legal_hold_released_by_user_id
            },
            "cancellation_supported": matches!(run.status.as_str(), "queued" | "running"),
            "cancellation_state": report_run_cancellation_state(run)
        },
        "failure": {
            "failure_code": run.failure_code.clone().or_else(|| run.error_code.clone()),
            "failure_message_redacted": run.failure_message_redacted
        },
        "export_metadata": {
            "redaction_state": if can_view_restricted { run.redaction_state.clone() } else { "financial_restricted".to_string() },
            "redacted_fields": redacted_fields_for_access(can_view_restricted)
        },
        "created_by_user_id": run.created_by_user_id,
        "created_at": run.created_at,
        "completed_at": run.completed_at
    })
}

fn report_run_has_failure(run: &ReportRunRow) -> bool {
    matches!(run.status.as_str(), "failed" | "timed_out" | "cancelled") || run.failure_code.is_some()
}

fn report_run_retry_allowed(run: &ReportRunRow) -> bool {
    matches!(run.status.as_str(), "failed" | "timed_out" | "cancelled")
        || run.failure_code.as_deref().is_some_and(|code| code != "cancelled_by_user")
}

fn report_support_id(run: &ReportRunRow) -> String {
    let run_token: String = run.id.simple().to_string().chars().take(12).collect();
    let correlation_token = run
        .correlation_id
        .as_deref()
        .map(|value| {
            value
                .chars()
                .filter(|character| character.is_ascii_alphanumeric())
                .take(12)
                .collect::<String>()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "noctx".to_string());
    format!("FR-{run_token}-{correlation_token}")
}

fn report_run_recovery_json(run: &ReportRunRow) -> Value {
    let has_failure = report_run_has_failure(run);
    json!({
        "visible": has_failure,
        "support_id": report_support_id(run),
        "retry_allowed": report_run_retry_allowed(run),
        "rerun_allowed": has_failure || matches!(run.status.as_str(), "completed" | "expired"),
        "edit_filters_allowed": true,
        "idempotency_required": true,
        "retry_route": format!("/api/finance/reports/runs/{}/retry", run.id),
        "rerun_route": format!("/api/finance/reports/runs/{}/rerun", run.id),
        "error_summary_route": format!("/api/finance/reports/runs/{}/error-summary", run.id),
        "contact_support_context": "Share only the support ID and safe error summary; do not paste raw exports, SQL, stack traces, credentials, tokens, cookies, or restricted finance values.",
        "safe_next_actions": [
            "Retry the failed run once the upstream condition is corrected.",
            "Rerun with the same filters when the original request should be reproduced.",
            "Edit filters when date range, required filters, or source freshness likely caused the failure.",
            "Download the safe error summary before opening a support case."
        ]
    })
}

fn report_run_error_summary_json(run: &ReportRunRow) -> Value {
    json!({
        "run_id": run.id,
        "report_key": run.report_key.clone(),
        "report_title": run.report_title.clone(),
        "status": run.status.clone(),
        "failure_code": run.failure_code.clone().or_else(|| run.error_code.clone()),
        "failure_message": run.failure_message_redacted.clone().unwrap_or_else(|| "Report failed safely; detailed diagnostics are retained in audit evidence.".to_string()),
        "support_id": report_support_id(run),
        "correlation_state": if run.correlation_id.is_some() { "audit_correlated" } else { "audit_record_only" },
        "audit_route": format!("/api/finance/reports/runs/{}/audit", run.id),
        "retry_route": format!("/api/finance/reports/runs/{}/retry", run.id),
        "rerun_route": format!("/api/finance/reports/runs/{}/rerun", run.id),
        "redaction_state": "operator_safe",
        "safe_next_actions": report_run_recovery_json(run)["safe_next_actions"].clone(),
        "excludes": [
            "raw SQL",
            "stack traces",
            "provider payloads",
            "credentials",
            "tokens",
            "cookies",
            "restricted finance values"
        ]
    })
}

fn report_crosses_incomplete_source_boundary(date_to: NaiveDate) -> bool {
    date_to > Utc::now().date_naive()
}

fn report_accounting_closed_through(today: NaiveDate) -> NaiveDate {
    let first_day_of_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    first_day_of_month.pred_opt().unwrap_or(first_day_of_month)
}

fn report_period_status(date_from: NaiveDate, date_to: NaiveDate, closed_through: NaiveDate) -> &'static str {
    if date_to <= closed_through {
        "closed_period"
    } else if date_from <= closed_through {
        "crosses_closed_period_boundary"
    } else {
        "open_period"
    }
}

fn report_freshness_policy_json(
    date_from: NaiveDate,
    date_to: NaiveDate,
    as_of_timestamp: chrono::DateTime<Utc>,
) -> Value {
    let today = as_of_timestamp.date_naive();
    let closed_through = report_accounting_closed_through(today);
    let source_refresh_timestamp = as_of_timestamp;
    let period_status = report_period_status(date_from, date_to, closed_through);
    let incomplete_source_boundary = date_to > today;
    json!({
        "accounting_cutoff": closed_through,
        "timezone": REPORTING_TIMEZONE,
        "as_of_timestamp": as_of_timestamp,
        "source_refresh_timestamp": source_refresh_timestamp,
        "closed_period_status": period_status,
        "period_lock_rules": {
            "closed_through": closed_through,
            "closed_periods_locked": true,
            "future_source_dates_blocked": true,
            "cross_closed_open_boundary": period_status == "crosses_closed_period_boundary"
        },
        "incomplete_source_boundary": incomplete_source_boundary,
        "warnings": if period_status == "crosses_closed_period_boundary" {
            vec!["report_range_crosses_closed_and_open_periods"]
        } else {
            Vec::<&str>::new()
        }
    })
}

fn report_run_freshness_json(run: &ReportRunRow) -> Value {
    run.result_snapshot
        .get("freshness")
        .cloned()
        .unwrap_or_else(|| {
            report_freshness_policy_json(
                run.date_from,
                run.date_to,
                run.completed_at.unwrap_or(run.created_at),
            )
        })
}

fn report_run_progress_json(run: &ReportRunRow) -> Value {
    let state = if run.failure_code.as_deref() == Some("finance_report_timeout") || run.status == "timed_out" {
        "timed_out"
    } else {
        match run.status.as_str() {
            "queued" => "queued",
            "running" => "running",
            "canceling" => "canceling",
            "cancelled" => "canceled",
            "failed" => "failed",
            "completed" => "complete",
            "expired" => "expired",
            _ => "unknown",
        }
    };
    let percent = match state {
        "queued" => 5,
        "running" => 45,
        "canceling" => 75,
        "complete" => 100,
        "failed" | "timed_out" | "canceled" | "expired" => 100,
        _ => 0,
    };
    let detail = match state {
        "queued" => "Queued for reporting worker",
        "running" => "Report is running with safe progress polling",
        "canceling" => "Cancellation requested",
        "complete" => "Report completed",
        "failed" => "Report failed safely",
        "timed_out" => "Report timed out safely",
        "canceled" => "Report was canceled",
        "expired" => "Report export window expired",
        _ => "Report state unavailable",
    };
    json!({
        "state": state,
        "percent": percent,
        "detail": detail,
        "poll_after_ms": if matches!(state, "queued" | "running" | "canceling") { 5000 } else { 0 },
        "safe": true
    })
}

fn report_run_cancellation_state(run: &ReportRunRow) -> &'static str {
    match run.status.as_str() {
        "queued" | "running" => "available",
        "canceling" => "canceling",
        "cancelled" => "canceled",
        "completed" => "not_available_completed",
        "failed" => "not_available_failed",
        "expired" => "not_available_expired",
        _ => "not_available",
    }
}

fn report_run_trust_json(run: &ReportRunRow) -> Value {
    let stale = run
        .completed_at
        .map(|value| Utc::now().signed_duration_since(value).num_hours() > 24)
        .unwrap_or(true);
    let partial = run.error_code.is_some() || run.failure_code.is_some();
    let confidence_state = if run.status == "failed" {
        "suspect"
    } else if partial {
        "partial"
    } else if stale {
        "stale"
    } else {
        "fresh"
    };
    json!({
        "last_reconciled_at": run.completed_at,
        "source_freshness": if stale { "stale" } else { "fresh" },
        "row_count": run.row_count,
        "variance_warnings": if partial { vec!["partial_source_availability"] } else { Vec::<&str>::new() },
        "source_cutoff": run.completed_at,
        "confidence_state": confidence_state,
        "support_safe_details": "Trust details are summarized without SQL, stack traces, or provider payloads"
    })
}

fn report_run_audit_timeline_json(run: &ReportRunRow) -> Vec<Value> {
    let mut events = Vec::new();
    events.push(report_audit_event_json(
        "run_created",
        "Report run created",
        run.created_at,
        run.created_by_user_id,
        "POST /api/finance/reports/:report_key/run",
        run.correlation_id.as_deref(),
        "Run request accepted with company scope and filters redacted",
    ));
    if let Some(started_at) = run.started_at {
        events.push(report_audit_event_json(
            "report_executed",
            "Report executed",
            started_at,
            run.created_by_user_id,
            "POST /api/finance/reports/:report_key/run",
            run.correlation_id.as_deref(),
            "Report execution started",
        ));
    }
    if let Some(completed_at) = run.completed_at {
        events.push(report_audit_event_json(
            "export_generated",
            "Export generated",
            completed_at,
            run.created_by_user_id,
            "GET /api/finance/reports/runs/:run_id/export",
            run.correlation_id.as_deref(),
            if run.export_ready { "Export-ready snapshot available" } else { "Export not available" },
        ));
    }
    if let Some(cancelled_by) = run.cancelled_by_user_id {
        events.push(report_audit_event_json(
            "canceled",
            "Report canceled",
            run.completed_at.unwrap_or(run.updated_at),
            Some(cancelled_by),
            "POST /api/finance/reports/runs/:run_id/cancel",
            run.correlation_id.as_deref(),
            "Cancellation recorded",
        ));
    }
    if run.failure_code.is_some() || run.status == "failed" {
        events.push(report_audit_event_json(
            "failed",
            "Report failed",
            run.failed_at.or(run.completed_at).unwrap_or(run.updated_at),
            run.created_by_user_id,
            "GET /api/finance/reports/runs/:run_id",
            run.correlation_id.as_deref(),
            run.failure_code.as_deref().unwrap_or("Report failed safely"),
        ));
    }
    if run.legal_hold_active {
        events.push(report_audit_event_json(
            "retained",
            "Report retained",
            run.legal_hold_placed_at.unwrap_or(run.updated_at),
            run.legal_hold_placed_by_user_id,
            "retention policy",
            run.correlation_id.as_deref(),
            "Legal hold or retention policy active",
        ));
    }
    if run.expired_by_policy {
        events.push(report_audit_event_json(
            "expired",
            "Report expired",
            run.expires_at.unwrap_or(run.updated_at),
            run.created_by_user_id,
            "retention policy",
            run.correlation_id.as_deref(),
            "Export expired by policy",
        ));
    }
    events
}

fn report_audit_event_json(
    event_key: &str,
    label: &str,
    timestamp: chrono::DateTime<Utc>,
    actor_user_id: Option<Uuid>,
    route: &str,
    correlation_id: Option<&str>,
    safe_reason: &str,
) -> Value {
    json!({
        "event_key": event_key,
        "label": label,
        "timestamp": timestamp,
        "actor_user_id": actor_user_id,
        "route": route,
        "correlation_id": correlation_id,
        "safe_reason": safe_reason,
        "redacted": true
    })
}

fn export_review_policy_json(run: &ReportRunRow) -> Value {
    let risks = export_review_risk_reasons(run, 0);
    let stored = export_review_value(run);
    json!({
        "required": !risks.is_empty(),
        "risk_reasons": risks,
        "status": stored
            .and_then(|review| review.get("status"))
            .and_then(Value::as_str)
            .unwrap_or(if export_review_risk_reasons(run, 0).is_empty() { "not_required" } else { "missing" }),
        "review": stored,
        "approved": export_review_approved(run),
        "rejected": export_review_rejected(run),
    })
}

fn export_review_value(run: &ReportRunRow) -> Option<&Value> {
    run.result_snapshot
        .get("export_review")
        .filter(|value| value.is_object())
}

fn export_review_required(run: &ReportRunRow) -> bool {
    !export_review_risk_reasons(run, 0).is_empty()
}

fn export_review_approved(run: &ReportRunRow) -> bool {
    export_review_value(run)
        .and_then(|review| review.get("status"))
        .and_then(Value::as_str)
        == Some("approved")
}

fn export_review_rejected(run: &ReportRunRow) -> bool {
    export_review_value(run)
        .and_then(|review| review.get("status"))
        .and_then(Value::as_str)
        == Some("rejected")
}

fn export_review_risk_reasons(run: &ReportRunRow, external_recipients_count: usize) -> Vec<String> {
    let mut reasons = Vec::new();
    if report_requires_restricted_permission(&run.report_key) {
        reasons.push("restricted_fields".to_string());
    }
    if run.row_count >= 1000 {
        reasons.push("large_row_count".to_string());
    }
    if matches!(
        run.report_key.as_str(),
        "margin_summary" | "fuel_ifta" | "document_billing" | "audit_activity"
    ) {
        reasons.push("cross_functional_dataset".to_string());
    }
    if external_recipients_count > 0 {
        reasons.push("external_recipients".to_string());
    }
    reasons.sort();
    reasons.dedup();
    reasons
}

fn export_review_json(
    review_id: Uuid,
    status: &'static str,
    required: bool,
    risk_reasons: Vec<String>,
    requested_by_user_id: Option<Uuid>,
    reviewer_user_id: Option<Uuid>,
    request_reason: Option<&str>,
    decision: Option<&str>,
    decision_reason: Option<&str>,
    external_recipients_count: usize,
) -> Value {
    json!({
        "review_id": review_id,
        "status": status,
        "required": required,
        "risk_reasons": risk_reasons,
        "requested_by_user_id": requested_by_user_id,
        "requested_at": Utc::now(),
        "request_reason": request_reason.unwrap_or("Sensitive export review requested"),
        "reviewer_user_id": reviewer_user_id,
        "decision": decision,
        "decision_reason": decision_reason,
        "decided_at": Value::Null,
        "external_recipients_count": external_recipients_count,
    })
}

async fn update_run_export_review(
    db: &sqlx::PgPool,
    company: &str,
    run_id: Uuid,
    review: &Value,
) -> Option<ReportRunRow> {
    let mut snapshot = fetch_run(db, company, run_id).await.ok().flatten()?.result_snapshot;
    if !snapshot.is_object() {
        snapshot = json!({});
    }
    snapshot["export_review"] = review.clone();
    sqlx::query_as::<_, ReportRunRow>(
        r#"
        update finance_report_runs
        set result_snapshot = $3::jsonb,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, report_key, report_title, status, date_from, date_to, filters,
                  result_snapshot, row_count, redaction_state, export_formats, export_ready,
                  error_code, queued_at, started_at, completed_at, failed_at, expires_at,
                  failure_code, failure_message_redacted, created_by_user_id, cancelled_by_user_id,
                  created_at, updated_at, run_by_user_id, idempotency_key, request_hash,
                  correlation_id, retention_class, purge_eligible_after, legal_hold_active,
                  legal_hold_reason, legal_hold_placed_at, legal_hold_placed_by_user_id,
                  legal_hold_released_at, legal_hold_released_by_user_id, expired_by_policy
        "#,
    )
    .bind(run_id)
    .bind(company)
    .bind(snapshot.to_string())
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
}

fn report_export_file_json(run: &ReportRunRow, can_view_restricted: bool) -> Value {
    let format = run
        .export_formats
        .first()
        .cloned()
        .unwrap_or_else(|| "csv".to_string());
    json!({
        "export_id": run.id,
        "run_id": run.id,
        "report_key": run.report_key,
        "report_title": run.report_title,
        "format": format,
        "file_size_bytes": export_body(run, &format, can_view_restricted).len(),
        "generated_at": run.completed_at.or(Some(run.created_at)),
        "expires_at": run.expires_at,
        "generated_by_user_id": run.created_by_user_id,
        "redaction_state": export_redaction_state(run, can_view_restricted),
        "download_ready": run.export_ready && run.status == "completed",
        "revoked": !run.export_ready && run.expired_by_policy,
        "download_route": format!("/api/finance/reports/exports/{}/download?format={}", run.id, format),
        "revoke_route": format!("/api/finance/reports/exports/{}/revoke", run.id),
        "regenerate_route": format!("/api/finance/reports/exports/{}/regenerate", run.id),
    })
}

fn result_snapshot_for_access(snapshot: &Value, can_view_restricted: bool) -> Value {
    let mut snapshot = snapshot.clone();
    if !can_view_restricted {
        redact_snapshot(&mut snapshot);
    }
    snapshot
}

fn filters_for_access(filters: &Value, can_view_restricted: bool) -> Value {
    if can_view_restricted || filters.as_object().is_some_and(|object| object.is_empty()) {
        return filters.clone();
    }
    json!({
        "redacted": true,
        "redacted_fields": ["filters"]
    })
}

fn redacted_fields_for_access(can_view_restricted: bool) -> Vec<&'static str> {
    if can_view_restricted {
        Vec::new()
    } else {
        REPORT_REDACTED_FIELDS.to_vec()
    }
}

fn redact_snapshot(snapshot: &mut Value) {
    if let Some(rows) = snapshot.get_mut("rows").and_then(Value::as_array_mut) {
        for row in rows {
            if let Some(object) = row.as_object_mut() {
                redact_report_object(object);
                object.insert(
                    "redaction_state".to_string(),
                    Value::String("financial_restricted".to_string()),
                );
            }
        }
    }
}

fn redact_report_object(object: &mut serde_json::Map<String, Value>) {
    for field in REPORT_REDACTED_FIELDS
        .iter()
        .copied()
        .filter(|field| *field != "filters")
    {
        object.insert(field.to_string(), Value::Null);
    }
}

fn export_format_supported(run: &ReportRunRow, format: &str) -> bool {
    export_content_type(format).is_some()
        && run.export_formats.iter().any(|supported| supported == format)
}

fn export_content_type(format: &str) -> Option<&'static str> {
    match format {
        "csv" => Some("text/csv; charset=utf-8"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "pdf" => Some("application/pdf"),
        _ => None,
    }
}

fn export_file_extension(format: &str) -> Option<&'static str> {
    match format {
        "csv" => Some("csv"),
        "xlsx" => Some("xlsx"),
        "pdf" => Some("pdf"),
        _ => None,
    }
}

fn export_content_disposition(run: &ReportRunRow, format: &str) -> String {
    let extension = export_file_extension(format).unwrap_or("csv");
    format!(
        "attachment; filename=\"finance-report-{}-{}.{}\"",
        safe_export_token(&run.report_key),
        run.id,
        extension
    )
}

fn export_redaction_state(run: &ReportRunRow, can_view_restricted: bool) -> String {
    if can_view_restricted {
        run.redaction_state.clone()
    } else {
        "financial_restricted".to_string()
    }
}

fn export_audit_filters(
    run: &ReportRunRow,
    format: &str,
    redaction_state: &str,
    user: &AuthUser,
    company: &str,
    correlation_id: Option<&str>,
    outcome: &str,
) -> Value {
    json!({
        "report_key": run.report_key,
        "run_id": run.id,
        "format": format,
        "row_count": run.row_count,
        "redaction_state": redaction_state,
        "actor_user_id": user.id,
        "company_scope": company,
        "correlation_id": correlation_id,
        "outcome": outcome
    })
}

fn safe_export_token(value: &str) -> String {
    let token = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect::<String>();
    token.trim_matches('-').to_string()
}

fn export_body(run: &ReportRunRow, format: &str, can_view_restricted: bool) -> Vec<u8> {
    if format == "pdf" {
        return pdf_export_body(run, can_view_restricted).into_bytes();
    }
    if format == "xlsx" {
        return xlsx_export_body(run, can_view_restricted);
    }
    let snapshot = result_snapshot_for_access(&run.result_snapshot, can_view_restricted);
    let redacted_fields = redacted_fields_for_access(can_view_restricted);

    let mut csv = format!(
        "Report Run ID,{}\nReport Key,{}\nRedaction State,{}\nRedacted Fields,{}\nLabel,Loads,Documents,Audit Events,Revenue,Cost,Margin,Margin Percent,Redaction\n",
        run.id,
        csv_cell(&run.report_key),
        export_redaction_state(run, can_view_restricted),
        csv_cell(&redacted_fields.join("|")),
    );
    if let Some(rows) = snapshot.get("rows").and_then(Value::as_array) {
        for row in rows {
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}\n",
                csv_cell(row["label"].as_str().unwrap_or_default()),
                row["load_count"].as_i64().unwrap_or_default(),
                row["document_count"].as_i64().unwrap_or_default(),
                row["audit_event_count"].as_i64().unwrap_or_default(),
                cell_or_redacted(&row["revenue_amount"]),
                cell_or_redacted(&row["cost_amount"]),
                cell_or_redacted(&row["margin_amount"]),
                cell_or_redacted(&row["margin_percent"]),
                row["redaction_state"]
                    .as_str()
                    .unwrap_or("financial_restricted")
            ));
        }
    }
    csv.into_bytes()
}

fn pdf_export_body(run: &ReportRunRow, can_view_restricted: bool) -> String {
    let snapshot = result_snapshot_for_access(&run.result_snapshot, can_view_restricted);
    let redacted_fields = redacted_fields_for_access(can_view_restricted);
    let generated_at = run
        .completed_at
        .unwrap_or(run.created_at)
        .to_rfc3339();
    let filters_summary = export_pdf_safe_text(&reporting_filters_summary_for_export(&run.filters, can_view_restricted));
    let redaction_state = export_redaction_state(run, can_view_restricted);
    let mut lines = vec![
        "SABER TMS".to_string(),
        format!("Report: {}", export_pdf_safe_text(&run.report_title)),
        format!("Report key: {}", export_pdf_safe_text(&run.report_key)),
        format!("Run ID: {}", run.id),
        format!("Date range: {} to {}", run.date_from, run.date_to),
        format!("Generated: {generated_at}"),
        "Actor/company: recorded in audit evidence".to_string(),
        format!("Filters: {filters_summary}"),
        format!("Redaction: {redaction_state}"),
        format!("Redacted fields: {}", export_pdf_safe_text(&redacted_fields.join("|"))),
        "Print QA: header, footer, page number, repeated table headings, totals, and redaction state included.".to_string(),
        "Label | Loads | Documents | Audit Events | Revenue | Cost | Margin | Redaction".to_string(),
    ];
    let mut total_loads = 0_i64;
    let mut total_documents = 0_i64;
    let mut total_audit_events = 0_i64;
    if let Some(rows) = snapshot.get("rows").and_then(Value::as_array) {
        for row in rows {
            total_loads += row["load_count"].as_i64().unwrap_or_default();
            total_documents += row["document_count"].as_i64().unwrap_or_default();
            total_audit_events += row["audit_event_count"].as_i64().unwrap_or_default();
            lines.push(format!(
                "{} | {} | {} | {} | {} | {} | {} | {}",
                export_pdf_safe_text(row["label"].as_str().unwrap_or_default()),
                row["load_count"].as_i64().unwrap_or_default(),
                row["document_count"].as_i64().unwrap_or_default(),
                row["audit_event_count"].as_i64().unwrap_or_default(),
                export_pdf_safe_text(&pdf_cell_or_redacted(&row["revenue_amount"])),
                export_pdf_safe_text(&pdf_cell_or_redacted(&row["cost_amount"])),
                export_pdf_safe_text(&pdf_cell_or_redacted(&row["margin_amount"])),
                export_pdf_safe_text(row["redaction_state"].as_str().unwrap_or("financial_restricted")),
            ));
        }
    }
    lines.push(format!(
        "Totals | {} | {} | {} | page 1 of 1",
        total_loads, total_documents, total_audit_events
    ));
    lines.push("Footer: Saber TMS finance report export | Page 1 of 1".to_string());

    let mut content = String::from("BT\n/F1 10 Tf\n50 760 Td\n");
    for (index, line) in lines.iter().take(36).enumerate() {
        if index > 0 {
            content.push_str("0 -18 Td\n");
        }
        content.push_str(&format!("({}) Tj\n", pdf_escape(line)));
    }
    content.push_str("ET\n");
    let content_length = content.as_bytes().len();
    let objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        format!("<< /Length {content_length} >>\nstream\n{content}endstream"),
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.as_bytes().len());
        pdf.push_str(&format!("{} 0 obj\n{}\nendobj\n", index + 1, object));
    }
    let xref_offset = pdf.as_bytes().len();
    pdf.push_str("xref\n0 6\n0000000000 65535 f \n");
    for offset in offsets {
        pdf.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
    ));
    pdf
}

fn xlsx_export_body(run: &ReportRunRow, can_view_restricted: bool) -> Vec<u8> {
    let snapshot = result_snapshot_for_access(&run.result_snapshot, can_view_restricted);
    let redaction_state = export_redaction_state(run, can_view_restricted);
    let generated_at = run.completed_at.unwrap_or(run.created_at).to_rfc3339();
    let headers = [
        "Label",
        "Loads",
        "Documents",
        "Audit Events",
        "Revenue",
        "Cost",
        "Margin",
        "Margin Percent",
        "Redaction",
    ];
    let mut rows = Vec::<Vec<String>>::new();
    rows.push(headers.iter().map(|value| value.to_string()).collect());
    let mut total_loads = 0_i64;
    let mut total_documents = 0_i64;
    let mut total_audit_events = 0_i64;
    if let Some(snapshot_rows) = snapshot.get("rows").and_then(Value::as_array) {
        for row in snapshot_rows {
            total_loads += row["load_count"].as_i64().unwrap_or_default();
            total_documents += row["document_count"].as_i64().unwrap_or_default();
            total_audit_events += row["audit_event_count"].as_i64().unwrap_or_default();
            rows.push(vec![
                row["label"].as_str().unwrap_or_default().to_string(),
                row["load_count"].as_i64().unwrap_or_default().to_string(),
                row["document_count"].as_i64().unwrap_or_default().to_string(),
                row["audit_event_count"].as_i64().unwrap_or_default().to_string(),
                pdf_cell_or_redacted(&row["revenue_amount"]),
                pdf_cell_or_redacted(&row["cost_amount"]),
                pdf_cell_or_redacted(&row["margin_amount"]),
                pdf_cell_or_redacted(&row["margin_percent"]),
                row["redaction_state"]
                    .as_str()
                    .unwrap_or("financial_restricted")
                    .to_string(),
            ]);
        }
    }
    rows.push(vec![
        "Totals".to_string(),
        total_loads.to_string(),
        total_documents.to_string(),
        total_audit_events.to_string(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        redaction_state.clone(),
    ]);
    let metadata_rows = vec![
        vec!["Report title".to_string(), run.report_title.clone()],
        vec!["Report key".to_string(), run.report_key.clone()],
        vec!["Run id".to_string(), run.id.to_string()],
        vec!["Date range".to_string(), format!("{} to {}", run.date_from, run.date_to)],
        vec!["Generated".to_string(), generated_at],
        vec!["Redaction".to_string(), redaction_state],
        vec![
            "Filters".to_string(),
            reporting_filters_summary_for_export(&run.filters, can_view_restricted),
        ],
    ];
    let files = vec![
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#.as_bytes().to_vec(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>"#.as_bytes().to_vec(),
        ),
        (
            "xl/workbook.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Report" sheetId="1" r:id="rId1"/><sheet name="Metadata" sheetId="2" r:id="rId2"/></sheets></workbook>"#.as_bytes().to_vec(),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#.as_bytes().to_vec(),
        ),
        ("xl/worksheets/sheet1.xml", xlsx_sheet_xml(&rows).into_bytes()),
        ("xl/worksheets/sheet2.xml", xlsx_sheet_xml(&metadata_rows).into_bytes()),
        (
            "docProps/core.xml",
            format!(r#"<?xml version="1.0" encoding="UTF-8"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{}</dc:title><dc:creator>Saber TMS</dc:creator></cp:coreProperties>"#, xml_escape(&run.report_title)).into_bytes(),
        ),
        (
            "docProps/app.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Saber TMS</Application></Properties>"#.as_bytes().to_vec(),
        ),
    ];
    zip_store_files(files)
}

fn xlsx_sheet_xml(rows: &[Vec<String>]) -> String {
    let mut sheet = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#);
    for (row_index, row) in rows.iter().enumerate() {
        let excel_row = row_index + 1;
        sheet.push_str(&format!(r#"<row r="{excel_row}">"#));
        for (column_index, value) in row.iter().enumerate() {
            let cell_ref = format!("{}{}", xlsx_column_name(column_index), excel_row);
            sheet.push_str(&format!(
                r#"<c r="{cell_ref}" t="inlineStr"><is><t>{}</t></is></c>"#,
                xml_escape(value)
            ));
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");
    sheet
}

fn xlsx_column_name(index: usize) -> String {
    let mut number = index + 1;
    let mut name = String::new();
    while number > 0 {
        let remainder = (number - 1) % 26;
        name.insert(0, (b'A' + remainder as u8) as char);
        number = (number - 1) / 26;
    }
    name
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn zip_store_files(files: Vec<(&'static str, Vec<u8>)>) -> Vec<u8> {
    struct CentralDirectoryEntry {
        name: &'static str,
        crc32: u32,
        size: u32,
        offset: u32,
    }
    let mut output = Vec::new();
    let mut central = Vec::<CentralDirectoryEntry>::new();
    for (name, data) in files {
        let offset = output.len() as u32;
        let crc32 = crc32(&data);
        let size = data.len() as u32;
        output.extend_from_slice(&0x04034b50_u32.to_le_bytes());
        output.extend_from_slice(&20_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&crc32.to_le_bytes());
        output.extend_from_slice(&size.to_le_bytes());
        output.extend_from_slice(&size.to_le_bytes());
        output.extend_from_slice(&(name.as_bytes().len() as u16).to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(name.as_bytes());
        output.extend_from_slice(&data);
        central.push(CentralDirectoryEntry {
            name,
            crc32,
            size,
            offset,
        });
    }
    let central_offset = output.len() as u32;
    for entry in &central {
        output.extend_from_slice(&0x02014b50_u32.to_le_bytes());
        output.extend_from_slice(&20_u16.to_le_bytes());
        output.extend_from_slice(&20_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&entry.crc32.to_le_bytes());
        output.extend_from_slice(&entry.size.to_le_bytes());
        output.extend_from_slice(&entry.size.to_le_bytes());
        output.extend_from_slice(&(entry.name.as_bytes().len() as u16).to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0_u32.to_le_bytes());
        output.extend_from_slice(&entry.offset.to_le_bytes());
        output.extend_from_slice(entry.name.as_bytes());
    }
    let central_size = output.len() as u32 - central_offset;
    output.extend_from_slice(&0x06054b50_u32.to_le_bytes());
    output.extend_from_slice(&0_u16.to_le_bytes());
    output.extend_from_slice(&0_u16.to_le_bytes());
    output.extend_from_slice(&(central.len() as u16).to_le_bytes());
    output.extend_from_slice(&(central.len() as u16).to_le_bytes());
    output.extend_from_slice(&central_size.to_le_bytes());
    output.extend_from_slice(&central_offset.to_le_bytes());
    output.extend_from_slice(&0_u16.to_le_bytes());
    output
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            let mask = 0_u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

fn reporting_filters_summary_for_export(filters: &Value, can_view_restricted: bool) -> String {
    if !can_view_restricted && filters.as_object().is_some_and(|object| !object.is_empty()) {
        return "[redacted filters]".to_string();
    }
    filters
        .as_object()
        .map(|object| {
            if object.is_empty() {
                "none".to_string()
            } else {
                object
                    .iter()
                    .take(6)
                    .map(|(key, value)| format!("{key}={}", export_pdf_safe_text(&value.to_string())))
                    .collect::<Vec<_>>()
                    .join("; ")
            }
        })
        .unwrap_or_else(|| "none".to_string())
}

fn pdf_cell_or_redacted(value: &Value) -> String {
    match value {
        Value::Null => "[redacted]".to_string(),
        Value::String(value) => value.clone(),
        value => value.to_string(),
    }
}

fn export_pdf_safe_text(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_control() || *character == '\n')
        .collect::<String>()
}

fn pdf_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

async fn audit_report(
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
            "finance_reporting",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_report_run"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get(IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| value.len() >= 8 && value.len() <= 128)
        .map(str::to_string)
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}

fn request_hash(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}

fn csv_cell(value: &str) -> String {
    let value = formula_safe_csv_value(value);
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

fn formula_safe_csv_value(value: &str) -> String {
    if matches!(value.chars().next(), Some('=') | Some('+') | Some('-') | Some('@')) {
        format!("'{}", value)
    } else {
        value.to_string()
    }
}

fn cell_or_redacted(value: &Value) -> String {
    match value {
        Value::Null => "[redacted]".to_string(),
        Value::String(value) => csv_cell(value),
        value => csv_cell(&value.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report_run_fixture(report_key: &str) -> ReportRunRow {
        ReportRunRow {
            id: Uuid::from_u128(1),
            report_key: report_key.to_string(),
            report_title: "Margin Summary".to_string(),
            status: "completed".to_string(),
            date_from: parse_date("2026-06-01").unwrap(),
            date_to: parse_date("2026-06-30").unwrap(),
            filters: json!({"customer": "Private Customer", "invoice_number": "INV-100"}),
            result_snapshot: json!({"rows":[{"label":"June","load_count":1,"document_count":0,"audit_event_count":0,"revenue_amount":"1000","cost_amount":"750","margin_amount":"250","margin_percent":"25","fuel_amount":"100","ifta_tax_due":"10","redaction_state":"full"}]}),
            row_count: 1,
            redaction_state: "full".to_string(),
            export_formats: vec!["csv".to_string()],
            export_ready: true,
            error_code: None,
            request_hash: Some(request_hash(
                &json!({
                    "report_key": report_key,
                    "request": {
                        "date_from": "2026-06-01",
                        "date_to": "2026-06-30",
                        "filters": {},
                        "format": "csv"
                    }
                })
                .to_string(),
            )),
            queued_at: Some(Utc::now()),
            started_at: Some(Utc::now()),
            created_at: Utc::now(),
            completed_at: Some(Utc::now()),
            failed_at: None,
            expires_at: Some(Utc::now()),
            failure_code: None,
            failure_message_redacted: None,
            created_by_user_id: Some(Uuid::from_u128(2)),
            cancelled_by_user_id: None,
            retention_class: FINANCE_REPORT_RETENTION_CLASS.to_string(),
            purge_eligible_after: Some(Utc::now()),
            legal_hold_active: false,
            legal_hold_reason: None,
            legal_hold_placed_at: None,
            legal_hold_placed_by_user_id: None,
            legal_hold_released_at: None,
            legal_hold_released_by_user_id: None,
            expired_by_policy: false,
        }
    }

    #[test]
    fn finance_reporting_routes_require_catalog_run_export_contracts() {
        let source = include_str!("finance_reports.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_report_routes",
            "GET /api/finance/reports",
            "GET /api/finance/reports/:report_key",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/export",
            "FINANCE_REPORTING_READ",
            "FINANCE_REPORTING_RUN",
            "FINANCE_REPORTING_EXPORT",
            "FINANCE_REPORTING_RESTRICTED",
            "finance.v1",
            "idempotency-key",
            "finance_report_run",
            "financial_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing reporting source contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing reporting docs contract {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_catalog_defines_restricted_and_safe_reports() {
        assert!(report_definition("margin_summary").is_some_and(|report| report.restricted));
        assert!(report_definition("document_billing").is_some_and(|report| !report.restricted));
        assert!(report_definition("missing").is_none());
    }

    #[test]
    fn finance_reporting_export_redacts_null_financials() {
        let run = report_run_fixture("margin_summary");

        let csv = String::from_utf8(export_body(&run, "csv", false)).expect("csv utf8");
        assert!(csv.contains("[redacted]"));
        assert!(csv.contains("Redacted Fields"));
        assert!(!csv.contains(",1000,750,250,25,"));
    }

    #[test]
    fn finance_reporting_exports_advertise_real_csv_xlsx_and_pdf() {
        let mut run = report_run_fixture("margin_summary");
        run.export_formats = vec!["csv".to_string(), "xlsx".to_string(), "pdf".to_string()];

        assert!(export_format_supported(&run, "csv"));
        assert!(export_format_supported(&run, "xlsx"));
        assert!(export_format_supported(&run, "pdf"));
        assert_eq!(export_content_type("csv"), Some("text/csv; charset=utf-8"));
        assert_eq!(
            export_content_type("xlsx"),
            Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
        );
        assert_eq!(export_content_type("pdf"), Some("application/pdf"));
        assert_eq!(export_file_extension("csv"), Some("csv"));
        assert_eq!(export_file_extension("xlsx"), Some("xlsx"));
        assert_eq!(export_file_extension("pdf"), Some("pdf"));
    }

    #[test]
    fn finance_reporting_export_filename_and_headers_are_report_specific() {
        let source = include_str!("finance_reports.rs");
        let run = report_run_fixture("margin_summary");
        let disposition = export_content_disposition(&run, "csv");

        assert!(disposition.contains("finance-report-margin_summary-"));
        assert!(disposition.ends_with(".csv\""));
        assert!(source.contains("x-sabertms-report-run-id"));
        assert!(source.contains("x-sabertms-report-key"));
        assert!(source.contains("x-sabertms-redaction-state"));
    }

    #[test]
    fn finance_reporting_csv_cells_are_formula_safe() {
        assert_eq!(csv_cell("=SUM(A1:A2)"), "'=SUM(A1:A2)");
        assert_eq!(csv_cell("+100"), "'+100");
        assert_eq!(csv_cell("-100"), "'-100");
        assert_eq!(csv_cell("@cmd"), "'@cmd");
        assert_eq!(csv_cell("plain"), "plain");
    }

    #[test]
    fn finance_reporting_empty_export_is_header_only_csv() {
        let mut run = report_run_fixture("audit_activity");
        run.result_snapshot = json!({"rows":[]});
        run.row_count = 0;

        let csv = String::from_utf8(export_body(&run, "csv", true)).expect("csv utf8");
        assert!(csv.starts_with("Report Run ID,"));
        assert!(csv.contains("Label,Loads,Documents,Audit Events,Revenue,Cost,Margin,Margin Percent,Redaction\n"));
        assert_eq!(csv.matches("\n").count(), 5);
    }

    #[test]
    fn finance_reporting_export_audit_filters_are_complete_and_safe() {
        let run = report_run_fixture("margin_summary");
        let user = AuthUser {
            id: Uuid::from_u128(9),
            email: "auditor@example.com".to_string(),
            display_name: "Audit User".to_string(),
            company_name: Some("Acme Logistics".to_string()),
            permissions: Vec::new(),
        };
        let filters = export_audit_filters(
            &run,
            "csv",
            "financial_restricted",
            &user,
            "Acme Logistics",
            Some("corr-123"),
            "success",
        );

        assert_eq!(filters["report_key"], "margin_summary");
        assert_eq!(filters["run_id"], run.id.to_string());
        assert_eq!(filters["format"], "csv");
        assert_eq!(filters["row_count"], 1);
        assert_eq!(filters["redaction_state"], "financial_restricted");
        assert_eq!(filters["actor_user_id"], user.id.to_string());
        assert_eq!(filters["company_scope"], "Acme Logistics");
        assert_eq!(filters["correlation_id"], "corr-123");
        assert_eq!(filters["outcome"], "success");
        assert!(filters.get("result_snapshot").is_none());
        assert!(filters.get("filters").is_none());
    }

    #[test]
    fn finance_reporting_export_audit_is_mandatory_and_denials_are_audited() {
        let source = include_str!("finance_reports.rs");
        let export_start = source.find("async fn export_finance_report_run").unwrap();
        let export_end = source[export_start..]
            .find("fn report_definition(")
            .map(|offset| export_start + offset)
            .unwrap();
        let export_source = &source[export_start..export_end];

        assert!(!export_source.contains("_ = audit_report"));
        assert!(export_source.contains("finance_report_export_denied"));
        assert!(export_source.contains("restricted_permission_required"));
        assert!(export_source.contains("unsupported_format"));
        assert!(export_source.contains("finance_report_audit_failed"));
        assert!(export_source.contains(".is_err()"));
    }

    #[test]
    fn finance_reporting_source_metrics_use_authoritative_tables_without_placeholder_math() {
        let source = include_str!("finance_reports.rs");

        for required in [
            "finance_accounting_invoices",
            "finance_carrier_payments",
            "finance_fuel_transactions",
            "finance_ifta_periods",
            "source_lineage",
            "as_of_timestamp",
            "timezone",
            "currency_code",
            "input_row_count",
            "included_row_count",
            "excluded_row_count",
            "exclusion_reasons",
        ] {
            assert!(
                source.contains(required),
                "missing finance reporting source metric contract {required}"
            );
        }

        for forbidden in [
            concat!("load_count ", "* 1000"),
            concat!("load_count ", "* 750"),
            concat!("included ", "when configured"),
        ] {
            assert!(
                !source.contains(forbidden),
                "placeholder reporting math/source marker remains: {forbidden}"
            );
        }
    }

    #[test]
    fn finance_reporting_metric_selection_is_report_specific() {
        let mut metrics = ReportSourceMetrics::default();
        metrics.load_count = 3;
        metrics.invoice_count = 2;
        metrics.revenue_amount = BigDecimal::from(2000);
        metrics.accessorial_amount = BigDecimal::from(200);
        metrics.carrier_payment_count = 1;
        metrics.carrier_cost_amount = BigDecimal::from(900);
        metrics.carrier_deduction_amount = BigDecimal::from(100);
        metrics.fuel_transaction_count = 4;
        metrics.fuel_amount = BigDecimal::from(500);
        metrics.fuel_gallons = BigDecimal::from(125);
        metrics.ifta_period_count = 1;
        metrics.ifta_tax_due = BigDecimal::from(75);

        let revenue = metrics_for_report("load_revenue", &metrics);
        assert_eq!(revenue.revenue_amount.to_string(), "2200");
        assert_eq!(revenue.cost_amount.to_string(), "0");
        assert_eq!(revenue.input_row_count, 5);
        assert_eq!(revenue.included_row_count, 2);
        assert!(revenue
            .exclusion_reasons
            .contains(&"loads_without_accounting_invoice".to_string()));

        let carrier = metrics_for_report("carrier_cost", &metrics);
        assert_eq!(carrier.cost_amount.to_string(), "800");
        assert_eq!(carrier.carrier_payment_count, 1);

        let fuel = metrics_for_report("fuel_ifta", &metrics);
        assert_eq!(fuel.cost_amount.to_string(), "575");
        assert_eq!(fuel.fuel_gallons.to_string(), "125");
        assert_eq!(fuel.ifta_tax_due.to_string(), "75");
    }

    #[test]
    fn finance_reporting_run_history_query_rejects_invalid_status_and_cursor() {
        let params = parse_run_history_query(Some(500), Some("10"), Some("completed")).unwrap();
        assert_eq!(params.limit, MAX_RUN_HISTORY_LIMIT);
        assert_eq!(params.offset, 10);
        assert_eq!(params.status.as_deref(), Some("completed"));

        assert_eq!(
            parse_run_history_query(Some(0), None, Some("completed")).unwrap_err(),
            "finance_report_limit_invalid"
        );

        assert_eq!(
            parse_run_history_query(Some(25), None, Some("pending")).unwrap_err(),
            "finance_report_status_invalid"
        );
        assert_eq!(
            parse_run_history_query(Some(25), Some("-1"), Some("completed")).unwrap_err(),
            "finance_report_cursor_invalid"
        );
        assert_eq!(
            parse_run_history_query(Some(25), Some("not-a-cursor"), None).unwrap_err(),
            "finance_report_cursor_invalid"
        );
    }

    #[test]
    fn finance_reporting_run_history_static_contract_mentions_lifecycle_and_paging() {
        let source = include_str!("finance_reports.rs");
        for required in [
            "queued_at",
            "started_at",
            "failed_at",
            "expires_at",
            "failure_code",
            "failure_message_redacted",
            "created_by_user_id",
            "cancelled_by_user_id",
            "expired_by_policy",
            "retention_class",
            "purge_eligible_after",
            "legal_hold_active",
            "legal_hold",
            "purge_blockers",
            "finance_report_run_7y",
            "next_cursor",
            "MAX_RUN_HISTORY_LIMIT",
            "finance_report_status_invalid",
            "finance_report_limit_invalid",
            "finance_report_cursor_invalid",
            "cancellation_supported",
            "unsupported_synchronous_v1",
        ] {
            assert!(
                source.contains(required),
                "missing finance report lifecycle contract marker {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_observability_contract_covers_routes_limits_and_alerts() {
        let source = include_str!("finance_reports.rs");
        let docs = include_str!("../../../docs/finance-reporting-production-readiness.md");

        for required in [
            "REPORTING_OUTPUT_ROW_LIMIT",
            "REPORTING_SOURCE_ROW_LIMIT",
            "REPORTING_RUN_TIMEOUT_MS",
            "REPORTING_SLOW_ROUTE_ALERT_MS",
            "REPORTING_RUN_SLOW_ALERT_MS",
            "reporting_route_observability",
            "reporting_observability_alert",
            "finance_report_run_failures",
            "finance_report_export_failures",
            "finance_report_audit_failures",
            "finance_report_timeout_failures",
            "finance_report_redaction_denied_events",
            "finance_report_slow_routes",
            "finance_report_slow_runs",
            "duration_ms",
            "Source row limit",
            "Output row limit",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing reporting observability contract {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_observability_rate_limit_timeout_and_audit_duration_are_wired() {
        let source = include_str!("finance_reports.rs");

        for required in [
            "RateLimitTier::ReportingRun",
            "RateLimitTier::ReportingExport",
            "reporting_rate_limit_guard",
            "finance_report_rate_limited",
            "timeout(",
            "TokioDuration::from_millis(REPORTING_RUN_TIMEOUT_MS)",
            "finance_report_timeout",
            "started.elapsed().as_millis()",
            "audit_report(",
            "reporting_error_status",
        ] {
            assert!(
                source.contains(required),
                "missing reporting performance wiring {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_observability_limits_fail_closed() {
        let mut metrics = ReportSourceMetrics::default();
        metrics.load_count = REPORTING_SOURCE_ROW_LIMIT + 1;

        assert!(reporting_source_row_count(&metrics) > REPORTING_SOURCE_ROW_LIMIT);
        assert_eq!(
            reporting_error_status("finance_report_source_row_limit_exceeded"),
            StatusCode::PAYLOAD_TOO_LARGE
        );
        assert_eq!(
            reporting_error_status("finance_report_row_limit_exceeded"),
            StatusCode::PAYLOAD_TOO_LARGE
        );
        assert_eq!(
            reporting_error_status("finance_report_timeout"),
            StatusCode::REQUEST_TIMEOUT
        );
        assert_eq!(
            reporting_error_status("finance_report_rate_limited"),
            StatusCode::TOO_MANY_REQUESTS
        );
    }

    #[test]
    fn finance_reporting_governance_run_json_blocks_legal_hold_purge() {
        let mut run = report_run_fixture("margin_summary");
        run.legal_hold_active = true;
        run.legal_hold_reason = Some("litigation_hold".to_string());
        run.legal_hold_placed_at = Some(Utc::now());
        run.purge_eligible_after = Some(Utc::now() - chrono::Duration::days(1));

        let value = report_run_json(&run, true);

        assert_eq!(value["lifecycle"]["retention_class"], FINANCE_REPORT_RETENTION_CLASS);
        assert_eq!(value["lifecycle"]["legal_hold"]["active"], true);
        assert_eq!(value["lifecycle"]["purge_eligible"], false);
        assert!(value["lifecycle"]["purge_blockers"]
            .as_array()
            .unwrap()
            .contains(&Value::String("legal_hold_active".to_string())));
    }

    #[test]
    fn finance_reporting_governance_static_contract_blocks_expired_exports() {
        let source = include_str!("finance_reports.rs");
        let docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0414_finance_reporting_hardening.sql");

        for required in [
            "finance_report_run_is_expired_for_export",
            "finance_report_expired_export_blocked",
            "expired_by_policy",
            "legal_hold_active",
            "purge_eligible_after",
            "finance_report_purge_denied",
            "finance_report_legal_hold_placed",
            "finance_report_legal_hold_released",
        ] {
            assert!(
                source.contains(required) || docs.contains(required) || migration.contains(required),
                "missing reporting governance contract {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_idempotency_replay_uses_current_caller_redaction() {
        let source = include_str!("finance_reports.rs");
        assert!(!source.contains(concat!("report_run_json(&existing, ", "true)")));
        assert!(source.contains(concat!(
            "report_run_json(&existing, ",
            "can_view_restricted)"
        )));
    }

    #[test]
    fn finance_reporting_run_json_redacts_snapshot_filters_and_metadata() {
        let run = report_run_fixture("margin_summary");
        let value = report_run_json(&run, false);
        let row = &value["result_snapshot"]["rows"][0];

        assert!(row["revenue_amount"].is_null());
        assert!(row["cost_amount"].is_null());
        assert!(row["fuel_amount"].is_null());
        assert_eq!(value["filters"]["redacted"], true);
        assert!(value["redacted_fields"]
            .as_array()
            .unwrap()
            .contains(&Value::String("filters".to_string())));
        assert!(value["export_metadata"]["redacted_fields"]
            .as_array()
            .unwrap()
            .contains(&Value::String("revenue_amount".to_string())));
    }

    #[test]
    fn finance_reporting_safe_report_replay_redacts_financial_fields() {
        let run = report_run_fixture("document_billing");
        let value = report_run_json(&run, false);
        let row = &value["result_snapshot"]["rows"][0];

        assert!(row["revenue_amount"].is_null());
        assert!(row["margin_amount"].is_null());
        assert_eq!(value["redaction_state"], "financial_restricted");
    }

    #[test]
    fn finance_reporting_restricted_report_replay_gate_precedes_idempotency_lookup() {
        let source = include_str!("finance_reports.rs");
        let restricted_gate = source
            .find("if definition.restricted && !has_permission(&user, FINANCE_REPORTING_RESTRICTED)")
            .expect("restricted permission gate missing");
        let idempotency_lookup = source
            .find("fetch_idempotent_run(db, &company, definition.key, &idempotency_key)")
            .expect("idempotency lookup missing");

        assert!(restricted_gate < idempotency_lookup);
    }

    #[test]
    fn finance_reporting_permissions_cross_company_access_is_scoped_for_list_detail_replay_and_export() {
        let source = include_str!("finance_reports.rs");
        let implementation = source.split("#[cfg(test)]").next().unwrap_or(source);

        for required in [
            "fetch_report_runs_page(\n            db,\n            &company",
            "fetch_run(db, &company, run_id)",
            "fetch_idempotent_run(db, &company, definition.key, &idempotency_key)",
            "where company_name = $1",
            "where company_name = $1 and id = $2",
            "where company_name = $1 and report_key = $2 and idempotency_key = $3",
            "finance_report_run_not_found",
        ] {
            assert!(
                implementation.contains(required),
                "missing cross-company reporting access guard {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_permissions_route_gates_cover_read_run_export_and_restricted_profiles() {
        let source = include_str!("finance_reports.rs");
        let implementation = source.split("#[cfg(test)]").next().unwrap_or(source);

        for required in [
            "finance_report_user(&state, &headers, FINANCE_REPORTING_READ)",
            "finance_report_mutation_user(&state, &headers, FINANCE_REPORTING_RUN)",
            "finance_report_user(&state, &headers, FINANCE_REPORTING_EXPORT)",
            "has_permission(&user, FINANCE_REPORTING_RESTRICTED)",
            "report_requires_restricted_permission(&run.report_key)",
            "finance_report_restricted",
            "finance_report_export_denied",
            "restricted_permission_required",
        ] {
            assert!(
                implementation.contains(required),
                "missing reporting permission route guard {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_permissions_missing_auth_company_csrf_and_idempotency_fail_closed() {
        let source = include_str!("finance_reports.rs");
        let implementation = source.split("#[cfg(test)]").next().unwrap_or(source);
        let contract = crate::domain::reporting::finance_reporting_contract();

        for required in [
            "require_user(state, headers).await?",
            "company_scope(&user)",
            "missing_company_scope",
            "require_csrf(headers)?",
            "finance_csrf_required",
            "idempotency_key(&headers)",
            "finance_idempotency_required",
            "authentication_required",
        ] {
            assert!(
                implementation.contains(required) || contract.stable_errors.contains(&required),
                "missing fail-closed auth/company/csrf/idempotency guard {required}"
            );
        }
    }

    #[test]
    fn finance_reporting_permissions_idempotency_conflict_rejects_reused_key_with_changed_request_hash() {
        let source = include_str!("finance_reports.rs");
        let implementation = source.split("#[cfg(test)]").next().unwrap_or(source);
        let contract = crate::domain::reporting::finance_reporting_contract();

        for required in [
            "current_request_hash",
            "existing\n            .request_hash",
            "stored_hash != current_request_hash.as_str()",
            "StatusCode::CONFLICT",
            "finance_report_idempotency_conflict",
            ".bind(&current_request_hash)",
        ] {
            assert!(
                implementation.contains(required),
                "missing idempotency conflict guard {required}"
            );
        }
        assert!(contract
            .stable_errors
            .contains(&"finance_report_idempotency_conflict"));

        let original = request_hash("same-key-original-request");
        let changed = request_hash("same-key-changed-request");
        assert_ne!(original, changed);
    }

    #[test]
    fn finance_reporting_api_returned_errors_are_in_domain_contract() {
        let source = include_str!("finance_reports.rs");
        let implementation = source.split("#[cfg(test)]").next().unwrap_or(source);
        let contract = crate::domain::reporting::finance_reporting_contract();

        for code in [
            "database_unconfigured",
            "finance_report_not_found",
            "finance_report_restricted",
            "finance_idempotency_required",
            "finance_report_run_failed",
            "finance_report_audit_failed",
            "finance_report_run_not_found",
            "finance_report_export_format_unsupported",
            "finance_report_expired_export_blocked",
            "finance_report_rate_limited",
            "finance_report_timeout",
            "finance_report_row_limit_exceeded",
            "finance_report_source_row_limit_exceeded",
            "finance_report_cursor_invalid",
            "finance_report_status_invalid",
            "finance_report_limit_invalid",
            "finance_csrf_required",
            "missing_company_scope",
            "forbidden",
            "finance_report_idempotency_conflict",
        ] {
            assert!(
                implementation.contains(code),
                "reporting API no longer returns {code}"
            );
            assert!(
                contract.stable_errors.contains(&code),
                "reporting API error {code} missing from domain contract"
            );
        }

        assert!(contract.stable_errors.contains(&"authentication_required"));
        for code in [
            validate_report_date_range("2026-07-01", "2026-06-01", MAX_REPORT_DAYS).unwrap_err(),
            validate_report_date_range("2025-01-01", "2026-06-07", MAX_REPORT_DAYS).unwrap_err(),
        ] {
            assert!(
                contract.stable_errors.contains(&code),
                "reporting date validation error {code} missing from domain contract"
            );
        }
    }
}
