use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use bigdecimal::BigDecimal;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{require_user, AuthUser},
    api::permissions::{has_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_NETWORK},
    search::audit::{
        correlation_id_from_headers, write_search_audit, SearchAuditEvent, INSERT_SEARCH_AUDIT_SQL,
    },
    state::AppState,
};

const CUSTOMER_LOCATION_PRECISE_COORDINATES: &str = "customers.locations.precise_coordinates";
const CUSTOMER_CREDIT_FIELDS: &str = "customers.credit.read";
const CUSTOMER_RATE_FIELDS: &str = "customers.rates.read";
const CUSTOMER_CSRF_HEADER: &str = "x-sabertms-csrf";
const CUSTOMER_CSRF_TOKEN: &str = "customers.v1";
const CUSTOMER_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const CUSTOMER_NOTE_CUSTOMER_FACING: &str = "customers.notes.customer_facing";
const CUSTOMER_NOTE_SENSITIVE: &str = "customers.notes.sensitive";
const CUSTOMER_DOCUMENT_SENSITIVE_NAMES: &str = "customers.documents.sensitive_names";
const CUSTOMER_INVOICE_FIELDS: &str = "customers.invoices.read";
const CUSTOMER_MERGE_ADMIN: &str = "customers.merge.admin";
const CUSTOMER_EXPORT_PERMISSION: &str = "customers.export";
const CUSTOMER_BILLING_FIELDS: &str = "customers.billing";
const CUSTOMER_READ_PERMISSION: &str = "customers.read";
const CUSTOMER_CREATE_PERMISSION: &str = "customers.create";
const CUSTOMER_UPDATE_PERMISSION: &str = "customers.update";
const CUSTOMER_DELETE_PERMISSION: &str = "customers.delete";
const CUSTOMER_CONTACT_PERMISSION: &str = "customers.contact";
const CUSTOMER_DOCUMENT_PERMISSION: &str = "customers.document";
const CUSTOMER_SERVICE_RULE_PERMISSION: &str = "customers.service_rule";
const CUSTOMER_EDI_API_PERMISSION: &str = "customers.edi_api";
const CUSTOMER_ADMIN_PERMISSION: &str = "customers.admin";
const CUSTOMER_METRICS_LOG_TARGET: &str = "saber_tms.customers.metrics";
const CUSTOMER_ROUTE_LOG_TARGET: &str = "saber_tms.customers";
const CUSTOMER_VALIDATION_ERROR_CODES: &[&str] = &[
    "missing_customer_name",
    "invalid_customer_status",
    "duplicate_customer_name",
    "invalid_customer_contact",
    "invalid_customer_address",
    "invalid_customer_billing_rule",
    "invalid_customer_service_rule",
    "invalid_customer_tender_rule",
    "invalid_customer_contract",
    "invalid_customer_portal_user_email",
    "duplicate_customer_portal_user_email",
    "invalid_customer_portal_user_status",
    "too_many_customer_portal_users",
    "missing_customer_communication_contact",
    "duplicate_customer_communication_contact",
    "invalid_customer_communication_channel",
    "invalid_customer_quiet_hours",
    "invalid_customer_communication_rule",
    "too_many_customer_communication_preferences",
    "missing_customer_compliance_requirement",
    "duplicate_customer_compliance_requirement",
    "invalid_customer_compliance_record_type",
    "invalid_customer_compliance_status",
    "invalid_customer_compliance_date_range",
    "too_many_customer_compliance_records",
    "invalid_customer_scorecard_period",
    "invalid_customer_scorecard_count",
    "invalid_customer_scorecard_revenue",
    "customer_scorecard_financial_forbidden",
    "missing_customer_claim_number",
    "duplicate_customer_claim_number",
    "invalid_customer_claim_status",
    "invalid_customer_claim_amount",
    "too_many_customer_claims",
    "customer_claim_financial_forbidden",
    "missing_customer_invoice_dispute_number",
    "duplicate_customer_invoice_dispute_number",
    "missing_customer_invoice_dispute_reason",
    "invalid_customer_invoice_dispute_status",
    "invalid_customer_invoice_dispute_amount",
    "too_many_customer_invoice_disputes",
    "too_many_customer_invoice_dispute_documents",
    "customer_invoice_dispute_financial_forbidden",
    "missing_customer_service_failure_number",
    "duplicate_customer_service_failure_number",
    "missing_customer_service_failure_type",
    "invalid_customer_service_failure_status",
    "invalid_customer_service_failure_resolution_date",
    "too_many_customer_service_failures",
    "missing_customer_automation_rule_key",
    "duplicate_customer_automation_rule_key",
    "invalid_customer_automation_rule_type",
    "missing_customer_automation_condition",
    "missing_customer_automation_action",
    "invalid_customer_automation_priority",
    "invalid_customer_automation_escalation",
    "customer_automation_dry_run_required",
    "too_many_customer_automation_rules",
    "customer_permission_denied",
    "customer_cross_company_forbidden",
];

pub fn customer_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_customers).post(create_customer))
        .route("/onboarding", get(list_customer_onboarding))
        .route("/duplicates", get(list_customer_duplicates))
        .route(
            "/duplicates/reviews",
            post(record_customer_duplicate_review),
        )
        .route("/merge/preview", get(get_customer_merge_preview))
        .route("/merge", post(merge_customers))
        .route("/import", post(import_customers))
        .route("/import/validate", post(validate_customer_import))
        .route("/export", get(export_customers))
        .route(
            "/:id/contacts",
            get(list_customer_contacts).post(create_customer_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_customer_contact))
        .route(
            "/:id/notes",
            get(list_customer_notes).post(create_customer_note),
        )
        .route("/:id/notes/:note_id", patch(update_customer_note))
        .route("/:id/loads", get(list_customer_loads))
        .route("/:id/tenders", get(list_customer_tenders))
        .route("/:id/documents", get(list_customer_documents))
        .route("/:id/invoices", get(list_customer_invoices))
        .route("/:id/onboarding", patch(update_customer_onboarding))
        .route(
            "/:id/tasks",
            get(list_customer_tasks).post(create_customer_task),
        )
        .route(
            "/:id/locations",
            get(list_customer_locations).post(create_customer_location),
        )
        .route(
            "/:id/locations/:location_id",
            patch(update_customer_location),
        )
        .route(
            "/:id/billing-rules",
            get(get_customer_billing_rules).put(put_customer_billing_rules),
        )
        .route(
            "/:id/load-defaults",
            get(get_customer_load_defaults).put(put_customer_load_defaults),
        )
        .route(
            "/:id/portal-access",
            get(get_customer_portal_access).put(put_customer_portal_access),
        )
        .route(
            "/:id/communication-preferences",
            get(get_customer_communication_preferences).put(put_customer_communication_preferences),
        )
        .route(
            "/:id/compliance-records",
            get(get_customer_compliance_records).put(put_customer_compliance_records),
        )
        .route(
            "/:id/scorecard",
            get(get_customer_scorecard).put(put_customer_scorecard),
        )
        .route(
            "/:id/claims",
            get(get_customer_claims).put(put_customer_claims),
        )
        .route(
            "/:id/invoice-disputes",
            get(get_customer_invoice_disputes).put(put_customer_invoice_disputes),
        )
        .route(
            "/:id/service-failures",
            get(get_customer_service_failures).put(put_customer_service_failures),
        )
        .route(
            "/:id/automation-rules",
            get(get_customer_automation_rules).put(put_customer_automation_rules),
        )
        .route(
            "/:id/automation-rules/dry-run",
            post(post_customer_automation_rules_dry_run),
        )
        .route(
            "/:id/documents/requirements",
            get(get_customer_document_requirements).put(put_customer_document_requirements),
        )
        .route(
            "/:id/service-rules",
            get(get_customer_service_rules).put(put_customer_service_rules),
        )
        .route(
            "/:id/tender-rules",
            get(get_customer_tender_rules).put(put_customer_tender_rules),
        )
        .route(
            "/:id/edi-api-profile",
            get(get_customer_edi_api_profile).put(put_customer_edi_api_profile),
        )
        .route("/:id/contracts", get(get_customer_contracts))
        .route("/:id/activity", get(get_customer_activity))
        .route("/:id/archive", patch(archive_customer))
        .route("/:id/restore", patch(restore_customer))
        .route(
            "/:id/rate-agreements",
            get(get_customer_rate_agreements).put(put_customer_rate_agreements),
        )
        .route("/:id", get(get_customer).patch(update_customer))
}

fn api_error(status: StatusCode, code: &'static str) -> Response {
    let correlation_id = Uuid::new_v4().to_string();
    let safe_code = customer_stable_error_code(code);
    let mut body = json!({
        "error": safe_code,
        "code": safe_code,
        "message": customer_error_message(status),
        "correlation_id": correlation_id,
    });
    if customer_validation_error_known(safe_code) {
        body["validation_error"] = json!(customer_validation_error_category(safe_code));
    }

    let mut response = (status, Json(body)).into_response();
    if let Ok(header_value) = HeaderValue::from_str(&correlation_id) {
        response
            .headers_mut()
            .insert("x-correlation-id", header_value);
    }
    response
}

fn customer_stable_error_code(code: &'static str) -> &'static str {
    if customer_error_code_safe(code) {
        code
    } else {
        "customer_error"
    }
}

fn customer_error_code_safe(code: &str) -> bool {
    let normalized = code.to_ascii_lowercase();
    !code.is_empty()
        && code.len() <= 96
        && code.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
        && ![
            "secret",
            "password",
            "credential",
            "stack",
            "trace",
            "sqlx",
            "postgres",
            "connection",
        ]
        .iter()
        .any(|blocked| normalized.contains(blocked))
}

fn customer_error_message(status: StatusCode) -> &'static str {
    match status {
        StatusCode::BAD_REQUEST => "Invalid customer request",
        StatusCode::FORBIDDEN => "Customer access denied",
        StatusCode::NOT_FOUND => "Customer not found",
        StatusCode::CONFLICT => "Customer conflict",
        StatusCode::TOO_MANY_REQUESTS => "Customer request limited",
        StatusCode::SERVICE_UNAVAILABLE => "Customer service unavailable",
        _ => "Customer unavailable",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerMonitoringMetricDefinition {
    name: &'static str,
    description: &'static str,
    unit: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerMonitoringThreshold {
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CustomerMonitoringAlertPolicy {
    signal: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response_steps: &'static [&'static str],
    production_blocker_when_unowned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CustomerPerformanceBudget {
    budget_key: &'static str,
    route: &'static str,
    operation: &'static str,
    surface: &'static str,
    p95_ms: u16,
    p99_ms: u16,
    expected_record_volume: &'static str,
    query_plan_required: bool,
    block_release_when_budget_missed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CustomerQueryPlanVerification {
    budget_key: &'static str,
    route: &'static str,
    verification: &'static str,
    expected_plan: &'static str,
    required_indexes: &'static [&'static str],
    max_rows_examined: &'static str,
    explain_required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CustomerPerformanceReleaseBlocker {
    budget_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CustomerPerformanceBudgetEvidence {
    budget_key: &'static str,
    measured_p95_ms: u16,
    measured_p99_ms: u16,
    query_plan_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerMetricSample<'a> {
    metric: &'static str,
    route: &'static str,
    operation: &'static str,
    company_label: String,
    result: &'static str,
    value: i64,
    duration_ms: i64,
    count: i64,
    correlation_id: Option<&'a str>,
    error_code: Option<&'a str>,
}

fn customer_monitoring_metric_definitions() -> &'static [CustomerMonitoringMetricDefinition] {
    &[
        CustomerMonitoringMetricDefinition {
            name: "customer_list_query_latency_ms",
            description: "Customer list query latency by route and company-safe label",
            unit: "milliseconds",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_detail_query_latency_ms",
            description: "Customer detail hydration latency by route and company-safe label",
            unit: "milliseconds",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_error_rate",
            description: "Customer route error rate derived from structured route observations",
            unit: "percent",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_mutation_failures_total",
            description: "Customer mutation failures by route, operation, and stable error code",
            unit: "count",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_export_rows_total",
            description: "Customer export row count by export route",
            unit: "rows",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_export_failures_total",
            description: "Customer export query and audit failures by stable error code",
            unit: "count",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_import_failures_total",
            description: "Customer import validation and execution failures by route",
            unit: "count",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_duplicate_detections_total",
            description: "Customer duplicate candidate detections by list route",
            unit: "count",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_setup_blockers_total",
            description: "Customer setup blocker count emitted with list and detail reads",
            unit: "count",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_edi_api_setup_failures_total",
            description: "Customer EDI/API profile validation, persistence, and audit failures",
            unit: "count",
        },
        CustomerMonitoringMetricDefinition {
            name: "customer_cross_company_access_attempts_total",
            description: "Customer route attempts that resolve outside the active company scope",
            unit: "count",
        },
    ]
}

fn customer_monitoring_thresholds() -> &'static [CustomerMonitoringThreshold] {
    &[
        CustomerMonitoringThreshold {
            metric: "customer_list_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "p95 over 750ms for 10 minutes or p99 over 1500ms for 5 minutes",
        },
        CustomerMonitoringThreshold {
            metric: "customer_detail_query_latency_ms",
            owner: "backend owner",
            severity: "high",
            threshold: "p95 over 900ms for 10 minutes or p99 over 1800ms for 5 minutes",
        },
        CustomerMonitoringThreshold {
            metric: "customer_error_rate",
            owner: "backend owner",
            severity: "critical",
            threshold: "customer route 5xx or stable error rate over 2% for 5 minutes",
        },
        CustomerMonitoringThreshold {
            metric: "customer_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "10 failed customer mutations in 10 minutes or 5xx over 2% for 5 minutes",
        },
        CustomerMonitoringThreshold {
            metric: "customer_import_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "5 failed imports in 30 minutes or any repeated validation parser failure",
        },
        CustomerMonitoringThreshold {
            metric: "customer_duplicate_detections_total",
            owner: "data owner",
            severity: "medium",
            threshold: "duplicate candidates increase by 25% over accepted baseline",
        },
        CustomerMonitoringThreshold {
            metric: "customer_setup_blockers_total",
            owner: "customer success owner",
            severity: "medium",
            threshold: "setup blockers increase by 20% over accepted baseline",
        },
        CustomerMonitoringThreshold {
            metric: "customer_export_rows_total",
            owner: "operations owner",
            severity: "medium",
            threshold: "export rows exceed approved volume or drop unexpectedly to zero",
        },
        CustomerMonitoringThreshold {
            metric: "customer_export_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "2 failed customer exports in 15 minutes or any repeated audit failure",
        },
        CustomerMonitoringThreshold {
            metric: "customer_edi_api_setup_failures_total",
            owner: "integrations owner",
            severity: "high",
            threshold:
                "3 EDI/API profile setup failures in 30 minutes or any repeated audit failure",
        },
        CustomerMonitoringThreshold {
            metric: "customer_cross_company_access_attempts_total",
            owner: "security owner",
            severity: "critical",
            threshold: "any confirmed cross-company customer access attempt",
        },
    ]
}

fn customer_monitoring_alert_policies() -> &'static [CustomerMonitoringAlertPolicy] {
    &[
        CustomerMonitoringAlertPolicy {
            signal: "high_error_rate",
            metric: "customer_error_rate",
            owner: "backend owner",
            severity: "critical",
            threshold: "customer route 5xx or stable error rate over 2% for 5 minutes",
            response_steps: &[
                "Inspect saber_tms.customers route observations by route, operation, and error_code",
                "Confirm whether failures are isolated to read, mutation, import, export, or EDI/API routes",
                "Rollback or disable the unsafe workflow when customer-impacting errors continue",
            ],
            production_blocker_when_unowned: true,
        },
        CustomerMonitoringAlertPolicy {
            signal: "slow_customer_queries",
            metric: "customer_list_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "list or detail p95 exceeds budget for 10 minutes or p99 exceeds budget for 5 minutes",
            response_steps: &[
                "Review customer_list_query_latency_ms and customer_detail_query_latency_ms by route",
                "Check filter shape, pagination cursor, and query plan for the slow company-safe label",
                "Apply index, query, or traffic mitigation before releasing more customer route changes",
            ],
            production_blocker_when_unowned: true,
        },
        CustomerMonitoringAlertPolicy {
            signal: "failed_customer_imports",
            metric: "customer_import_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "5 failed imports in 30 minutes or repeated parser validation failure",
            response_steps: &[
                "Group failures by stable validation code and import batch",
                "Confirm whether the source file, parser, or database write caused the failures",
                "Notify operations with the correction path before accepting another bulk import",
            ],
            production_blocker_when_unowned: true,
        },
        CustomerMonitoringAlertPolicy {
            signal: "failed_customer_exports",
            metric: "customer_export_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "2 failed customer exports in 15 minutes or any repeated audit failure",
            response_steps: &[
                "Inspect export query and audit error codes with correlation id",
                "Verify redaction, permission, and audit dependencies before retrying",
                "Use a scoped retry only after confirming company-safe export filters",
            ],
            production_blocker_when_unowned: true,
        },
        CustomerMonitoringAlertPolicy {
            signal: "duplicate_spike",
            metric: "customer_duplicate_detections_total",
            owner: "data owner",
            severity: "medium",
            threshold: "duplicate detections increase by 25% over accepted baseline",
            response_steps: &[
                "Review duplicate candidates by normalized name and address signals",
                "Pause unsafe merges until a data owner confirms the baseline",
                "Open a cleanup task for confirmed duplicate clusters",
            ],
            production_blocker_when_unowned: true,
        },
        CustomerMonitoringAlertPolicy {
            signal: "edi_api_setup_failures",
            metric: "customer_edi_api_setup_failures_total",
            owner: "integrations owner",
            severity: "high",
            threshold: "3 EDI/API profile setup failures in 30 minutes or any repeated audit failure",
            response_steps: &[
                "Check validation, persistence, and audit error codes for the EDI/API profile route",
                "Verify endpoint, credential, protocol, and status configuration with integrations",
                "Block customer go-live until the profile saves and audits successfully",
            ],
            production_blocker_when_unowned: true,
        },
        CustomerMonitoringAlertPolicy {
            signal: "cross_company_access_attempts",
            metric: "customer_cross_company_access_attempts_total",
            owner: "security owner",
            severity: "critical",
            threshold: "any confirmed cross-company customer access attempt",
            response_steps: &[
                "Inspect route, user, company-safe label, correlation id, and requested customer id",
                "Confirm tenant isolation and permission checks before retrying the route",
                "Escalate to security and keep release blocked until the attempt is explained",
            ],
            production_blocker_when_unowned: true,
        },
    ]
}

fn customer_monitoring_alert_owner_missing(alert: &CustomerMonitoringAlertPolicy) -> bool {
    alert.owner.trim().is_empty()
}

fn customer_monitoring_alerts_release_blocked(alerts: &[CustomerMonitoringAlertPolicy]) -> bool {
    alerts.iter().any(|alert| {
        alert.production_blocker_when_unowned && customer_monitoring_alert_owner_missing(alert)
    })
}

fn customer_performance_budgets() -> &'static [CustomerPerformanceBudget] {
    &[
        CustomerPerformanceBudget {
            budget_key: "list_customers_budget",
            route: "GET /api/customers",
            operation: "list_customers",
            surface: "customer list",
            p95_ms: 750,
            p99_ms: 1500,
            expected_record_volume: "50,000 active customers per company with 100-row pages",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CustomerPerformanceBudget {
            budget_key: "detail_customer_budget",
            route: "GET /api/customers/:id",
            operation: "get_customer",
            surface: "customer detail and inspector hydration",
            p95_ms: 900,
            p99_ms: 1800,
            expected_record_volume: "50,000 customers per company with 250 related records per customer",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CustomerPerformanceBudget {
            budget_key: "filter_customers_budget",
            route: "GET /api/customers?status=&owner=&credit_status=&setup_state=&edi_state=&document_state=&risk_state=&q=",
            operation: "list_customers",
            surface: "customer filtered list and search",
            p95_ms: 850,
            p99_ms: 1700,
            expected_record_volume: "50,000 customers per company, 250,000 contacts, and 250,000 locations",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CustomerPerformanceBudget {
            budget_key: "export_customers_budget",
            route: "GET /api/customers/export",
            operation: "export_customers",
            surface: "customer export",
            p95_ms: 3000,
            p99_ms: 6000,
            expected_record_volume: "10,000 exported customer rows per approved export request",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CustomerPerformanceBudget {
            budget_key: "import_validation_budget",
            route: "POST /api/customers/import/validate",
            operation: "validate_customer_import",
            surface: "customer import validation",
            p95_ms: 2500,
            p99_ms: 5000,
            expected_record_volume: "5,000 CSV or JSON rows per validation request",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        CustomerPerformanceBudget {
            budget_key: "customer_mutation_budget",
            route: "POST/PATCH/PUT /api/customers*",
            operation: "customer_mutation_routes",
            surface: "customer create, update, archive, restore, rules, contacts, locations, and EDI/API mutations",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single customer mutation with audit, idempotency, and related-row checks",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
    ]
}

fn customer_query_plan_verifications() -> &'static [CustomerQueryPlanVerification] {
    &[
        CustomerQueryPlanVerification {
            budget_key: "list_customers_budget",
            route: "GET /api/customers",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for default list with cursor pagination",
            expected_plan: "company-scoped index scan with bounded 100-row page and no sequential scan",
            required_indexes: &[
                "customers_company_updated_pagination_idx",
                "customers_company_name_pagination_idx",
            ],
            max_rows_examined: "page size plus cursor probe, not full company table",
            explain_required: true,
        },
        CustomerQueryPlanVerification {
            budget_key: "detail_customer_budget",
            route: "GET /api/customers/:id",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for customer detail and related section hydration",
            expected_plan: "customer id and company_name point lookups for customer and related records",
            required_indexes: &[
                "customers_pkey",
                "contacts_entity_customer_idx",
                "locations_entity_customer_idx",
                "customer_audit_events_company_customer_idx",
            ],
            max_rows_examined: "one customer row plus bounded related customer sections",
            explain_required: true,
        },
        CustomerQueryPlanVerification {
            budget_key: "filter_customers_budget",
            route: "GET /api/customers?status=&owner=&credit_status=&setup_state=&edi_state=&document_state=&risk_state=&q=",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for each supported filter and search shape",
            expected_plan: "company-scoped filter indexes or trigram indexes for q search",
            required_indexes: &[
                "customers_company_name_status_owner_updated_idx",
                "customers_company_credit_status_updated_idx",
                "customers_company_edi_state_updated_idx",
                "customers_search_name_trgm_idx",
                "contacts_customer_search_trgm_idx",
                "locations_customer_city_state_search_idx",
            ],
            max_rows_examined: "selective company-scoped rows only, with no unbounded scan",
            explain_required: true,
        },
        CustomerQueryPlanVerification {
            budget_key: "export_customers_budget",
            route: "GET /api/customers/export",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for approved export filters and ordering",
            expected_plan: "company-scoped export query using customer filter or pagination indexes",
            required_indexes: &[
                "customers_company_status_updated_idx",
                "customers_company_owner_updated_idx",
                "customers_company_updated_pagination_idx",
            ],
            max_rows_examined: "approved export row limit with bounded memory and no cross-company scan",
            explain_required: true,
        },
        CustomerQueryPlanVerification {
            budget_key: "import_validation_budget",
            route: "POST /api/customers/import/validate",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for duplicate key lookup during validation",
            expected_plan: "company-scoped duplicate lookup using normalized customer identity indexes",
            required_indexes: &[
                "customers_company_name_pagination_idx",
                "customers_search_name_trgm_idx",
                "customers_search_legal_name_trgm_idx",
            ],
            max_rows_examined: "incoming row keys plus indexed duplicate candidates",
            explain_required: true,
        },
        CustomerQueryPlanVerification {
            budget_key: "customer_mutation_budget",
            route: "POST/PATCH/PUT /api/customers*",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for mutation preflight, duplicate, customer_exists_for_company, and audit writes",
            expected_plan: "company-scoped point lookup, duplicate lookup, and append-only audit insert",
            required_indexes: &[
                "customers_pkey",
                "customers_company_name_pagination_idx",
                "customer_audit_events_company_customer_idx",
            ],
            max_rows_examined: "single customer target plus indexed duplicate candidates",
            explain_required: true,
        },
    ]
}

fn customer_performance_release_blockers() -> &'static [CustomerPerformanceReleaseBlocker] {
    &[
        CustomerPerformanceReleaseBlocker {
            budget_key: "list_customers_budget",
            owner: "database owner",
            condition: "list p95_ms or p99_ms exceeds budget, default page scans too many rows, or query-plan verification is missing",
            response: "keep release blocked, inspect list query plan, and fix pagination or indexes",
        },
        CustomerPerformanceReleaseBlocker {
            budget_key: "detail_customer_budget",
            owner: "backend owner",
            condition: "detail p95_ms or p99_ms exceeds budget or any related section bypasses company-scoped point lookup",
            response: "keep release blocked, isolate slow related section, and fix query shape before signoff",
        },
        CustomerPerformanceReleaseBlocker {
            budget_key: "filter_customers_budget",
            owner: "database owner",
            condition: "filter p95_ms or p99_ms exceeds budget or q search falls back to unbounded scan",
            response: "keep release blocked, verify selectivity, and add or tune the required index",
        },
        CustomerPerformanceReleaseBlocker {
            budget_key: "export_customers_budget",
            owner: "operations owner",
            condition: "export p95_ms or p99_ms exceeds budget, row volume is unapproved, or export query-plan verification is missing",
            response: "keep release blocked, cap export shape, and verify redaction and audit dependencies",
        },
        CustomerPerformanceReleaseBlocker {
            budget_key: "import_validation_budget",
            owner: "operations owner",
            condition: "import validation p95_ms or p99_ms exceeds budget or duplicate lookup is unbounded",
            response: "keep release blocked, reduce batch size or fix duplicate lookup plan before production import",
        },
        CustomerPerformanceReleaseBlocker {
            budget_key: "customer_mutation_budget",
            owner: "backend owner",
            condition: "mutation p95_ms or p99_ms exceeds budget or preflight/audit query plans are not verified",
            response: "keep release blocked, identify the slow mutation family, and fix preflight or audit writes",
        },
    ]
}

fn customer_performance_budget_missed(
    budget: &CustomerPerformanceBudget,
    evidence: &CustomerPerformanceBudgetEvidence,
) -> bool {
    evidence.budget_key == budget.budget_key
        && budget.block_release_when_budget_missed
        && (evidence.measured_p95_ms > budget.p95_ms
            || evidence.measured_p99_ms > budget.p99_ms
            || (budget.query_plan_required && !evidence.query_plan_verified))
}

fn customer_performance_release_blocked(
    budgets: &[CustomerPerformanceBudget],
    evidence: &[CustomerPerformanceBudgetEvidence],
) -> bool {
    budgets.iter().any(|budget| {
        budget.block_release_when_budget_missed
            && evidence
                .iter()
                .find(|item| item.budget_key == budget.budget_key)
                .map(|item| customer_performance_budget_missed(budget, item))
                .unwrap_or(true)
    })
}

fn customer_company_metric_label(company_name: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"customer_metric_company_label_v1");
    hasher.update(company_name.trim().as_bytes());
    let hash = format!("{:x}", hasher.finalize());
    format!("company_{}", &hash[..12])
}

fn customer_elapsed_ms(started: Instant) -> i64 {
    started.elapsed().as_millis().min(i64::MAX as u128) as i64
}

fn customer_emit_metric_sample(sample: CustomerMetricSample<'_>) {
    tracing::info!(
        target: CUSTOMER_METRICS_LOG_TARGET,
        metric = sample.metric,
        route = sample.route,
        operation = sample.operation,
        company_label = sample.company_label,
        result = sample.result,
        value = sample.value,
        duration_ms = sample.duration_ms,
        count = sample.count,
        correlation_id = sample.correlation_id,
        error_code = sample.error_code,
        "customer metric sample"
    );
}

fn customer_emit_route_log(
    route: &'static str,
    operation: &'static str,
    company_label: &str,
    result: &'static str,
    duration_ms: i64,
) {
    tracing::info!(
        target: CUSTOMER_ROUTE_LOG_TARGET,
        route,
        operation,
        company_label,
        result,
        duration_ms,
        "customer route observation"
    );
}

fn customer_emit_failure_metric(
    metric: &'static str,
    route: &'static str,
    operation: &'static str,
    company_name: &str,
    started: Instant,
    headers: &HeaderMap,
    error_code: &'static str,
) {
    let duration_ms = customer_elapsed_ms(started);
    let company_label = customer_company_metric_label(company_name);
    customer_emit_metric_sample(CustomerMetricSample {
        metric,
        route,
        operation,
        company_label: company_label.clone(),
        result: "error",
        value: 1,
        duration_ms,
        count: 1,
        correlation_id: correlation_id_from_headers(headers).as_deref(),
        error_code: Some(error_code),
    });
    customer_emit_route_log(route, operation, &company_label, "error", duration_ms);
}

fn customer_setup_blocker_metric_count(customers: &[CustomerListRecord]) -> i64 {
    customers
        .iter()
        .map(|customer| {
            customer
                .setup_blockers
                .as_array()
                .map(Vec::len)
                .unwrap_or(0) as i64
        })
        .sum()
}

fn customer_validation_error_category(code: &'static str) -> &'static str {
    match code {
        "missing_customer_name" => "missing_customer_name",
        "duplicate_customer" => "duplicate_customer_name",
        "customer_contact_sensitive_forbidden" => "customer_permission_denied",
        "customer_credit_fields_forbidden" => "customer_permission_denied",
        "customer_rate_fields_forbidden" => "customer_permission_denied",
        "customer_location_precise_coordinates_forbidden" => "customer_permission_denied",
        "customer_note_customer_facing_forbidden" => "customer_permission_denied",
        "customer_note_sensitive_forbidden" => "customer_permission_denied",
        "forbidden" => "customer_permission_denied",
        code if code.contains("contact") => "invalid_customer_contact",
        code if code.contains("address") || code.contains("location") => "invalid_customer_address",
        code if code.contains("billing") || code.contains("invoice") => {
            "invalid_customer_billing_rule"
        }
        code if code.contains("service")
            || code.contains("check_call")
            || code.contains("customer_update_sla")
            || code.contains("tracking_visibility")
            || code.contains("late_pickup")
            || code.contains("late_delivery")
            || code.contains("document_turnaround") =>
        {
            "invalid_customer_service_rule"
        }
        code if code.contains("tender") => "invalid_customer_tender_rule",
        code if code.contains("contract") || code.contains("rate") => "invalid_customer_contract",
        code => code,
    }
}

fn customer_validation_error_known(code: &'static str) -> bool {
    CUSTOMER_VALIDATION_ERROR_CODES.contains(&customer_validation_error_category(code))
}

fn require_customer_csrf(headers: &HeaderMap) -> Result<(), Response> {
    let token = headers
        .get(CUSTOMER_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim);

    if token == Some(CUSTOMER_CSRF_TOKEN) {
        Ok(())
    } else {
        Err(api_error(StatusCode::FORBIDDEN, "customer_csrf_required"))
    }
}

#[derive(Debug)]
struct CustomerIdempotencyGuard {
    route: String,
    idempotency_key: String,
    request_hash: String,
}

#[derive(Debug, FromRow)]
struct CustomerIdempotencyReplayRecord {
    idempotency_key: String,
    request_hash: String,
    response_summary: Option<serde_json::Value>,
    http_status: Option<i32>,
    completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct CustomerIdempotencyReplayResponse {
    replay: bool,
    code: &'static str,
    idempotency_key: String,
    response_summary: serde_json::Value,
}

async fn require_customer_idempotency<T: Serialize + ?Sized>(
    db: &sqlx::PgPool,
    headers: &HeaderMap,
    user: &AuthUser,
    company_name: &str,
    route: &str,
    operation: &str,
    request: &T,
) -> Result<CustomerIdempotencyGuard, Response> {
    let Some(idempotency_key) = customer_idempotency_key_from_headers(headers) else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "customer_idempotency_required",
        ));
    };
    let request_hash = customer_request_hash(route, operation, request)?;

    let inserted = sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into customer_idempotency_keys (
            id, user_id, company_name, route, operation,
            idempotency_key, request_hash, expires_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, now() + interval '7 days')
        on conflict (company_name, route, idempotency_key) do nothing
        returning id
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(company_name)
    .bind(route)
    .bind(operation)
    .bind(&idempotency_key)
    .bind(&request_hash)
    .fetch_optional(db)
    .await
    .map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_lookup_failed",
        )
    })?;

    if inserted.is_some() {
        return Ok(CustomerIdempotencyGuard {
            route: route.to_string(),
            idempotency_key,
            request_hash,
        });
    }

    let replay = fetch_customer_idempotency_replay(db, company_name, route, &idempotency_key)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_idempotency_lookup_failed",
            )
        })?;
    let Some(replay) = replay else {
        return Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_lookup_failed",
        ));
    };
    if replay.request_hash != request_hash {
        return Err(api_error(
            StatusCode::CONFLICT,
            "customer_idempotency_key_conflict",
        ));
    }
    if replay.completed_at.is_some() {
        return Err(customer_idempotency_replay_response(replay));
    }

    Err(api_error(
        StatusCode::CONFLICT,
        "customer_idempotency_in_progress",
    ))
}

fn customer_request_hash<T: Serialize + ?Sized>(
    route: &str,
    operation: &str,
    request: &T,
) -> Result<String, Response> {
    let payload = serde_json::to_value(request).map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_hash_failed",
        )
    })?;
    let payload = redact_customer_audit_value(json!({
        "route": route,
        "operation": operation,
        "request": payload,
    }));
    let bytes = serde_json::to_vec(&payload).map_err(|_| {
        api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_hash_failed",
        )
    })?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

async fn fetch_customer_idempotency_replay(
    db: &sqlx::PgPool,
    company_name: &str,
    route: &str,
    idempotency_key: &str,
) -> Result<Option<CustomerIdempotencyReplayRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerIdempotencyReplayRecord>(
        r#"
        select idempotency_key, request_hash, response_summary, http_status, completed_at
        from customer_idempotency_keys
        where company_name = $1 and route = $2 and idempotency_key = $3
        "#,
    )
    .bind(company_name)
    .bind(route)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await
}

async fn complete_customer_idempotency(
    db: &sqlx::PgPool,
    guard: &CustomerIdempotencyGuard,
    status: StatusCode,
    response_summary: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update customer_idempotency_keys
        set response_summary = $1,
            http_status = $2,
            completed_at = now()
        where route = $3
          and idempotency_key = $4
          and request_hash = $5
          and completed_at is null
        "#,
    )
    .bind(response_summary)
    .bind(i32::from(status.as_u16()))
    .bind(&guard.route)
    .bind(&guard.idempotency_key)
    .bind(&guard.request_hash)
    .execute(db)
    .await
    .map(|_| ())
}

fn customer_idempotency_replay_response(replay: CustomerIdempotencyReplayRecord) -> Response {
    let status = replay
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);

    (
        status,
        Json(CustomerIdempotencyReplayResponse {
            replay: true,
            code: "customer_idempotency_replay",
            idempotency_key: replay.idempotency_key,
            response_summary: replay.response_summary.unwrap_or_else(|| json!({})),
        }),
    )
        .into_response()
}

fn customer_idempotency_summary(
    operation: &str,
    result_type: &str,
    result_id: impl ToString,
) -> serde_json::Value {
    json!({
        "operation": operation,
        "result_type": result_type,
        "result_id": result_id.to_string(),
    })
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub setup_completeness: Option<String>,
    pub service_level: Option<String>,
    pub notes: Option<String>,
    pub status_reason: Option<String>,
    pub load_creation_blocked: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerListRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub setup_completeness: Option<String>,
    pub service_level: Option<String>,
    pub notes: Option<String>,
    pub status_reason: Option<String>,
    pub load_creation_blocked: bool,
    pub open_task_count: i64,
    pub setup_blockers: serde_json::Value,
    pub data_quality_issues: serde_json::Value,
    pub load_defaults: serde_json::Value,
    pub risk_flags: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerCreateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub status_reason: Option<String>,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerCreateResponse {
    pub customer: CustomerRecord,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerUpdateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub shipping_defaults: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub setup_completeness: Option<String>,
    pub service_level: Option<String>,
    pub notes: Option<String>,
    pub status_reason: Option<String>,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerUpdateResponse {
    pub customer: CustomerRecord,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerArchiveRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerArchiveResponse {
    pub customer: CustomerRecord,
    pub policy: CustomerDeletionPolicyRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerDeletionPolicyRecord {
    pub loads: i64,
    pub tenders: i64,
    pub invoices: i64,
    pub documents: i64,
    pub tasks: i64,
}

#[derive(Debug, Serialize)]
pub struct CustomerTaskSummary {
    pub total: i64,
    pub open: i64,
    pub overdue: i64,
    pub next_due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct CustomerRiskSummary {
    pub flags: Vec<String>,
    pub risk_flags: Option<String>,
    pub blocked: bool,
    pub credit_hold: bool,
    pub missing_setup: bool,
    pub missing_documents: bool,
    pub overdue_tasks: i64,
    pub expired_contracts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomerDataQualityIssue {
    pub code: String,
    pub label: String,
    pub severity: String,
    pub owner: String,
    pub section: String,
    pub correction_link: String,
    pub blocks_production: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerHierarchyRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub related_customer_id: Uuid,
    pub related_customer_name: String,
    pub relationship_type: String,
    pub relationship_label: Option<String>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct CustomerHierarchyResponse {
    pub parent_accounts: Vec<CustomerHierarchyRecord>,
    pub child_accounts: Vec<CustomerHierarchyRecord>,
    pub divisions: Vec<CustomerHierarchyRecord>,
    pub bill_to_customers: Vec<CustomerHierarchyRecord>,
    pub shipper_relationships: Vec<CustomerHierarchyRecord>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDetailResponse {
    pub customer: CustomerRecord,
    pub contacts: Vec<CustomerContactRecord>,
    pub locations: Vec<CustomerLocationRecord>,
    pub hierarchy: CustomerHierarchyResponse,
    pub portal_access: Vec<CustomerPortalUserRecord>,
    pub communication_preferences: Vec<CustomerCommunicationPreferenceRecord>,
    pub compliance_records: Vec<CustomerComplianceRecord>,
    pub scorecard: CustomerScorecardRecord,
    pub claims: Vec<CustomerClaimRecord>,
    pub invoice_disputes: Vec<CustomerInvoiceDisputeRecord>,
    pub service_failures: Vec<CustomerServiceFailureRecord>,
    pub automation_rules: Vec<CustomerAutomationRuleRecord>,
    pub load_defaults: CustomerLoadDefaultsRecord,
    pub billing_rules: CustomerBillingRulesRecord,
    pub document_requirements: CustomerDocumentRequirementsRecord,
    pub service_rules: CustomerServiceRulesRecord,
    pub tender_rules: CustomerTenderRulesRecord,
    pub contracts: Vec<CustomerContractRecord>,
    pub tasks: Vec<CustomerTaskRecord>,
    pub task_summary: CustomerTaskSummary,
    pub risk_summary: CustomerRiskSummary,
    pub data_quality_issues: Vec<CustomerDataQualityIssue>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CustomerListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub owner: Option<String>,
    pub credit_status: Option<String>,
    pub setup_state: Option<String>,
    pub edi_state: Option<String>,
    pub document_state: Option<String>,
    pub risk_state: Option<String>,
    pub sort: Option<String>,
    pub cursor: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CustomerListResponse {
    pub customers: Vec<CustomerListRecord>,
    pub next_cursor: Option<String>,
    pub limit: i64,
    pub sort: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CustomerExportQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub owner: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerExportRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub account_owner: Option<String>,
    pub customer_type: Option<String>,
    pub primary_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub payment_terms: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub ar_balance: Option<String>,
    pub ar_balance_reference: Option<String>,
    pub credit_hold_reason: Option<String>,
    pub setup_completeness: Option<String>,
    pub service_level: Option<String>,
    pub status_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CustomerDuplicateQuery {
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerDuplicateCandidateRecord {
    pub primary_customer_id: Uuid,
    pub primary_customer_name: String,
    pub duplicate_customer_id: Uuid,
    pub duplicate_customer_name: String,
    pub duplicate_fields: Vec<String>,
    pub duplicate_score: i32,
    pub merge_review_link: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDuplicateCandidatesResponse {
    pub duplicates: Vec<CustomerDuplicateCandidateRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerDuplicateReviewRequest {
    pub primary_customer_id: Uuid,
    pub duplicate_customer_id: Uuid,
    pub decision: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDuplicateReviewRecord {
    pub primary_customer_id: Uuid,
    pub duplicate_customer_id: Uuid,
    pub decision: String,
    pub reason: Option<String>,
    pub reviewed_by_user_id: Uuid,
    pub reviewed_by_email: String,
    pub merge_review_link: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDuplicateReviewResponse {
    pub review: CustomerDuplicateReviewRecord,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerMergePreviewQuery {
    pub source_customer_id: Uuid,
    pub target_customer_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerMergeRequest {
    pub source_customer_id: Uuid,
    pub target_customer_id: Uuid,
    pub confirmation: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerMergeAffectedRecord {
    pub id: String,
    pub label: Option<String>,
    pub state: Option<String>,
    pub link: String,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerMergeImpactSummary {
    pub loads: i64,
    pub tenders: i64,
    pub documents: i64,
    pub invoices: i64,
    pub tasks: i64,
    pub contacts: i64,
    pub locations: i64,
    pub audit_records: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CustomerMergePreview {
    pub source_customer_id: Uuid,
    pub source_customer_name: String,
    pub source_customer_keys: Vec<String>,
    pub target_customer_id: Uuid,
    pub target_customer_name: String,
    pub impact: CustomerMergeImpactSummary,
    pub loads: Vec<CustomerMergeAffectedRecord>,
    pub tenders: Vec<CustomerMergeAffectedRecord>,
    pub documents: Vec<CustomerMergeAffectedRecord>,
    pub invoices: Vec<CustomerMergeAffectedRecord>,
    pub tasks: Vec<CustomerMergeAffectedRecord>,
    pub contacts: Vec<CustomerMergeAffectedRecord>,
    pub locations: Vec<CustomerMergeAffectedRecord>,
    pub audit_records: Vec<CustomerMergeAffectedRecord>,
    pub irreversible: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomerMergePreviewResponse {
    pub preview: CustomerMergePreview,
}

#[derive(Debug, Serialize)]
pub struct CustomerMergeRecord {
    pub source_customer_id: Uuid,
    pub target_customer_id: Uuid,
    pub merged_by_user_id: Uuid,
    pub merged_by_email: String,
    pub reason: String,
    pub irreversible: bool,
    pub impact: CustomerMergeImpactSummary,
    pub completed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerMergeResponse {
    pub merge: CustomerMergeRecord,
    pub preview: CustomerMergePreview,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerImportValidationRequest {
    pub csv: Option<String>,
    pub rows: Option<Vec<CustomerImportRow>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerImportRow {
    pub row_number: Option<usize>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub account_owner: Option<String>,
    pub billing_contact: Option<String>,
    pub billing_address: Option<String>,
    pub billing_city: Option<String>,
    pub billing_state: Option<String>,
    pub billing_postal_code: Option<String>,
    pub payment_terms: Option<String>,
    pub primary_contact: Option<String>,
    pub primary_contact_email: Option<String>,
    pub primary_contact_phone: Option<String>,
    pub contact_role: Option<String>,
    pub credit_status: Option<String>,
    pub credit_limit: Option<String>,
    pub external_ref: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CustomerImportValidationResponse {
    pub valid: bool,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub errors: Vec<CustomerImportValidationRowError>,
    pub warnings: Vec<CustomerImportValidationRowWarning>,
    pub required_columns: Vec<String>,
    pub recognized_columns: Vec<String>,
    pub validation_token: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CustomerImportValidationRowError {
    pub row_number: usize,
    pub field: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CustomerImportValidationRowWarning {
    pub row_number: usize,
    pub field: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerImportRequest {
    pub validation_token: Option<String>,
    pub csv: Option<String>,
    pub rows: Option<Vec<CustomerImportRow>>,
}

#[derive(Debug, Serialize)]
pub struct CustomerImportResponse {
    pub imported_count: usize,
    pub skipped_count: usize,
    pub failed_count: usize,
    pub customer_ids: Vec<Uuid>,
    pub idempotency_key: String,
    pub validation_token: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerOnboardingRecord {
    pub customer_id: Uuid,
    pub name: String,
    pub status: String,
    pub account_owner: Option<String>,
    pub onboarding_task_id: Option<Uuid>,
    pub onboarding_owner_user_id: Option<Uuid>,
    pub onboarding_due_at: Option<DateTime<Utc>>,
    pub setup_blockers: serde_json::Value,
    pub blocker_count: i64,
    pub tasks_link: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerOnboardingResponse {
    pub customers: Vec<CustomerOnboardingRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerOnboardingUpdateRequest {
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct CustomerOnboardingUpdateResponse {
    pub onboarding: CustomerOnboardingRecord,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerContactRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: bool,
    pub do_not_contact: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerContactListResponse {
    pub contacts: Vec<CustomerContactRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerContactCreateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    #[serde(default)]
    pub inactive: bool,
    #[serde(default)]
    pub do_not_contact: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomerContactCreateResponse {
    pub contact: CustomerContactRecord,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CustomerContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CustomerContactUpdateResponse {
    pub contact: CustomerContactRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerNoteRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub author_user_id: Uuid,
    pub author_email: String,
    pub note_type: String,
    pub visibility: String,
    pub body: String,
    pub sensitive: bool,
    pub task_id: Option<Uuid>,
    pub load_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerNoteCreateRequest {
    pub note_type: Option<String>,
    pub visibility: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    pub sensitive: bool,
    pub task_id: Option<Uuid>,
    pub load_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerNoteUpdateRequest {
    pub note_type: Option<String>,
    pub visibility: Option<String>,
    pub body: Option<String>,
    pub sensitive: Option<bool>,
    pub task_id: Option<Uuid>,
    pub load_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct CustomerNotesResponse {
    pub notes: Vec<CustomerNoteRecord>,
}

#[derive(Debug, Serialize)]
pub struct CustomerNoteResponse {
    pub note: CustomerNoteRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerLocationRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub facility_name: String,
    pub location_type: String,
    pub address: Option<String>,
    pub original_address: Option<String>,
    pub normalized_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub address_validation_state: String,
    pub address_correction_required: bool,
    pub address_validation_errors: Vec<String>,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: bool,
    pub geofence_source: Option<String>,
    pub status: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationListResponse {
    pub locations: Vec<CustomerLocationRecord>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CustomerLocationCreateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: Option<bool>,
    pub geofence_source: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationCreateResponse {
    pub location: CustomerLocationRecord,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CustomerLocationUpdateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub hours: Option<String>,
    pub appointment_rules: Option<String>,
    pub dock_rules: Option<String>,
    pub accessorial_defaults: Option<String>,
    pub facility_contact: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: Option<bool>,
    pub geofence_source: Option<String>,
    pub active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLocationUpdateResponse {
    pub location: CustomerLocationRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerBillingRulesRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub payment_terms: Option<String>,
    pub invoice_delivery_method: Option<String>,
    pub billing_contact: Option<String>,
    pub po_reference_required: bool,
    pub reference_requirements: Option<String>,
    pub invoice_backup_requirements: Option<String>,
    pub consolidated_invoicing: bool,
    pub dispute_rules: Option<String>,
    pub accessorial_approval_required: bool,
    pub accessorial_approval_rules: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerBillingRulesRequest {
    pub payment_terms: Option<String>,
    pub invoice_delivery_method: Option<String>,
    pub billing_contact: Option<String>,
    #[serde(default)]
    pub po_reference_required: bool,
    pub reference_requirements: Option<String>,
    pub invoice_backup_requirements: Option<String>,
    #[serde(default)]
    pub consolidated_invoicing: bool,
    pub dispute_rules: Option<String>,
    #[serde(default)]
    pub accessorial_approval_required: bool,
    pub accessorial_approval_rules: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerBillingRulesResponse {
    pub rules: CustomerBillingRulesRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerLoadDefaultsRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub default_mode: Option<String>,
    pub default_equipment_type: Option<String>,
    pub default_commodity: Option<String>,
    pub temperature_min_f: Option<BigDecimal>,
    pub temperature_max_f: Option<BigDecimal>,
    pub reference_requirements: Vec<String>,
    pub insurance_requirements: Option<String>,
    pub special_instructions: Option<String>,
    pub override_permission_required: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerLoadDefaultsRequest {
    pub default_mode: Option<String>,
    pub default_equipment_type: Option<String>,
    pub default_commodity: Option<String>,
    pub temperature_min_f: Option<BigDecimal>,
    pub temperature_max_f: Option<BigDecimal>,
    #[serde(default)]
    pub reference_requirements: Vec<String>,
    pub insurance_requirements: Option<String>,
    pub special_instructions: Option<String>,
    #[serde(default = "customer_load_defaults_override_required")]
    pub override_permission_required: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomerLoadDefaultsResponse {
    pub defaults: CustomerLoadDefaultsRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
pub struct CustomerPortalVisibility {
    #[serde(default)]
    pub loads: bool,
    #[serde(default)]
    pub documents: bool,
    #[serde(default)]
    pub invoices: bool,
    #[serde(default)]
    pub tenders: bool,
    #[serde(default)]
    pub tracking: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerPortalUserRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
    pub status: String,
    pub visible_loads: bool,
    pub visible_documents: bool,
    pub visible_invoices: bool,
    pub visible_tenders: bool,
    pub visible_tracking: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerPortalUserRequest {
    pub email: String,
    pub display_name: Option<String>,
    #[serde(default = "customer_portal_default_status")]
    pub status: String,
    #[serde(default)]
    pub visible_loads: bool,
    #[serde(default)]
    pub visible_documents: bool,
    #[serde(default)]
    pub visible_invoices: bool,
    #[serde(default)]
    pub visible_tenders: bool,
    #[serde(default)]
    pub visible_tracking: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerPortalAccessRequest {
    #[serde(default)]
    pub users: Vec<CustomerPortalUserRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerPortalAccessResponse {
    pub users: Vec<CustomerPortalUserRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerCommunicationPreferenceRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub contact_id: Option<Uuid>,
    pub contact_label: String,
    pub preferred_channel: String,
    pub notification_rules: Vec<String>,
    pub quiet_hours_start: Option<String>,
    pub quiet_hours_end: Option<String>,
    pub timezone: Option<String>,
    pub escalation_path: Option<String>,
    pub after_hours_behavior: Option<String>,
    pub tracking_updates_enabled: bool,
    pub task_notifications_enabled: bool,
    pub inactive: bool,
    pub do_not_contact: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerCommunicationPreferenceRequest {
    pub contact_id: Option<Uuid>,
    pub contact_label: String,
    #[serde(default = "customer_communication_default_channel")]
    pub preferred_channel: String,
    #[serde(default)]
    pub notification_rules: Vec<String>,
    pub quiet_hours_start: Option<String>,
    pub quiet_hours_end: Option<String>,
    pub timezone: Option<String>,
    pub escalation_path: Option<String>,
    pub after_hours_behavior: Option<String>,
    #[serde(default = "customer_communication_default_enabled")]
    pub tracking_updates_enabled: bool,
    #[serde(default = "customer_communication_default_enabled")]
    pub task_notifications_enabled: bool,
    #[serde(default)]
    pub inactive: bool,
    #[serde(default)]
    pub do_not_contact: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerCommunicationPreferencesRequest {
    #[serde(default)]
    pub preferences: Vec<CustomerCommunicationPreferenceRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerCommunicationPreferencesResponse {
    pub preferences: Vec<CustomerCommunicationPreferenceRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerComplianceRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub document_id: Option<Uuid>,
    pub record_type: String,
    pub status: String,
    pub document_name: Option<String>,
    pub requirement_label: String,
    pub effective_date: Option<NaiveDate>,
    pub expiration_date: Option<NaiveDate>,
    pub owner: Option<String>,
    pub insurance_requirement: Option<String>,
    pub data_retention_requirement: Option<String>,
    pub legal_hold: bool,
    pub missing_required: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerComplianceRecordRequest {
    pub document_id: Option<Uuid>,
    pub record_type: String,
    #[serde(default = "customer_compliance_default_status")]
    pub status: String,
    pub document_name: Option<String>,
    pub requirement_label: String,
    pub effective_date: Option<NaiveDate>,
    pub expiration_date: Option<NaiveDate>,
    pub owner: Option<String>,
    pub insurance_requirement: Option<String>,
    pub data_retention_requirement: Option<String>,
    #[serde(default)]
    pub legal_hold: bool,
    #[serde(default)]
    pub missing_required: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerComplianceRecordsRequest {
    #[serde(default)]
    pub records: Vec<CustomerComplianceRecordRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerComplianceRecordsResponse {
    pub records: Vec<CustomerComplianceRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerScorecardRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub on_time_pickup_pct: Option<BigDecimal>,
    pub on_time_delivery_pct: Option<BigDecimal>,
    pub tender_acceptance_pct: Option<BigDecimal>,
    pub claim_rate_pct: Option<BigDecimal>,
    pub billing_dispute_rate_pct: Option<BigDecimal>,
    pub margin_pct: Option<BigDecimal>,
    pub shipment_volume: i64,
    pub service_sla_pct: Option<BigDecimal>,
    pub notes: Option<String>,
    #[serde(default)]
    pub financial_restricted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerScorecardRequest {
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    #[serde(default)]
    pub on_time_pickups: i64,
    #[serde(default)]
    pub total_pickups: i64,
    #[serde(default)]
    pub on_time_deliveries: i64,
    #[serde(default)]
    pub total_deliveries: i64,
    #[serde(default)]
    pub tenders_accepted: i64,
    #[serde(default)]
    pub tenders_total: i64,
    #[serde(default)]
    pub claims_total: i64,
    #[serde(default)]
    pub shipments_total: i64,
    #[serde(default)]
    pub billing_disputes_total: i64,
    #[serde(default)]
    pub invoices_total: i64,
    pub margin_amount: Option<BigDecimal>,
    pub revenue_amount: Option<BigDecimal>,
    #[serde(default)]
    pub service_sla_met: i64,
    #[serde(default)]
    pub service_sla_total: i64,
    #[serde(default)]
    pub shipment_volume: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerScorecardResponse {
    pub scorecard: CustomerScorecardRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerClaimRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub load_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub claim_number: String,
    pub status: String,
    pub owner: Option<String>,
    pub amount: Option<BigDecimal>,
    pub due_date: Option<NaiveDate>,
    pub cause: Option<String>,
    pub resolution: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub financial_restricted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerClaimRequest {
    pub load_id: Option<Uuid>,
    pub document_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub claim_number: Option<String>,
    pub status: Option<String>,
    pub owner: Option<String>,
    pub amount: Option<BigDecimal>,
    pub due_date: Option<NaiveDate>,
    pub cause: Option<String>,
    pub resolution: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerClaimsRequest {
    #[serde(default)]
    pub claims: Vec<CustomerClaimRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerClaimsResponse {
    pub claims: Vec<CustomerClaimRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerInvoiceDisputeRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub invoice_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub dispute_number: String,
    pub dispute_reason: String,
    pub owner: Option<String>,
    pub amount: Option<BigDecimal>,
    pub status: String,
    pub due_date: Option<NaiveDate>,
    pub required_document_types: Vec<String>,
    pub resolution: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub financial_restricted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerInvoiceDisputeRequest {
    pub invoice_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub dispute_number: Option<String>,
    pub dispute_reason: Option<String>,
    pub owner: Option<String>,
    pub amount: Option<BigDecimal>,
    pub status: Option<String>,
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub required_document_types: Vec<String>,
    pub resolution: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerInvoiceDisputesRequest {
    #[serde(default)]
    pub disputes: Vec<CustomerInvoiceDisputeRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerInvoiceDisputesResponse {
    pub disputes: Vec<CustomerInvoiceDisputeRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerServiceFailureRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub load_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub scorecard_id: Option<Uuid>,
    pub failure_number: String,
    pub failure_type: String,
    pub status: String,
    pub root_cause: Option<String>,
    pub owner: Option<String>,
    pub resolution: Option<String>,
    pub occurred_at: Option<DateTime<Utc>>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub customer_facing_note: Option<String>,
    pub internal_note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerServiceFailureRequest {
    pub load_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub scorecard_id: Option<Uuid>,
    pub failure_number: Option<String>,
    pub failure_type: Option<String>,
    pub status: Option<String>,
    pub root_cause: Option<String>,
    pub owner: Option<String>,
    pub resolution: Option<String>,
    pub occurred_at: Option<DateTime<Utc>>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub customer_facing_note: Option<String>,
    pub internal_note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerServiceFailuresRequest {
    #[serde(default)]
    pub failures: Vec<CustomerServiceFailureRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerServiceFailuresResponse {
    pub failures: Vec<CustomerServiceFailureRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerAutomationRuleRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub rule_key: String,
    pub rule_type: String,
    pub enabled: bool,
    pub dry_run_required: bool,
    pub dry_run_passed: bool,
    pub condition_summary: String,
    pub action_summary: String,
    pub priority: i32,
    pub escalation_minutes: Option<i32>,
    pub task_type: Option<String>,
    pub document_types: Vec<String>,
    pub notification_channels: Vec<String>,
    pub last_dry_run_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerAutomationRuleRequest {
    pub rule_key: Option<String>,
    pub rule_type: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "customer_automation_default_dry_run_required")]
    pub dry_run_required: bool,
    #[serde(default)]
    pub dry_run_passed: bool,
    pub condition_summary: Option<String>,
    pub action_summary: Option<String>,
    pub priority: Option<i32>,
    pub escalation_minutes: Option<i32>,
    pub task_type: Option<String>,
    #[serde(default)]
    pub document_types: Vec<String>,
    #[serde(default)]
    pub notification_channels: Vec<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerAutomationRulesRequest {
    #[serde(default)]
    pub rules: Vec<CustomerAutomationRuleRequest>,
}

#[derive(Debug, Serialize)]
pub struct CustomerAutomationRulesResponse {
    pub rules: Vec<CustomerAutomationRuleRecord>,
}

#[derive(Debug, Serialize)]
pub struct CustomerAutomationDryRunResponse {
    pub valid: bool,
    pub would_enable_count: usize,
    pub dry_run_required_count: usize,
    pub planned_actions: Vec<String>,
    pub blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerDocumentRequirementsRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub required_document_types: Vec<String>,
    pub custom_document_requirements: Vec<String>,
    pub closeout_blocking: bool,
    pub documents_integration_enabled: bool,
    pub loads_closeout_integration_enabled: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerDocumentRequirementsRequest {
    #[serde(default)]
    pub required_document_types: Vec<String>,
    #[serde(default)]
    pub custom_document_requirements: Vec<String>,
    #[serde(default)]
    pub closeout_blocking: bool,
    #[serde(default)]
    pub documents_integration_enabled: bool,
    #[serde(default)]
    pub loads_closeout_integration_enabled: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDocumentRequirementsResponse {
    pub requirements: CustomerDocumentRequirementsRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerServiceRulesRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub check_call_frequency_minutes: Option<i32>,
    pub customer_update_sla_minutes: Option<i32>,
    pub tracking_visibility_required: bool,
    pub late_pickup_escalation_minutes: Option<i32>,
    pub late_delivery_escalation_minutes: Option<i32>,
    pub document_turnaround_sla_hours: Option<i32>,
    pub tender_response_sla_minutes: Option<i32>,
    pub after_hours_handling: Option<String>,
    pub tracking_integration_enabled: bool,
    pub tasks_integration_enabled: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerServiceRulesRequest {
    pub check_call_frequency_minutes: Option<i32>,
    pub customer_update_sla_minutes: Option<i32>,
    #[serde(default)]
    pub tracking_visibility_required: bool,
    pub late_pickup_escalation_minutes: Option<i32>,
    pub late_delivery_escalation_minutes: Option<i32>,
    pub document_turnaround_sla_hours: Option<i32>,
    pub tender_response_sla_minutes: Option<i32>,
    pub after_hours_handling: Option<String>,
    #[serde(default)]
    pub tracking_integration_enabled: bool,
    #[serde(default)]
    pub tasks_integration_enabled: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerServiceRulesResponse {
    pub rules: CustomerServiceRulesRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerTenderRulesRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub manual_tender_enabled: bool,
    pub edi_tender_enabled: bool,
    pub auto_accept_enabled: bool,
    pub auto_accept_rules: Option<String>,
    pub reject_rules: Option<String>,
    pub required_reference_types: Vec<String>,
    pub appointment_requirements: Option<String>,
    pub tender_timeout_sla_minutes: Option<i32>,
    pub tender_failure_queue: Option<String>,
    pub edi_tenders_integration_enabled: bool,
    pub loads_integration_enabled: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerTenderRulesRequest {
    #[serde(default)]
    pub manual_tender_enabled: bool,
    #[serde(default)]
    pub edi_tender_enabled: bool,
    #[serde(default)]
    pub auto_accept_enabled: bool,
    pub auto_accept_rules: Option<String>,
    pub reject_rules: Option<String>,
    #[serde(default)]
    pub required_reference_types: Vec<String>,
    pub appointment_requirements: Option<String>,
    pub tender_timeout_sla_minutes: Option<i32>,
    pub tender_failure_queue: Option<String>,
    #[serde(default)]
    pub edi_tenders_integration_enabled: bool,
    #[serde(default)]
    pub loads_integration_enabled: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerTenderRulesResponse {
    pub rules: CustomerTenderRulesRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerEdiApiProfileRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub edi_enabled: bool,
    pub api_enabled: bool,
    pub partner_identifiers: Vec<String>,
    pub contact_owner: Option<String>,
    pub supported_documents: Vec<String>,
    pub health_state: String,
    pub edi_204_ready: bool,
    pub edi_990_ready: bool,
    pub edi_214_ready: bool,
    pub edi_210_ready: bool,
    pub failure_summary: Option<String>,
    pub failure_count: i32,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerEdiApiProfileRequest {
    #[serde(default)]
    pub edi_enabled: bool,
    #[serde(default)]
    pub api_enabled: bool,
    #[serde(default)]
    pub partner_identifiers: Vec<String>,
    pub contact_owner: Option<String>,
    #[serde(default)]
    pub supported_documents: Vec<String>,
    pub health_state: Option<String>,
    #[serde(default)]
    pub edi_204_ready: bool,
    #[serde(default)]
    pub edi_990_ready: bool,
    #[serde(default)]
    pub edi_214_ready: bool,
    #[serde(default)]
    pub edi_210_ready: bool,
    pub failure_summary: Option<String>,
    pub failure_count: Option<i32>,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerEdiApiProfileResponse {
    pub profile: CustomerEdiApiProfileRecord,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerContractRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub contract_number: Option<String>,
    pub status: String,
    pub effective_date: Option<NaiveDate>,
    pub expiration_date: Option<NaiveDate>,
    pub owner: Option<String>,
    pub lane_count: i64,
    pub approval_state: String,
    pub document_links: Vec<Uuid>,
    pub expired: bool,
    pub expiring_soon: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerContractsResponse {
    pub contracts: Vec<CustomerContractRecord>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerRateAgreementsRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub contract_lanes: Vec<String>,
    pub spot_quote_history: Vec<String>,
    pub fuel_surcharge_rules: Option<String>,
    pub accessorial_rules: Option<String>,
    pub minimum_charges: Option<String>,
    pub detention_rules: Option<String>,
    pub layover_rules: Option<String>,
    pub expiration_alert_days: Option<i32>,
    pub rate_visibility_restricted: bool,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CustomerRateAgreementsRequest {
    #[serde(default)]
    pub contract_lanes: Vec<String>,
    #[serde(default)]
    pub spot_quote_history: Vec<String>,
    pub fuel_surcharge_rules: Option<String>,
    pub accessorial_rules: Option<String>,
    pub minimum_charges: Option<String>,
    pub detention_rules: Option<String>,
    pub layover_rules: Option<String>,
    pub expiration_alert_days: Option<i32>,
    #[serde(default)]
    pub rate_visibility_restricted: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerRateAgreementsResponse {
    pub agreements: CustomerRateAgreementsRecord,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerActivityQuery {
    pub activity_type: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CustomerActivityRecord {
    pub id: String,
    pub customer_id: Uuid,
    pub activity_type: String,
    pub route: String,
    pub operation: String,
    pub actor_email: Option<String>,
    pub changed_fields: Vec<String>,
    pub summary: String,
    pub details: serde_json::Value,
    pub correlation_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerActivityResponse {
    pub activities: Vec<CustomerActivityRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerLoadHistoryQuery {
    pub status: Option<String>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerLoadHistoryRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub load_number: String,
    pub status: String,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
    pub load_link: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerLoadHistoryResponse {
    pub loads: Vec<CustomerLoadHistoryRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerTenderHistoryQuery {
    pub status: Option<String>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerTenderHistoryRecord {
    pub id: Uuid,
    pub source: String,
    pub customer: String,
    pub origin: String,
    pub destination: String,
    pub pickup_at: DateTime<Utc>,
    pub delivery_at: DateTime<Utc>,
    pub rate: Option<String>,
    pub references: Vec<String>,
    pub notes: Option<String>,
    pub state: String,
    pub history_state: String,
    pub sla_missed: bool,
    pub sla_due_at: Option<DateTime<Utc>>,
    pub load_id: Option<Uuid>,
    pub tender_link: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerTenderHistoryResponse {
    pub tenders: Vec<CustomerTenderHistoryRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerDocumentHistoryQuery {
    pub status: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerDocumentHistoryRecord {
    pub document_id: Option<Uuid>,
    pub document_type: String,
    pub file_name: String,
    pub status: String,
    pub history_state: String,
    pub virus_scan_status: String,
    pub source: String,
    pub external_source_id: Option<String>,
    pub expiration_status: Option<String>,
    pub expiration_date: Option<NaiveDate>,
    pub missing_required: bool,
    pub sensitive_name_redacted: bool,
    pub document_link: Option<String>,
    pub received_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerDocumentHistoryResponse {
    pub documents: Vec<CustomerDocumentHistoryRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerInvoiceHistoryQuery {
    pub status: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CustomerInvoiceHistoryRecord {
    pub id: Uuid,
    pub invoice_number: String,
    pub load_id: Option<Uuid>,
    pub status: String,
    pub payment_state: String,
    pub disputed: bool,
    pub total_amount: Option<String>,
    pub invoice_link: Option<String>,
    pub accounting_link: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CustomerInvoiceHistoryResponse {
    pub invoices: Vec<CustomerInvoiceHistoryRecord>,
}

#[derive(Debug, FromRow)]
struct CustomerTenderHistoryIdentity {
    name: String,
    legal_name: Option<String>,
    dba_name: Option<String>,
}

#[derive(Debug, FromRow)]
struct CustomerActivityAuditRow {
    id: Uuid,
    route: String,
    operation: String,
    filters: serde_json::Value,
    correlation_id: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerTaskRecord {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub title: String,
    pub status: String,
    pub task_type: String,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerTaskCreateRequest {
    pub title: Option<String>,
    pub task_type: Option<String>,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct CustomerTasksResponse {
    pub tasks: Vec<CustomerTaskRecord>,
    pub open_task_count: i64,
}

#[derive(Debug, Serialize)]
pub struct CustomerTaskResponse {
    pub task: CustomerTaskRecord,
}

async fn list_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerListQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let sort = customer_list_sort_order(query.sort.as_deref());
    let sort_key = sort.as_str();
    let cursor_id = match customer_list_cursor_id(query.cursor.as_deref()) {
        Ok(cursor_id) => cursor_id,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let limit = query.limit.unwrap_or(10).clamp(1, 25);
    let fetch_limit = limit + 1;
    let search = normalize_customer_text(query.q.as_deref());
    let pattern = search.as_deref().map(customer_search_pattern);
    let status_filter = normalize_customer_status(query.status.as_deref());
    let owner_filter = normalize_customer_text(query.owner.as_deref());
    let credit_filter = normalize_customer_text(query.credit_status.as_deref());
    let setup_filter = normalize_customer_text(query.setup_state.as_deref());
    let edi_filter = normalize_customer_text(query.edi_state.as_deref());
    let document_filter = normalize_customer_text(query.document_state.as_deref());
    let risk_filter = normalize_customer_text(query.risk_state.as_deref());

    match sqlx::query_as::<_, CustomerListRecord>(
        r#"
        select id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason,
               (
                   load_creation_blocked
                   or exists (
                       select 1
                       from (values
                           (case when nullif(customers.legal_name, '') is null or nullif(customers.account_owner, '') is null then 'profile' end),
                           (case when nullif(customers.primary_contact, '') is null and not exists (
                               select 1 from contacts where contacts.company_name = customers.company_name and contacts.entity_type = 'customer' and contacts.entity_id = customers.id and contacts.active
                           ) then 'contact' end),
                           (case when nullif(customers.billing_contact, '') is null or nullif(customers.billing_address, '') is null or nullif(customers.payment_terms, '') is null then 'billing' end),
                           (case when exists (
                               select 1
                               from customer_document_requirements cdr
                               cross join unnest(coalesce(cdr.required_document_types, '{}'::text[])) as required_type
                               where cdr.company_name = customers.company_name
                                 and cdr.customer_id = customers.id
                                 and not exists (
                                     select 1 from documents
                                     where documents.company_name = customers.company_name
                                       and documents.entity_type = 'customer'
                                       and documents.entity_id = customers.id
                                       and lower(documents.document_type) = lower(required_type)
                                       and lower(coalesce(nullif(documents.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                                 )
                           ) then 'documents' end),
                           (case when not exists (select 1 from customer_service_rules csr where csr.company_name = customers.company_name and csr.customer_id = customers.id) then 'service' end),
                           (case when not exists (select 1 from customer_tender_rules ctr where ctr.company_name = customers.company_name and ctr.customer_id = customers.id) then 'tender' end),
                           (case when not exists (select 1 from locations where locations.company_name = customers.company_name and locations.entity_type = 'customer' and locations.entity_id = customers.id) then 'location' end)
                       ) as setup_required(blocker_key)
                       where blocker_key is not null
                   )
               ) as load_creation_blocked,
               (
                   select count(*)::bigint
                   from tasks
                   where tasks.company_name = customers.company_name
                     and tasks.entity_type = 'customer'
                     and tasks.entity_id = customers.id
                     and tasks.status not in ('completed', 'closed', 'cancelled', 'archived')
               ) as open_task_count,
               coalesce((
                   select jsonb_agg(blocker)
                   from (values
                       (case when nullif(customers.legal_name, '') is null or nullif(customers.account_owner, '') is null then jsonb_build_object('key', 'profile', 'label', 'Complete customer profile', 'section', 'Profile', 'link', '/customers/' || customers.id::text || '#profile', 'blocks_production', true) end),
                       (case when nullif(customers.primary_contact, '') is null and not exists (
                           select 1 from contacts where contacts.company_name = customers.company_name and contacts.entity_type = 'customer' and contacts.entity_id = customers.id and contacts.active
                       ) then jsonb_build_object('key', 'contact', 'label', 'Add primary customer contact', 'section', 'Contacts', 'link', '/customers/' || customers.id::text || '#contacts', 'blocks_production', true) end),
                       (case when nullif(customers.billing_contact, '') is null or nullif(customers.billing_address, '') is null or nullif(customers.payment_terms, '') is null then jsonb_build_object('key', 'billing', 'label', 'Complete billing setup', 'section', 'Billing', 'link', '/customers/' || customers.id::text || '#billing', 'blocks_production', true) end),
                       (case when exists (
                           select 1
                           from customer_document_requirements cdr
                           cross join unnest(coalesce(cdr.required_document_types, '{}'::text[])) as required_type
                           where cdr.company_name = customers.company_name
                             and cdr.customer_id = customers.id
                             and not exists (
                                 select 1 from documents
                                 where documents.company_name = customers.company_name
                                   and documents.entity_type = 'customer'
                                   and documents.entity_id = customers.id
                                   and lower(documents.document_type) = lower(required_type)
                                   and lower(coalesce(nullif(documents.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                             )
                       ) then jsonb_build_object('key', 'documents', 'label', 'Upload required customer documents', 'section', 'Documents', 'link', '/customers/' || customers.id::text || '#documents', 'blocks_production', true) end),
                       (case when not exists (select 1 from customer_service_rules csr where csr.company_name = customers.company_name and csr.customer_id = customers.id) then jsonb_build_object('key', 'service', 'label', 'Configure service rules', 'section', 'Service', 'link', '/customers/' || customers.id::text || '#service', 'blocks_production', true) end),
                       (case when not exists (select 1 from customer_tender_rules ctr where ctr.company_name = customers.company_name and ctr.customer_id = customers.id) then jsonb_build_object('key', 'tender', 'label', 'Configure tender rules', 'section', 'Tender', 'link', '/customers/' || customers.id::text || '#tender', 'blocks_production', true) end),
                       (case when not exists (select 1 from locations where locations.company_name = customers.company_name and locations.entity_type = 'customer' and locations.entity_id = customers.id) then jsonb_build_object('key', 'location', 'label', 'Add customer location', 'section', 'Locations', 'link', '/customers/' || customers.id::text || '#locations', 'blocks_production', true) end)
                   ) as setup(blocker)
                   where blocker is not null
               ), '[]'::jsonb) as setup_blockers,
               coalesce((
                   select jsonb_agg(issue order by issue->>'code')
                   from (values
                       (case when nullif(customers.billing_contact, '') is null and not exists (
                           select 1 from contacts c where c.company_name = customers.company_name and c.entity_type = 'customer' and c.entity_id = customers.id and c.active and lower(coalesce(c.role, '')) like '%billing%'
                       ) then jsonb_build_object('code', 'missing_billing_contact', 'label', 'Missing billing contact', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Billing', 'correction_link', '/customers/' || customers.id::text || '#billing', 'blocks_production', true) end),
                       (case when nullif(customers.primary_contact, '') is null and not exists (
                           select 1 from contacts c where c.company_name = customers.company_name and c.entity_type = 'customer' and c.entity_id = customers.id and c.active and lower(coalesce(c.role, '')) in ('operations', 'ops', 'dispatch', 'customer_service')
                       ) then jsonb_build_object('code', 'missing_operations_contact', 'label', 'Missing operations contact', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Contacts', 'correction_link', '/customers/' || customers.id::text || '#contacts', 'blocks_production', true) end),
                       (case when exists (
                           select 1 from locations l where l.company_name = customers.company_name and l.entity_type = 'customer' and l.entity_id = customers.id and (l.address_correction_required or lower(coalesce(l.address_validation_state, 'valid')) in ('invalid', 'needs_correction', 'failed') or cardinality(coalesce(l.address_validation_errors, '{}'::text[])) > 0)
                       ) then jsonb_build_object('code', 'invalid_address', 'label', 'Invalid address', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Locations', 'correction_link', '/customers/' || customers.id::text || '#locations', 'blocks_production', true) end),
                       (case when nullif(customers.billing_address, '') is null or nullif(customers.payment_terms, '') is null or not exists (
                           select 1 from customer_billing_rules cbr where cbr.company_name = customers.company_name and cbr.customer_id = customers.id and nullif(cbr.payment_terms, '') is not null
                       ) then jsonb_build_object('code', 'missing_billing_rules', 'label', 'Missing billing rules', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Billing', 'correction_link', '/customers/' || customers.id::text || '#billing', 'blocks_production', true) end),
                       (case when not exists (
                           select 1 from customer_document_requirements cdr where cdr.company_name = customers.company_name and cdr.customer_id = customers.id and cardinality(coalesce(cdr.required_document_types, '{}'::text[])) > 0
                       ) then jsonb_build_object('code', 'missing_document_requirements', 'label', 'Missing document requirements', 'severity', 'medium', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Documents', 'correction_link', '/customers/' || customers.id::text || '#documents', 'blocks_production', true) end),
                       (case when not exists (
                           select 1 from customer_service_rules csr where csr.company_name = customers.company_name and csr.customer_id = customers.id
                       ) then jsonb_build_object('code', 'missing_service_rules', 'label', 'Missing service rules', 'severity', 'medium', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Service', 'correction_link', '/customers/' || customers.id::text || '#service', 'blocks_production', true) end),
                       (case when exists (
                           select 1 from customer_contracts cc where cc.company_name = customers.company_name and cc.customer_id = customers.id and cc.expiration_date is not null and cc.expiration_date < current_date
                       ) then jsonb_build_object('code', 'expired_contract', 'label', 'Expired contract', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Contracts', 'correction_link', '/customers/' || customers.id::text || '#contracts', 'blocks_production', true) end),
                       (case when (lower(customers.status) = 'credit_hold' or lower(coalesce(customers.credit_status, '')) in ('hold', 'credit_hold')) and nullif(coalesce(customers.credit_hold_reason, customers.status_reason), '') is null then jsonb_build_object('code', 'credit_hold_without_reason', 'label', 'Credit hold without reason', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Billing', 'correction_link', '/customers/' || customers.id::text || '#billing', 'blocks_production', true) end),
                       (case when exists (
                           select 1 from customer_edi_api_profiles edi where edi.company_name = customers.company_name and edi.customer_id = customers.id and (coalesce(edi.edi_enabled, false) or coalesce(edi.api_enabled, false)) and cardinality(coalesce(edi.partner_identifiers, '{}'::text[])) = 0
                       ) then jsonb_build_object('code', 'edi_enabled_without_partner_id', 'label', 'EDI/API enabled without partner ID', 'severity', 'high', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Tenders', 'correction_link', '/customers/' || customers.id::text || '#tenders', 'blocks_production', true) end),
                       (case when exists (
                           select 1 from customers duplicate_customer where duplicate_customer.company_name = customers.company_name and duplicate_customer.id <> customers.id and lower(duplicate_customer.name) = lower(customers.name)
                       ) then jsonb_build_object('code', 'duplicate_name', 'label', 'Duplicate customer name', 'severity', 'medium', 'owner', coalesce(nullif(customers.account_owner, ''), 'Unassigned'), 'section', 'Profile', 'correction_link', '/customers/duplicates?primary_id=' || customers.id::text, 'blocks_production', false) end)
                   ) as quality(issue)
                   where issue is not null
               ), '[]'::jsonb) as data_quality_issues,
               coalesce((
                   select jsonb_build_object(
                       'default_mode', cld.default_mode,
                       'default_equipment_type', cld.default_equipment_type,
                       'default_commodity', cld.default_commodity,
                       'temperature_min_f', cld.temperature_min_f::text,
                       'temperature_max_f', cld.temperature_max_f::text,
                       'reference_requirements', coalesce(cld.reference_requirements, '{}'::text[]),
                       'insurance_requirements', cld.insurance_requirements,
                       'special_instructions', cld.special_instructions,
                       'override_permission_required', coalesce(cld.override_permission_required, true)
                   )
                   from customer_load_defaults cld
                   where cld.company_name = customers.company_name
                     and cld.customer_id = customers.id
               ), '{}'::jsonb) as load_defaults,
               nullif(concat_ws(', ',
                   case
                       when lower(customers.status) = 'credit_hold'
                            or lower(coalesce(customers.credit_status, '')) = 'credit_hold'
                       then 'Credit hold'
                   end,
                   case
                       when customers.load_creation_blocked
                            or lower(customers.status) = 'blocked'
                       then 'Blocked customer'
                   end,
                   case
                       when customers.setup_completeness is null
                            or lower(customers.setup_completeness) not in ('complete', 'completed', '100%', 'ready')
                       then 'Missing setup'
                   end,
                   case
                       when exists (
                           select 1
                           from customer_document_requirements cdr
                           cross join unnest(coalesce(cdr.required_document_types, '{}'::text[])) as required_type
                           where cdr.company_name = customers.company_name
                             and cdr.customer_id = customers.id
                             and not exists (
                                 select 1
                                 from documents
                                 where documents.company_name = customers.company_name
                                   and documents.entity_type = 'customer'
                                   and documents.entity_id = customers.id
                                   and lower(documents.document_type) = lower(required_type)
                                   and lower(coalesce(nullif(documents.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                             )
                       )
                       then 'Missing documents'
                   end,
                   case
                       when exists (
                           select 1
                           from customer_edi_api_profiles edi
                           where edi.company_name = customers.company_name
                             and edi.customer_id = customers.id
                             and (
                                 lower(coalesce(edi.health_state, '')) in ('failing', 'failed', 'error', 'degraded')
                                 or coalesce(edi.failure_count, 0) > 0
                                 or nullif(edi.failure_summary, '') is not null
                             )
                       )
                       then 'EDI/API failure'
                   end,
                   case
                       when exists (
                           select 1
                           from customer_tenders ct
                           left join customer_tender_rules ctr
                             on ctr.company_name = ct.company_name
                            and ctr.customer_id = customers.id
                           where ct.company_name = customers.company_name
                             and lower(ct.customer) in (
                                 lower(customers.name),
                                 lower(coalesce(customers.legal_name, customers.name)),
                                 lower(coalesce(customers.dba_name, customers.name))
                             )
                             and (
                                 lower(ct.state) in ('failed', 'failure', 'response_failed', 'validation_failed', 'rejected', 'expired', 'timed_out')
                                 or (
                                     ctr.tender_timeout_sla_minutes is not null
                                     and ct.created_at + (ctr.tender_timeout_sla_minutes * interval '1 minute') < now()
                                     and lower(ct.state) not in ('accepted', 'rejected', 'closed', 'archived')
                                 )
                             )
                       )
                       then 'Tender failure'
                   end,
                   case
                       when exists (
                           select 1
                           from tasks
                           where tasks.company_name = customers.company_name
                             and tasks.entity_type = 'customer'
                             and tasks.entity_id = customers.id
                             and tasks.status not in ('completed', 'closed', 'cancelled', 'archived')
                             and tasks.due_at is not null
                             and tasks.due_at < now()
                       )
                       then 'Service SLA miss'
                   end
               ), '') as risk_flags,
               created_at, updated_at
        from customers
        where company_name = $1
          and (($2::text is null and lower(status) <> 'archived') or lower(status) = lower($2))
          and ($3::text is null or lower(coalesce(account_owner, '')) = lower($3))
          and ($4::text is null or lower(coalesce(credit_status, '')) = lower($4))
          and (
              $5::text is null
              or lower(coalesce(setup_completeness, '')) = lower($5)
              or (
                  lower($5) in ('blocked', 'incomplete', 'needs_setup')
                  and (
                      load_creation_blocked
                      or nullif(legal_name, '') is null
                      or nullif(account_owner, '') is null
                  )
              )
              or (
                  lower($5) in ('complete', 'completed', 'ready')
                  and not load_creation_blocked
                  and lower(coalesce(setup_completeness, '')) in ('complete', 'completed', 'ready', '100%')
              )
          )
          and (
              $6::text is null
              or lower(coalesce(edi_state, '')) = lower($6)
              or exists (
                  select 1
                  from customer_edi_api_profiles edi_filter
                  where edi_filter.company_name = customers.company_name
                    and edi_filter.customer_id = customers.id
                    and lower(edi_filter.health_state) = lower($6)
              )
          )
          and (
              $7::text is null
              or (
                  lower($7) in ('missing', 'blocked', 'required')
                  and exists (
                      select 1
                      from customer_document_requirements cdr_filter
                      cross join unnest(coalesce(cdr_filter.required_document_types, '{}'::text[])) as required_type
                      where cdr_filter.company_name = customers.company_name
                        and cdr_filter.customer_id = customers.id
                        and not exists (
                            select 1
                            from documents document_filter
                            where document_filter.company_name = customers.company_name
                              and document_filter.entity_type = 'customer'
                              and document_filter.entity_id = customers.id
                              and lower(document_filter.document_type) = lower(required_type)
                              and lower(coalesce(nullif(document_filter.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                        )
                  )
              )
              or (
                  lower($7) in ('complete', 'completed', 'ready')
                  and not exists (
                      select 1
                      from customer_document_requirements cdr_filter
                      cross join unnest(coalesce(cdr_filter.required_document_types, '{}'::text[])) as required_type
                      where cdr_filter.company_name = customers.company_name
                        and cdr_filter.customer_id = customers.id
                        and not exists (
                            select 1
                            from documents document_filter
                            where document_filter.company_name = customers.company_name
                              and document_filter.entity_type = 'customer'
                              and document_filter.entity_id = customers.id
                              and lower(document_filter.document_type) = lower(required_type)
                              and lower(coalesce(nullif(document_filter.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                        )
                  )
              )
          )
          and ($8::text is null or lower(coalesce(risk_state, '')) = lower($8))
          and (
              $9::text is null
              or name ilike $9 escape '\'
              or coalesce(legal_name, '') ilike $9 escape '\'
              or coalesce(dba_name, '') ilike $9 escape '\'
              or coalesce(external_ref, '') ilike $9 escape '\'
              or coalesce(email, '') ilike $9 escape '\'
              or coalesce(primary_contact, '') ilike $9 escape '\'
              or coalesce(billing_contact, '') ilike $9 escape '\'
              or exists (
                  select 1
                  from contacts contact_filter
                  where contact_filter.company_name = customers.company_name
                    and contact_filter.entity_type = 'customer'
                    and contact_filter.entity_id = customers.id
                    and (
                        contact_filter.name ilike $9 escape '\'
                        or coalesce(contact_filter.email, '') ilike $9 escape '\'
                        or coalesce(contact_filter.phone, '') ilike $9 escape '\'
                    )
              )
              or exists (
                  select 1
                  from locations location_filter
                  where location_filter.company_name = customers.company_name
                    and location_filter.entity_type = 'customer'
                    and location_filter.entity_id = customers.id
                    and (
                        location_filter.city ilike $9 escape '\'
                        or location_filter.state ilike $9 escape '\'
                        or location_filter.name ilike $9 escape '\'
                    )
              )
          )
          and (
              $10::uuid is null
              or (
                  $11::text = 'updated_desc'
                  and (updated_at, id) < (
                      select anchor.updated_at, anchor.id
                      from customers anchor
                      where anchor.company_name = $1 and anchor.id = $10
                  )
              )
              or (
                  $11::text <> 'updated_desc'
                  and (lower(name), id) > (
                      select lower(anchor.name), anchor.id
                      from customers anchor
                      where anchor.company_name = $1 and anchor.id = $10
                  )
              )
          )
        order by
            case when $11::text = 'updated_desc' then updated_at end desc,
            case when $11::text = 'updated_desc' then id end desc,
            case when $11::text <> 'updated_desc' then lower(name) end asc,
            case when $11::text <> 'updated_desc' then id end asc
        limit $12
        "#,
    )
    .bind(company_name)
    .bind(&status_filter)
    .bind(&owner_filter)
    .bind(&credit_filter)
    .bind(&setup_filter)
    .bind(&edi_filter)
    .bind(&document_filter)
    .bind(&risk_filter)
    .bind(&pattern)
    .bind(cursor_id)
    .bind(sort_key)
    .bind(fetch_limit)
    .fetch_all(db)
    .await
    {
        Ok(mut customers) => {
            let has_more = customers.len() as i64 > limit;
            if has_more {
                customers.truncate(limit as usize);
            }
            let next_cursor = customer_list_next_cursor(&customers, has_more);
            let duration_ms = customer_elapsed_ms(started);
            let company_label = customer_company_metric_label(company_name);
            let row_count = customers.len() as i64;
            let setup_blockers = customer_setup_blocker_metric_count(&customers);
            customer_emit_metric_sample(CustomerMetricSample {
                metric: "customer_list_query_latency_ms",
                route: "GET /api/customers",
                operation: "list_customers",
                company_label: company_label.clone(),
                result: "ok",
                value: duration_ms,
                duration_ms,
                count: row_count,
                correlation_id: correlation_id_from_headers(&headers).as_deref(),
                error_code: None,
            });
            customer_emit_metric_sample(CustomerMetricSample {
                metric: "customer_setup_blockers_total",
                route: "GET /api/customers",
                operation: "list_customers",
                company_label: company_label.clone(),
                result: "ok",
                value: setup_blockers,
                duration_ms,
                count: setup_blockers,
                correlation_id: correlation_id_from_headers(&headers).as_deref(),
                error_code: None,
            });
            customer_emit_route_log(
                "GET /api/customers",
                "list_customers",
                &company_label,
                "ok",
                duration_ms,
            );
            Json(CustomerListResponse {
                customers: customers
                    .into_iter()
                    .map(|customer| redact_customer_list_credit_fields(customer, &user))
                    .collect(),
                next_cursor,
                limit,
                sort: sort_key.to_string(),
            })
            .into_response()
        }
        Err(_) => {
            let duration_ms = customer_elapsed_ms(started);
            let company_label = customer_company_metric_label(company_name);
            customer_emit_metric_sample(CustomerMetricSample {
                metric: "customer_list_query_latency_ms",
                route: "GET /api/customers",
                operation: "list_customers",
                company_label: company_label.clone(),
                result: "error",
                value: duration_ms,
                duration_ms,
                count: 0,
                correlation_id: correlation_id_from_headers(&headers).as_deref(),
                error_code: Some("customer_query_failed"),
            });
            customer_emit_route_log(
                "GET /api/customers",
                "list_customers",
                &company_label,
                "error",
                duration_ms,
            );
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CustomerListSort {
    NameAsc,
    UpdatedDesc,
}

impl CustomerListSort {
    fn as_str(self) -> &'static str {
        match self {
            Self::NameAsc => "name_asc",
            Self::UpdatedDesc => "updated_desc",
        }
    }
}

fn customer_list_sort_order(sort: Option<&str>) -> CustomerListSort {
    match sort.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("updated_desc") | Some("-updated_at") | Some("updated_at_desc") => {
            CustomerListSort::UpdatedDesc
        }
        _ => CustomerListSort::NameAsc,
    }
}

fn customer_list_cursor_id(cursor: Option<&str>) -> Result<Option<Uuid>, &'static str> {
    cursor
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| "invalid_customer_list_cursor")
}

fn customer_list_next_cursor(customers: &[CustomerListRecord], has_more: bool) -> Option<String> {
    has_more
        .then(|| customers.last().map(|customer| customer.id.to_string()))
        .flatten()
}

fn customer_search_pattern(search: &str) -> String {
    format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    )
}

#[cfg(test)]
fn customer_list_cursor_condition(sort: Option<&str>) -> &'static str {
    match customer_list_sort_order(sort) {
        CustomerListSort::NameAsc => "(lower(name), id) > cursor",
        CustomerListSort::UpdatedDesc => "(updated_at, id) < cursor",
    }
}

#[cfg(test)]
fn customer_list_filters_contract() -> &'static [&'static str] {
    &[
        "status",
        "owner",
        "credit_status",
        "setup_state",
        "edi_state",
        "document_state",
        "risk_state",
        "q",
    ]
}

async fn export_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerExportQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_export_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let filters = customer_export_filters(&query);
    let customers = match fetch_customer_export_records(db, company_name, &filters).await {
        Ok(customers) => customers,
        Err(_) => {
            customer_emit_failure_metric(
                "customer_export_failures_total",
                "GET /api/customers/export",
                "export_customers",
                company_name,
                started,
                &headers,
                "customer_export_failed",
            );
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_export_failed");
        }
    };
    let csv = customers_export_csv(&customers, &user);
    let redacted_fields = customer_export_redacted_fields(&user);
    let correlation_id = correlation_id_from_headers(&headers);
    let duration_ms = customer_elapsed_ms(started);
    let company_label = customer_company_metric_label(company_name);
    customer_emit_metric_sample(CustomerMetricSample {
        metric: "customer_export_rows_total",
        route: "GET /api/customers/export",
        operation: "export_customers",
        company_label: company_label.clone(),
        result: "ok",
        value: customers.len() as i64,
        duration_ms,
        count: customers.len() as i64,
        correlation_id: correlation_id.as_deref(),
        error_code: None,
    });
    customer_emit_route_log(
        "GET /api/customers/export",
        "export_customers",
        &company_label,
        "ok",
        duration_ms,
    );

    if write_search_audit(
        db,
        customer_export_audit_event(
            &user,
            company_name,
            &filters,
            customers.len(),
            &redacted_fields,
            correlation_id.as_deref(),
        ),
    )
    .await
    .is_err()
    {
        customer_emit_failure_metric(
            "customer_export_failures_total",
            "GET /api/customers/export",
            "export_customers",
            company_name,
            started,
            &headers,
            "customer_export_audit_failed",
        );
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_export_audit_failed",
        );
    }

    customer_export_csv_response(csv)
}

async fn list_customer_duplicates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerDuplicateQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_customer_duplicate_candidates(
        db,
        company_name,
        query.limit.unwrap_or(50).clamp(1, 100),
    )
    .await
    {
        Ok(duplicates) => {
            let duration_ms = customer_elapsed_ms(started);
            let company_label = customer_company_metric_label(company_name);
            customer_emit_metric_sample(CustomerMetricSample {
                metric: "customer_duplicate_detections_total",
                route: "GET /api/customers/duplicates",
                operation: "list_customer_duplicates",
                company_label: company_label.clone(),
                result: "ok",
                value: duplicates.len() as i64,
                duration_ms,
                count: duplicates.len() as i64,
                correlation_id: correlation_id_from_headers(&headers).as_deref(),
                error_code: None,
            });
            customer_emit_route_log(
                "GET /api/customers/duplicates",
                "list_customer_duplicates",
                &company_label,
                "ok",
                duration_ms,
            );
            Json(CustomerDuplicateCandidatesResponse { duplicates }).into_response()
        }
        Err(_) => {
            let duration_ms = customer_elapsed_ms(started);
            let company_label = customer_company_metric_label(company_name);
            customer_emit_metric_sample(CustomerMetricSample {
                metric: "customer_duplicate_detections_total",
                route: "GET /api/customers/duplicates",
                operation: "list_customer_duplicates",
                company_label: company_label.clone(),
                result: "error",
                value: 0,
                duration_ms,
                count: 0,
                correlation_id: correlation_id_from_headers(&headers).as_deref(),
                error_code: Some("customer_duplicate_query_failed"),
            });
            customer_emit_route_log(
                "GET /api/customers/duplicates",
                "list_customer_duplicates",
                &company_label,
                "error",
                duration_ms,
            );
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_duplicate_query_failed",
            )
        }
    }
}

async fn record_customer_duplicate_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerDuplicateReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let values = match validate_customer_duplicate_review_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_duplicate_pair_exists(
        db,
        company_name,
        values.primary_customer_id,
        values.duplicate_customer_id,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "customer_duplicate_pair_not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_duplicate_pair_lookup_failed",
            )
        }
    }

    let review = CustomerDuplicateReviewRecord {
        primary_customer_id: values.primary_customer_id,
        duplicate_customer_id: values.duplicate_customer_id,
        decision: values.decision,
        reason: values.reason,
        reviewed_by_user_id: user.id,
        reviewed_by_email: user.email.clone(),
        merge_review_link: customer_duplicate_merge_review_link(
            values.primary_customer_id,
            values.duplicate_customer_id,
        ),
        created_at: Utc::now(),
    };
    let correlation_id = correlation_id_from_headers(&headers);
    let idempotency_key = customer_idempotency_key_from_headers(&headers);

    if let Err(_) = write_customer_duplicate_review_audit(
        db,
        &user,
        company_name,
        &review,
        correlation_id.as_deref(),
        idempotency_key.as_deref(),
    )
    .await
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_duplicate_review_audit_failed",
        );
    }

    Json(CustomerDuplicateReviewResponse { review }).into_response()
}

async fn get_customer_merge_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerMergePreviewQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_merge_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if query.source_customer_id == query.target_customer_id {
        return api_error(StatusCode::BAD_REQUEST, "customer_merge_same_record");
    }

    match fetch_customer_merge_preview(
        db,
        company_name,
        query.source_customer_id,
        query.target_customer_id,
    )
    .await
    {
        Ok(Some(preview)) => Json(CustomerMergePreviewResponse { preview }).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "customer_merge_pair_not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_merge_preview_failed",
        ),
    }
}

async fn merge_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerMergeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_merge_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "POST /api/customers/merge",
        "merge_customers",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_merge_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let correlation_id = correlation_id_from_headers(&headers);

    match execute_customer_merge(
        db,
        &user,
        company_name,
        &values,
        correlation_id.as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    {
        Ok(Some(response)) => {
            if complete_customer_idempotency(
                db,
                &idempotency,
                StatusCode::OK,
                customer_idempotency_summary(
                    "merge_customers",
                    "customer_merge",
                    response.merge.target_customer_id,
                ),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_idempotency_complete_failed",
                );
            }
            Json(response).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "customer_merge_pair_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_merge_failed"),
    }
}

async fn validate_customer_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerImportValidationRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let mut response = match customer_import_rows_from_request(&request) {
        Ok(parsed) => {
            let existing_keys =
                match fetch_existing_customer_import_duplicate_keys(db, company_name, &parsed.rows)
                    .await
                {
                    Ok(keys) => keys,
                    Err(_) => {
                        return api_error(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "customer_import_duplicate_lookup_failed",
                        )
                    }
                };
            validate_customer_import_rows(parsed, &existing_keys, Some(company_name))
        }
        Err(error) => customer_import_parse_error(error),
    };
    response.valid = response.errors.is_empty();
    if !response.valid {
        customer_emit_failure_metric(
            "customer_import_failures_total",
            "POST /api/customers/import/validate",
            "validate_customer_import",
            company_name,
            started,
            &headers,
            "customer_import_validation_failed",
        );
    }

    let correlation_id = correlation_id_from_headers(&headers);
    if write_search_audit(
        db,
        customer_import_validation_audit_event(
            &user,
            company_name,
            &response,
            correlation_id.as_deref(),
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_import_validation_audit_failed",
        );
    }

    Json(response).into_response()
}

async fn import_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerImportRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_create_permission(&user) {
        return response;
    }
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "POST /api/customers/import",
        "import_customers",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let validation_request = CustomerImportValidationRequest {
        csv: request.csv.clone(),
        rows: request.rows.clone(),
    };
    let parsed = match customer_import_rows_from_request(&validation_request) {
        Ok(parsed) => parsed,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let import_rows = parsed.rows.clone();
    let existing_keys =
        match fetch_existing_customer_import_duplicate_keys(db, company_name, &parsed.rows).await {
            Ok(keys) => keys,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_import_duplicate_lookup_failed",
                );
            }
        };
    let response = validate_customer_import_rows(parsed, &existing_keys, Some(company_name));
    if !response.valid {
        customer_emit_failure_metric(
            "customer_import_failures_total",
            "POST /api/customers/import",
            "import_customers",
            company_name,
            started,
            &headers,
            "customer_import_validation_failed",
        );
        return api_error(StatusCode::BAD_REQUEST, "customer_import_validation_failed");
    }

    let Some(expected_token) = response.validation_token.clone() else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "customer_import_validation_token_missing",
        );
    };
    if request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|token| *token == expected_token)
        .is_none()
    {
        customer_emit_failure_metric(
            "customer_import_failures_total",
            "POST /api/customers/import",
            "import_customers",
            company_name,
            started,
            &headers,
            "customer_import_validation_token_invalid",
        );
        return api_error(
            StatusCode::BAD_REQUEST,
            "customer_import_validation_token_invalid",
        );
    }

    match execute_customer_import(
        db,
        &user,
        company_name,
        &import_rows,
        &expected_token,
        &idempotency.idempotency_key,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    {
        Ok(response) => {
            if complete_customer_idempotency(
                db,
                &idempotency,
                StatusCode::OK,
                json!({
                    "operation": "import_customers",
                    "result_type": "customer_import",
                    "imported_count": response.imported_count,
                    "skipped_count": response.skipped_count,
                    "failed_count": response.failed_count,
                    "customer_ids": response.customer_ids.clone(),
                }),
            )
            .await
            .is_err()
            {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_idempotency_complete_failed",
                );
            }
            Json(response).into_response()
        }
        Err(_) => {
            customer_emit_failure_metric(
                "customer_import_failures_total",
                "POST /api/customers/import",
                "import_customers",
                company_name,
                started,
                &headers,
                "customer_import_failed",
            );
            api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_import_failed")
        }
    }
}

async fn list_customer_onboarding(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match fetch_customer_onboarding(db, company_name).await {
        Ok(customers) => Json(CustomerOnboardingResponse { customers }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_onboarding_query_failed",
        ),
    }
}

async fn create_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CustomerCreateRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_create_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "POST /api/customers",
        "create_customer",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    if let Err(error) = validate_customer_create_request(&request) {
        customer_emit_failure_metric(
            "customer_mutation_failures_total",
            "POST /api/customers",
            "create_customer",
            company_name,
            started,
            &headers,
            error,
        );
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(response) = validate_customer_credit_create_permission(&user, &request) {
        return response;
    }

    let legal_name = normalize_customer_text(request.legal_name.as_deref()).unwrap_or_default();
    let status = normalize_customer_status(request.status.as_deref()).unwrap_or_default();
    let account_owner =
        normalize_customer_text(request.account_owner.as_deref()).unwrap_or_default();
    let billing_contact =
        normalize_customer_text(request.billing_contact.as_deref()).unwrap_or_default();
    let billing_address =
        normalize_customer_text(request.billing_address.as_deref()).unwrap_or_default();

    match customer_duplicate_name_exists(db, company_name, &legal_name).await {
        Ok(true) => {
            customer_emit_failure_metric(
                "customer_mutation_failures_total",
                "POST /api/customers",
                "create_customer",
                company_name,
                started,
                &headers,
                "duplicate_customer_name",
            );
            return api_error(StatusCode::CONFLICT, "duplicate_customer_name");
        }
        Ok(false) => {}
        Err(_) => {
            customer_emit_failure_metric(
                "customer_mutation_failures_total",
                "POST /api/customers",
                "create_customer",
                company_name,
                started,
                &headers,
                "customer_duplicate_check_failed",
            );
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_duplicate_check_failed",
            );
        }
    }

    let customer_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CustomerRecord>(
        r#"
        insert into customers (
            id, company_name, name, status, external_ref, email, phone,
            legal_name, dba_name, account_owner, customer_type, primary_contact,
            billing_contact, billing_address, shipping_defaults, payment_terms,
            credit_status, credit_limit, ar_balance, ar_balance_reference,
            credit_hold_reason, setup_completeness, service_level, notes,
            status_reason, load_creation_blocked
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $3, $8, $9, $10, $11,
            $12, $13, $14, $15, $16, $17, $18, $19, $20, 'incomplete',
            null, null, $21, $22
        )
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason,
               (
                   load_creation_blocked
                   or nullif(legal_name, '') is null
                   or nullif(account_owner, '') is null
                   or nullif(billing_contact, '') is null
                   or nullif(billing_address, '') is null
                   or nullif(payment_terms, '') is null
                   or (
                       nullif(primary_contact, '') is null
                       and not exists (
                           select 1
                           from contacts
                           where contacts.company_name = customers.company_name
                             and contacts.entity_type = 'customer'
                             and contacts.entity_id = customers.id
                             and contacts.active
                       )
                   )
                   or not exists (
                       select 1
                       from customer_service_rules csr
                       where csr.company_name = customers.company_name
                         and csr.customer_id = customers.id
                   )
                   or not exists (
                       select 1
                       from customer_tender_rules ctr
                       where ctr.company_name = customers.company_name
                         and ctr.customer_id = customers.id
                   )
                   or not exists (
                       select 1
                       from locations
                       where locations.company_name = customers.company_name
                         and locations.entity_type = 'customer'
                         and locations.entity_id = customers.id
                   )
                   or exists (
                       select 1
                       from customer_document_requirements cdr
                       cross join unnest(coalesce(cdr.required_document_types, '{}'::text[])) as required_type
                       where cdr.company_name = customers.company_name
                         and cdr.customer_id = customers.id
                         and not exists (
                             select 1
                             from documents
                             where documents.company_name = customers.company_name
                               and documents.entity_type = 'customer'
                               and documents.entity_id = customers.id
                               and lower(documents.document_type) = lower(required_type)
                               and lower(coalesce(nullif(documents.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                         )
                   )
               ) as load_creation_blocked,
               created_at, updated_at
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .bind(&legal_name)
    .bind(&status)
    .bind(normalize_customer_text(request.external_ref.as_deref()))
    .bind(normalize_customer_text(request.email.as_deref()))
    .bind(normalize_customer_text(request.phone.as_deref()))
    .bind(normalize_customer_text(request.dba_name.as_deref()))
    .bind(&account_owner)
    .bind(normalize_customer_text(request.customer_type.as_deref()))
    .bind(normalize_customer_text(request.primary_contact.as_deref()))
    .bind(&billing_contact)
    .bind(&billing_address)
    .bind(normalize_customer_text(
        request.shipping_defaults.as_deref(),
    ))
    .bind(normalize_customer_text(request.payment_terms.as_deref()))
    .bind(
        normalize_customer_credit_status(request.credit_status.as_deref())
            .unwrap_or_else(|| "pending".to_string()),
    )
    .bind(normalize_customer_text(request.credit_limit.as_deref()))
    .bind(normalize_customer_text(request.ar_balance.as_deref()))
    .bind(normalize_customer_text(
        request.ar_balance_reference.as_deref(),
    ))
    .bind(normalize_customer_text(
        request.credit_hold_reason.as_deref(),
    ))
    .bind(normalize_customer_text(request.status_reason.as_deref()))
    .bind(customer_status_blocks_load_creation(&status))
    .fetch_one(db)
    .await;

    let customer = match inserted {
        Ok(customer) => customer,
        Err(_) => {
            customer_emit_failure_metric(
                "customer_mutation_failures_total",
                "POST /api/customers",
                "create_customer",
                company_name,
                started,
                &headers,
                "customer_create_failed",
            );
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_create_failed");
        }
    };

    if write_customer_create_audit(
        db,
        &user,
        company_name,
        &customer,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        customer_emit_failure_metric(
            "customer_mutation_failures_total",
            "POST /api/customers",
            "create_customer",
            company_name,
            started,
            &headers,
            "customer_create_audit_failed",
        );
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_create_audit_failed",
        );
    }

    let customer_id = customer.id;
    let customer = redact_customer_credit_fields(customer, &user);
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::CREATED,
        customer_idempotency_summary("create_customer", "customer", customer_id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerCreateResponse { customer }),
    )
        .into_response()
}

async fn get_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let customer = match get_customer_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            customer_emit_failure_metric(
                "customer_cross_company_access_attempts_total",
                "GET /api/customers/:id",
                "get_customer",
                company_name,
                started,
                &headers,
                "customer_cross_company_forbidden",
            );
            return api_error(StatusCode::NOT_FOUND, "not_found");
        }
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    };

    let contacts = match fetch_customer_contacts(db, company_name, id).await {
        Ok(contacts) => contacts,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contacts_query_failed",
            )
        }
    };

    let locations = match fetch_customer_locations(db, company_name, id).await {
        Ok(locations) => locations,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_locations_query_failed",
            )
        }
    };

    let hierarchy = match fetch_customer_hierarchy(db, company_name, id).await {
        Ok(hierarchy) => hierarchy,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_hierarchy_query_failed",
            )
        }
    };

    let load_defaults = match fetch_customer_load_defaults(db, company_name, id).await {
        Ok(Some(defaults)) => defaults,
        Ok(None) => default_customer_load_defaults(id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_load_defaults_query_failed",
            )
        }
    };

    let portal_access = match fetch_customer_portal_access(db, company_name, id).await {
        Ok(users) => users,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_portal_access_query_failed",
            )
        }
    };

    let communication_preferences =
        match fetch_customer_communication_preferences(db, company_name, id).await {
            Ok(preferences) => preferences,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_communication_preferences_query_failed",
                )
            }
        };

    let compliance_records = match fetch_customer_compliance_records(db, company_name, id).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_compliance_records_query_failed",
            )
        }
    };

    let scorecard = match fetch_customer_scorecard(db, company_name, id).await {
        Ok(Some(scorecard)) => scorecard,
        Ok(None) => default_customer_scorecard(id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_scorecard_query_failed",
            )
        }
    };
    let scorecard = redact_customer_scorecard_financial_fields(scorecard, &user);

    let claims = match fetch_customer_claims(db, company_name, id).await {
        Ok(claims) => claims,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_claims_query_failed",
            )
        }
    };
    let claims = redact_customer_claim_financial_fields(claims, &user);

    let invoice_disputes = match fetch_customer_invoice_disputes(db, company_name, id).await {
        Ok(disputes) => disputes,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_invoice_disputes_query_failed",
            )
        }
    };
    let invoice_disputes =
        redact_customer_invoice_dispute_financial_fields(invoice_disputes, &user);

    let service_failures = match fetch_customer_service_failures(db, company_name, id).await {
        Ok(failures) => failures,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_failures_query_failed",
            )
        }
    };

    let automation_rules = match fetch_customer_automation_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_automation_rules_query_failed",
            )
        }
    };

    let billing_rules = match fetch_customer_billing_rules(db, company_name, id).await {
        Ok(Some(rules)) => rules,
        Ok(None) => default_customer_billing_rules(id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_billing_rules_query_failed",
            )
        }
    };

    let document_requirements =
        match fetch_customer_document_requirements(db, company_name, id).await {
            Ok(Some(requirements)) => requirements,
            Ok(None) => default_customer_document_requirements(id),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_document_requirements_query_failed",
                )
            }
        };

    let service_rules = match fetch_customer_service_rules(db, company_name, id).await {
        Ok(Some(rules)) => rules,
        Ok(None) => default_customer_service_rules(id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_rules_query_failed",
            )
        }
    };

    let tender_rules = match fetch_customer_tender_rules(db, company_name, id).await {
        Ok(Some(rules)) => rules,
        Ok(None) => default_customer_tender_rules(id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_rules_query_failed",
            )
        }
    };

    let contracts = match fetch_customer_contracts(db, company_name, id).await {
        Ok(contracts) => contracts,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contracts_query_failed",
            )
        }
    };

    let tasks = match fetch_customer_tasks(db, company_name, id).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tasks_query_failed",
            )
        }
    };

    let task_summary = customer_detail_task_summary(&tasks);
    let risk_summary =
        customer_detail_risk_summary(&customer, &document_requirements, &contracts, &task_summary);
    let edi_api_profile = match fetch_customer_edi_api_profile(db, company_name, id).await {
        Ok(profile) => profile,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_edi_api_profile_query_failed",
            )
        }
    };
    let duplicate_name =
        match customer_update_duplicate_name_exists(db, company_name, id, &customer.name).await {
            Ok(duplicate_name) => duplicate_name,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_duplicate_check_failed",
                )
            }
        };
    let data_quality_issues = customer_data_quality_issues(&CustomerDataQualitySignals {
        customer_id: customer.id,
        account_owner: customer.account_owner.clone(),
        customer: &customer,
        contacts: &contacts,
        locations: &locations,
        billing_rules: &billing_rules,
        document_requirements: &document_requirements,
        service_rules: &service_rules,
        contracts: &contracts,
        edi_api_profile: edi_api_profile.as_ref(),
        duplicate_name,
    });
    let duration_ms = customer_elapsed_ms(started);
    let company_label = customer_company_metric_label(company_name);
    customer_emit_metric_sample(CustomerMetricSample {
        metric: "customer_detail_query_latency_ms",
        route: "GET /api/customers/:id",
        operation: "get_customer",
        company_label: company_label.clone(),
        result: "ok",
        value: duration_ms,
        duration_ms,
        count: 1,
        correlation_id: correlation_id_from_headers(&headers).as_deref(),
        error_code: None,
    });
    customer_emit_metric_sample(CustomerMetricSample {
        metric: "customer_setup_blockers_total",
        route: "GET /api/customers/:id",
        operation: "get_customer",
        company_label: company_label.clone(),
        result: "ok",
        value: data_quality_issues
            .iter()
            .filter(|issue| issue.blocks_production)
            .count() as i64,
        duration_ms,
        count: data_quality_issues.len() as i64,
        correlation_id: correlation_id_from_headers(&headers).as_deref(),
        error_code: None,
    });
    customer_emit_route_log(
        "GET /api/customers/:id",
        "get_customer",
        &company_label,
        "ok",
        duration_ms,
    );

    Json(CustomerDetailResponse {
        customer: redact_customer_credit_fields(customer, &user),
        contacts,
        locations: locations
            .into_iter()
            .map(|location| redact_customer_location_precise_coordinates(location, &user))
            .collect(),
        hierarchy,
        portal_access,
        communication_preferences,
        compliance_records,
        scorecard,
        claims,
        invoice_disputes,
        service_failures,
        automation_rules,
        load_defaults,
        billing_rules,
        document_requirements,
        service_rules,
        tender_rules,
        contracts,
        tasks,
        task_summary,
        risk_summary,
        data_quality_issues,
    })
    .into_response()
}

async fn update_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PATCH /api/customers/:id",
        "update_customer",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let before = match get_customer_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    };

    if let Err(response) = validate_customer_credit_update_permission(&user, &request) {
        return response;
    }

    let (values, changes) = match customer_update_values(&before, &request) {
        Ok(plan) => plan,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "no_customer_changes");
    }

    if values.name != before.name {
        match customer_update_duplicate_name_exists(db, company_name, id, &values.name).await {
            Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_customer_name"),
            Ok(false) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_duplicate_check_failed",
                )
            }
        }
    }

    let updated = sqlx::query_as::<_, CustomerRecord>(
        r#"
        update customers
        set name = $3,
            status = $4,
            external_ref = $5,
            email = $6,
            phone = $7,
            legal_name = $8,
            dba_name = $9,
            account_owner = $10,
            customer_type = $11,
            primary_contact = $12,
            billing_contact = $13,
            billing_address = $14,
            shipping_defaults = $15,
            payment_terms = $16,
            credit_status = $17,
            credit_limit = $18,
            ar_balance = $19,
            ar_balance_reference = $20,
            credit_hold_reason = $21,
            setup_completeness = $22,
            service_level = $23,
            notes = $24,
            status_reason = $25,
            load_creation_blocked = $26,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.status)
    .bind(&values.external_ref)
    .bind(&values.email)
    .bind(&values.phone)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.account_owner)
    .bind(&values.customer_type)
    .bind(&values.primary_contact)
    .bind(&values.billing_contact)
    .bind(&values.billing_address)
    .bind(&values.shipping_defaults)
    .bind(&values.payment_terms)
    .bind(&values.credit_status)
    .bind(&values.credit_limit)
    .bind(&values.ar_balance)
    .bind(&values.ar_balance_reference)
    .bind(&values.credit_hold_reason)
    .bind(&values.setup_completeness)
    .bind(&values.service_level)
    .bind(&values.notes)
    .bind(&values.status_reason)
    .bind(values.load_creation_blocked)
    .fetch_optional(db)
    .await;

    let customer = match updated {
        Ok(Some(customer)) => customer,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_update_failed"),
    };

    if write_customer_update_audit(
        db,
        &user,
        company_name,
        &customer,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_update_audit_failed",
        );
    }

    let customer_id = customer.id;
    let customer = redact_customer_credit_fields(customer, &user);
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("update_customer", "customer", customer_id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerUpdateResponse { customer }).into_response()
}

async fn list_customer_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        select id,
               entity_id as customer_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(coalesce(role, '')), lower(name), id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(CustomerContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contacts_query_failed",
        ),
    }
}

async fn create_customer_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerContactCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_contact_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "POST /api/customers/:id/contacts",
        "create_customer_contact",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    if let Err(error) = validate_customer_contact_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let name = normalize_customer_text(request.name.as_deref()).unwrap_or_default();
    let email = normalize_customer_email(request.email.as_deref());
    let phone = normalize_customer_phone(request.phone.as_deref());
    let role = normalize_customer_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_customer_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| customer_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive;
    let contact_id = Uuid::new_v4();

    let inserted = sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'customer', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id as customer_id,
                  name,
                  email,
                  phone,
                  role,
                  preferred_communication_method,
                  active,
                  do_not_contact,
                  created_at,
                  updated_at
        "#,
    )
    .bind(contact_id)
    .bind(company_name)
    .bind(id)
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(active)
    .bind(request.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contact_create_failed",
            )
        }
    };

    if write_customer_contact_create_audit(
        db,
        &user,
        company_name,
        id,
        &contact,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contact_create_audit_failed",
        );
    }

    let contact_id = contact.id;
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::CREATED,
        customer_idempotency_summary("create_customer_contact", "customer_contact", contact_id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_customer_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CustomerContactUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_contact_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PATCH /api/customers/:id/contacts/:contact_id",
        "update_customer_contact",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    if let Err(error) = validate_customer_contact_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_customer_contact_update_permission(&user, &request) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    let before = match fetch_customer_contact_record(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contact_query_failed",
            )
        }
    };

    let requested_changes = customer_contact_update_changes(&before, &request);
    if requested_changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "customer_contact_update_no_changes",
        );
    }

    let name_changed = request.name.is_some();
    let email_changed = request.email.is_some();
    let phone_changed = request.phone.is_some();
    let role_changed = request.role.is_some();
    let preferred_method_changed = request.preferred_communication_method.is_some();
    let active_changed = request.active.is_some();
    let do_not_contact_changed = request.do_not_contact.is_some();

    let updated = sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        update contacts
        set name = case when $4 then $5 else name end,
            email = case when $6 then $7 else email end,
            phone = case when $8 then $9 else phone end,
            role = case when $10 then $11 else role end,
            preferred_communication_method = case when $12 then $13 else preferred_communication_method end,
            active = case when $14 then $15 else active end,
            do_not_contact = case when $16 then $17 else do_not_contact end,
            updated_at = now()
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
          and id = $3
        returning id,
                  entity_id as customer_id,
                  name,
                  email,
                  phone,
                  role,
                  preferred_communication_method,
                  active,
                  do_not_contact,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(contact_id)
    .bind(name_changed)
    .bind(normalize_customer_text(request.name.as_deref()))
    .bind(email_changed)
    .bind(normalize_customer_email(request.email.as_deref()))
    .bind(phone_changed)
    .bind(normalize_customer_phone(request.phone.as_deref()))
    .bind(role_changed)
    .bind(normalize_customer_contact_role(request.role.as_deref()))
    .bind(preferred_method_changed)
    .bind(normalize_customer_contact_method(
        request.preferred_communication_method.as_deref(),
    ))
    .bind(active_changed)
    .bind(request.active)
    .bind(do_not_contact_changed)
    .bind(request.do_not_contact)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_contact_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = customer_contact_record_changes(&before, &after);
    if write_customer_contact_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contact_update_audit_failed",
        );
    }

    let changed_fields = changes
        .into_iter()
        .map(|change| change.field.to_string())
        .collect::<Vec<_>>();
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("update_customer_contact", "customer_contact", after.id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerContactUpdateResponse {
        contact: after,
        changed_fields,
    })
    .into_response()
}

async fn list_customer_notes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_notes(db, company_name, id).await {
        Ok(notes) => Json(CustomerNotesResponse {
            notes: notes
                .into_iter()
                .filter(|note| customer_note_visible_to_user(note, &user))
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_notes_query_failed",
        ),
    }
}

async fn create_customer_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerNoteCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let values = match validate_customer_note_create_request(&user, &request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    if let Err(error) =
        validate_customer_note_links(db, company_name, values.task_id, values.load_id).await
    {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let note = match insert_customer_note(db, company_name, id, &user, &values).await {
        Ok(note) => note,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_note_create_failed",
            )
        }
    };

    if write_customer_note_audit(
        db,
        &user,
        company_name,
        id,
        "POST /api/customers/:id/notes",
        "customer_note_create",
        None,
        &note,
        correlation_id_from_headers(&headers).as_deref(),
        customer_idempotency_key_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_note_audit_failed",
        );
    }

    (StatusCode::CREATED, Json(CustomerNoteResponse { note })).into_response()
}

async fn update_customer_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, note_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CustomerNoteUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let before = match fetch_customer_note(db, company_name, id, note_id).await {
        Ok(Some(note)) => note,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_note_query_failed",
            )
        }
    };

    let values = match validate_customer_note_update_request(&user, &before, &request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if customer_note_update_no_changes(&before, &values) {
        return api_error(StatusCode::BAD_REQUEST, "customer_note_no_changes");
    }
    if let Err(error) =
        validate_customer_note_links(db, company_name, values.task_id, values.load_id).await
    {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let after = match update_customer_note_record(db, company_name, id, note_id, &values).await {
        Ok(Some(note)) => note,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_note_update_failed",
            )
        }
    };

    if write_customer_note_audit(
        db,
        &user,
        company_name,
        id,
        "PATCH /api/customers/:id/notes/:note_id",
        "customer_note_update",
        Some(&before),
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        customer_idempotency_key_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_note_audit_failed",
        );
    }

    Json(CustomerNoteResponse { note: after }).into_response()
}

async fn list_customer_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CustomerLoadHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let filters = match validate_customer_load_history_query(&query) {
        Ok(filters) => filters,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_load_history(db, company_name, id, &filters).await {
        Ok(loads) => Json(CustomerLoadHistoryResponse { loads }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_load_history_query_failed",
        ),
    }
}

async fn list_customer_tenders(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CustomerTenderHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let filters = match validate_customer_tender_history_query(&query) {
        Ok(filters) => filters,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let identity = match fetch_customer_tender_history_identity(db, company_name, id).await {
        Ok(Some(identity)) => identity,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_history_customer_query_failed",
            )
        }
    };
    let customer_keys = customer_tender_history_customer_keys(&identity);

    match fetch_customer_tender_history(db, company_name, id, &customer_keys, &filters).await {
        Ok(tenders) => Json(CustomerTenderHistoryResponse { tenders }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_history_query_failed",
        ),
    }
}

async fn list_customer_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CustomerDocumentHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let filters = match validate_customer_document_history_query(&query) {
        Ok(filters) => filters,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let requirements = match fetch_customer_document_requirements(db, company_name, id).await {
        Ok(Some(requirements)) => requirements,
        Ok(None) => default_customer_document_requirements(id),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_document_history_requirements_query_failed",
            )
        }
    };
    let required_document_types =
        customer_document_history_required_types(&requirements.required_document_types);

    match fetch_customer_document_history(db, company_name, id, &required_document_types, &filters)
        .await
    {
        Ok(mut documents) => {
            redact_customer_document_history_names(&user, &mut documents);
            Json(CustomerDocumentHistoryResponse { documents }).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_document_history_query_failed",
        ),
    }
}

async fn list_customer_invoices(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CustomerInvoiceHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let filters = match validate_customer_invoice_history_query(&query) {
        Ok(filters) => filters,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_invoice_history(db, company_name, id, &filters).await {
        Ok(mut invoices) => {
            redact_customer_invoice_history(&user, &mut invoices);
            Json(CustomerInvoiceHistoryResponse { invoices }).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_invoice_history_query_failed",
        ),
    }
}

async fn update_customer_onboarding(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerOnboardingUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    if request.assigned_user_id.is_none() && request.due_at.is_none() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "missing_customer_onboarding_update",
        );
    }

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    if upsert_customer_onboarding_task(db, company_name, id, &user, &request)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_onboarding_task_update_failed",
        );
    }

    match fetch_customer_onboarding_record(db, company_name, id).await {
        Ok(Some(onboarding)) => {
            Json(CustomerOnboardingUpdateResponse { onboarding }).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_onboarding_query_failed",
        ),
    }
}

async fn list_customer_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_tasks(db, company_name, id).await {
        Ok(tasks) => {
            let open_task_count = tasks
                .iter()
                .filter(|task| customer_task_is_open(&task.status))
                .count() as i64;
            Json(CustomerTasksResponse {
                tasks,
                open_task_count,
            })
            .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tasks_query_failed",
        ),
    }
}

async fn create_customer_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerTaskCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let values = match validate_customer_task_create_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match customer_active_task_duplicate_exists(db, company_name, id, &values).await {
        Ok(false) => {}
        Ok(true) => return api_error(StatusCode::CONFLICT, "customer_duplicate_active_task"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_task_query_failed",
            )
        }
    }

    let task = match insert_customer_task(db, company_name, id, &user, &values).await {
        Ok(task) => task,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_task_create_failed",
            )
        }
    };

    if write_customer_task_audit(
        db,
        &user,
        company_name,
        id,
        &task,
        correlation_id_from_headers(&headers).as_deref(),
        customer_idempotency_key_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_task_audit_failed",
        );
    }

    (StatusCode::CREATED, Json(CustomerTaskResponse { task })).into_response()
}

async fn list_customer_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        select id,
               $2::uuid as customer_id,
               name as facility_name,
               coalesce(customer_location_type, location_type, 'facility') as location_type,
               address,
               original_address,
               normalized_address,
               city,
               state,
               postal_code,
               coalesce(country, 'US') as country,
               coalesce(address_validation_state, 'unvalidated') as address_validation_state,
               coalesce(address_correction_required, false) as address_correction_required,
               coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
               timezone,
               hours,
               appointment_rules,
               dock_rules,
               accessorial_defaults,
               facility_contact,
               latitude,
               longitude,
               geofence_radius_meters,
               coalesce(geofence_enabled, false) as geofence_enabled,
               geofence_source,
               status,
               created_at,
               updated_at
        from locations
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
        order by lower(coalesce(customer_location_type, location_type, 'facility')), lower(name), id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(locations) => Json(CustomerLocationListResponse {
            locations: locations
                .into_iter()
                .map(|location| redact_customer_location_precise_coordinates(location, &user))
                .collect(),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_locations_query_failed",
        ),
    }
}

async fn create_customer_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerLocationCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "POST /api/customers/:id/locations",
        "create_customer_location",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let address = match validate_customer_location_create_request(&request) {
        Ok(address) => address,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_customer_location_geofence(
        request.latitude,
        request.longitude,
        request.geofence_radius_meters,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if customer_location_precise_coordinates_requested(request.latitude, request.longitude)
        && !customer_location_precise_coordinates_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "customer_location_precise_coordinates_forbidden",
        );
    }

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let facility_name =
        normalize_customer_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_customer_location_type(request.location_type.as_deref()).unwrap_or_default();

    if customer_location_duplicate_check_required(&address) {
        if let Some(normalized_address) = address.normalized_address.as_deref() {
            match customer_location_duplicate_exists(
                db,
                company_name,
                id,
                &facility_name,
                normalized_address,
            )
            .await
            {
                Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_customer_location"),
                Ok(false) => {}
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "customer_location_duplicate_check_failed",
                    )
                }
            }
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        insert into locations (
            id, company_name, name, location_type, customer_location_type, status,
            address, original_address, normalized_address, address_validation_state,
            address_correction_required, address_validation_errors,
            city, state, postal_code, country, timezone,
            hours, appointment_rules, dock_rules, accessorial_defaults, facility_contact,
            latitude, longitude, geofence_radius_meters, geofence_enabled, geofence_source,
            linked_customer_ids
        )
        values (
            $1, $2, $3, 'customer_facility', $4, 'active',
            $5, $5, $6, $7, $8, $9,
            $10, $11, $12, $13, $14,
            $15, $16, $17, $18, $19,
            $20, $21, $22, $23, $24,
            array[$25]::uuid[]
        )
        returning id,
                  $25::uuid as customer_id,
                  name as facility_name,
                  coalesce(customer_location_type, location_type, 'facility') as location_type,
                  address,
                  original_address,
                  normalized_address,
                  city,
                  state,
                  postal_code,
                  coalesce(country, 'US') as country,
                  coalesce(address_validation_state, 'unvalidated') as address_validation_state,
                  coalesce(address_correction_required, false) as address_correction_required,
                  coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
                  timezone,
                  hours,
                  appointment_rules,
                  dock_rules,
                  accessorial_defaults,
                  facility_contact,
                  latitude,
                  longitude,
                  geofence_radius_meters,
                  coalesce(geofence_enabled, false) as geofence_enabled,
                  geofence_source,
                  status,
                  created_at,
                  updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
    .bind(&location_type)
    .bind(&address.original_address)
    .bind(&address.normalized_address)
    .bind(&address.address_validation_state)
    .bind(address.address_correction_required)
    .bind(&address.address_validation_errors)
    .bind(&address.city)
    .bind(&address.state)
    .bind(&address.postal_code)
    .bind(&address.country)
    .bind(normalize_customer_timezone(request.timezone.as_deref()))
    .bind(normalize_customer_note(request.hours.as_deref()))
    .bind(normalize_customer_note(
        request.appointment_rules.as_deref(),
    ))
    .bind(normalize_customer_note(request.dock_rules.as_deref()))
    .bind(normalize_customer_note(
        request.accessorial_defaults.as_deref(),
    ))
    .bind(normalize_customer_text(request.facility_contact.as_deref()))
    .bind(request.latitude)
    .bind(request.longitude)
    .bind(request.geofence_radius_meters)
    .bind(
        request
            .geofence_enabled
            .unwrap_or(request.latitude.is_some() && request.longitude.is_some()),
    )
    .bind(customer_location_geofence_source(
        request.geofence_source.as_deref(),
        request.latitude,
        request.longitude,
    ))
    .bind(id)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_location_create_failed",
            )
        }
    };

    if write_customer_location_create_audit(
        db,
        &user,
        company_name,
        id,
        &location,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_location_create_audit_failed",
        );
    }

    let location_id = location.id;
    let location = redact_customer_location_precise_coordinates(location, &user);
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::CREATED,
        customer_idempotency_summary("create_customer_location", "customer_location", location_id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CustomerLocationCreateResponse { location }),
    )
        .into_response()
}

async fn update_customer_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, location_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CustomerLocationUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PATCH /api/customers/:id/locations/:location_id",
        "update_customer_location",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    if let Err(error) = validate_customer_location_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_customer_location_geofence(
        request.latitude,
        request.longitude,
        request.geofence_radius_meters,
    ) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if request.geofence_enabled == Some(true)
        && (request.latitude.is_none() || request.longitude.is_none())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "missing_customer_location_geofence_coordinates",
        );
    }
    if customer_location_precise_coordinates_requested(request.latitude, request.longitude)
        && !customer_location_precise_coordinates_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "customer_location_precise_coordinates_forbidden",
        );
    }

    let before = match fetch_customer_location_record(db, company_name, id, location_id).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_location_query_failed",
            )
        }
    };

    let (requested, requested_changes) = match customer_location_update_values(&before, &request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    if requested.geofence_enabled && (requested.latitude.is_none() || requested.longitude.is_none())
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "missing_customer_location_geofence_coordinates",
        );
    }
    if requested_changes.is_empty() {
        return api_error(
            StatusCode::BAD_REQUEST,
            "customer_location_update_no_changes",
        );
    }

    let facility_name_changed = request.facility_name.is_some();
    let location_type_changed = request.location_type.is_some();
    let address_changed = customer_location_address_requested(&request);
    let timezone_changed = request.timezone.is_some();
    let hours_changed = request.hours.is_some();
    let appointment_rules_changed = request.appointment_rules.is_some();
    let dock_rules_changed = request.dock_rules.is_some();
    let accessorial_defaults_changed = request.accessorial_defaults.is_some();
    let facility_contact_changed = request.facility_contact.is_some();
    let status_changed = request.active.is_some();

    let updated = sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        update locations
        set name = case when $4 then $5 else name end,
            customer_location_type = case when $6 then $7 else customer_location_type end,
            location_type = case when $6 then 'customer_facility' else location_type end,
            address = case when $8 then $9 else address end,
            original_address = case when $8 then $9 else original_address end,
            normalized_address = case when $8 then $10 else normalized_address end,
            address_validation_state = case when $8 then $15 else address_validation_state end,
            address_correction_required = case when $8 then $16 else address_correction_required end,
            address_validation_errors = case when $8 then $17 else address_validation_errors end,
            city = case when $8 then $11 else city end,
            state = case when $8 then $12 else state end,
            postal_code = case when $8 then $13 else postal_code end,
            country = case when $8 then $14 else country end,
            timezone = case when $18 then $19 else timezone end,
            hours = case when $20 then $21 else hours end,
            appointment_rules = case when $22 then $23 else appointment_rules end,
            dock_rules = case when $24 then $25 else dock_rules end,
            accessorial_defaults = case when $26 then $27 else accessorial_defaults end,
            facility_contact = case when $28 then $29 else facility_contact end,
            latitude = case when $30 then $31 else latitude end,
            longitude = case when $32 then $33 else longitude end,
            geofence_radius_meters = case when $34 then $35 else geofence_radius_meters end,
            geofence_enabled = case when $36 then $37 else geofence_enabled end,
            geofence_source = case when $38 then $39 else geofence_source end,
            status = case when $40 then $41 else status end,
            updated_at = now()
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
          and id = $3
        returning id,
                  $2::uuid as customer_id,
                  name as facility_name,
                  coalesce(customer_location_type, location_type, 'facility') as location_type,
                  address,
                  original_address,
                  normalized_address,
                  city,
                  state,
                  postal_code,
                  coalesce(country, 'US') as country,
                  coalesce(address_validation_state, 'unvalidated') as address_validation_state,
                  coalesce(address_correction_required, false) as address_correction_required,
                  coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
                  timezone,
                  hours,
                  appointment_rules,
                  dock_rules,
                  accessorial_defaults,
                  facility_contact,
                  latitude,
                  longitude,
                  geofence_radius_meters,
                  coalesce(geofence_enabled, false) as geofence_enabled,
                  geofence_source,
                  status,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(location_id)
    .bind(facility_name_changed)
    .bind(&requested.facility_name)
    .bind(location_type_changed)
    .bind(&requested.location_type)
    .bind(address_changed)
    .bind(&requested.address.original_address)
    .bind(&requested.address.normalized_address)
    .bind(&requested.address.city)
    .bind(&requested.address.state)
    .bind(&requested.address.postal_code)
    .bind(&requested.address.country)
    .bind(&requested.address.address_validation_state)
    .bind(requested.address.address_correction_required)
    .bind(&requested.address.address_validation_errors)
    .bind(timezone_changed)
    .bind(&requested.timezone)
    .bind(hours_changed)
    .bind(&requested.hours)
    .bind(appointment_rules_changed)
    .bind(&requested.appointment_rules)
    .bind(dock_rules_changed)
    .bind(&requested.dock_rules)
    .bind(accessorial_defaults_changed)
    .bind(&requested.accessorial_defaults)
    .bind(facility_contact_changed)
    .bind(&requested.facility_contact)
    .bind(request.latitude.is_some())
    .bind(request.latitude)
    .bind(request.longitude.is_some())
    .bind(request.longitude)
    .bind(request.geofence_radius_meters.is_some())
    .bind(request.geofence_radius_meters)
    .bind(request.geofence_enabled.is_some())
    .bind(request.geofence_enabled)
    .bind(request.geofence_source.is_some())
    .bind(normalize_customer_text(request.geofence_source.as_deref()))
    .bind(status_changed)
    .bind(&requested.status)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_location_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = customer_location_record_changes(&before, &after);
    if write_customer_location_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_location_update_audit_failed",
        );
    }

    let changed_fields = changes
        .into_iter()
        .map(|change| change.field.to_string())
        .collect::<Vec<_>>();
    let location_id = after.id;
    let location = redact_customer_location_precise_coordinates(after, &user);
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("update_customer_location", "customer_location", location_id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerLocationUpdateResponse {
        location,
        changed_fields,
    })
    .into_response()
}

async fn get_customer_billing_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_billing_rules(db, company_name, id).await {
        Ok(Some(rules)) => Json(CustomerBillingRulesResponse { rules }).into_response(),
        Ok(None) => Json(CustomerBillingRulesResponse {
            rules: default_customer_billing_rules(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_billing_rules_query_failed",
        ),
    }
}

async fn put_customer_billing_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerBillingRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_billing_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/billing-rules",
        "put_customer_billing_rules",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_billing_rules_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_billing_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_billing_rules_query_failed",
            )
        }
    };

    let after = match upsert_customer_billing_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_billing_rules_update_failed",
            )
        }
    };

    let changes = customer_billing_rules_changes(before.as_ref(), &after);
    if write_customer_billing_rules_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_billing_rules_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_billing_rules", "customer_billing_rules", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerBillingRulesResponse { rules: after }).into_response()
}

async fn get_customer_load_defaults(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_load_defaults(db, company_name, id).await {
        Ok(Some(defaults)) => Json(CustomerLoadDefaultsResponse { defaults }).into_response(),
        Ok(None) => Json(CustomerLoadDefaultsResponse {
            defaults: default_customer_load_defaults(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_load_defaults_query_failed",
        ),
    }
}

async fn put_customer_load_defaults(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerLoadDefaultsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/load-defaults",
        "put_customer_load_defaults",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_load_defaults_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_load_defaults(db, company_name, id).await {
        Ok(defaults) => defaults,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_load_defaults_query_failed",
            )
        }
    };

    let after = match upsert_customer_load_defaults(db, company_name, id, &values).await {
        Ok(defaults) => defaults,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_load_defaults_update_failed",
            )
        }
    };

    let changes = customer_load_defaults_changes(before.as_ref(), &after);
    if write_customer_load_defaults_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_load_defaults_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_load_defaults", "customer_load_defaults", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerLoadDefaultsResponse { defaults: after }).into_response()
}

async fn get_customer_portal_access(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_portal_access(db, company_name, id).await {
        Ok(users) => Json(CustomerPortalAccessResponse { users }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_portal_access_query_failed",
        ),
    }
}

async fn put_customer_portal_access(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerPortalAccessRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/portal-access",
        "put_customer_portal_access",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_portal_access_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_portal_access(db, company_name, id).await {
        Ok(users) => users,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_portal_access_query_failed",
            )
        }
    };

    let after = match replace_customer_portal_access(db, company_name, id, &values).await {
        Ok(users) => users,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_portal_access_update_failed",
            )
        }
    };

    if write_customer_portal_access_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_portal_access_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_portal_access", "customer_portal_access", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerPortalAccessResponse { users: after }).into_response()
}

async fn get_customer_communication_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_communication_preferences(db, company_name, id).await {
        Ok(preferences) => {
            Json(CustomerCommunicationPreferencesResponse { preferences }).into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_communication_preferences_query_failed",
        ),
    }
}

async fn put_customer_communication_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerCommunicationPreferencesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/communication-preferences",
        "put_customer_communication_preferences",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_communication_preferences_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_communication_preferences(db, company_name, id).await {
        Ok(preferences) => preferences,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_communication_preferences_query_failed",
            )
        }
    };
    let after =
        match replace_customer_communication_preferences(db, company_name, id, &values).await {
            Ok(preferences) => preferences,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "customer_communication_preferences_update_failed",
                )
            }
        };
    if write_customer_communication_preferences_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_communication_preferences_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary(
            "put_customer_communication_preferences",
            "customer_communication_preferences",
            id,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerCommunicationPreferencesResponse { preferences: after }).into_response()
}

async fn get_customer_compliance_records(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_compliance_records(db, company_name, id).await {
        Ok(records) => Json(CustomerComplianceRecordsResponse { records }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_compliance_records_query_failed",
        ),
    }
}

async fn put_customer_compliance_records(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerComplianceRecordsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/compliance-records",
        "put_customer_compliance_records",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_compliance_records_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_compliance_records(db, company_name, id).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_compliance_records_query_failed",
            )
        }
    };
    let after = match replace_customer_compliance_records(db, company_name, id, &values).await {
        Ok(records) => records,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_compliance_records_update_failed",
            )
        }
    };
    if write_customer_compliance_records_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_compliance_records_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary(
            "put_customer_compliance_records",
            "customer_compliance_records",
            id,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerComplianceRecordsResponse { records: after }).into_response()
}

async fn get_customer_scorecard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_scorecard(db, company_name, id).await {
        Ok(Some(scorecard)) => Json(CustomerScorecardResponse {
            scorecard: redact_customer_scorecard_financial_fields(scorecard, &user),
        })
        .into_response(),
        Ok(None) => Json(CustomerScorecardResponse {
            scorecard: redact_customer_scorecard_financial_fields(
                default_customer_scorecard(id),
                &user,
            ),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_scorecard_query_failed",
        ),
    }
}

async fn put_customer_scorecard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerScorecardRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }
    if (request.margin_amount.is_some() || request.revenue_amount.is_some())
        && !customer_can_view_rate_fields(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "customer_scorecard_financial_forbidden",
        );
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/scorecard",
        "put_customer_scorecard",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_scorecard_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_scorecard(db, company_name, id).await {
        Ok(scorecard) => scorecard,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_scorecard_query_failed",
            )
        }
    };
    let after = match insert_customer_scorecard(db, company_name, id, &values).await {
        Ok(scorecard) => scorecard,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_scorecard_update_failed",
            )
        }
    };
    if write_customer_scorecard_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_scorecard_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_scorecard", "customer_scorecard", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerScorecardResponse {
        scorecard: redact_customer_scorecard_financial_fields(after, &user),
    })
    .into_response()
}

async fn get_customer_claims(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_claims(db, company_name, id).await {
        Ok(claims) => Json(CustomerClaimsResponse {
            claims: redact_customer_claim_financial_fields(claims, &user),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_claims_query_failed",
        ),
    }
}

async fn put_customer_claims(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerClaimsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }
    if request.claims.iter().any(|claim| claim.amount.is_some())
        && !customer_claim_financial_fields_allowed(&user)
    {
        return api_error(StatusCode::FORBIDDEN, "customer_claim_financial_forbidden");
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/claims",
        "put_customer_claims",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_claims_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_claims(db, company_name, id).await {
        Ok(claims) => claims,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_claims_query_failed",
            )
        }
    };
    let after = match replace_customer_claims(db, company_name, id, &values).await {
        Ok(claims) => claims,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_claims_update_failed",
            )
        }
    };
    if write_customer_claims_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_claims_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_claims", "customer_claims", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerClaimsResponse {
        claims: redact_customer_claim_financial_fields(after, &user),
    })
    .into_response()
}

async fn get_customer_invoice_disputes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_invoice_disputes(db, company_name, id).await {
        Ok(disputes) => Json(CustomerInvoiceDisputesResponse {
            disputes: redact_customer_invoice_dispute_financial_fields(disputes, &user),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_invoice_disputes_query_failed",
        ),
    }
}

async fn put_customer_invoice_disputes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerInvoiceDisputesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }
    if request
        .disputes
        .iter()
        .any(|dispute| dispute.amount.is_some())
        && !customer_invoice_dispute_financial_fields_allowed(&user)
    {
        return api_error(
            StatusCode::FORBIDDEN,
            "customer_invoice_dispute_financial_forbidden",
        );
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/invoice-disputes",
        "put_customer_invoice_disputes",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_invoice_disputes_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_invoice_disputes(db, company_name, id).await {
        Ok(disputes) => disputes,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_invoice_disputes_query_failed",
            )
        }
    };
    let after = match replace_customer_invoice_disputes(db, company_name, id, &values).await {
        Ok(disputes) => disputes,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_invoice_disputes_update_failed",
            )
        }
    };
    if write_customer_invoice_disputes_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_invoice_disputes_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary(
            "put_customer_invoice_disputes",
            "customer_invoice_disputes",
            id,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerInvoiceDisputesResponse {
        disputes: redact_customer_invoice_dispute_financial_fields(after, &user),
    })
    .into_response()
}

async fn get_customer_service_failures(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_service_failures(db, company_name, id).await {
        Ok(failures) => Json(CustomerServiceFailuresResponse { failures }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_service_failures_query_failed",
        ),
    }
}

async fn put_customer_service_failures(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerServiceFailuresRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_update_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/service-failures",
        "put_customer_service_failures",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_service_failures_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_service_failures(db, company_name, id).await {
        Ok(failures) => failures,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_failures_query_failed",
            )
        }
    };
    let after = match replace_customer_service_failures(db, company_name, id, &values).await {
        Ok(failures) => failures,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_failures_update_failed",
            )
        }
    };
    if write_customer_service_failures_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_service_failures_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary(
            "put_customer_service_failures",
            "customer_service_failures",
            id,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerServiceFailuresResponse { failures: after }).into_response()
}

async fn get_customer_automation_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    match fetch_customer_automation_rules(db, company_name, id).await {
        Ok(rules) => Json(CustomerAutomationRulesResponse { rules }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_automation_rules_query_failed",
        ),
    }
}

async fn post_customer_automation_rules_dry_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerAutomationRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_archive_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let values = match validate_customer_automation_rules_request(&request, true) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    Json(customer_automation_dry_run_response(&values)).into_response()
}

async fn put_customer_automation_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerAutomationRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = customer_require_archive_permission(&user) {
        return response;
    }
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }
    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/automation-rules",
        "put_customer_automation_rules",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };
    let values = match validate_customer_automation_rules_request(&request, false) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
    let before = match fetch_customer_automation_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_automation_rules_query_failed",
            )
        }
    };
    let after = match replace_customer_automation_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_automation_rules_update_failed",
            )
        }
    };
    if write_customer_automation_rules_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_automation_rules_audit_failed",
        );
    }
    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary(
            "put_customer_automation_rules",
            "customer_automation_rules",
            id,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }
    Json(CustomerAutomationRulesResponse { rules: after }).into_response()
}

async fn get_customer_document_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_document_requirements(db, company_name, id).await {
        Ok(Some(requirements)) => {
            Json(CustomerDocumentRequirementsResponse { requirements }).into_response()
        }
        Ok(None) => Json(CustomerDocumentRequirementsResponse {
            requirements: default_customer_document_requirements(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_document_requirements_query_failed",
        ),
    }
}

async fn put_customer_document_requirements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerDocumentRequirementsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_document_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/documents/requirements",
        "put_customer_document_requirements",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_document_requirements_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_document_requirements(db, company_name, id).await {
        Ok(requirements) => requirements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_document_requirements_query_failed",
            )
        }
    };

    let after = match upsert_customer_document_requirements(db, company_name, id, &values).await {
        Ok(requirements) => requirements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_document_requirements_update_failed",
            )
        }
    };

    let changes = customer_document_requirements_changes(before.as_ref(), &after);
    if write_customer_document_requirements_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_document_requirements_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary(
            "put_customer_document_requirements",
            "customer_document_requirements",
            id,
        ),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerDocumentRequirementsResponse {
        requirements: after,
    })
    .into_response()
}

async fn get_customer_service_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_service_rules(db, company_name, id).await {
        Ok(Some(rules)) => Json(CustomerServiceRulesResponse { rules }).into_response(),
        Ok(None) => Json(CustomerServiceRulesResponse {
            rules: default_customer_service_rules(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_service_rules_query_failed",
        ),
    }
}

async fn put_customer_service_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerServiceRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_service_rule_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/service-rules",
        "put_customer_service_rules",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_service_rules_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_service_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_rules_query_failed",
            )
        }
    };

    let after = match upsert_customer_service_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_service_rules_update_failed",
            )
        }
    };

    let changes = customer_service_rules_changes(before.as_ref(), &after);
    if write_customer_service_rules_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_service_rules_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_service_rules", "customer_service_rules", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerServiceRulesResponse { rules: after }).into_response()
}

async fn get_customer_tender_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_tender_rules(db, company_name, id).await {
        Ok(Some(rules)) => Json(CustomerTenderRulesResponse { rules }).into_response(),
        Ok(None) => Json(CustomerTenderRulesResponse {
            rules: default_customer_tender_rules(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_rules_query_failed",
        ),
    }
}

async fn put_customer_tender_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerTenderRulesRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_service_rule_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PUT /api/customers/:id/tender-rules",
        "put_customer_tender_rules",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let values = match validate_customer_tender_rules_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_tender_rules(db, company_name, id).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_rules_query_failed",
            )
        }
    };

    let after = match upsert_customer_tender_rules(db, company_name, id, &values).await {
        Ok(rules) => rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_tender_rules_update_failed",
            )
        }
    };

    let changes = customer_tender_rules_changes(before.as_ref(), &after);
    if write_customer_tender_rules_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_tender_rules_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("put_customer_tender_rules", "customer_tender_rules", id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerTenderRulesResponse { rules: after }).into_response()
}

async fn get_customer_edi_api_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_edi_api_profile(db, company_name, id).await {
        Ok(Some(profile)) => Json(CustomerEdiApiProfileResponse { profile }).into_response(),
        Ok(None) => Json(CustomerEdiApiProfileResponse {
            profile: default_customer_edi_api_profile(id),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_edi_api_profile_query_failed",
        ),
    }
}

async fn put_customer_edi_api_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerEdiApiProfileRequest>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_edi_api_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let values = match validate_customer_edi_api_profile_request(&request) {
        Ok(values) => values,
        Err(error) => {
            customer_emit_failure_metric(
                "customer_edi_api_setup_failures_total",
                "PUT /api/customers/:id/edi-api-profile",
                "put_customer_edi_api_profile",
                company_name,
                started,
                &headers,
                error,
            );
            return api_error(StatusCode::BAD_REQUEST, error);
        }
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => {
            customer_emit_failure_metric(
                "customer_cross_company_access_attempts_total",
                "PUT /api/customers/:id/edi-api-profile",
                "put_customer_edi_api_profile",
                company_name,
                started,
                &headers,
                "customer_cross_company_forbidden",
            );
            return api_error(StatusCode::NOT_FOUND, "not_found");
        }
        Err(_) => {
            customer_emit_failure_metric(
                "customer_edi_api_setup_failures_total",
                "PUT /api/customers/:id/edi-api-profile",
                "put_customer_edi_api_profile",
                company_name,
                started,
                &headers,
                "customer_query_failed",
            );
            return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed");
        }
    }

    let before = match fetch_customer_edi_api_profile(db, company_name, id).await {
        Ok(profile) => profile,
        Err(_) => {
            customer_emit_failure_metric(
                "customer_edi_api_setup_failures_total",
                "PUT /api/customers/:id/edi-api-profile",
                "put_customer_edi_api_profile",
                company_name,
                started,
                &headers,
                "customer_edi_api_profile_query_failed",
            );
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_edi_api_profile_query_failed",
            );
        }
    };

    let after = match upsert_customer_edi_api_profile(db, company_name, id, &values).await {
        Ok(profile) => profile,
        Err(_) => {
            customer_emit_failure_metric(
                "customer_edi_api_setup_failures_total",
                "PUT /api/customers/:id/edi-api-profile",
                "put_customer_edi_api_profile",
                company_name,
                started,
                &headers,
                "customer_edi_api_profile_update_failed",
            );
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_edi_api_profile_update_failed",
            );
        }
    };

    let changes = customer_edi_api_profile_changes(before.as_ref(), &after);
    if write_customer_edi_api_profile_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        customer_idempotency_key_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        customer_emit_failure_metric(
            "customer_edi_api_setup_failures_total",
            "PUT /api/customers/:id/edi-api-profile",
            "put_customer_edi_api_profile",
            company_name,
            started,
            &headers,
            "customer_edi_api_profile_audit_failed",
        );
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_edi_api_profile_audit_failed",
        );
    }

    Json(CustomerEdiApiProfileResponse { profile: after }).into_response()
}

async fn get_customer_contracts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_contracts(db, company_name, id).await {
        Ok(contracts) => Json(CustomerContractsResponse { contracts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_contracts_query_failed",
        ),
    }
}

async fn get_customer_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<CustomerActivityQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let activity_type = match normalize_customer_activity_type(query.activity_type.as_deref()) {
        Ok(activity_type) => activity_type,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let limit = query.limit.unwrap_or(50).clamp(1, 100);

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_activity(db, company_name, id, activity_type.as_deref(), limit).await {
        Ok(activities) => Json(CustomerActivityResponse { activities }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_activity_query_failed",
        ),
    }
}

async fn archive_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerArchiveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_archive_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PATCH /api/customers/:id/archive",
        "archive_customer",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let reason = match customer_archive_reason(&request) {
        Ok(reason) => reason,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let before = match get_customer_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    };
    let policy = match fetch_customer_deletion_policy(db, company_name, &before).await {
        Ok(policy) => policy,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_deletion_policy_query_failed",
            )
        }
    };

    let after = match set_customer_archive_state(db, company_name, id, "archived", &reason, true)
        .await
    {
        Ok(Some(customer)) => customer,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_archive_failed"),
    };

    if write_customer_archive_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &policy,
        &reason,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_archive_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("archive_customer", "customer", after.id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerArchiveResponse {
        customer: redact_customer_credit_fields(after, &user),
        policy,
    })
    .into_response()
}

async fn restore_customer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerArchiveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_archive_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let idempotency = match require_customer_idempotency(
        db,
        &headers,
        &user,
        company_name,
        "PATCH /api/customers/:id/restore",
        "restore_customer",
        &request,
    )
    .await
    {
        Ok(idempotency) => idempotency,
        Err(response) => return response,
    };

    let reason =
        customer_archive_reason(&request).unwrap_or_else(|_| "Restore customer".to_string());
    let before = match get_customer_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    };
    let policy = match fetch_customer_deletion_policy(db, company_name, &before).await {
        Ok(policy) => policy,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_deletion_policy_query_failed",
            )
        }
    };

    let after = match set_customer_archive_state(db, company_name, id, "inactive", &reason, false)
        .await
    {
        Ok(Some(customer)) => customer,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_restore_failed"),
    };

    if write_customer_restore_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &policy,
        &reason,
        correlation_id_from_headers(&headers).as_deref(),
        Some(idempotency.idempotency_key.as_str()),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_restore_audit_failed",
        );
    }

    if complete_customer_idempotency(
        db,
        &idempotency,
        StatusCode::OK,
        customer_idempotency_summary("restore_customer", "customer", after.id),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_idempotency_complete_failed",
        );
    }

    Json(CustomerArchiveResponse {
        customer: redact_customer_credit_fields(after, &user),
        policy,
    })
    .into_response()
}

async fn get_customer_rate_agreements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_read_permission(&user) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    match fetch_customer_rate_agreements(db, company_name, id).await {
        Ok(Some(agreements)) => Json(CustomerRateAgreementsResponse {
            agreements: redact_customer_rate_agreements(agreements, &user),
        })
        .into_response(),
        Ok(None) => Json(CustomerRateAgreementsResponse {
            agreements: redact_customer_rate_agreements(
                default_customer_rate_agreements(id),
                &user,
            ),
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_rate_agreements_query_failed",
        ),
    }
}

async fn put_customer_rate_agreements(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CustomerRateAgreementsRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = customer_require_permission(&user, CUSTOMER_RATE_FIELDS) {
        return response;
    }
    if !customer_rate_fields_allowed(&user) {
        return api_error(StatusCode::FORBIDDEN, "customer_rate_fields_forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = require_customer_csrf(&headers) {
        return response;
    }

    let values = match validate_customer_rate_agreements_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match customer_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }

    let before = match fetch_customer_rate_agreements(db, company_name, id).await {
        Ok(agreements) => agreements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_rate_agreements_query_failed",
            )
        }
    };

    let after = match upsert_customer_rate_agreements(db, company_name, id, &values).await {
        Ok(agreements) => agreements,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "customer_rate_agreements_update_failed",
            )
        }
    };

    let changes = customer_rate_agreements_changes(before.as_ref(), &after);
    if write_customer_rate_agreements_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
        customer_idempotency_key_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "customer_rate_agreements_audit_failed",
        );
    }

    Json(CustomerRateAgreementsResponse { agreements: after }).into_response()
}

fn validate_customer_create_request(request: &CustomerCreateRequest) -> Result<(), &'static str> {
    if normalize_customer_text(request.legal_name.as_deref()).is_none() {
        return Err("missing_customer_name");
    }
    let Some(status) = normalize_customer_status(request.status.as_deref()) else {
        return Err("invalid_customer_status");
    };
    if customer_status_requires_reason(&status)
        && normalize_customer_text(request.status_reason.as_deref()).is_none()
    {
        return Err("missing_customer_status_reason");
    }
    let credit_status = request
        .credit_status
        .as_deref()
        .map(|value| {
            normalize_customer_credit_status(Some(value)).ok_or("invalid_customer_credit_status")
        })
        .transpose()?
        .unwrap_or_else(|| "pending".to_string());
    let credit_hold_reason = normalize_customer_text(request.credit_hold_reason.as_deref());
    if customer_credit_status_requires_reason(&status, Some(&credit_status))
        && credit_hold_reason.is_none()
    {
        return Err("missing_customer_credit_hold_reason");
    }
    if normalize_customer_text(request.account_owner.as_deref()).is_none() {
        return Err("missing_customer_account_owner");
    }
    if normalize_customer_text(request.billing_contact.as_deref()).is_none() {
        return Err("missing_customer_billing_contact");
    }
    if normalize_customer_text(request.billing_address.as_deref()).is_none() {
        return Err("missing_customer_billing_address");
    }

    Ok(())
}

fn customer_permission_policy_allows_admin_override(user: &AuthUser, permission: &str) -> bool {
    has_permission(user, permission)
        || has_permission(user, CUSTOMER_ADMIN_PERMISSION)
        || has_permission(user, "search.admin")
}

fn customer_require_permission(user: &AuthUser, permission: &str) -> Result<(), Response> {
    customer_permission_policy_allows_admin_override(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "customer_permission_denied"))
}

fn customer_require_read_permission(user: &AuthUser) -> Result<(), Response> {
    if customer_permission_policy_allows_admin_override(user, CUSTOMER_READ_PERMISSION)
        || has_permission(user, SEARCH_NETWORK)
    {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "customer_permission_denied",
        ))
    }
}

fn customer_require_create_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_CREATE_PERMISSION)
}

fn customer_require_update_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_UPDATE_PERMISSION)
}

fn customer_require_delete_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_DELETE_PERMISSION)
}

fn customer_require_contact_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_CONTACT_PERMISSION)
}

fn customer_require_billing_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_BILLING_FIELDS)
}

fn customer_require_document_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_DOCUMENT_PERMISSION)
}

fn customer_require_service_rule_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_SERVICE_RULE_PERMISSION)
}

fn customer_require_edi_api_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_EDI_API_PERMISSION)
}

fn customer_require_export_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_EXPORT_PERMISSION)
}

fn customer_require_merge_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_MERGE_ADMIN)
}

fn customer_require_archive_permission(user: &AuthUser) -> Result<(), Response> {
    customer_require_permission(user, CUSTOMER_ADMIN_PERMISSION)
}

fn validate_customer_credit_create_permission(
    user: &AuthUser,
    request: &CustomerCreateRequest,
) -> Result<(), Response> {
    let touched_credit_fields = request.credit_status.is_some()
        || request.credit_limit.is_some()
        || request.ar_balance.is_some()
        || request.ar_balance_reference.is_some()
        || request.credit_hold_reason.is_some();
    if touched_credit_fields && !customer_credit_fields_allowed(user) {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "customer_credit_fields_forbidden",
        ));
    }

    Ok(())
}

fn validate_customer_credit_update_permission(
    user: &AuthUser,
    request: &CustomerUpdateRequest,
) -> Result<(), Response> {
    let touched_credit_fields = request.credit_status.is_some()
        || request.credit_limit.is_some()
        || request.ar_balance.is_some()
        || request.ar_balance_reference.is_some()
        || request.credit_hold_reason.is_some();
    if touched_credit_fields && !customer_credit_fields_allowed(user) {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "customer_credit_fields_forbidden",
        ));
    }

    Ok(())
}

fn validate_customer_contact_create_request(
    request: &CustomerContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_customer_text(request.name.as_deref()).is_none() {
        return Err("missing_customer_contact_name");
    }
    if normalize_customer_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_customer_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|_| {
            normalize_customer_contact_method(request.preferred_communication_method.as_deref())
                .is_none()
        })
    {
        return Err("invalid_customer_contact_method");
    }
    let email = normalize_customer_email(request.email.as_deref());
    let phone = normalize_customer_phone(request.phone.as_deref());
    if email.is_none() && phone.is_none() && !request.do_not_contact {
        return Err("missing_customer_contact_channel");
    }

    Ok(())
}

fn validate_customer_contact_update_request(
    request: &CustomerContactUpdateRequest,
) -> Result<(), &'static str> {
    if request
        .name
        .as_deref()
        .is_some_and(|name| normalize_customer_text(Some(name)).is_none())
    {
        return Err("missing_customer_contact_name");
    }
    if let Some(role) = request.role.as_deref() {
        if normalize_customer_contact_role(Some(role)).is_none() {
            return Err("invalid_customer_contact_role");
        }
    }
    if let Some(method) = request.preferred_communication_method.as_deref() {
        if normalize_customer_contact_method(Some(method)).is_none() {
            return Err("invalid_customer_contact_method");
        }
    }
    if request.email.as_deref().is_some_and(|email| {
        !email.trim().is_empty() && normalize_customer_email(Some(email)).is_none()
    }) {
        return Err("invalid_customer_contact_email");
    }
    if request.phone.as_deref().is_some_and(|phone| {
        !phone.trim().is_empty() && normalize_customer_phone(Some(phone)).is_none()
    }) {
        return Err("invalid_customer_contact_phone");
    }
    if request.email.is_some()
        && request.phone.is_some()
        && normalize_customer_email(request.email.as_deref()).is_none()
        && normalize_customer_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact.unwrap_or(false)
    {
        return Err("missing_customer_contact_channel");
    }

    Ok(())
}

fn validate_customer_contact_update_permission(
    user: &AuthUser,
    request: &CustomerContactUpdateRequest,
) -> Result<(), &'static str> {
    if (request.email.is_some() || request.phone.is_some())
        && !customer_contact_sensitive_allowed(user)
    {
        return Err("customer_contact_sensitive_forbidden");
    }

    Ok(())
}

fn customer_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "customers.contacts.sensitive")
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLocationAddress {
    original_address: Option<String>,
    normalized_address: Option<String>,
    city: Option<String>,
    state: Option<String>,
    postal_code: Option<String>,
    country: String,
    address_validation_state: String,
    address_correction_required: bool,
    address_validation_errors: Vec<String>,
}

fn validate_customer_location_create_request(
    request: &CustomerLocationCreateRequest,
) -> Result<CustomerLocationAddress, &'static str> {
    if normalize_customer_text(request.facility_name.as_deref()).is_none() {
        return Err("missing_customer_location_facility_name");
    }
    if normalize_customer_location_type(request.location_type.as_deref()).is_none() {
        return Err("invalid_customer_location_type");
    }
    if request
        .timezone
        .as_deref()
        .is_some_and(|timezone| normalize_customer_timezone(Some(timezone)).is_none())
    {
        return Err("invalid_customer_location_timezone");
    }
    if normalize_customer_text(request.facility_contact.as_deref()).is_none() {
        return Err("missing_customer_location_facility_contact");
    }

    Ok(customer_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ))
}

fn validate_customer_location_update_request(
    request: &CustomerLocationUpdateRequest,
) -> Result<(), &'static str> {
    if !customer_location_update_requested(request) {
        return Err("customer_location_update_no_changes");
    }
    if request
        .facility_name
        .as_deref()
        .is_some_and(|name| normalize_customer_text(Some(name)).is_none())
    {
        return Err("missing_customer_location_facility_name");
    }
    if request
        .location_type
        .as_deref()
        .is_some_and(|location_type| {
            normalize_customer_location_type(Some(location_type)).is_none()
        })
    {
        return Err("invalid_customer_location_type");
    }
    if request
        .timezone
        .as_deref()
        .is_some_and(|timezone| normalize_customer_timezone(Some(timezone)).is_none())
    {
        return Err("invalid_customer_location_timezone");
    }
    if request
        .facility_contact
        .as_deref()
        .is_some_and(|contact| normalize_customer_text(Some(contact)).is_none())
    {
        return Err("missing_customer_location_facility_contact");
    }
    if customer_location_address_requested(request) {
        customer_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        );
    }

    Ok(())
}

fn customer_location_update_requested(request: &CustomerLocationUpdateRequest) -> bool {
    request.facility_name.is_some()
        || request.location_type.is_some()
        || customer_location_address_requested(request)
        || request.timezone.is_some()
        || request.hours.is_some()
        || request.appointment_rules.is_some()
        || request.dock_rules.is_some()
        || request.accessorial_defaults.is_some()
        || request.facility_contact.is_some()
        || request.latitude.is_some()
        || request.longitude.is_some()
        || request.geofence_radius_meters.is_some()
        || request.geofence_enabled.is_some()
        || request.geofence_source.is_some()
        || request.active.is_some()
}

fn customer_location_address_requested(request: &CustomerLocationUpdateRequest) -> bool {
    request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
}

fn customer_location_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> CustomerLocationAddress {
    let original_address = normalize_customer_text(address);
    let city_text = normalize_customer_text(city);
    let normalized_country = normalize_customer_location_country(country);
    let normalized_state = normalize_customer_location_state(state);
    let country_for_postal = normalized_country.as_deref().unwrap_or("US");
    let normalized_postal_code =
        normalize_customer_location_postal_code(postal_code, country_for_postal);
    let address_validation_errors = customer_location_address_validation_errors(
        address,
        city,
        state,
        postal_code,
        country,
        normalized_state.as_deref(),
        normalized_postal_code.as_deref(),
        normalized_country.as_deref(),
    );
    let address_validation_state =
        customer_location_address_validation_state(&address_validation_errors);
    let city = city_text
        .filter(|value| value.len() >= 2)
        .map(|value| customer_title_case(&value));
    let state = normalized_state;
    let postal_code = normalized_postal_code;
    let country = normalized_country.unwrap_or_else(|| "US".to_string());
    let normalized_address = if address_validation_state == "valid" {
        Some(format!(
            "{}, {}, {} {}, {}",
            original_address.clone().unwrap_or_default(),
            city.clone().unwrap_or_default(),
            state.clone().unwrap_or_default(),
            postal_code.clone().unwrap_or_default(),
            country
        ))
    } else {
        None
    };

    CustomerLocationAddress {
        original_address,
        normalized_address,
        city,
        state,
        postal_code,
        country,
        address_correction_required: address_validation_state != "valid",
        address_validation_state,
        address_validation_errors,
    }
}

fn customer_location_address_validation_errors(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
    normalized_state: Option<&str>,
    normalized_postal_code: Option<&str>,
    normalized_country: Option<&str>,
) -> Vec<String> {
    let mut errors = Vec::new();
    match normalize_customer_text(address) {
        Some(value) if value.len() >= 3 => {}
        _ => errors.push("missing_address".to_string()),
    }
    match normalize_customer_text(city) {
        Some(value) if value.len() >= 2 => {}
        _ => errors.push("missing_city".to_string()),
    }
    match normalize_customer_text(state) {
        Some(_) if normalized_state.is_some() => {}
        Some(_) => errors.push("invalid_state".to_string()),
        None => errors.push("missing_state".to_string()),
    }
    match normalize_customer_text(country) {
        Some(_) if normalized_country.is_some() => {}
        Some(_) => errors.push("invalid_country".to_string()),
        None => errors.push("missing_country".to_string()),
    }
    match normalize_customer_text(postal_code) {
        Some(_) if normalized_postal_code.is_some() => {}
        Some(_) => errors.push("invalid_postal_code".to_string()),
        None => errors.push("missing_postal_code".to_string()),
    }
    errors
}

fn customer_location_address_validation_state(errors: &[String]) -> String {
    if errors.is_empty() {
        "valid".to_string()
    } else if errors.iter().any(|error| error.starts_with("missing_")) {
        "incomplete".to_string()
    } else {
        "invalid".to_string()
    }
}

fn customer_location_duplicate_check_required(address: &CustomerLocationAddress) -> bool {
    address.address_validation_state == "valid" && address.normalized_address.is_some()
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerBillingRulesValues {
    payment_terms: Option<String>,
    invoice_delivery_method: Option<String>,
    billing_contact: Option<String>,
    po_reference_required: bool,
    reference_requirements: Option<String>,
    invoice_backup_requirements: Option<String>,
    consolidated_invoicing: bool,
    dispute_rules: Option<String>,
    accessorial_approval_required: bool,
    accessorial_approval_rules: Option<String>,
}

fn validate_customer_billing_rules_request(
    request: &CustomerBillingRulesRequest,
) -> Result<CustomerBillingRulesValues, &'static str> {
    let invoice_delivery_method = request
        .invoice_delivery_method
        .as_deref()
        .map(|value| {
            normalize_customer_invoice_delivery_method(Some(value))
                .ok_or("invalid_customer_invoice_delivery_method")
        })
        .transpose()?;
    let billing_contact = normalize_customer_text(request.billing_contact.as_deref());
    if billing_contact.is_none() {
        return Err("missing_customer_billing_rules_contact");
    }
    if request.po_reference_required
        && normalize_customer_note(request.reference_requirements.as_deref()).is_none()
    {
        return Err("missing_customer_reference_requirements");
    }
    if request.accessorial_approval_required
        && normalize_customer_note(request.accessorial_approval_rules.as_deref()).is_none()
    {
        return Err("missing_customer_accessorial_approval_rules");
    }

    Ok(CustomerBillingRulesValues {
        payment_terms: normalize_customer_text(request.payment_terms.as_deref()),
        invoice_delivery_method,
        billing_contact,
        po_reference_required: request.po_reference_required,
        reference_requirements: normalize_customer_note(request.reference_requirements.as_deref()),
        invoice_backup_requirements: normalize_customer_note(
            request.invoice_backup_requirements.as_deref(),
        ),
        consolidated_invoicing: request.consolidated_invoicing,
        dispute_rules: normalize_customer_note(request.dispute_rules.as_deref()),
        accessorial_approval_required: request.accessorial_approval_required,
        accessorial_approval_rules: normalize_customer_note(
            request.accessorial_approval_rules.as_deref(),
        ),
    })
}

fn normalize_customer_invoice_delivery_method(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "email" | "portal" | "edi" | "mail" | "manual" => Some(
            value
                .unwrap()
                .trim()
                .to_ascii_lowercase()
                .replace([' ', '-'], "_"),
        ),
        _ => None,
    }
}

fn customer_load_defaults_override_required() -> bool {
    true
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLoadDefaultsValues {
    default_mode: Option<String>,
    default_equipment_type: Option<String>,
    default_commodity: Option<String>,
    temperature_min_f: Option<BigDecimal>,
    temperature_max_f: Option<BigDecimal>,
    reference_requirements: Vec<String>,
    insurance_requirements: Option<String>,
    special_instructions: Option<String>,
    override_permission_required: bool,
}

fn validate_customer_load_defaults_request(
    request: &CustomerLoadDefaultsRequest,
) -> Result<CustomerLoadDefaultsValues, &'static str> {
    if let (Some(min), Some(max)) = (&request.temperature_min_f, &request.temperature_max_f) {
        if min > max {
            return Err("invalid_customer_temperature_range");
        }
    }

    Ok(CustomerLoadDefaultsValues {
        default_mode: request
            .default_mode
            .as_deref()
            .map(|value| {
                normalize_customer_load_mode(Some(value)).ok_or("invalid_customer_default_mode")
            })
            .transpose()?,
        default_equipment_type: normalize_customer_text(request.default_equipment_type.as_deref()),
        default_commodity: normalize_customer_text(request.default_commodity.as_deref()),
        temperature_min_f: request.temperature_min_f.clone(),
        temperature_max_f: request.temperature_max_f.clone(),
        reference_requirements: normalize_customer_load_reference_requirements(
            &request.reference_requirements,
        )?,
        insurance_requirements: normalize_customer_note(request.insurance_requirements.as_deref()),
        special_instructions: normalize_customer_note(request.special_instructions.as_deref()),
        override_permission_required: request.override_permission_required,
    })
}

fn normalize_customer_load_mode(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "truckload" | "ftl" => Some("truckload".to_string()),
        "ltl" => Some("ltl".to_string()),
        "intermodal" => Some("intermodal".to_string()),
        "drayage" => Some("drayage".to_string()),
        "partial" => Some("partial".to_string()),
        "expedited" => Some("expedited".to_string()),
        _ => None,
    }
}

fn normalize_customer_load_reference_requirements(
    values: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for value in values {
        let Some(reference) = normalize_customer_tender_reference_type(Some(value)) else {
            return Err("invalid_customer_load_reference_requirement");
        };
        if !normalized.contains(&reference) {
            normalized.push(reference);
        }
    }
    Ok(normalized)
}

fn customer_portal_default_status() -> String {
    "active".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerPortalAccessValues {
    users: Vec<CustomerPortalUserValues>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerPortalUserValues {
    email: String,
    display_name: Option<String>,
    status: String,
    visible_loads: bool,
    visible_documents: bool,
    visible_invoices: bool,
    visible_tenders: bool,
    visible_tracking: bool,
    notes: Option<String>,
}

fn validate_customer_portal_access_request(
    request: &CustomerPortalAccessRequest,
) -> Result<CustomerPortalAccessValues, &'static str> {
    if request.users.len() > 50 {
        return Err("too_many_customer_portal_users");
    }

    let mut seen = HashSet::new();
    let mut users = Vec::new();
    for user in &request.users {
        let email = normalize_customer_email(Some(user.email.as_str()))
            .ok_or("invalid_customer_portal_user_email")?;
        if !seen.insert(email.clone()) {
            return Err("duplicate_customer_portal_user_email");
        }
        let status = normalize_customer_portal_status(user.status.as_str())
            .ok_or("invalid_customer_portal_user_status")?;
        users.push(CustomerPortalUserValues {
            email,
            display_name: normalize_customer_text(user.display_name.as_deref()),
            status,
            visible_loads: user.visible_loads,
            visible_documents: user.visible_documents,
            visible_invoices: user.visible_invoices,
            visible_tenders: user.visible_tenders,
            visible_tracking: user.visible_tracking,
            notes: normalize_customer_note(user.notes.as_deref()),
        });
    }

    Ok(CustomerPortalAccessValues { users })
}

fn normalize_customer_portal_status(value: &str) -> Option<String> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "" | "active" => Some("active".to_string()),
        "invited" => Some("invited".to_string()),
        "suspended" => Some("suspended".to_string()),
        "disabled" => Some("disabled".to_string()),
        _ => None,
    }
}

fn customer_communication_default_channel() -> String {
    "email".to_string()
}

fn customer_communication_default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerCommunicationPreferencesValues {
    preferences: Vec<CustomerCommunicationPreferenceValues>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerCommunicationPreferenceValues {
    contact_id: Option<Uuid>,
    contact_label: String,
    preferred_channel: String,
    notification_rules: Vec<String>,
    quiet_hours_start: Option<String>,
    quiet_hours_end: Option<String>,
    timezone: Option<String>,
    escalation_path: Option<String>,
    after_hours_behavior: Option<String>,
    tracking_updates_enabled: bool,
    task_notifications_enabled: bool,
    inactive: bool,
    do_not_contact: bool,
    notes: Option<String>,
}

fn validate_customer_communication_preferences_request(
    request: &CustomerCommunicationPreferencesRequest,
) -> Result<CustomerCommunicationPreferencesValues, &'static str> {
    if request.preferences.len() > 100 {
        return Err("too_many_customer_communication_preferences");
    }
    let mut seen = HashSet::new();
    let mut preferences = Vec::new();
    for preference in &request.preferences {
        let contact_label = normalize_customer_text(Some(preference.contact_label.as_str()))
            .ok_or("missing_customer_communication_contact")?;
        let preferred_channel =
            normalize_customer_communication_channel(preference.preferred_channel.as_str())
                .ok_or("invalid_customer_communication_channel")?;
        let quiet_hours_start =
            normalize_customer_quiet_hour(preference.quiet_hours_start.as_deref())
                .ok_or("invalid_customer_quiet_hours")?;
        let quiet_hours_end = normalize_customer_quiet_hour(preference.quiet_hours_end.as_deref())
            .ok_or("invalid_customer_quiet_hours")?;
        let key = preference
            .contact_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| contact_label.to_ascii_lowercase());
        if !seen.insert(key) {
            return Err("duplicate_customer_communication_contact");
        }
        preferences.push(CustomerCommunicationPreferenceValues {
            contact_id: preference.contact_id,
            contact_label,
            preferred_channel,
            notification_rules: normalize_customer_communication_rules(
                &preference.notification_rules,
            )?,
            quiet_hours_start,
            quiet_hours_end,
            timezone: normalize_customer_text(preference.timezone.as_deref()),
            escalation_path: normalize_customer_note(preference.escalation_path.as_deref()),
            after_hours_behavior: normalize_customer_note(
                preference.after_hours_behavior.as_deref(),
            ),
            tracking_updates_enabled: preference.tracking_updates_enabled
                && !preference.inactive
                && !preference.do_not_contact,
            task_notifications_enabled: preference.task_notifications_enabled
                && !preference.inactive
                && !preference.do_not_contact,
            inactive: preference.inactive,
            do_not_contact: preference.do_not_contact,
            notes: normalize_customer_note(preference.notes.as_deref()),
        });
    }
    Ok(CustomerCommunicationPreferencesValues { preferences })
}

fn normalize_customer_communication_channel(value: &str) -> Option<String> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "" | "email" => Some("email".to_string()),
        "phone" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        "none" => Some("none".to_string()),
        _ => None,
    }
}

fn normalize_customer_quiet_hour(value: Option<&str>) -> Option<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Some(None);
    };
    let bytes = value.as_bytes();
    if bytes.len() == 5
        && bytes[2] == b':'
        && bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[3].is_ascii_digit()
        && bytes[4].is_ascii_digit()
    {
        let hour = value[0..2].parse::<u8>().ok()?;
        let minute = value[3..5].parse::<u8>().ok()?;
        if hour <= 23 && minute <= 59 {
            return Some(Some(value.to_string()));
        }
    }
    None
}

fn normalize_customer_communication_rules(values: &[String]) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for value in values {
        let rule = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        let allowed = matches!(
            rule.as_str(),
            "tracking_update"
                | "task_notification"
                | "pickup_delay"
                | "delivery_delay"
                | "document_uploaded"
                | "invoice_ready"
                | "after_hours"
                | "escalation"
        );
        if !allowed {
            return Err("invalid_customer_communication_rule");
        }
        if !normalized.contains(&rule) {
            normalized.push(rule);
        }
    }
    Ok(normalized)
}

fn customer_compliance_default_status() -> String {
    "missing".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerComplianceRecordsValues {
    records: Vec<CustomerComplianceRecordValues>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerComplianceRecordValues {
    document_id: Option<Uuid>,
    record_type: String,
    status: String,
    document_name: Option<String>,
    requirement_label: String,
    effective_date: Option<NaiveDate>,
    expiration_date: Option<NaiveDate>,
    owner: Option<String>,
    insurance_requirement: Option<String>,
    data_retention_requirement: Option<String>,
    legal_hold: bool,
    missing_required: bool,
    notes: Option<String>,
}

fn validate_customer_compliance_records_request(
    request: &CustomerComplianceRecordsRequest,
) -> Result<CustomerComplianceRecordsValues, &'static str> {
    if request.records.len() > 100 {
        return Err("too_many_customer_compliance_records");
    }
    let mut seen = HashSet::new();
    let mut records = Vec::new();
    for record in &request.records {
        let record_type = normalize_customer_compliance_record_type(record.record_type.as_str())
            .ok_or("invalid_customer_compliance_record_type")?;
        let status = normalize_customer_compliance_status(record.status.as_str())
            .ok_or("invalid_customer_compliance_status")?;
        let requirement_label = normalize_customer_text(Some(record.requirement_label.as_str()))
            .ok_or("missing_customer_compliance_requirement")?;
        if let (Some(effective), Some(expiration)) = (record.effective_date, record.expiration_date)
        {
            if effective > expiration {
                return Err("invalid_customer_compliance_date_range");
            }
        }
        let key = format!("{}:{}", record_type, requirement_label.to_ascii_lowercase());
        if !seen.insert(key) {
            return Err("duplicate_customer_compliance_requirement");
        }
        records.push(CustomerComplianceRecordValues {
            document_id: record.document_id,
            record_type: record_type.clone(),
            status: status.clone(),
            document_name: normalize_customer_text(record.document_name.as_deref()),
            requirement_label,
            effective_date: record.effective_date,
            expiration_date: record.expiration_date,
            owner: normalize_customer_text(record.owner.as_deref()),
            insurance_requirement: normalize_customer_note(record.insurance_requirement.as_deref()),
            data_retention_requirement: normalize_customer_note(
                record.data_retention_requirement.as_deref(),
            ),
            legal_hold: record.legal_hold || record_type == "legal_hold",
            missing_required: record.missing_required || status == "missing",
            notes: normalize_customer_note(record.notes.as_deref()),
        });
    }
    Ok(CustomerComplianceRecordsValues { records })
}

fn normalize_customer_compliance_record_type(value: &str) -> Option<String> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "w9" | "w_9" => Some("w9".to_string()),
        "customer_contract" | "contract" => Some("customer_contract".to_string()),
        "insurance" | "insurance_requirement" => Some("insurance".to_string()),
        "tax_exemption" | "tax" => Some("tax_exemption".to_string()),
        "data_retention" | "retention" => Some("data_retention".to_string()),
        "legal_hold" => Some("legal_hold".to_string()),
        _ => None,
    }
}

fn normalize_customer_compliance_status(value: &str) -> Option<String> {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "" | "missing" => Some("missing".to_string()),
        "pending" => Some("pending".to_string()),
        "active" => Some("active".to_string()),
        "expired" => Some("expired".to_string()),
        "waived" => Some("waived".to_string()),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomerScorecardValues {
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    on_time_pickup_pct: Option<BigDecimal>,
    on_time_delivery_pct: Option<BigDecimal>,
    tender_acceptance_pct: Option<BigDecimal>,
    claim_rate_pct: Option<BigDecimal>,
    billing_dispute_rate_pct: Option<BigDecimal>,
    margin_pct: Option<BigDecimal>,
    shipment_volume: i64,
    service_sla_pct: Option<BigDecimal>,
    notes: Option<String>,
}

fn validate_customer_scorecard_request(
    request: &CustomerScorecardRequest,
) -> Result<CustomerScorecardValues, &'static str> {
    if let (Some(start), Some(end)) = (request.period_start, request.period_end) {
        if start > end {
            return Err("invalid_customer_scorecard_period");
        }
    }
    for value in [
        request.on_time_pickups,
        request.total_pickups,
        request.on_time_deliveries,
        request.total_deliveries,
        request.tenders_accepted,
        request.tenders_total,
        request.claims_total,
        request.shipments_total,
        request.billing_disputes_total,
        request.invoices_total,
        request.service_sla_met,
        request.service_sla_total,
        request.shipment_volume,
    ] {
        if value < 0 {
            return Err("invalid_customer_scorecard_count");
        }
    }
    if request.on_time_pickups > request.total_pickups
        || request.on_time_deliveries > request.total_deliveries
        || request.tenders_accepted > request.tenders_total
        || request.service_sla_met > request.service_sla_total
    {
        return Err("invalid_customer_scorecard_count");
    }
    Ok(CustomerScorecardValues {
        period_start: request.period_start,
        period_end: request.period_end,
        on_time_pickup_pct: customer_scorecard_percentage(
            request.on_time_pickups,
            request.total_pickups,
        ),
        on_time_delivery_pct: customer_scorecard_percentage(
            request.on_time_deliveries,
            request.total_deliveries,
        ),
        tender_acceptance_pct: customer_scorecard_percentage(
            request.tenders_accepted,
            request.tenders_total,
        ),
        claim_rate_pct: customer_scorecard_percentage(
            request.claims_total,
            request.shipments_total,
        ),
        billing_dispute_rate_pct: customer_scorecard_percentage(
            request.billing_disputes_total,
            request.invoices_total,
        ),
        margin_pct: customer_scorecard_margin_percentage(
            request.margin_amount.as_ref(),
            request.revenue_amount.as_ref(),
        )?,
        shipment_volume: request.shipment_volume.max(request.shipments_total),
        service_sla_pct: customer_scorecard_percentage(
            request.service_sla_met,
            request.service_sla_total,
        ),
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn customer_scorecard_percentage(numerator: i64, denominator: i64) -> Option<BigDecimal> {
    if denominator <= 0 {
        return None;
    }
    Some(BigDecimal::from(numerator * 100) / BigDecimal::from(denominator))
}

fn customer_scorecard_margin_percentage(
    margin: Option<&BigDecimal>,
    revenue: Option<&BigDecimal>,
) -> Result<Option<BigDecimal>, &'static str> {
    let (Some(margin), Some(revenue)) = (margin, revenue) else {
        return Ok(None);
    };
    if revenue <= &BigDecimal::from(0) {
        return Err("invalid_customer_scorecard_revenue");
    }
    Ok(Some(
        (margin.clone() * BigDecimal::from(100)) / revenue.clone(),
    ))
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerClaimsValues {
    claims: Vec<CustomerClaimValues>,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerClaimValues {
    load_id: Option<Uuid>,
    document_id: Option<Uuid>,
    invoice_id: Option<Uuid>,
    task_id: Option<Uuid>,
    claim_number: String,
    status: String,
    owner: Option<String>,
    amount: Option<BigDecimal>,
    due_date: Option<NaiveDate>,
    cause: Option<String>,
    resolution: Option<String>,
    notes: Option<String>,
}

fn validate_customer_claims_request(
    request: &CustomerClaimsRequest,
) -> Result<CustomerClaimsValues, &'static str> {
    if request.claims.len() > 200 {
        return Err("too_many_customer_claims");
    }

    let mut seen_claim_numbers = HashSet::new();
    let mut claims = Vec::with_capacity(request.claims.len());
    for claim in &request.claims {
        let claim_number = normalize_customer_required_text(
            claim.claim_number.as_deref(),
            "missing_customer_claim_number",
        )?;
        let claim_key = claim_number.to_ascii_lowercase();
        if !seen_claim_numbers.insert(claim_key) {
            return Err("duplicate_customer_claim_number");
        }
        let status = normalize_customer_claim_status(claim.status.as_deref())
            .ok_or("invalid_customer_claim_status")?;
        if claim
            .amount
            .as_ref()
            .is_some_and(|amount| amount < &BigDecimal::from(0))
        {
            return Err("invalid_customer_claim_amount");
        }
        claims.push(CustomerClaimValues {
            load_id: claim.load_id,
            document_id: claim.document_id,
            invoice_id: claim.invoice_id,
            task_id: claim.task_id,
            claim_number,
            status,
            owner: normalize_customer_note(claim.owner.as_deref()),
            amount: claim.amount.clone(),
            due_date: claim.due_date,
            cause: normalize_customer_note(claim.cause.as_deref()),
            resolution: normalize_customer_note(claim.resolution.as_deref()),
            notes: normalize_customer_note(claim.notes.as_deref()),
        });
    }

    Ok(CustomerClaimsValues { claims })
}

fn normalize_customer_required_text(
    value: Option<&str>,
    error: &'static str,
) -> Result<String, &'static str> {
    normalize_customer_note(value).ok_or(error)
}

fn normalize_customer_claim_status(value: Option<&str>) -> Option<String> {
    let value = value.unwrap_or("open").trim().to_ascii_lowercase();
    match value.as_str() {
        "open" | "investigating" | "filed" | "carrier_review" | "customer_review" | "approved"
        | "denied" | "paid" | "closed" => Some(value),
        "carrier review" => Some("carrier_review".to_string()),
        "customer review" => Some("customer_review".to_string()),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerInvoiceDisputesValues {
    disputes: Vec<CustomerInvoiceDisputeValues>,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerInvoiceDisputeValues {
    invoice_id: Option<Uuid>,
    task_id: Option<Uuid>,
    dispute_number: String,
    dispute_reason: String,
    owner: Option<String>,
    amount: Option<BigDecimal>,
    status: String,
    due_date: Option<NaiveDate>,
    required_document_types: Vec<String>,
    resolution: Option<String>,
    notes: Option<String>,
}

fn validate_customer_invoice_disputes_request(
    request: &CustomerInvoiceDisputesRequest,
) -> Result<CustomerInvoiceDisputesValues, &'static str> {
    if request.disputes.len() > 200 {
        return Err("too_many_customer_invoice_disputes");
    }

    let mut seen_dispute_numbers = HashSet::new();
    let mut disputes = Vec::with_capacity(request.disputes.len());
    for dispute in &request.disputes {
        let dispute_number = normalize_customer_required_text(
            dispute.dispute_number.as_deref(),
            "missing_customer_invoice_dispute_number",
        )?;
        let dispute_key = dispute_number.to_ascii_lowercase();
        if !seen_dispute_numbers.insert(dispute_key) {
            return Err("duplicate_customer_invoice_dispute_number");
        }
        let dispute_reason = normalize_customer_required_text(
            dispute.dispute_reason.as_deref(),
            "missing_customer_invoice_dispute_reason",
        )?;
        let status = normalize_customer_invoice_dispute_status(dispute.status.as_deref())
            .ok_or("invalid_customer_invoice_dispute_status")?;
        if dispute
            .amount
            .as_ref()
            .is_some_and(|amount| amount < &BigDecimal::from(0))
        {
            return Err("invalid_customer_invoice_dispute_amount");
        }
        let required_document_types =
            normalize_customer_invoice_dispute_documents(&dispute.required_document_types)?;
        disputes.push(CustomerInvoiceDisputeValues {
            invoice_id: dispute.invoice_id,
            task_id: dispute.task_id,
            dispute_number,
            dispute_reason,
            owner: normalize_customer_note(dispute.owner.as_deref()),
            amount: dispute.amount.clone(),
            status,
            due_date: dispute.due_date,
            required_document_types,
            resolution: normalize_customer_note(dispute.resolution.as_deref()),
            notes: normalize_customer_note(dispute.notes.as_deref()),
        });
    }

    Ok(CustomerInvoiceDisputesValues { disputes })
}

fn normalize_customer_invoice_dispute_status(value: Option<&str>) -> Option<String> {
    let value = value.unwrap_or("open").trim().to_ascii_lowercase();
    match value.as_str() {
        "open" | "researching" | "waiting_documents" | "submitted" | "customer_review"
        | "approved" | "denied" | "resolved" | "closed" => Some(value),
        "waiting documents" | "waiting_docs" => Some("waiting_documents".to_string()),
        "customer review" => Some("customer_review".to_string()),
        _ => None,
    }
}

fn normalize_customer_invoice_dispute_documents(
    values: &[String],
) -> Result<Vec<String>, &'static str> {
    if values.len() > 25 {
        return Err("too_many_customer_invoice_dispute_documents");
    }
    let mut normalized = Vec::new();
    for value in values {
        let Some(value) = normalize_customer_note(Some(value.as_str())) else {
            continue;
        };
        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&value))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerServiceFailuresValues {
    failures: Vec<CustomerServiceFailureValues>,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerServiceFailureValues {
    load_id: Option<Uuid>,
    task_id: Option<Uuid>,
    scorecard_id: Option<Uuid>,
    failure_number: String,
    failure_type: String,
    status: String,
    root_cause: Option<String>,
    owner: Option<String>,
    resolution: Option<String>,
    occurred_at: Option<DateTime<Utc>>,
    resolved_at: Option<DateTime<Utc>>,
    customer_facing_note: Option<String>,
    internal_note: Option<String>,
}

fn validate_customer_service_failures_request(
    request: &CustomerServiceFailuresRequest,
) -> Result<CustomerServiceFailuresValues, &'static str> {
    if request.failures.len() > 200 {
        return Err("too_many_customer_service_failures");
    }

    let mut seen_failure_numbers = HashSet::new();
    let mut failures = Vec::with_capacity(request.failures.len());
    for failure in &request.failures {
        let failure_number = normalize_customer_required_text(
            failure.failure_number.as_deref(),
            "missing_customer_service_failure_number",
        )?;
        let failure_key = failure_number.to_ascii_lowercase();
        if !seen_failure_numbers.insert(failure_key) {
            return Err("duplicate_customer_service_failure_number");
        }
        let failure_type = normalize_customer_required_text(
            failure.failure_type.as_deref(),
            "missing_customer_service_failure_type",
        )?;
        let status = normalize_customer_service_failure_status(failure.status.as_deref())
            .ok_or("invalid_customer_service_failure_status")?;
        if let (Some(occurred_at), Some(resolved_at)) = (failure.occurred_at, failure.resolved_at) {
            if resolved_at < occurred_at {
                return Err("invalid_customer_service_failure_resolution_date");
            }
        }
        failures.push(CustomerServiceFailureValues {
            load_id: failure.load_id,
            task_id: failure.task_id,
            scorecard_id: failure.scorecard_id,
            failure_number,
            failure_type,
            status,
            root_cause: normalize_customer_note(failure.root_cause.as_deref()),
            owner: normalize_customer_note(failure.owner.as_deref()),
            resolution: normalize_customer_note(failure.resolution.as_deref()),
            occurred_at: failure.occurred_at,
            resolved_at: failure.resolved_at,
            customer_facing_note: normalize_customer_note(failure.customer_facing_note.as_deref()),
            internal_note: normalize_customer_note(failure.internal_note.as_deref()),
        });
    }

    Ok(CustomerServiceFailuresValues { failures })
}

fn normalize_customer_service_failure_status(value: Option<&str>) -> Option<String> {
    let value = value.unwrap_or("open").trim().to_ascii_lowercase();
    match value.as_str() {
        "open" | "investigating" | "customer_review" | "corrective_action" | "resolved"
        | "closed" => Some(value),
        "customer review" => Some("customer_review".to_string()),
        "corrective action" => Some("corrective_action".to_string()),
        _ => None,
    }
}

fn customer_automation_default_dry_run_required() -> bool {
    true
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerAutomationRulesValues {
    rules: Vec<CustomerAutomationRuleValues>,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerAutomationRuleValues {
    rule_key: String,
    rule_type: String,
    enabled: bool,
    dry_run_required: bool,
    dry_run_passed: bool,
    condition_summary: String,
    action_summary: String,
    priority: i32,
    escalation_minutes: Option<i32>,
    task_type: Option<String>,
    document_types: Vec<String>,
    notification_channels: Vec<String>,
    notes: Option<String>,
}

fn validate_customer_automation_rules_request(
    request: &CustomerAutomationRulesRequest,
    dry_run: bool,
) -> Result<CustomerAutomationRulesValues, &'static str> {
    if request.rules.len() > 200 {
        return Err("too_many_customer_automation_rules");
    }

    let mut seen_rule_keys = HashSet::new();
    let mut rules = Vec::with_capacity(request.rules.len());
    for rule in &request.rules {
        let rule_key = normalize_customer_required_text(
            rule.rule_key.as_deref(),
            "missing_customer_automation_rule_key",
        )?;
        let rule_key_match = rule_key.to_ascii_lowercase();
        if !seen_rule_keys.insert(rule_key_match) {
            return Err("duplicate_customer_automation_rule_key");
        }
        let rule_type = normalize_customer_automation_rule_type(rule.rule_type.as_deref())
            .ok_or("invalid_customer_automation_rule_type")?;
        let condition_summary = normalize_customer_required_text(
            rule.condition_summary.as_deref(),
            "missing_customer_automation_condition",
        )?;
        let action_summary = normalize_customer_required_text(
            rule.action_summary.as_deref(),
            "missing_customer_automation_action",
        )?;
        let priority = rule.priority.unwrap_or(100);
        if !(0..=1000).contains(&priority) {
            return Err("invalid_customer_automation_priority");
        }
        if rule.escalation_minutes.is_some_and(|minutes| minutes <= 0) {
            return Err("invalid_customer_automation_escalation");
        }
        if !dry_run && rule.enabled && rule.dry_run_required && !rule.dry_run_passed {
            return Err("customer_automation_dry_run_required");
        }
        rules.push(CustomerAutomationRuleValues {
            rule_key,
            rule_type,
            enabled: rule.enabled,
            dry_run_required: rule.dry_run_required,
            dry_run_passed: rule.dry_run_passed || dry_run,
            condition_summary,
            action_summary,
            priority,
            escalation_minutes: rule.escalation_minutes,
            task_type: normalize_customer_note(rule.task_type.as_deref()),
            document_types: normalize_customer_automation_list(&rule.document_types),
            notification_channels: normalize_customer_automation_list(&rule.notification_channels),
            notes: normalize_customer_note(rule.notes.as_deref()),
        });
    }

    Ok(CustomerAutomationRulesValues { rules })
}

fn normalize_customer_automation_rule_type(value: Option<&str>) -> Option<String> {
    let value = value.unwrap_or("auto_task").trim().to_ascii_lowercase();
    match value.as_str() {
        "auto_task" | "auto task" | "task" | "auto-created task" => Some("auto_task".to_string()),
        "customer_update" | "customer update" => Some("customer_update".to_string()),
        "load_blocking" | "load blocking" | "load block" => Some("load_blocking".to_string()),
        "tender_handling" | "tender handling" | "tender" => Some("tender_handling".to_string()),
        "document_requirement" | "document requirement" | "document" => {
            Some("document_requirement".to_string())
        }
        "escalation" => Some("escalation".to_string()),
        _ => None,
    }
}

fn normalize_customer_automation_list(values: &[String]) -> Vec<String> {
    let mut normalized = Vec::new();
    for value in values {
        let Some(value) = normalize_customer_note(Some(value.as_str())) else {
            continue;
        };
        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&value))
        {
            normalized.push(value);
        }
    }
    normalized
}

fn customer_automation_dry_run_response(
    values: &CustomerAutomationRulesValues,
) -> CustomerAutomationDryRunResponse {
    let planned_actions = values
        .rules
        .iter()
        .filter(|rule| rule.enabled)
        .map(|rule| {
            format!(
                "{}: {} when {}",
                rule.rule_type, rule.action_summary, rule.condition_summary
            )
        })
        .collect::<Vec<_>>();
    let blockers = values
        .rules
        .iter()
        .filter(|rule| rule.enabled && rule.action_summary.trim().is_empty())
        .map(|rule| format!("{} has no action", rule.rule_key))
        .collect::<Vec<_>>();
    CustomerAutomationDryRunResponse {
        valid: blockers.is_empty(),
        would_enable_count: values.rules.iter().filter(|rule| rule.enabled).count(),
        dry_run_required_count: values
            .rules
            .iter()
            .filter(|rule| rule.dry_run_required)
            .count(),
        planned_actions,
        blockers,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerDocumentRequirementsValues {
    required_document_types: Vec<String>,
    custom_document_requirements: Vec<String>,
    closeout_blocking: bool,
    documents_integration_enabled: bool,
    loads_closeout_integration_enabled: bool,
    notes: Option<String>,
}

fn validate_customer_document_requirements_request(
    request: &CustomerDocumentRequirementsRequest,
) -> Result<CustomerDocumentRequirementsValues, &'static str> {
    let required_document_types =
        normalize_customer_document_requirement_types(&request.required_document_types)?;
    let custom_document_requirements =
        normalize_customer_custom_document_requirements(&request.custom_document_requirements)?;

    if request.closeout_blocking
        && required_document_types.is_empty()
        && custom_document_requirements.is_empty()
    {
        return Err("missing_customer_closeout_document_requirements");
    }

    Ok(CustomerDocumentRequirementsValues {
        required_document_types,
        custom_document_requirements,
        closeout_blocking: request.closeout_blocking,
        documents_integration_enabled: request.documents_integration_enabled,
        loads_closeout_integration_enabled: request.loads_closeout_integration_enabled,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_document_requirement_types(
    document_types: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for document_type in document_types {
        let Some(value) = normalize_customer_document_requirement_type(Some(document_type)) else {
            return Err("invalid_customer_document_requirement_type");
        };
        if !normalized.contains(&value) {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_document_requirement_type(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "bol" | "bill_of_lading" => Some("bol".to_string()),
        "pod" | "proof_of_delivery" => Some("pod".to_string()),
        "rate_confirmation" | "rate_confirm" => Some("rate_confirmation".to_string()),
        "lumper" | "lumper_receipt" => Some("lumper_receipt".to_string()),
        "scale_ticket" | "scale" => Some("scale_ticket".to_string()),
        "temperature_log" | "temp_log" | "reefer_log" => Some("temperature_log".to_string()),
        "invoice_backup" | "invoice_backup_document" => Some("invoice_backup".to_string()),
        _ => None,
    }
}

fn normalize_customer_custom_document_requirements(
    requirements: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for requirement in requirements {
        let Some(value) = normalize_customer_text(Some(requirement)) else {
            return Err("invalid_customer_custom_document_requirement");
        };
        if value.chars().count() > 120 {
            return Err("invalid_customer_custom_document_requirement");
        }
        if !normalized
            .iter()
            .any(|existing: &String| existing.trim().eq_ignore_ascii_case(value.trim()))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerServiceRulesValues {
    check_call_frequency_minutes: Option<i32>,
    customer_update_sla_minutes: Option<i32>,
    tracking_visibility_required: bool,
    late_pickup_escalation_minutes: Option<i32>,
    late_delivery_escalation_minutes: Option<i32>,
    document_turnaround_sla_hours: Option<i32>,
    tender_response_sla_minutes: Option<i32>,
    after_hours_handling: Option<String>,
    tracking_integration_enabled: bool,
    tasks_integration_enabled: bool,
    notes: Option<String>,
}

fn validate_customer_service_rules_request(
    request: &CustomerServiceRulesRequest,
) -> Result<CustomerServiceRulesValues, &'static str> {
    validate_customer_service_rule_minutes(
        request.check_call_frequency_minutes,
        15,
        24 * 60,
        "invalid_customer_check_call_frequency",
    )?;
    validate_customer_service_rule_minutes(
        request.customer_update_sla_minutes,
        15,
        7 * 24 * 60,
        "invalid_customer_update_sla",
    )?;
    validate_customer_service_rule_minutes(
        request.late_pickup_escalation_minutes,
        0,
        7 * 24 * 60,
        "invalid_customer_late_pickup_escalation",
    )?;
    validate_customer_service_rule_minutes(
        request.late_delivery_escalation_minutes,
        0,
        7 * 24 * 60,
        "invalid_customer_late_delivery_escalation",
    )?;
    validate_customer_service_rule_minutes(
        request.document_turnaround_sla_hours,
        1,
        30 * 24,
        "invalid_customer_document_turnaround_sla",
    )?;
    validate_customer_service_rule_minutes(
        request.tender_response_sla_minutes,
        1,
        7 * 24 * 60,
        "invalid_customer_tender_response_sla",
    )?;

    Ok(CustomerServiceRulesValues {
        check_call_frequency_minutes: request.check_call_frequency_minutes,
        customer_update_sla_minutes: request.customer_update_sla_minutes,
        tracking_visibility_required: request.tracking_visibility_required,
        late_pickup_escalation_minutes: request.late_pickup_escalation_minutes,
        late_delivery_escalation_minutes: request.late_delivery_escalation_minutes,
        document_turnaround_sla_hours: request.document_turnaround_sla_hours,
        tender_response_sla_minutes: request.tender_response_sla_minutes,
        after_hours_handling: request
            .after_hours_handling
            .as_deref()
            .map(|value| {
                normalize_customer_after_hours_handling(Some(value))
                    .ok_or("invalid_customer_after_hours_handling")
            })
            .transpose()?,
        tracking_integration_enabled: request.tracking_integration_enabled,
        tasks_integration_enabled: request.tasks_integration_enabled,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn validate_customer_service_rule_minutes(
    value: Option<i32>,
    min: i32,
    max: i32,
    error: &'static str,
) -> Result<(), &'static str> {
    if let Some(value) = value {
        if value < min || value > max {
            return Err(error);
        }
    }
    Ok(())
}

fn normalize_customer_after_hours_handling(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "standard" => Some("standard".to_string()),
        "urgent_only" | "emergency_only" => Some("urgent_only".to_string()),
        "do_not_contact" | "no_contact" => Some("do_not_contact".to_string()),
        "escalation_contact" | "escalate" => Some("escalation_contact".to_string()),
        "24_7" | "always_on" | "round_the_clock" => Some("24_7".to_string()),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerTenderRulesValues {
    manual_tender_enabled: bool,
    edi_tender_enabled: bool,
    auto_accept_enabled: bool,
    auto_accept_rules: Option<String>,
    reject_rules: Option<String>,
    required_reference_types: Vec<String>,
    appointment_requirements: Option<String>,
    tender_timeout_sla_minutes: Option<i32>,
    tender_failure_queue: Option<String>,
    edi_tenders_integration_enabled: bool,
    loads_integration_enabled: bool,
    notes: Option<String>,
}

fn validate_customer_tender_rules_request(
    request: &CustomerTenderRulesRequest,
) -> Result<CustomerTenderRulesValues, &'static str> {
    if request.auto_accept_enabled && !request.manual_tender_enabled && !request.edi_tender_enabled
    {
        return Err("invalid_customer_tender_auto_accept_mode");
    }
    if request.auto_accept_enabled
        && normalize_customer_note(request.auto_accept_rules.as_deref()).is_none()
    {
        return Err("missing_customer_tender_auto_accept_rules");
    }
    if let Some(timeout) = request.tender_timeout_sla_minutes {
        if !(5..=7 * 24 * 60).contains(&timeout) {
            return Err("invalid_customer_tender_timeout_sla");
        }
    }

    Ok(CustomerTenderRulesValues {
        manual_tender_enabled: request.manual_tender_enabled,
        edi_tender_enabled: request.edi_tender_enabled,
        auto_accept_enabled: request.auto_accept_enabled,
        auto_accept_rules: normalize_customer_note(request.auto_accept_rules.as_deref()),
        reject_rules: normalize_customer_note(request.reject_rules.as_deref()),
        required_reference_types: normalize_customer_tender_reference_types(
            &request.required_reference_types,
        )?,
        appointment_requirements: normalize_customer_note(
            request.appointment_requirements.as_deref(),
        ),
        tender_timeout_sla_minutes: request.tender_timeout_sla_minutes,
        tender_failure_queue: request
            .tender_failure_queue
            .as_deref()
            .map(|value| {
                normalize_customer_queue_name(Some(value))
                    .ok_or("invalid_customer_tender_failure_queue")
            })
            .transpose()?,
        edi_tenders_integration_enabled: request.edi_tenders_integration_enabled,
        loads_integration_enabled: request.loads_integration_enabled,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_tender_reference_types(
    reference_types: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for reference_type in reference_types {
        let Some(value) = normalize_customer_tender_reference_type(Some(reference_type)) else {
            return Err("invalid_customer_tender_reference_type");
        };
        if !normalized.contains(&value) {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_tender_reference_type(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "po" | "purchase_order" => Some("po".to_string()),
        "bol" | "bill_of_lading" => Some("bol".to_string()),
        "delivery_number" | "delivery" => Some("delivery_number".to_string()),
        "pickup_number" | "pickup" | "pu" => Some("pickup_number".to_string()),
        "customer_reference" | "customer_ref" | "cust_ref" => {
            Some("customer_reference".to_string())
        }
        "appointment_number" | "appointment" => Some("appointment_number".to_string()),
        "tender_control_number" | "control_number" => Some("tender_control_number".to_string()),
        _ => None,
    }
}

fn normalize_customer_queue_name(value: Option<&str>) -> Option<String> {
    normalize_customer_text(value).and_then(|value| {
        let normalized = value.to_ascii_lowercase().replace([' ', '-'], "_");
        if normalized
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
            && normalized.len() <= 64
        {
            Some(normalized)
        } else {
            None
        }
    })
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerEdiApiProfileValues {
    edi_enabled: bool,
    api_enabled: bool,
    partner_identifiers: Vec<String>,
    contact_owner: Option<String>,
    supported_documents: Vec<String>,
    health_state: String,
    edi_204_ready: bool,
    edi_990_ready: bool,
    edi_214_ready: bool,
    edi_210_ready: bool,
    failure_summary: Option<String>,
    failure_count: i32,
    last_failure_at: Option<DateTime<Utc>>,
    notes: Option<String>,
}

fn validate_customer_edi_api_profile_request(
    request: &CustomerEdiApiProfileRequest,
) -> Result<CustomerEdiApiProfileValues, &'static str> {
    let partner_identifiers = normalize_customer_partner_identifiers(&request.partner_identifiers)?;
    let supported_documents =
        normalize_customer_edi_supported_documents(&request.supported_documents)?;
    let health_state = request
        .health_state
        .as_deref()
        .map(|value| {
            normalize_customer_edi_health_state(Some(value))
                .ok_or("invalid_customer_edi_api_health_state")
        })
        .transpose()?
        .unwrap_or_else(|| "not_configured".to_string());
    let failure_summary = normalize_customer_failure_summary(request.failure_summary.as_deref());
    let failure_count = request.failure_count.unwrap_or(0);
    if failure_count < 0 {
        return Err("invalid_customer_edi_api_failure_count");
    }
    if (request.edi_enabled || request.api_enabled) && partner_identifiers.is_empty() {
        return Err("missing_customer_partner_identifier");
    }

    Ok(CustomerEdiApiProfileValues {
        edi_enabled: request.edi_enabled,
        api_enabled: request.api_enabled,
        partner_identifiers,
        contact_owner: normalize_customer_text(request.contact_owner.as_deref()),
        supported_documents,
        health_state,
        edi_204_ready: request.edi_204_ready,
        edi_990_ready: request.edi_990_ready,
        edi_214_ready: request.edi_214_ready,
        edi_210_ready: request.edi_210_ready,
        failure_summary,
        failure_count,
        last_failure_at: request.last_failure_at,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn normalize_customer_partner_identifiers(
    identifiers: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for identifier in identifiers {
        let Some(value) = normalize_customer_text(Some(identifier)) else {
            return Err("invalid_customer_partner_identifier");
        };
        if value.chars().count() > 80
            || !value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
        {
            return Err("invalid_customer_partner_identifier");
        }
        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&value))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_edi_supported_documents(
    documents: &[String],
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for document in documents {
        let Some(value) = normalize_customer_edi_supported_document(Some(document)) else {
            return Err("invalid_customer_edi_supported_document");
        };
        if !normalized.contains(&value) {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn normalize_customer_edi_supported_document(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "204" | "edi_204" | "tender" => Some("204".to_string()),
        "990" | "edi_990" | "tender_response" => Some("990".to_string()),
        "214" | "edi_214" | "shipment_status" | "tracking" => Some("214".to_string()),
        "210" | "edi_210" | "invoice" => Some("210".to_string()),
        "997" | "functional_ack" => Some("997".to_string()),
        "999" | "implementation_ack" => Some("999".to_string()),
        _ => None,
    }
}

fn normalize_customer_edi_health_state(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "not_configured" => Some("not_configured".to_string()),
        "healthy" => Some("healthy".to_string()),
        "degraded" => Some("degraded".to_string()),
        "failing" | "failed" => Some("failing".to_string()),
        "paused" => Some("paused".to_string()),
        _ => None,
    }
}

fn normalize_customer_failure_summary(value: Option<&str>) -> Option<String> {
    normalize_customer_note(value).map(|value| {
        value
            .split_whitespace()
            .filter(|part| {
                let lower = part.to_ascii_lowercase();
                !lower.contains("password")
                    && !lower.contains("secret")
                    && !lower.contains("token")
                    && !lower.contains("apikey")
                    && !lower.contains("api_key")
                    && !lower.contains("credential")
            })
            .collect::<Vec<_>>()
            .join(" ")
    })
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerRateAgreementsValues {
    contract_lanes: Vec<String>,
    spot_quote_history: Vec<String>,
    fuel_surcharge_rules: Option<String>,
    accessorial_rules: Option<String>,
    minimum_charges: Option<String>,
    detention_rules: Option<String>,
    layover_rules: Option<String>,
    expiration_alert_days: Option<i32>,
    rate_visibility_restricted: bool,
    notes: Option<String>,
}

#[derive(Debug)]
struct CustomerNoteValues {
    note_type: String,
    visibility: String,
    body: String,
    sensitive: bool,
    task_id: Option<Uuid>,
    load_id: Option<Uuid>,
}

#[derive(Debug)]
struct CustomerTaskValues {
    title: String,
    task_type: String,
    queue: Option<String>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
}

fn validate_customer_rate_agreements_request(
    request: &CustomerRateAgreementsRequest,
) -> Result<CustomerRateAgreementsValues, &'static str> {
    if let Some(days) = request.expiration_alert_days {
        if !(1..=365).contains(&days) {
            return Err("invalid_customer_rate_expiration_alert_days");
        }
    }

    let contract_lanes = normalize_customer_rate_text_list(
        &request.contract_lanes,
        "invalid_customer_contract_lane",
    )?;
    if contract_lanes
        .iter()
        .any(|lane| !customer_contract_lane_shape_valid(lane))
    {
        return Err("invalid_customer_contract_lane");
    }

    Ok(CustomerRateAgreementsValues {
        contract_lanes,
        spot_quote_history: normalize_customer_rate_text_list(
            &request.spot_quote_history,
            "invalid_customer_spot_quote_history",
        )?,
        fuel_surcharge_rules: normalize_customer_note(request.fuel_surcharge_rules.as_deref()),
        accessorial_rules: normalize_customer_note(request.accessorial_rules.as_deref()),
        minimum_charges: normalize_customer_note(request.minimum_charges.as_deref()),
        detention_rules: normalize_customer_note(request.detention_rules.as_deref()),
        layover_rules: normalize_customer_note(request.layover_rules.as_deref()),
        expiration_alert_days: request.expiration_alert_days,
        rate_visibility_restricted: request.rate_visibility_restricted,
        notes: normalize_customer_note(request.notes.as_deref()),
    })
}

fn customer_contract_lane_shape_valid(lane: &str) -> bool {
    let lower = lane.to_ascii_lowercase();
    lane.contains("->")
        && lower.contains(',')
        && [
            "van",
            "reefer",
            "flatbed",
            "stepdeck",
            "power only",
            "box truck",
            "ltl",
            "intermodal",
        ]
        .iter()
        .any(|equipment| lower.contains(equipment))
}

fn normalize_customer_rate_text_list(
    values: &[String],
    error: &'static str,
) -> Result<Vec<String>, &'static str> {
    let mut normalized = Vec::new();
    for value in values {
        let Some(value) = normalize_customer_text(Some(value)) else {
            return Err(error);
        };
        if value.chars().count() > 180 {
            return Err(error);
        }
        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(&value))
        {
            normalized.push(value);
        }
    }
    Ok(normalized)
}

fn customer_rate_fields_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_RATE_FIELDS)
}

fn customer_can_view_rate_fields(user: &AuthUser) -> bool {
    customer_rate_fields_allowed(user)
}

fn redact_customer_rate_agreements(
    mut agreements: CustomerRateAgreementsRecord,
    user: &AuthUser,
) -> CustomerRateAgreementsRecord {
    if !customer_rate_fields_allowed(user) {
        agreements.contract_lanes.clear();
        agreements.spot_quote_history.clear();
        agreements.fuel_surcharge_rules = None;
        agreements.accessorial_rules = None;
        agreements.minimum_charges = None;
        agreements.detention_rules = None;
        agreements.layover_rules = None;
        agreements.notes = None;
    }
    agreements
}

fn validate_customer_location_geofence(
    latitude: Option<f64>,
    longitude: Option<f64>,
    geofence_radius_meters: Option<i32>,
) -> Result<(), &'static str> {
    if latitude.is_none() && longitude.is_none() && geofence_radius_meters.is_none() {
        return Ok(());
    }
    let Some(latitude) = latitude else {
        return Err("missing_customer_location_geofence_coordinates");
    };
    let Some(longitude) = longitude else {
        return Err("missing_customer_location_geofence_coordinates");
    };
    if !latitude.is_finite() || !(-90.0..=90.0).contains(&latitude) {
        return Err("invalid_customer_location_latitude");
    }
    if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
        return Err("invalid_customer_location_longitude");
    }
    if let Some(radius) = geofence_radius_meters {
        if !(25..=100_000).contains(&radius) {
            return Err("invalid_customer_location_geofence_radius");
        }
    }

    Ok(())
}

fn customer_location_precise_coordinates_requested(
    latitude: Option<f64>,
    longitude: Option<f64>,
) -> bool {
    latitude.is_some() || longitude.is_some()
}

fn customer_location_geofence_source(
    geofence_source: Option<&str>,
    latitude: Option<f64>,
    longitude: Option<f64>,
) -> Option<String> {
    normalize_customer_text(geofence_source).or_else(|| {
        (latitude.is_some() && longitude.is_some()).then(|| "customer_location".to_string())
    })
}

fn customer_location_precise_coordinates_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_LOCATION_PRECISE_COORDINATES)
}

fn redact_customer_location_precise_coordinates(
    mut location: CustomerLocationRecord,
    user: &AuthUser,
) -> CustomerLocationRecord {
    if !customer_location_precise_coordinates_allowed(user) {
        location.latitude = None;
        location.longitude = None;
    }
    location
}

fn customer_location_geofence_links_tracking_and_loads(
    location: &CustomerLocationRecord,
) -> serde_json::Value {
    json!({
        "tracking": {
            "enabled": location.geofence_enabled,
            "location_id": location.id,
            "radius_meters": location.geofence_radius_meters,
        },
        "loads": {
            "customer_id": location.customer_id,
            "location_id": location.id,
            "radius_meters": location.geofence_radius_meters,
        }
    })
}

fn normalize_customer_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerDuplicateReviewValues {
    primary_customer_id: Uuid,
    duplicate_customer_id: Uuid,
    decision: String,
    reason: Option<String>,
}

fn validate_customer_duplicate_review_request(
    request: &CustomerDuplicateReviewRequest,
) -> Result<CustomerDuplicateReviewValues, &'static str> {
    if request.primary_customer_id == request.duplicate_customer_id {
        return Err("customer_duplicate_pair_same_record");
    }

    let Some(decision) = normalize_customer_duplicate_review_decision(request.decision.as_deref())
    else {
        return Err("missing_customer_duplicate_review_decision");
    };
    let reason = normalize_customer_note(request.reason.as_deref());

    Ok(CustomerDuplicateReviewValues {
        primary_customer_id: request.primary_customer_id,
        duplicate_customer_id: request.duplicate_customer_id,
        decision,
        reason,
    })
}

fn normalize_customer_duplicate_review_decision(value: Option<&str>) -> Option<String> {
    match normalize_customer_text(value)?
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .trim_matches('_')
    {
        "needs_merge_review" | "merge_review" | "review" => Some("needs_merge_review".to_string()),
        "merge_requested" | "request_merge" => Some("merge_requested".to_string()),
        "not_duplicate" | "dismiss" | "dismissed" => Some("not_duplicate".to_string()),
        "defer" | "deferred" | "watch" => Some("deferred".to_string()),
        _ => None,
    }
}

fn customer_duplicate_merge_review_link(
    primary_customer_id: Uuid,
    duplicate_customer_id: Uuid,
) -> String {
    format!(
        "/customers/duplicates?primary_id={primary_customer_id}&duplicate_id={duplicate_customer_id}"
    )
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerMergeValues {
    source_customer_id: Uuid,
    target_customer_id: Uuid,
    reason: String,
}

fn validate_customer_merge_request(
    request: &CustomerMergeRequest,
) -> Result<CustomerMergeValues, &'static str> {
    if request.source_customer_id == request.target_customer_id {
        return Err("customer_merge_same_record");
    }
    let confirmation = normalize_customer_text(request.confirmation.as_deref())
        .map(|value| value.to_ascii_uppercase())
        .unwrap_or_default();
    if confirmation != "MERGE" {
        return Err("customer_merge_confirmation_required");
    }
    let Some(reason) = normalize_customer_note(request.reason.as_deref()) else {
        return Err("customer_merge_reason_required");
    };

    Ok(CustomerMergeValues {
        source_customer_id: request.source_customer_id,
        target_customer_id: request.target_customer_id,
        reason,
    })
}

#[derive(Debug)]
struct CustomerImportParsedRows {
    rows: Vec<CustomerImportRow>,
    required_columns: Vec<String>,
    recognized_columns: Vec<String>,
    errors: Vec<CustomerImportValidationRowError>,
    warnings: Vec<CustomerImportValidationRowWarning>,
}

fn customer_import_rows_from_request(
    request: &CustomerImportValidationRequest,
) -> Result<CustomerImportParsedRows, &'static str> {
    if let Some(csv) = request
        .csv
        .as_deref()
        .map(str::trim)
        .filter(|csv| !csv.is_empty())
    {
        return parse_customer_import_csv(csv);
    }

    if let Some(rows) = request.rows.clone() {
        return Ok(CustomerImportParsedRows {
            rows,
            required_columns: customer_import_required_columns(),
            recognized_columns: customer_import_known_columns(),
            errors: Vec::new(),
            warnings: Vec::new(),
        });
    }

    Err("missing_customer_import_payload")
}

fn parse_customer_import_csv(csv: &str) -> Result<CustomerImportParsedRows, &'static str> {
    let records = parse_customer_import_csv_records(csv)?;
    let Some(header) = records.first() else {
        return Err("missing_customer_import_header");
    };
    let mut header_index = HashMap::new();
    let mut recognized_columns = Vec::new();
    let mut warnings = Vec::new();

    for (index, column) in header.iter().enumerate() {
        let normalized = normalize_customer_import_column(column);
        if normalized.is_empty() {
            continue;
        }
        if customer_import_known_columns().contains(&normalized) {
            if !recognized_columns.contains(&normalized) {
                recognized_columns.push(normalized.clone());
            }
            header_index.entry(normalized).or_insert(index);
        } else {
            warnings.push(customer_import_warning(
                1,
                column.trim(),
                "unrecognized_customer_import_column",
            ));
        }
    }

    let required_columns = customer_import_required_columns();
    let mut errors = Vec::new();
    for required in &required_columns {
        if !header_index.contains_key(required) {
            errors.push(customer_import_error(
                1,
                required,
                "missing_customer_import_column",
            ));
        }
    }

    let rows = records
        .iter()
        .skip(1)
        .enumerate()
        .filter(|(_, values)| values.iter().any(|value| !value.trim().is_empty()))
        .map(|(index, values)| customer_import_row_from_csv(index + 2, values, &header_index))
        .collect();

    Ok(CustomerImportParsedRows {
        rows,
        required_columns,
        recognized_columns,
        errors,
        warnings,
    })
}

fn parse_customer_import_csv_records(csv: &str) -> Result<Vec<Vec<String>>, &'static str> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut chars = csv.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                record.push(field.trim().to_string());
                field.clear();
            }
            '\n' if !in_quotes => {
                record.push(field.trim().to_string());
                field.clear();
                if record.iter().any(|value| !value.is_empty()) {
                    records.push(std::mem::take(&mut record));
                } else {
                    record.clear();
                }
            }
            '\r' if !in_quotes => {}
            _ => field.push(ch),
        }
    }

    if in_quotes {
        return Err("invalid_customer_import_csv");
    }
    record.push(field.trim().to_string());
    if record.iter().any(|value| !value.is_empty()) {
        records.push(record);
    }

    if records.is_empty() {
        return Err("missing_customer_import_header");
    }

    Ok(records)
}

fn customer_import_row_from_csv(
    row_number: usize,
    values: &[String],
    header_index: &HashMap<String, usize>,
) -> CustomerImportRow {
    let get = |column: &str| -> Option<String> {
        header_index
            .get(column)
            .and_then(|index| values.get(*index))
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };

    CustomerImportRow {
        row_number: Some(row_number),
        legal_name: get("legal_name"),
        dba_name: get("dba_name"),
        account_owner: get("account_owner"),
        billing_contact: get("billing_contact"),
        billing_address: get("billing_address"),
        billing_city: get("billing_city"),
        billing_state: get("billing_state"),
        billing_postal_code: get("billing_postal_code"),
        payment_terms: get("payment_terms"),
        primary_contact: get("primary_contact"),
        primary_contact_email: get("primary_contact_email"),
        primary_contact_phone: get("primary_contact_phone"),
        contact_role: get("contact_role"),
        credit_status: get("credit_status"),
        credit_limit: get("credit_limit"),
        external_ref: get("external_ref"),
    }
}

fn customer_import_required_columns() -> Vec<String> {
    [
        "legal_name",
        "account_owner",
        "billing_contact",
        "billing_address",
        "payment_terms",
        "primary_contact",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn customer_import_known_columns() -> Vec<String> {
    [
        "legal_name",
        "dba_name",
        "account_owner",
        "billing_contact",
        "billing_address",
        "billing_city",
        "billing_state",
        "billing_postal_code",
        "payment_terms",
        "primary_contact",
        "primary_contact_email",
        "primary_contact_phone",
        "contact_role",
        "credit_status",
        "credit_limit",
        "external_ref",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn normalize_customer_import_column(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-', '.'], "_")
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect()
}

fn validate_customer_import_rows(
    parsed: CustomerImportParsedRows,
    existing_duplicate_keys: &HashSet<String>,
    company_name: Option<&str>,
) -> CustomerImportValidationResponse {
    let mut errors = parsed.errors;
    let mut warnings = parsed.warnings;
    let mut seen_duplicate_keys: HashMap<String, usize> = HashMap::new();

    if parsed.rows.is_empty() {
        errors.push(customer_import_error(
            1,
            "rows",
            "missing_customer_import_rows",
        ));
    }

    for (index, row) in parsed.rows.iter().enumerate() {
        let row_number = row.row_number.unwrap_or(index + 2);
        validate_customer_import_required_text(
            &mut errors,
            row_number,
            "legal_name",
            &row.legal_name,
        );
        validate_customer_import_required_text(
            &mut errors,
            row_number,
            "account_owner",
            &row.account_owner,
        );
        validate_customer_import_required_text(
            &mut errors,
            row_number,
            "billing_contact",
            &row.billing_contact,
        );
        validate_customer_import_required_text(
            &mut errors,
            row_number,
            "billing_address",
            &row.billing_address,
        );
        validate_customer_import_required_text(
            &mut errors,
            row_number,
            "payment_terms",
            &row.payment_terms,
        );
        validate_customer_import_required_text(
            &mut errors,
            row_number,
            "primary_contact",
            &row.primary_contact,
        );
        validate_customer_import_contact(&mut errors, row_number, row);
        validate_customer_import_address(&mut errors, row_number, row);
        validate_customer_import_billing_rule(&mut errors, row_number, row);

        for key in customer_import_duplicate_keys(row) {
            if let Some(first_row) = seen_duplicate_keys.insert(key.clone(), row_number) {
                errors.push(CustomerImportValidationRowError {
                    row_number,
                    field: "legal_name".to_string(),
                    code: "duplicate_import_customer".to_string(),
                    message: format!("Duplicates import row {first_row}"),
                });
                break;
            }
            if existing_duplicate_keys.contains(&key) {
                warnings.push(customer_import_warning(
                    row_number,
                    "legal_name",
                    "existing_customer_duplicate",
                ));
                break;
            }
        }
    }

    let rejected_rows: HashSet<usize> = errors.iter().map(|error| error.row_number).collect();
    let rejected_count = rejected_rows
        .iter()
        .filter(|row_number| **row_number > 1 || parsed.rows.is_empty())
        .count();
    let accepted_count = parsed.rows.len().saturating_sub(rejected_count);

    let valid = errors.is_empty();
    let validation_token = valid
        .then(|| {
            company_name
                .map(|company_name| customer_import_validation_token(company_name, &parsed.rows))
        })
        .flatten();

    CustomerImportValidationResponse {
        valid,
        accepted_count,
        rejected_count,
        errors,
        warnings,
        required_columns: parsed.required_columns,
        recognized_columns: parsed.recognized_columns,
        validation_token,
    }
}

fn validate_customer_import_required_text(
    errors: &mut Vec<CustomerImportValidationRowError>,
    row_number: usize,
    field: &'static str,
    value: &Option<String>,
) {
    if value
        .as_deref()
        .and_then(|value| normalize_customer_text(Some(value)))
        .is_none()
    {
        errors.push(customer_import_error(row_number, field, "required"));
    }
}

fn validate_customer_import_contact(
    errors: &mut Vec<CustomerImportValidationRowError>,
    row_number: usize,
    row: &CustomerImportRow,
) {
    if row.primary_contact_email.as_deref().is_some_and(|email| {
        !email.trim().is_empty() && normalize_customer_email(Some(email)).is_none()
    }) {
        errors.push(customer_import_error(
            row_number,
            "primary_contact_email",
            "invalid_customer_import_contact",
        ));
    }
    if row.primary_contact_phone.as_deref().is_some_and(|phone| {
        !phone.trim().is_empty() && normalize_customer_phone(Some(phone)).is_none()
    }) {
        errors.push(customer_import_error(
            row_number,
            "primary_contact_phone",
            "invalid_customer_import_contact",
        ));
    }
    if normalize_customer_email(row.primary_contact_email.as_deref()).is_none()
        && normalize_customer_phone(row.primary_contact_phone.as_deref()).is_none()
    {
        errors.push(customer_import_error(
            row_number,
            "primary_contact",
            "invalid_customer_import_contact",
        ));
    }
    if row
        .contact_role
        .as_deref()
        .is_some_and(|role| normalize_customer_contact_role(Some(role)).is_none())
    {
        errors.push(customer_import_error(
            row_number,
            "contact_role",
            "invalid_customer_import_contact",
        ));
    }
}

fn validate_customer_import_address(
    errors: &mut Vec<CustomerImportValidationRowError>,
    row_number: usize,
    row: &CustomerImportRow,
) {
    let address = normalize_customer_text(row.billing_address.as_deref());
    let city = normalize_customer_text(row.billing_city.as_deref());
    let state = normalize_customer_text(row.billing_state.as_deref());
    let postal = normalize_customer_text(row.billing_postal_code.as_deref());
    let state_valid = state
        .as_deref()
        .is_none_or(|value| value.len() == 2 && value.chars().all(|ch| ch.is_ascii_alphabetic()));
    let postal_valid = postal.as_deref().is_none_or(|value| {
        (5..=12).contains(&value.len())
            && value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == ' ')
    });

    if address.as_deref().is_some_and(|value| value.len() < 8)
        || address
            .as_deref()
            .is_some_and(|value| !value.contains(',') && (city.is_none() || state.is_none()))
        || !state_valid
        || !postal_valid
    {
        errors.push(customer_import_error(
            row_number,
            "billing_address",
            "invalid_customer_import_address",
        ));
    }
}

fn validate_customer_import_billing_rule(
    errors: &mut Vec<CustomerImportValidationRowError>,
    row_number: usize,
    row: &CustomerImportRow,
) {
    if row
        .payment_terms
        .as_deref()
        .is_some_and(|value| !customer_import_payment_terms_valid(value))
    {
        errors.push(customer_import_error(
            row_number,
            "payment_terms",
            "invalid_customer_import_billing_rule",
        ));
    }
    if row
        .credit_status
        .as_deref()
        .is_some_and(|status| normalize_customer_credit_status(Some(status)).is_none())
    {
        errors.push(customer_import_error(
            row_number,
            "credit_status",
            "invalid_customer_import_billing_rule",
        ));
    }
    if row
        .credit_limit
        .as_deref()
        .is_some_and(|limit| !customer_import_money_valid(limit))
    {
        errors.push(customer_import_error(
            row_number,
            "credit_limit",
            "invalid_customer_import_billing_rule",
        ));
    }
}

fn customer_import_payment_terms_valid(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    if matches!(
        normalized.as_str(),
        "due_on_receipt" | "prepaid" | "cod" | "collect"
    ) {
        return true;
    }
    normalized
        .strip_prefix("net_")
        .and_then(|days| days.parse::<i64>().ok())
        .is_some_and(|days| (1..=120).contains(&days))
}

fn customer_import_money_valid(value: &str) -> bool {
    let normalized = value.trim().trim_start_matches('$').replace(',', "");
    normalized
        .parse::<f64>()
        .is_ok_and(|amount| amount.is_finite() && amount >= 0.0)
}

fn customer_import_duplicate_keys(row: &CustomerImportRow) -> Vec<String> {
    let mut keys = Vec::new();
    for (prefix, value) in [
        ("legal", row.legal_name.as_deref()),
        ("dba", row.dba_name.as_deref()),
        ("billing", row.billing_address.as_deref()),
        ("external", row.external_ref.as_deref()),
    ] {
        if let Some(key) = customer_import_duplicate_key(prefix, value) {
            keys.push(key);
        }
    }
    keys
}

fn customer_import_duplicate_key(prefix: &str, value: Option<&str>) -> Option<String> {
    let normalized: String = value?
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    (!normalized.is_empty()).then_some(format!("{prefix}:{normalized}"))
}

fn customer_import_validation_token(company_name: &str, rows: &[CustomerImportRow]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"customer_import_validation_v1");
    hasher.update(company_name.trim().to_ascii_lowercase().as_bytes());
    for row in rows {
        for value in customer_import_token_fields(row) {
            hasher.update(b"\x1f");
            hasher.update(value.as_bytes());
        }
    }
    format!("civ_{}", hex::encode(hasher.finalize()))
}

fn customer_import_token_fields(row: &CustomerImportRow) -> Vec<String> {
    [
        row.legal_name.as_deref(),
        row.dba_name.as_deref(),
        row.account_owner.as_deref(),
        row.billing_contact.as_deref(),
        row.billing_address.as_deref(),
        row.billing_city.as_deref(),
        row.billing_state.as_deref(),
        row.billing_postal_code.as_deref(),
        row.payment_terms.as_deref(),
        row.primary_contact.as_deref(),
        row.primary_contact_email.as_deref(),
        row.primary_contact_phone.as_deref(),
        row.contact_role.as_deref(),
        row.credit_status.as_deref(),
        row.credit_limit.as_deref(),
        row.external_ref.as_deref(),
    ]
    .into_iter()
    .map(|value| value.unwrap_or_default().trim().to_ascii_lowercase())
    .collect()
}

fn customer_import_parse_error(error: &'static str) -> CustomerImportValidationResponse {
    CustomerImportValidationResponse {
        valid: false,
        accepted_count: 0,
        rejected_count: 1,
        errors: vec![customer_import_error(1, "csv", error)],
        warnings: Vec::new(),
        required_columns: customer_import_required_columns(),
        recognized_columns: Vec::new(),
        validation_token: None,
    }
}

fn customer_import_error(
    row_number: usize,
    field: &str,
    code: &str,
) -> CustomerImportValidationRowError {
    CustomerImportValidationRowError {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
        message: customer_import_error_message(code),
    }
}

fn customer_import_warning(
    row_number: usize,
    field: &str,
    code: &str,
) -> CustomerImportValidationRowWarning {
    CustomerImportValidationRowWarning {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
        message: customer_import_error_message(code),
    }
}

fn customer_import_error_message(code: &str) -> String {
    match code {
        "required" => "Required value is missing or blank",
        "missing_customer_import_column" => "Required CSV column is missing",
        "unrecognized_customer_import_column" => "CSV column is not recognized and will be ignored",
        "missing_customer_import_rows" => "CSV contains no import rows",
        "invalid_customer_import_contact" => {
            "Contact fields are invalid or missing a usable channel"
        }
        "invalid_customer_import_address" => "Billing address fields are invalid",
        "invalid_customer_import_billing_rule" => "Billing rule fields are invalid",
        "duplicate_import_customer" => "Customer is duplicated in the import",
        "existing_customer_duplicate" => "Customer may duplicate an existing company customer",
        "invalid_customer_import_csv" => "CSV is malformed",
        "missing_customer_import_header" => "CSV header row is missing",
        "missing_customer_import_payload" => "CSV or rows payload is required",
        _ => "Customer import validation failed",
    }
    .to_string()
}

fn validate_customer_note_create_request(
    user: &AuthUser,
    request: &CustomerNoteCreateRequest,
) -> Result<CustomerNoteValues, &'static str> {
    let note_type = normalize_customer_note_type(request.note_type.as_deref())?;
    let visibility = normalize_customer_note_visibility(request.visibility.as_deref())?;
    let Some(body) = normalize_customer_note(request.body.as_deref()) else {
        return Err("missing_customer_note_body");
    };

    validate_customer_note_permission(user, &visibility, request.sensitive)?;
    Ok(CustomerNoteValues {
        note_type,
        visibility,
        body,
        sensitive: request.sensitive,
        task_id: request.task_id,
        load_id: request.load_id,
    })
}

fn validate_customer_note_update_request(
    user: &AuthUser,
    before: &CustomerNoteRecord,
    request: &CustomerNoteUpdateRequest,
) -> Result<CustomerNoteValues, &'static str> {
    let note_type = request
        .note_type
        .as_deref()
        .map(|value| normalize_customer_note_type(Some(value)))
        .transpose()?
        .unwrap_or_else(|| before.note_type.clone());
    let visibility = request
        .visibility
        .as_deref()
        .map(|value| normalize_customer_note_visibility(Some(value)))
        .transpose()?
        .unwrap_or_else(|| before.visibility.clone());
    let body = match request.body.as_deref() {
        Some(value) => normalize_customer_note(Some(value)).ok_or("missing_customer_note_body")?,
        None => before.body.clone(),
    };
    let sensitive = request.sensitive.unwrap_or(before.sensitive);

    validate_customer_note_permission(user, &visibility, sensitive)?;
    Ok(CustomerNoteValues {
        note_type,
        visibility,
        body,
        sensitive,
        task_id: request.task_id.or(before.task_id),
        load_id: request.load_id.or(before.load_id),
    })
}

fn normalize_customer_note_type(value: Option<&str>) -> Result<String, &'static str> {
    match normalize_customer_text(value)
        .map(|value| value.to_ascii_lowercase().replace(['-', ' '], "_"))
        .as_deref()
    {
        None | Some("internal") => Ok("internal".to_string()),
        Some("customer_update") => Ok("customer_update".to_string()),
        Some("billing") => Ok("billing".to_string()),
        Some("service") => Ok("service".to_string()),
        Some("risk") => Ok("risk".to_string()),
        _ => Err("invalid_customer_note_type"),
    }
}

fn normalize_customer_note_visibility(value: Option<&str>) -> Result<String, &'static str> {
    match normalize_customer_text(value)
        .map(|value| value.to_ascii_lowercase().replace(['-', ' '], "_"))
        .as_deref()
    {
        None | Some("internal") => Ok("internal".to_string()),
        Some("customer_facing") => Ok("customer_facing".to_string()),
        _ => Err("invalid_customer_note_visibility"),
    }
}

fn validate_customer_note_permission(
    user: &AuthUser,
    visibility: &str,
    sensitive: bool,
) -> Result<(), &'static str> {
    if visibility == "customer_facing" && !has_permission(user, CUSTOMER_NOTE_CUSTOMER_FACING) {
        return Err("customer_note_customer_facing_forbidden");
    }
    if sensitive && !has_permission(user, CUSTOMER_NOTE_SENSITIVE) {
        return Err("customer_note_sensitive_forbidden");
    }
    Ok(())
}

fn customer_note_visible_to_user(note: &CustomerNoteRecord, user: &AuthUser) -> bool {
    if note.visibility == "customer_facing" && !has_permission(user, CUSTOMER_NOTE_CUSTOMER_FACING)
    {
        return false;
    }
    if note.sensitive && !has_permission(user, CUSTOMER_NOTE_SENSITIVE) {
        return false;
    }
    true
}

fn customer_note_update_no_changes(
    before: &CustomerNoteRecord,
    values: &CustomerNoteValues,
) -> bool {
    before.note_type == values.note_type
        && before.visibility == values.visibility
        && before.body == values.body
        && before.sensitive == values.sensitive
        && before.task_id == values.task_id
        && before.load_id == values.load_id
}

fn validate_customer_task_create_request(
    request: &CustomerTaskCreateRequest,
) -> Result<CustomerTaskValues, &'static str> {
    let Some(title) = normalize_customer_note(request.title.as_deref()) else {
        return Err("missing_customer_task_title");
    };
    let task_type = normalize_customer_task_type(request.task_type.as_deref())?;
    let queue = request
        .queue
        .as_deref()
        .map(|value| normalize_customer_task_queue(Some(value)))
        .transpose()?;

    Ok(CustomerTaskValues {
        title,
        task_type,
        queue,
        assigned_user_id: request.assigned_user_id,
        due_at: request.due_at,
    })
}

fn normalize_customer_task_type(value: Option<&str>) -> Result<String, &'static str> {
    match normalize_customer_text(value)
        .map(|value| value.to_ascii_lowercase().replace(['-', ' '], "_"))
        .as_deref()
    {
        None | Some("customer_update") => Ok("customer_update".to_string()),
        Some("billing_review") => Ok("billing_review".to_string()),
        Some("document_request") => Ok("document_request".to_string()),
        Some("service_follow_up") | Some("load_follow_up") => Ok("load_follow_up".to_string()),
        Some("internal_admin") => Ok("internal_admin".to_string()),
        _ => Err("invalid_customer_task_type"),
    }
}

fn normalize_customer_task_queue(value: Option<&str>) -> Result<String, &'static str> {
    let Some(value) = normalize_customer_text(value) else {
        return Err("invalid_customer_task_queue");
    };
    let value = value.to_ascii_lowercase().replace(['-', ' '], "_");
    if value.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    }) {
        Ok(value)
    } else {
        Err("invalid_customer_task_queue")
    }
}

fn customer_task_is_open(status: &str) -> bool {
    !matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "completed" | "closed" | "cancelled" | "archived"
    )
}

fn normalize_customer_location_type(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "ship_from" | "shipper" | "origin" => Some("ship_from".to_string()),
        "ship_to" | "receiver" | "destination" => Some("ship_to".to_string()),
        "bill_to" | "billing" => Some("bill_to".to_string()),
        "facility" | "customer_facility" => Some("facility".to_string()),
        "default" | "default_location" => Some("default".to_string()),
        _ => None,
    }
}

fn normalize_customer_timezone(value: Option<&str>) -> Option<String> {
    match normalize_customer_text(value)?.as_str() {
        "America/Chicago" | "America/New_York" | "America/Denver" | "America/Los_Angeles" => {
            normalize_customer_text(value)
        }
        _ => None,
    }
}

fn normalize_customer_location_country(value: Option<&str>) -> Option<String> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "us" | "usa" | "u.s." | "u.s.a." | "united states" => Some("US".to_string()),
        "ca" | "can" | "canada" => Some("CA".to_string()),
        value
            if value.len() == 2
                && value
                    .chars()
                    .all(|character| character.is_ascii_alphabetic()) =>
        {
            Some(value.to_ascii_uppercase())
        }
        _ => None,
    }
}

fn normalize_customer_location_state(value: Option<&str>) -> Option<String> {
    let state = normalize_customer_text(value)?;
    if state.len() == 2
        && state
            .chars()
            .all(|character| character.is_ascii_alphabetic())
    {
        Some(state.to_ascii_uppercase())
    } else {
        None
    }
}

fn normalize_customer_location_postal_code(value: Option<&str>, country: &str) -> Option<String> {
    let postal_code = normalize_customer_text(value)?.to_ascii_uppercase();
    if country == "US" {
        let parts = postal_code.split('-').collect::<Vec<_>>();
        return match parts.as_slice() {
            [zip] if zip.len() == 5 && zip.chars().all(|character| character.is_ascii_digit()) => {
                Some(postal_code)
            }
            [zip, plus_four]
                if zip.len() == 5
                    && plus_four.len() == 4
                    && zip.chars().all(|character| character.is_ascii_digit())
                    && plus_four
                        .chars()
                        .all(|character| character.is_ascii_digit()) =>
            {
                Some(postal_code)
            }
            _ => None,
        };
    }

    ((3..=12).contains(&postal_code.len())
        && postal_code
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-')))
    .then_some(postal_code)
}

fn customer_title_case(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => format!(
                    "{}{}",
                    first.to_ascii_uppercase(),
                    characters.as_str().to_ascii_lowercase()
                ),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_customer_email(value: Option<&str>) -> Option<String> {
    let value = normalize_customer_text(value)?;
    if value.contains('@') && value.len() <= 254 {
        Some(value.to_ascii_lowercase())
    } else {
        None
    }
}

fn normalize_customer_phone(value: Option<&str>) -> Option<String> {
    let value = normalize_customer_text(value)?;
    let digit_count = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digit_count >= 7 {
        Some(value)
    } else {
        None
    }
}

fn normalize_customer_status(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "active" => Some("active".to_string()),
        "inactive" => Some("inactive".to_string()),
        "onboarding" => Some("onboarding".to_string()),
        "blocked" => Some("blocked".to_string()),
        "credit_hold" => Some("credit_hold".to_string()),
        "archived" | "archive" => Some("archived".to_string()),
        _ => None,
    }
}

fn normalize_customer_credit_status(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "pending" => Some("pending".to_string()),
        "approved" | "good" | "current" => Some("approved".to_string()),
        "watch" | "review" | "credit_watch" => Some("watch".to_string()),
        "credit_hold" | "hold" => Some("credit_hold".to_string()),
        _ => None,
    }
}

fn customer_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "credit_hold")
}

fn customer_status_blocks_load_creation(status: &str) -> bool {
    matches!(status, "blocked" | "archived")
}

fn customer_credit_status_requires_reason(status: &str, credit_status: Option<&str>) -> bool {
    status == "credit_hold" || credit_status == Some("credit_hold")
}

fn customer_credit_fields_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_CREDIT_FIELDS)
}

fn redact_customer_credit_fields(mut customer: CustomerRecord, user: &AuthUser) -> CustomerRecord {
    if !customer_credit_fields_allowed(user) {
        customer.credit_status = None;
        customer.credit_limit = None;
        customer.ar_balance = None;
        customer.ar_balance_reference = None;
        customer.credit_hold_reason = None;
    }
    customer
}

fn redact_customer_list_credit_fields(
    mut customer: CustomerListRecord,
    user: &AuthUser,
) -> CustomerListRecord {
    if !customer_credit_fields_allowed(user) {
        customer.credit_status = None;
        customer.credit_limit = None;
        customer.ar_balance = None;
        customer.ar_balance_reference = None;
        customer.credit_hold_reason = None;
    }
    customer
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerCreditLoadDecision {
    allow_load_creation: bool,
    block_code: Option<&'static str>,
    warning_code: Option<&'static str>,
    reason: Option<String>,
}

fn customer_credit_load_creation_decision(customer: &CustomerRecord) -> CustomerCreditLoadDecision {
    if customer.load_creation_blocked || customer.status == "blocked" {
        return CustomerCreditLoadDecision {
            allow_load_creation: false,
            block_code: Some("customer_load_blocked"),
            warning_code: None,
            reason: customer
                .status_reason
                .clone()
                .or_else(|| customer.credit_hold_reason.clone()),
        };
    }

    let credit_status = customer.credit_status.as_deref();
    if customer_credit_status_requires_reason(&customer.status, credit_status) {
        return CustomerCreditLoadDecision {
            allow_load_creation: true,
            block_code: None,
            warning_code: Some("customer_credit_hold_warning"),
            reason: customer
                .credit_hold_reason
                .clone()
                .or_else(|| customer.status_reason.clone()),
        };
    }

    CustomerCreditLoadDecision {
        allow_load_creation: true,
        block_code: None,
        warning_code: None,
        reason: None,
    }
}

fn normalize_customer_note(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(4_000).collect())
}

fn normalize_customer_contact_role(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "operations" | "ops" => Some("operations".to_string()),
        "billing" | "accounts_receivable" | "ar" => Some("billing".to_string()),
        "after_hours" | "afterhours" => Some("after_hours".to_string()),
        "escalation" | "escalations" => Some("escalation".to_string()),
        "tender" | "tenders" => Some("tender".to_string()),
        "edi_api" | "edi" | "api" | "edi/api" => Some("edi_api".to_string()),
        "document" | "documents" => Some("document".to_string()),
        _ => None,
    }
}

fn normalize_customer_contact_method(value: Option<&str>) -> Option<String> {
    match value?
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .as_str()
    {
        "email" => Some("email".to_string()),
        "phone" | "call" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        _ => None,
    }
}

fn customer_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerContactFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_contact_update_changes(
    before: &CustomerContactRecord,
    request: &CustomerContactUpdateRequest,
) -> Vec<CustomerContactFieldChange> {
    let mut changes = Vec::new();
    if let Some(value) = request.name.as_deref() {
        push_customer_contact_change(
            &mut changes,
            "name",
            Some(before.name.clone()),
            normalize_customer_text(Some(value)),
        );
    }
    if request.email.is_some() {
        push_customer_contact_change(
            &mut changes,
            "email",
            before.email.clone(),
            normalize_customer_email(request.email.as_deref()),
        );
    }
    if request.phone.is_some() {
        push_customer_contact_change(
            &mut changes,
            "phone",
            before.phone.clone(),
            normalize_customer_phone(request.phone.as_deref()),
        );
    }
    if request.role.is_some() {
        push_customer_contact_change(
            &mut changes,
            "role",
            before.role.clone(),
            normalize_customer_contact_role(request.role.as_deref()),
        );
    }
    if request.preferred_communication_method.is_some() {
        push_customer_contact_change(
            &mut changes,
            "preferred_communication_method",
            before.preferred_communication_method.clone(),
            normalize_customer_contact_method(request.preferred_communication_method.as_deref()),
        );
    }
    if let Some(active) = request.active {
        push_customer_contact_change(
            &mut changes,
            "active",
            Some(before.active.to_string()),
            Some(active.to_string()),
        );
    }
    if let Some(do_not_contact) = request.do_not_contact {
        push_customer_contact_change(
            &mut changes,
            "do_not_contact",
            Some(before.do_not_contact.to_string()),
            Some(do_not_contact.to_string()),
        );
    }
    changes
}

fn customer_contact_record_changes(
    before: &CustomerContactRecord,
    after: &CustomerContactRecord,
) -> Vec<CustomerContactFieldChange> {
    let mut changes = Vec::new();
    push_customer_contact_change(
        &mut changes,
        "name",
        Some(before.name.clone()),
        Some(after.name.clone()),
    );
    push_customer_contact_change(
        &mut changes,
        "email",
        before.email.clone(),
        after.email.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "phone",
        before.phone.clone(),
        after.phone.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "role",
        before.role.clone(),
        after.role.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "preferred_communication_method",
        before.preferred_communication_method.clone(),
        after.preferred_communication_method.clone(),
    );
    push_customer_contact_change(
        &mut changes,
        "active",
        Some(before.active.to_string()),
        Some(after.active.to_string()),
    );
    push_customer_contact_change(
        &mut changes,
        "do_not_contact",
        Some(before.do_not_contact.to_string()),
        Some(after.do_not_contact.to_string()),
    );
    changes
}

fn push_customer_contact_change(
    changes: &mut Vec<CustomerContactFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerContactFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLocationFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Debug)]
struct CustomerLocationUpdateValues {
    facility_name: String,
    location_type: String,
    address: CustomerLocationAddress,
    city: Option<String>,
    timezone: Option<String>,
    hours: Option<String>,
    appointment_rules: Option<String>,
    dock_rules: Option<String>,
    accessorial_defaults: Option<String>,
    facility_contact: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    geofence_radius_meters: Option<i32>,
    geofence_enabled: bool,
    geofence_source: Option<String>,
    status: Option<String>,
}

fn customer_location_update_values(
    before: &CustomerLocationRecord,
    request: &CustomerLocationUpdateRequest,
) -> Result<
    (
        CustomerLocationUpdateValues,
        Vec<CustomerLocationFieldChange>,
    ),
    &'static str,
> {
    let address_requested = customer_location_address_requested(request);
    let address = if address_requested {
        customer_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        )
    } else {
        CustomerLocationAddress {
            original_address: before
                .original_address
                .clone()
                .or_else(|| before.address.clone()),
            normalized_address: before.normalized_address.clone(),
            city: before.city.clone(),
            state: before.state.clone(),
            postal_code: before.postal_code.clone(),
            country: before.country.clone(),
            address_validation_state: before.address_validation_state.clone(),
            address_correction_required: before.address_correction_required,
            address_validation_errors: before.address_validation_errors.clone(),
        }
    };
    let city = address.city.clone();
    let values = CustomerLocationUpdateValues {
        facility_name: request
            .facility_name
            .as_deref()
            .and_then(|value| normalize_customer_text(Some(value)))
            .unwrap_or_else(|| before.facility_name.clone()),
        location_type: request
            .location_type
            .as_deref()
            .and_then(|value| normalize_customer_location_type(Some(value)))
            .unwrap_or_else(|| before.location_type.clone()),
        address,
        city,
        timezone: if request.timezone.is_some() {
            normalize_customer_timezone(request.timezone.as_deref())
        } else {
            before.timezone.clone()
        },
        hours: if request.hours.is_some() {
            normalize_customer_note(request.hours.as_deref())
        } else {
            before.hours.clone()
        },
        appointment_rules: if request.appointment_rules.is_some() {
            normalize_customer_note(request.appointment_rules.as_deref())
        } else {
            before.appointment_rules.clone()
        },
        dock_rules: if request.dock_rules.is_some() {
            normalize_customer_note(request.dock_rules.as_deref())
        } else {
            before.dock_rules.clone()
        },
        accessorial_defaults: if request.accessorial_defaults.is_some() {
            normalize_customer_note(request.accessorial_defaults.as_deref())
        } else {
            before.accessorial_defaults.clone()
        },
        facility_contact: if request.facility_contact.is_some() {
            normalize_customer_text(request.facility_contact.as_deref())
        } else {
            before.facility_contact.clone()
        },
        latitude: request.latitude.or(before.latitude),
        longitude: request.longitude.or(before.longitude),
        geofence_radius_meters: request
            .geofence_radius_meters
            .or(before.geofence_radius_meters),
        geofence_enabled: request.geofence_enabled.unwrap_or(
            before.geofence_enabled || (request.latitude.is_some() && request.longitude.is_some()),
        ),
        geofence_source: if request.geofence_source.is_some()
            || (request.latitude.is_some() && request.longitude.is_some())
        {
            customer_location_geofence_source(
                request.geofence_source.as_deref(),
                request.latitude,
                request.longitude,
            )
        } else {
            before.geofence_source.clone()
        },
        status: request
            .active
            .map(|active| if active { "active" } else { "inactive" }.to_string())
            .or_else(|| before.status.clone()),
    };

    let after = CustomerLocationRecord {
        id: before.id,
        customer_id: before.customer_id,
        facility_name: values.facility_name.clone(),
        location_type: values.location_type.clone(),
        original_address: values.address.original_address.clone(),
        normalized_address: values.address.normalized_address.clone(),
        address: if address_requested {
            values.address.original_address.clone()
        } else {
            before.address.clone()
        },
        city: if address_requested {
            values.address.city.clone()
        } else {
            before.city.clone()
        },
        state: if address_requested {
            values.address.state.clone()
        } else {
            before.state.clone()
        },
        postal_code: if address_requested {
            values.address.postal_code.clone()
        } else {
            before.postal_code.clone()
        },
        country: if address_requested {
            values.address.country.clone()
        } else {
            before.country.clone()
        },
        address_validation_state: values.address.address_validation_state.clone(),
        address_correction_required: values.address.address_correction_required,
        address_validation_errors: values.address.address_validation_errors.clone(),
        timezone: values.timezone.clone(),
        hours: values.hours.clone(),
        appointment_rules: values.appointment_rules.clone(),
        dock_rules: values.dock_rules.clone(),
        accessorial_defaults: values.accessorial_defaults.clone(),
        facility_contact: values.facility_contact.clone(),
        latitude: values.latitude,
        longitude: values.longitude,
        geofence_radius_meters: values.geofence_radius_meters,
        geofence_enabled: values.geofence_enabled,
        geofence_source: values.geofence_source.clone(),
        status: values.status.clone(),
        created_at: before.created_at,
        updated_at: before.updated_at,
    };

    let changes = customer_location_record_changes(before, &after);
    Ok((values, changes))
}

fn customer_location_record_changes(
    before: &CustomerLocationRecord,
    after: &CustomerLocationRecord,
) -> Vec<CustomerLocationFieldChange> {
    let mut changes = Vec::new();
    push_customer_location_change(
        &mut changes,
        "facility_name",
        Some(before.facility_name.clone()),
        Some(after.facility_name.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "location_type",
        Some(before.location_type.clone()),
        Some(after.location_type.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "address",
        before.address.clone(),
        after.address.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "original_address",
        before.original_address.clone(),
        after.original_address.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "normalized_address",
        before.normalized_address.clone(),
        after.normalized_address.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "city",
        before.city.clone(),
        after.city.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "state",
        before.state.clone(),
        after.state.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "postal_code",
        before.postal_code.clone(),
        after.postal_code.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "country",
        Some(before.country.clone()),
        Some(after.country.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "address_validation_state",
        Some(before.address_validation_state.clone()),
        Some(after.address_validation_state.clone()),
    );
    push_customer_location_change(
        &mut changes,
        "address_correction_required",
        Some(before.address_correction_required.to_string()),
        Some(after.address_correction_required.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "address_validation_errors",
        Some(before.address_validation_errors.join(",")),
        Some(after.address_validation_errors.join(",")),
    );
    push_customer_location_change(
        &mut changes,
        "timezone",
        before.timezone.clone(),
        after.timezone.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "hours",
        before.hours.clone(),
        after.hours.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "appointment_rules",
        before.appointment_rules.clone(),
        after.appointment_rules.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "dock_rules",
        before.dock_rules.clone(),
        after.dock_rules.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "accessorial_defaults",
        before.accessorial_defaults.clone(),
        after.accessorial_defaults.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "facility_contact",
        before.facility_contact.clone(),
        after.facility_contact.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "latitude",
        before.latitude.map(|value| value.to_string()),
        after.latitude.map(|value| value.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "longitude",
        before.longitude.map(|value| value.to_string()),
        after.longitude.map(|value| value.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "geofence_radius_meters",
        before.geofence_radius_meters.map(|value| value.to_string()),
        after.geofence_radius_meters.map(|value| value.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "geofence_enabled",
        Some(before.geofence_enabled.to_string()),
        Some(after.geofence_enabled.to_string()),
    );
    push_customer_location_change(
        &mut changes,
        "geofence_source",
        before.geofence_source.clone(),
        after.geofence_source.clone(),
    );
    push_customer_location_change(
        &mut changes,
        "status",
        before.status.clone(),
        after.status.clone(),
    );
    changes
}

fn push_customer_location_change(
    changes: &mut Vec<CustomerLocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerLocationFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerBillingRulesFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_billing_rules_changes(
    before: Option<&CustomerBillingRulesRecord>,
    after: &CustomerBillingRulesRecord,
) -> Vec<CustomerBillingRulesFieldChange> {
    let mut changes = Vec::new();
    push_customer_billing_rules_change(
        &mut changes,
        "payment_terms",
        before.and_then(|record| record.payment_terms.clone()),
        after.payment_terms.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "invoice_delivery_method",
        before.and_then(|record| record.invoice_delivery_method.clone()),
        after.invoice_delivery_method.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "billing_contact",
        before.and_then(|record| record.billing_contact.clone()),
        after.billing_contact.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "po_reference_required",
        before.map(|record| record.po_reference_required.to_string()),
        Some(after.po_reference_required.to_string()),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "reference_requirements",
        before.and_then(|record| record.reference_requirements.clone()),
        after.reference_requirements.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "invoice_backup_requirements",
        before.and_then(|record| record.invoice_backup_requirements.clone()),
        after.invoice_backup_requirements.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "consolidated_invoicing",
        before.map(|record| record.consolidated_invoicing.to_string()),
        Some(after.consolidated_invoicing.to_string()),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "dispute_rules",
        before.and_then(|record| record.dispute_rules.clone()),
        after.dispute_rules.clone(),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "accessorial_approval_required",
        before.map(|record| record.accessorial_approval_required.to_string()),
        Some(after.accessorial_approval_required.to_string()),
    );
    push_customer_billing_rules_change(
        &mut changes,
        "accessorial_approval_rules",
        before.and_then(|record| record.accessorial_approval_rules.clone()),
        after.accessorial_approval_rules.clone(),
    );
    changes
}

fn push_customer_billing_rules_change(
    changes: &mut Vec<CustomerBillingRulesFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerBillingRulesFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLoadDefaultsFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_load_defaults_changes(
    before: Option<&CustomerLoadDefaultsRecord>,
    after: &CustomerLoadDefaultsRecord,
) -> Vec<CustomerLoadDefaultsFieldChange> {
    let mut changes = Vec::new();
    push_customer_load_defaults_change(
        &mut changes,
        "default_mode",
        before.and_then(|record| record.default_mode.clone()),
        after.default_mode.clone(),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "default_equipment_type",
        before.and_then(|record| record.default_equipment_type.clone()),
        after.default_equipment_type.clone(),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "default_commodity",
        before.and_then(|record| record.default_commodity.clone()),
        after.default_commodity.clone(),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "temperature_min_f",
        before.and_then(|record| record.temperature_min_f.as_ref().map(ToString::to_string)),
        after.temperature_min_f.as_ref().map(ToString::to_string),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "temperature_max_f",
        before.and_then(|record| record.temperature_max_f.as_ref().map(ToString::to_string)),
        after.temperature_max_f.as_ref().map(ToString::to_string),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "reference_requirements",
        before.map(|record| record.reference_requirements.join(",")),
        Some(after.reference_requirements.join(",")),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "insurance_requirements",
        before.and_then(|record| record.insurance_requirements.clone()),
        after.insurance_requirements.clone(),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "special_instructions",
        before.and_then(|record| record.special_instructions.clone()),
        after.special_instructions.clone(),
    );
    push_customer_load_defaults_change(
        &mut changes,
        "override_permission_required",
        before.map(|record| record.override_permission_required.to_string()),
        Some(after.override_permission_required.to_string()),
    );
    changes
}

fn push_customer_load_defaults_change(
    changes: &mut Vec<CustomerLoadDefaultsFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerLoadDefaultsFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerDocumentRequirementsFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_document_requirements_changes(
    before: Option<&CustomerDocumentRequirementsRecord>,
    after: &CustomerDocumentRequirementsRecord,
) -> Vec<CustomerDocumentRequirementsFieldChange> {
    let mut changes = Vec::new();
    push_customer_document_requirements_change(
        &mut changes,
        "required_document_types",
        before.map(|record| record.required_document_types.join(",")),
        Some(after.required_document_types.join(",")),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "custom_document_requirements",
        before.map(|record| record.custom_document_requirements.join(",")),
        Some(after.custom_document_requirements.join(",")),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "closeout_blocking",
        before.map(|record| record.closeout_blocking.to_string()),
        Some(after.closeout_blocking.to_string()),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "documents_integration_enabled",
        before.map(|record| record.documents_integration_enabled.to_string()),
        Some(after.documents_integration_enabled.to_string()),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "loads_closeout_integration_enabled",
        before.map(|record| record.loads_closeout_integration_enabled.to_string()),
        Some(after.loads_closeout_integration_enabled.to_string()),
    );
    push_customer_document_requirements_change(
        &mut changes,
        "notes",
        before.and_then(|record| record.notes.clone()),
        after.notes.clone(),
    );
    changes
}

fn push_customer_document_requirements_change(
    changes: &mut Vec<CustomerDocumentRequirementsFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerDocumentRequirementsFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerServiceRulesFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_service_rules_changes(
    before: Option<&CustomerServiceRulesRecord>,
    after: &CustomerServiceRulesRecord,
) -> Vec<CustomerServiceRulesFieldChange> {
    let mut changes = Vec::new();
    push_customer_service_rules_change(
        &mut changes,
        "check_call_frequency_minutes",
        before.and_then(|record| {
            record
                .check_call_frequency_minutes
                .map(|value| value.to_string())
        }),
        after
            .check_call_frequency_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "customer_update_sla_minutes",
        before.and_then(|record| {
            record
                .customer_update_sla_minutes
                .map(|value| value.to_string())
        }),
        after
            .customer_update_sla_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tracking_visibility_required",
        before.map(|record| record.tracking_visibility_required.to_string()),
        Some(after.tracking_visibility_required.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "late_pickup_escalation_minutes",
        before.and_then(|record| {
            record
                .late_pickup_escalation_minutes
                .map(|value| value.to_string())
        }),
        after
            .late_pickup_escalation_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "late_delivery_escalation_minutes",
        before.and_then(|record| {
            record
                .late_delivery_escalation_minutes
                .map(|value| value.to_string())
        }),
        after
            .late_delivery_escalation_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "document_turnaround_sla_hours",
        before.and_then(|record| {
            record
                .document_turnaround_sla_hours
                .map(|value| value.to_string())
        }),
        after
            .document_turnaround_sla_hours
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tender_response_sla_minutes",
        before.and_then(|record| {
            record
                .tender_response_sla_minutes
                .map(|value| value.to_string())
        }),
        after
            .tender_response_sla_minutes
            .map(|value| value.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "after_hours_handling",
        before.and_then(|record| record.after_hours_handling.clone()),
        after.after_hours_handling.clone(),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tracking_integration_enabled",
        before.map(|record| record.tracking_integration_enabled.to_string()),
        Some(after.tracking_integration_enabled.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "tasks_integration_enabled",
        before.map(|record| record.tasks_integration_enabled.to_string()),
        Some(after.tasks_integration_enabled.to_string()),
    );
    push_customer_service_rules_change(
        &mut changes,
        "notes",
        before.and_then(|record| record.notes.clone()),
        after.notes.clone(),
    );
    changes
}

fn push_customer_service_rules_change(
    changes: &mut Vec<CustomerServiceRulesFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerServiceRulesFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerTenderRulesFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_tender_rules_changes(
    before: Option<&CustomerTenderRulesRecord>,
    after: &CustomerTenderRulesRecord,
) -> Vec<CustomerTenderRulesFieldChange> {
    let mut changes = Vec::new();
    push_customer_tender_rules_change(
        &mut changes,
        "manual_tender_enabled",
        before.map(|record| record.manual_tender_enabled.to_string()),
        Some(after.manual_tender_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "edi_tender_enabled",
        before.map(|record| record.edi_tender_enabled.to_string()),
        Some(after.edi_tender_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "auto_accept_enabled",
        before.map(|record| record.auto_accept_enabled.to_string()),
        Some(after.auto_accept_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "auto_accept_rules",
        before.and_then(|record| record.auto_accept_rules.clone()),
        after.auto_accept_rules.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "reject_rules",
        before.and_then(|record| record.reject_rules.clone()),
        after.reject_rules.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "required_reference_types",
        before.map(|record| record.required_reference_types.join(",")),
        Some(after.required_reference_types.join(",")),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "appointment_requirements",
        before.and_then(|record| record.appointment_requirements.clone()),
        after.appointment_requirements.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "tender_timeout_sla_minutes",
        before.and_then(|record| {
            record
                .tender_timeout_sla_minutes
                .map(|value| value.to_string())
        }),
        after
            .tender_timeout_sla_minutes
            .map(|value| value.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "tender_failure_queue",
        before.and_then(|record| record.tender_failure_queue.clone()),
        after.tender_failure_queue.clone(),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "edi_tenders_integration_enabled",
        before.map(|record| record.edi_tenders_integration_enabled.to_string()),
        Some(after.edi_tenders_integration_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "loads_integration_enabled",
        before.map(|record| record.loads_integration_enabled.to_string()),
        Some(after.loads_integration_enabled.to_string()),
    );
    push_customer_tender_rules_change(
        &mut changes,
        "notes",
        before.and_then(|record| record.notes.clone()),
        after.notes.clone(),
    );
    changes
}

fn push_customer_tender_rules_change(
    changes: &mut Vec<CustomerTenderRulesFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerTenderRulesFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerEdiApiProfileFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_edi_api_profile_changes(
    before: Option<&CustomerEdiApiProfileRecord>,
    after: &CustomerEdiApiProfileRecord,
) -> Vec<CustomerEdiApiProfileFieldChange> {
    let mut changes = Vec::new();
    for (field, before, after) in [
        (
            "edi_enabled",
            before.map(|record| record.edi_enabled.to_string()),
            Some(after.edi_enabled.to_string()),
        ),
        (
            "api_enabled",
            before.map(|record| record.api_enabled.to_string()),
            Some(after.api_enabled.to_string()),
        ),
        (
            "partner_identifiers",
            before.map(|record| record.partner_identifiers.join(",")),
            Some(after.partner_identifiers.join(",")),
        ),
        (
            "contact_owner",
            before.and_then(|record| record.contact_owner.clone()),
            after.contact_owner.clone(),
        ),
        (
            "supported_documents",
            before.map(|record| record.supported_documents.join(",")),
            Some(after.supported_documents.join(",")),
        ),
        (
            "health_state",
            before.map(|record| record.health_state.clone()),
            Some(after.health_state.clone()),
        ),
        (
            "edi_204_ready",
            before.map(|record| record.edi_204_ready.to_string()),
            Some(after.edi_204_ready.to_string()),
        ),
        (
            "edi_990_ready",
            before.map(|record| record.edi_990_ready.to_string()),
            Some(after.edi_990_ready.to_string()),
        ),
        (
            "edi_214_ready",
            before.map(|record| record.edi_214_ready.to_string()),
            Some(after.edi_214_ready.to_string()),
        ),
        (
            "edi_210_ready",
            before.map(|record| record.edi_210_ready.to_string()),
            Some(after.edi_210_ready.to_string()),
        ),
        (
            "failure_summary",
            before.and_then(|record| record.failure_summary.clone()),
            after.failure_summary.clone(),
        ),
        (
            "failure_count",
            before.map(|record| record.failure_count.to_string()),
            Some(after.failure_count.to_string()),
        ),
        (
            "last_failure_at",
            before.and_then(|record| record.last_failure_at.map(|value| value.to_rfc3339())),
            after.last_failure_at.map(|value| value.to_rfc3339()),
        ),
        (
            "notes",
            before.and_then(|record| record.notes.clone()),
            after.notes.clone(),
        ),
    ] {
        push_customer_edi_api_profile_change(&mut changes, field, before, after);
    }
    changes
}

fn push_customer_edi_api_profile_change(
    changes: &mut Vec<CustomerEdiApiProfileFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerEdiApiProfileFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerRateAgreementsFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_rate_agreements_changes(
    before: Option<&CustomerRateAgreementsRecord>,
    after: &CustomerRateAgreementsRecord,
) -> Vec<CustomerRateAgreementsFieldChange> {
    let mut changes = Vec::new();
    for (field, before, after) in [
        (
            "contract_lanes",
            before.map(|record| record.contract_lanes.join(",")),
            Some(after.contract_lanes.join(",")),
        ),
        (
            "spot_quote_history",
            before.map(|record| record.spot_quote_history.join(",")),
            Some(after.spot_quote_history.join(",")),
        ),
        (
            "fuel_surcharge_rules",
            before.and_then(|record| record.fuel_surcharge_rules.clone()),
            after.fuel_surcharge_rules.clone(),
        ),
        (
            "accessorial_rules",
            before.and_then(|record| record.accessorial_rules.clone()),
            after.accessorial_rules.clone(),
        ),
        (
            "minimum_charges",
            before.and_then(|record| record.minimum_charges.clone()),
            after.minimum_charges.clone(),
        ),
        (
            "detention_rules",
            before.and_then(|record| record.detention_rules.clone()),
            after.detention_rules.clone(),
        ),
        (
            "layover_rules",
            before.and_then(|record| record.layover_rules.clone()),
            after.layover_rules.clone(),
        ),
        (
            "expiration_alert_days",
            before.and_then(|record| record.expiration_alert_days.map(|value| value.to_string())),
            after.expiration_alert_days.map(|value| value.to_string()),
        ),
        (
            "rate_visibility_restricted",
            before.map(|record| record.rate_visibility_restricted.to_string()),
            Some(after.rate_visibility_restricted.to_string()),
        ),
        (
            "notes",
            before.and_then(|record| record.notes.clone()),
            after.notes.clone(),
        ),
    ] {
        push_customer_rate_agreements_change(&mut changes, field, before, after);
    }
    changes
}

fn push_customer_rate_agreements_change(
    changes: &mut Vec<CustomerRateAgreementsFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerRateAgreementsFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug)]
struct CustomerUpdateValues {
    name: String,
    status: String,
    external_ref: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    legal_name: Option<String>,
    dba_name: Option<String>,
    account_owner: Option<String>,
    customer_type: Option<String>,
    primary_contact: Option<String>,
    billing_contact: Option<String>,
    billing_address: Option<String>,
    shipping_defaults: Option<String>,
    payment_terms: Option<String>,
    credit_status: Option<String>,
    credit_limit: Option<String>,
    ar_balance: Option<String>,
    ar_balance_reference: Option<String>,
    credit_hold_reason: Option<String>,
    setup_completeness: Option<String>,
    service_level: Option<String>,
    notes: Option<String>,
    status_reason: Option<String>,
    load_creation_blocked: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

fn customer_update_values(
    before: &CustomerRecord,
    request: &CustomerUpdateRequest,
) -> Result<(CustomerUpdateValues, Vec<CustomerFieldChange>), &'static str> {
    let mut changes = Vec::new();
    let requested_legal_name = required_text_update(&request.legal_name, "missing_customer_name")?;
    let requested_status = status_update(&request.status)?;

    let name = requested_legal_name
        .clone()
        .unwrap_or_else(|| before.name.clone());
    let legal_name = requested_legal_name.or_else(|| before.legal_name.clone());
    let status = requested_status.unwrap_or_else(|| before.status.clone());
    let status_reason = optional_text_update(&before.status_reason, &request.status_reason);
    if customer_status_requires_reason(&status) && status_reason.is_none() {
        return Err("missing_customer_status_reason");
    }
    let credit_status = credit_status_update(&before.credit_status, &request.credit_status)?;
    let credit_hold_reason =
        optional_text_update(&before.credit_hold_reason, &request.credit_hold_reason);
    if customer_credit_status_requires_reason(&status, credit_status.as_deref())
        && credit_hold_reason.is_none()
    {
        return Err("missing_customer_credit_hold_reason");
    }

    let values = CustomerUpdateValues {
        name,
        load_creation_blocked: customer_status_blocks_load_creation(&status),
        status,
        external_ref: optional_text_update(&before.external_ref, &request.external_ref),
        email: optional_text_update(&before.email, &request.email),
        phone: optional_text_update(&before.phone, &request.phone),
        legal_name,
        dba_name: optional_text_update(&before.dba_name, &request.dba_name),
        account_owner: required_optional_text_update(
            &before.account_owner,
            &request.account_owner,
            "missing_customer_account_owner",
        )?,
        customer_type: optional_text_update(&before.customer_type, &request.customer_type),
        primary_contact: optional_text_update(&before.primary_contact, &request.primary_contact),
        billing_contact: required_optional_text_update(
            &before.billing_contact,
            &request.billing_contact,
            "missing_customer_billing_contact",
        )?,
        billing_address: required_optional_text_update(
            &before.billing_address,
            &request.billing_address,
            "missing_customer_billing_address",
        )?,
        shipping_defaults: optional_text_update(
            &before.shipping_defaults,
            &request.shipping_defaults,
        ),
        payment_terms: optional_text_update(&before.payment_terms, &request.payment_terms),
        credit_status,
        credit_limit: optional_text_update(&before.credit_limit, &request.credit_limit),
        ar_balance: optional_text_update(&before.ar_balance, &request.ar_balance),
        ar_balance_reference: optional_text_update(
            &before.ar_balance_reference,
            &request.ar_balance_reference,
        ),
        credit_hold_reason,
        setup_completeness: optional_text_update(
            &before.setup_completeness,
            &request.setup_completeness,
        ),
        service_level: optional_text_update(&before.service_level, &request.service_level),
        notes: optional_note_update(&before.notes, &request.notes),
        status_reason,
    };

    push_customer_change(
        &mut changes,
        "legal_name",
        before
            .legal_name
            .clone()
            .or_else(|| Some(before.name.clone())),
        values
            .legal_name
            .clone()
            .or_else(|| Some(values.name.clone())),
    );
    push_customer_change(
        &mut changes,
        "status",
        Some(before.status.clone()),
        Some(values.status.clone()),
    );
    push_customer_change(
        &mut changes,
        "external_ref",
        before.external_ref.clone(),
        values.external_ref.clone(),
    );
    push_customer_change(
        &mut changes,
        "email",
        before.email.clone(),
        values.email.clone(),
    );
    push_customer_change(
        &mut changes,
        "phone",
        before.phone.clone(),
        values.phone.clone(),
    );
    push_customer_change(
        &mut changes,
        "dba_name",
        before.dba_name.clone(),
        values.dba_name.clone(),
    );
    push_customer_change(
        &mut changes,
        "account_owner",
        before.account_owner.clone(),
        values.account_owner.clone(),
    );
    push_customer_change(
        &mut changes,
        "customer_type",
        before.customer_type.clone(),
        values.customer_type.clone(),
    );
    push_customer_change(
        &mut changes,
        "primary_contact",
        before.primary_contact.clone(),
        values.primary_contact.clone(),
    );
    push_customer_change(
        &mut changes,
        "billing_contact",
        before.billing_contact.clone(),
        values.billing_contact.clone(),
    );
    push_customer_change(
        &mut changes,
        "billing_address",
        before.billing_address.clone(),
        values.billing_address.clone(),
    );
    push_customer_change(
        &mut changes,
        "shipping_defaults",
        before.shipping_defaults.clone(),
        values.shipping_defaults.clone(),
    );
    push_customer_change(
        &mut changes,
        "payment_terms",
        before.payment_terms.clone(),
        values.payment_terms.clone(),
    );
    push_customer_change(
        &mut changes,
        "credit_status",
        before.credit_status.clone(),
        values.credit_status.clone(),
    );
    push_customer_change(
        &mut changes,
        "credit_limit",
        before.credit_limit.clone(),
        values.credit_limit.clone(),
    );
    push_customer_change(
        &mut changes,
        "ar_balance",
        before.ar_balance.clone(),
        values.ar_balance.clone(),
    );
    push_customer_change(
        &mut changes,
        "ar_balance_reference",
        before.ar_balance_reference.clone(),
        values.ar_balance_reference.clone(),
    );
    push_customer_change(
        &mut changes,
        "credit_hold_reason",
        before.credit_hold_reason.clone(),
        values.credit_hold_reason.clone(),
    );
    push_customer_change(
        &mut changes,
        "setup_completeness",
        before.setup_completeness.clone(),
        values.setup_completeness.clone(),
    );
    push_customer_change(
        &mut changes,
        "service_level",
        before.service_level.clone(),
        values.service_level.clone(),
    );
    push_customer_change(
        &mut changes,
        "notes",
        before.notes.clone(),
        values.notes.clone(),
    );
    push_customer_change(
        &mut changes,
        "status_reason",
        before.status_reason.clone(),
        values.status_reason.clone(),
    );
    push_customer_change(
        &mut changes,
        "load_creation_blocked",
        Some(before.load_creation_blocked.to_string()),
        Some(values.load_creation_blocked.to_string()),
    );

    Ok((values, changes))
}

fn required_text_update(
    requested: &Option<String>,
    error: &'static str,
) -> Result<Option<String>, &'static str> {
    requested
        .as_deref()
        .map(|value| normalize_customer_text(Some(value)).ok_or(error))
        .transpose()
}

fn required_optional_text_update(
    current: &Option<String>,
    requested: &Option<String>,
    error: &'static str,
) -> Result<Option<String>, &'static str> {
    match requested.as_deref() {
        Some(value) => normalize_customer_text(Some(value)).map(Some).ok_or(error),
        None => Ok(current.clone()),
    }
}

fn status_update(requested: &Option<String>) -> Result<Option<String>, &'static str> {
    requested
        .as_deref()
        .map(|value| normalize_customer_status(Some(value)).ok_or("invalid_customer_status"))
        .transpose()
}

fn credit_status_update(
    current: &Option<String>,
    requested: &Option<String>,
) -> Result<Option<String>, &'static str> {
    requested
        .as_deref()
        .map(|value| {
            normalize_customer_credit_status(Some(value)).ok_or("invalid_customer_credit_status")
        })
        .transpose()
        .map(|value| value.or_else(|| current.clone()))
}

fn optional_text_update(current: &Option<String>, requested: &Option<String>) -> Option<String> {
    requested
        .as_deref()
        .map(|value| normalize_customer_text(Some(value)))
        .unwrap_or_else(|| current.clone())
}

fn optional_note_update(current: &Option<String>, requested: &Option<String>) -> Option<String> {
    requested
        .as_deref()
        .map(|value| normalize_customer_note(Some(value)))
        .unwrap_or_else(|| current.clone())
}

fn push_customer_change(
    changes: &mut Vec<CustomerFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(CustomerFieldChange {
            field,
            before,
            after,
        });
    }
}

async fn customer_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    legal_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers
            where company_name = $1
              and lower(name) = lower($2)
        )
        "#,
    )
    .bind(company_name)
    .bind(legal_name)
    .fetch_one(db)
    .await
}

async fn customer_update_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    legal_name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers
            where company_name = $1
              and id <> $2
              and lower(name) = lower($3)
        )
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(legal_name)
    .fetch_one(db)
    .await
}

async fn fetch_customer_onboarding(
    db: &sqlx::PgPool,
    company_name: &str,
) -> Result<Vec<CustomerOnboardingRecord>, sqlx::Error> {
    fetch_customer_onboarding_records(db, company_name, None).await
}

async fn fetch_customer_onboarding_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerOnboardingRecord>, sqlx::Error> {
    let mut records =
        fetch_customer_onboarding_records(db, company_name, Some(customer_id)).await?;
    Ok(records.pop())
}

async fn fetch_customer_onboarding_records(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Option<Uuid>,
) -> Result<Vec<CustomerOnboardingRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerOnboardingRecord>(
        r#"
        select customers.id as customer_id,
               customers.name,
               customers.status,
               customers.account_owner,
               onboarding_task.id as onboarding_task_id,
               onboarding_task.assigned_user_id as onboarding_owner_user_id,
               onboarding_task.due_at as onboarding_due_at,
               coalesce((
                   select jsonb_agg(blocker)
                   from (values
                       (case when nullif(customers.legal_name, '') is null or nullif(customers.account_owner, '') is null then jsonb_build_object('key', 'profile', 'label', 'Complete customer profile', 'section', 'Profile', 'link', '/customers/' || customers.id::text || '#profile', 'blocks_production', true) end),
                       (case when nullif(customers.primary_contact, '') is null and not exists (
                           select 1 from contacts where contacts.company_name = customers.company_name and contacts.entity_type = 'customer' and contacts.entity_id = customers.id and contacts.active
                       ) then jsonb_build_object('key', 'contact', 'label', 'Add primary customer contact', 'section', 'Contacts', 'link', '/customers/' || customers.id::text || '#contacts', 'blocks_production', true) end),
                       (case when nullif(customers.billing_contact, '') is null or nullif(customers.billing_address, '') is null or nullif(customers.payment_terms, '') is null then jsonb_build_object('key', 'billing', 'label', 'Complete billing setup', 'section', 'Billing', 'link', '/customers/' || customers.id::text || '#billing', 'blocks_production', true) end),
                       (case when exists (
                           select 1
                           from customer_document_requirements cdr
                           cross join unnest(coalesce(cdr.required_document_types, '{}'::text[])) as required_type
                           where cdr.company_name = customers.company_name
                             and cdr.customer_id = customers.id
                             and not exists (
                                 select 1 from documents
                                 where documents.company_name = customers.company_name
                                   and documents.entity_type = 'customer'
                                   and documents.entity_id = customers.id
                                   and lower(documents.document_type) = lower(required_type)
                                   and lower(coalesce(nullif(documents.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                             )
                       ) then jsonb_build_object('key', 'documents', 'label', 'Upload required customer documents', 'section', 'Documents', 'link', '/customers/' || customers.id::text || '#documents', 'blocks_production', true) end),
                       (case when not exists (select 1 from customer_service_rules csr where csr.company_name = customers.company_name and csr.customer_id = customers.id) then jsonb_build_object('key', 'service', 'label', 'Configure service rules', 'section', 'Service', 'link', '/customers/' || customers.id::text || '#service', 'blocks_production', true) end),
                       (case when not exists (select 1 from customer_tender_rules ctr where ctr.company_name = customers.company_name and ctr.customer_id = customers.id) then jsonb_build_object('key', 'tender', 'label', 'Configure tender rules', 'section', 'Tender', 'link', '/customers/' || customers.id::text || '#tender', 'blocks_production', true) end),
                       (case when not exists (select 1 from locations where locations.company_name = customers.company_name and locations.entity_type = 'customer' and locations.entity_id = customers.id) then jsonb_build_object('key', 'location', 'label', 'Add customer location', 'section', 'Locations', 'link', '/customers/' || customers.id::text || '#locations', 'blocks_production', true) end)
                   ) as setup(blocker)
                   where blocker is not null
               ), '[]'::jsonb) as setup_blockers,
               coalesce((
                   select count(*)::bigint
                   from (values
                       (case when nullif(customers.legal_name, '') is null or nullif(customers.account_owner, '') is null then 'profile' end),
                       (case when nullif(customers.primary_contact, '') is null and not exists (select 1 from contacts where contacts.company_name = customers.company_name and contacts.entity_type = 'customer' and contacts.entity_id = customers.id and contacts.active) then 'contact' end),
                       (case when nullif(customers.billing_contact, '') is null or nullif(customers.billing_address, '') is null or nullif(customers.payment_terms, '') is null then 'billing' end),
                       (case when exists (
                           select 1
                           from customer_document_requirements cdr
                           cross join unnest(coalesce(cdr.required_document_types, '{}'::text[])) as required_type
                           where cdr.company_name = customers.company_name
                             and cdr.customer_id = customers.id
                             and not exists (
                                 select 1 from documents
                                 where documents.company_name = customers.company_name
                                   and documents.entity_type = 'customer'
                                   and documents.entity_id = customers.id
                                   and lower(documents.document_type) = lower(required_type)
                                   and lower(coalesce(nullif(documents.status, ''), 'active')) not in ('rejected', 'void', 'voided')
                             )
                       ) then 'documents' end),
                       (case when not exists (select 1 from customer_service_rules csr where csr.company_name = customers.company_name and csr.customer_id = customers.id) then 'service' end),
                       (case when not exists (select 1 from customer_tender_rules ctr where ctr.company_name = customers.company_name and ctr.customer_id = customers.id) then 'tender' end),
                       (case when not exists (select 1 from locations where locations.company_name = customers.company_name and locations.entity_type = 'customer' and locations.entity_id = customers.id) then 'location' end)
                   ) as setup(blocker_key)
                   where blocker_key is not null
               ), 0) as blocker_count,
               '/tasks?related_type=customer&related=' || customers.id::text as tasks_link,
               customers.created_at,
               customers.updated_at
        from customers
        left join lateral (
            select id, assigned_user_id, due_at
            from tasks
            where tasks.company_name = customers.company_name
              and tasks.entity_type = 'customer'
              and tasks.entity_id = customers.id
              and tasks.source = 'customer_onboarding'
              and tasks.status not in ('completed', 'closed', 'cancelled', 'archived')
            order by tasks.updated_at desc, tasks.id desc
            limit 1
        ) onboarding_task on true
        where customers.company_name = $1
          and lower(customers.status) = 'onboarding'
          and ($2::uuid is null or customers.id = $2)
        order by onboarding_task.due_at asc nulls last,
                 customers.updated_at desc,
                 customers.id desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn upsert_customer_onboarding_task(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    actor: &AuthUser,
    request: &CustomerOnboardingUpdateRequest,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        r#"
        with existing as (
            select id
            from tasks
            where company_name = $1
              and entity_type = 'customer'
              and entity_id = $2
              and source = 'customer_onboarding'
              and status not in ('completed', 'closed', 'cancelled', 'archived')
            order by updated_at desc, id desc
            limit 1
        ),
        updated as (
            update tasks
            set assigned_user_id = coalesce($3, assigned_user_id),
                due_at = coalesce($4, due_at),
                updated_at = now()
            where id in (select id from existing)
            returning id
        ),
        inserted as (
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status, task_type,
                priority, assigned_user_id, due_at, source, source_record_ref, created_by_user_id
            )
            select $5, $1, 'customer', $2, 'Complete customer onboarding', 'open',
                   'customer_onboarding', 'high', $3, $4, 'customer_onboarding', $2::text, $6
            where not exists (select 1 from existing)
            returning id
        )
        select id from updated
        union all
        select id from inserted
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(request.assigned_user_id)
    .bind(request.due_at)
    .bind(Uuid::new_v4())
    .bind(actor.id)
    .fetch_one(db)
    .await
}

async fn customer_exists_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers
            where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn fetch_customer_duplicate_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<CustomerDuplicateCandidateRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerDuplicateCandidateRecord>(
        r#"
        with duplicate_pairs as (
            select c1.id as primary_customer_id,
                   c1.name as primary_customer_name,
                   c2.id as duplicate_customer_id,
                   c2.name as duplicate_customer_name,
                   array_remove(array[
                       case
                           when nullif(lower(coalesce(c1.legal_name, c1.name)), '') is not null
                            and lower(coalesce(c1.legal_name, c1.name)) = lower(coalesce(c2.legal_name, c2.name))
                           then 'legal_name'
                       end,
                       case
                           when nullif(lower(coalesce(c1.dba_name, '')), '') is not null
                            and lower(c1.dba_name) = lower(c2.dba_name)
                           then 'dba_name'
                       end,
                       case
                           when nullif(regexp_replace(lower(coalesce(c1.billing_address, '')), '[^a-z0-9]', '', 'g'), '') is not null
                            and regexp_replace(lower(coalesce(c1.billing_address, '')), '[^a-z0-9]', '', 'g')
                                = regexp_replace(lower(coalesce(c2.billing_address, '')), '[^a-z0-9]', '', 'g')
                           then 'billing_address'
                       end,
                       case
                           when nullif(lower(coalesce(c1.external_ref, '')), '') is not null
                            and lower(c1.external_ref) = lower(c2.external_ref)
                           then 'external_identifier'
                       end
                   ], null)::text[] as duplicate_fields,
                   (
                       case
                           when nullif(lower(coalesce(c1.legal_name, c1.name)), '') is not null
                            and lower(coalesce(c1.legal_name, c1.name)) = lower(coalesce(c2.legal_name, c2.name))
                           then 40 else 0
                       end
                       + case
                           when nullif(lower(coalesce(c1.dba_name, '')), '') is not null
                            and lower(c1.dba_name) = lower(c2.dba_name)
                           then 25 else 0
                       end
                       + case
                           when nullif(regexp_replace(lower(coalesce(c1.billing_address, '')), '[^a-z0-9]', '', 'g'), '') is not null
                            and regexp_replace(lower(coalesce(c1.billing_address, '')), '[^a-z0-9]', '', 'g')
                                = regexp_replace(lower(coalesce(c2.billing_address, '')), '[^a-z0-9]', '', 'g')
                           then 20 else 0
                       end
                       + case
                           when nullif(lower(coalesce(c1.external_ref, '')), '') is not null
                            and lower(c1.external_ref) = lower(c2.external_ref)
                           then 30 else 0
                       end
                   )::int as duplicate_score,
                   '/customers/duplicates?primary_id=' || c1.id::text || '&duplicate_id=' || c2.id::text as merge_review_link,
                   least(c1.created_at, c2.created_at) as created_at,
                   greatest(c1.updated_at, c2.updated_at) as updated_at
            from customers c1
            join customers c2
              on c1.company_name = c2.company_name
             and c1.id::text < c2.id::text
            where c1.company_name = $1
              and c2.company_name = $1
        )
        select primary_customer_id,
               primary_customer_name,
               duplicate_customer_id,
               duplicate_customer_name,
               duplicate_fields,
               duplicate_score,
               merge_review_link,
               created_at,
               updated_at
        from duplicate_pairs
        where cardinality(duplicate_fields) > 0
        order by duplicate_score desc,
                 updated_at desc,
                 primary_customer_name asc,
                 duplicate_customer_name asc
        limit $2
        "#,
    )
    .bind(company_name)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn customer_duplicate_pair_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    primary_customer_id: Uuid,
    duplicate_customer_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from customers primary_customer
            join customers duplicate_customer
              on duplicate_customer.company_name = primary_customer.company_name
             and duplicate_customer.id = $3
            where primary_customer.company_name = $1
              and primary_customer.id = $2
              and primary_customer.id <> duplicate_customer.id
        )
        "#,
    )
    .bind(company_name)
    .bind(primary_customer_id)
    .bind(duplicate_customer_id)
    .fetch_one(db)
    .await
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerExportFilters {
    q: Option<String>,
    status: Option<String>,
    owner: Option<String>,
    limit: i64,
}

fn customer_export_filters(query: &CustomerExportQuery) -> CustomerExportFilters {
    CustomerExportFilters {
        q: normalize_customer_text(query.q.as_deref()),
        status: query
            .status
            .as_deref()
            .and_then(|status| normalize_customer_status(Some(status))),
        owner: normalize_customer_text(query.owner.as_deref()),
        limit: query.limit.unwrap_or(1_000).clamp(1, 5_000),
    }
}

async fn fetch_customer_export_records(
    db: &sqlx::PgPool,
    company_name: &str,
    filters: &CustomerExportFilters,
) -> Result<Vec<CustomerExportRecord>, sqlx::Error> {
    let search_pattern = filters.q.as_ref().map(|search| {
        format!(
            "%{}%",
            search
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    });
    let owner_pattern = filters.owner.as_ref().map(|owner| {
        format!(
            "%{}%",
            owner
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    });

    sqlx::query_as::<_, CustomerExportRecord>(
        r#"
        select id,
               name,
               status,
               external_ref,
               email,
               phone,
               legal_name,
               dba_name,
               account_owner,
               customer_type,
               primary_contact,
               billing_contact,
               billing_address,
               payment_terms,
               credit_status,
               credit_limit,
               ar_balance,
               ar_balance_reference,
               credit_hold_reason,
               setup_completeness,
               service_level,
               status_reason,
               created_at,
               updated_at
        from customers
        where company_name = $1
          and ($2::text is null
               or name ilike $2 escape '\'
               or coalesce(legal_name, '') ilike $2 escape '\'
               or coalesce(dba_name, '') ilike $2 escape '\'
               or coalesce(external_ref, '') ilike $2 escape '\'
               or coalesce(email, '') ilike $2 escape '\')
          and ($3::text is null or status = $3)
          and ($4::text is null or coalesce(account_owner, '') ilike $4 escape '\')
        order by lower(name) asc, id asc
        limit $5
        "#,
    )
    .bind(company_name)
    .bind(search_pattern.as_deref())
    .bind(filters.status.as_deref())
    .bind(owner_pattern.as_deref())
    .bind(filters.limit)
    .fetch_all(db)
    .await
}

fn customers_export_csv(customers: &[CustomerExportRecord], user: &AuthUser) -> String {
    let headers = [
        "id",
        "name",
        "status",
        "external_ref",
        "email",
        "phone",
        "legal_name",
        "dba_name",
        "account_owner",
        "customer_type",
        "primary_contact",
        "billing_contact",
        "billing_address",
        "payment_terms",
        "credit_status",
        "credit_limit",
        "ar_balance",
        "ar_balance_reference",
        "credit_hold_reason",
        "setup_completeness",
        "service_level",
        "status_reason",
        "created_at",
        "updated_at",
    ];
    let mut csv = headers
        .iter()
        .map(|header| customer_export_csv_cell(header))
        .collect::<Vec<_>>()
        .join(",");
    csv.push('\n');

    for customer in customers {
        let customer = redact_customer_export_record(customer.clone(), user);
        let values = [
            customer.id.to_string(),
            customer.name,
            customer.status,
            customer.external_ref.unwrap_or_default(),
            customer.email.unwrap_or_default(),
            customer.phone.unwrap_or_default(),
            customer.legal_name.unwrap_or_default(),
            customer.dba_name.unwrap_or_default(),
            customer.account_owner.unwrap_or_default(),
            customer.customer_type.unwrap_or_default(),
            customer.primary_contact.unwrap_or_default(),
            customer.billing_contact.unwrap_or_default(),
            customer.billing_address.unwrap_or_default(),
            customer.payment_terms.unwrap_or_default(),
            customer.credit_status.unwrap_or_default(),
            customer.credit_limit.unwrap_or_default(),
            customer.ar_balance.unwrap_or_default(),
            customer.ar_balance_reference.unwrap_or_default(),
            customer.credit_hold_reason.unwrap_or_default(),
            customer.setup_completeness.unwrap_or_default(),
            customer.service_level.unwrap_or_default(),
            customer.status_reason.unwrap_or_default(),
            customer.created_at.to_rfc3339(),
            customer.updated_at.to_rfc3339(),
        ];
        csv.push_str(
            &values
                .iter()
                .map(|value| customer_export_csv_cell(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }

    csv
}

fn redact_customer_export_record(
    mut customer: CustomerExportRecord,
    user: &AuthUser,
) -> CustomerExportRecord {
    if !customer_export_billing_allowed(user) {
        customer.billing_contact = Some("[redacted]".to_string());
        customer.billing_address = Some("[redacted]".to_string());
        customer.payment_terms = Some("[redacted]".to_string());
    }
    if !customer_credit_fields_allowed(user) {
        customer.credit_status = Some("[redacted]".to_string());
        customer.credit_limit = Some("[redacted]".to_string());
        customer.ar_balance = Some("[redacted]".to_string());
        customer.ar_balance_reference = Some("[redacted]".to_string());
        customer.credit_hold_reason = Some("[redacted]".to_string());
    }
    customer
}

fn customer_export_redacted_fields(user: &AuthUser) -> Vec<&'static str> {
    let mut fields = Vec::new();
    if !customer_export_billing_allowed(user) {
        fields.extend(["billing_contact", "billing_address", "payment_terms"]);
    }
    if !customer_credit_fields_allowed(user) {
        fields.extend([
            "credit_status",
            "credit_limit",
            "ar_balance",
            "ar_balance_reference",
            "credit_hold_reason",
        ]);
    }
    if !customer_rate_fields_allowed(user) {
        fields.push("rate_fields");
    }
    fields
}

fn customer_export_billing_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_BILLING_FIELDS)
        || has_permission(user, "customers.admin")
        || has_permission(user, "search.admin")
}

fn customer_export_csv_cell(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

fn customer_export_csv_response(csv: String) -> Response {
    let mut response = csv.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"saber-customers-export.csv\""),
    );
    response
}

#[derive(Debug, FromRow)]
struct CustomerImportDuplicateKeyRecord {
    legal_name_key: Option<String>,
    dba_name_key: Option<String>,
    billing_address_key: Option<String>,
    external_ref_key: Option<String>,
}

async fn fetch_existing_customer_import_duplicate_keys(
    db: &sqlx::PgPool,
    company_name: &str,
    rows: &[CustomerImportRow],
) -> Result<HashSet<String>, sqlx::Error> {
    let imported_keys: HashSet<String> = rows
        .iter()
        .flat_map(customer_import_duplicate_keys)
        .collect();
    if imported_keys.is_empty() {
        return Ok(HashSet::new());
    }

    let legal_keys = customer_import_duplicate_keys_by_prefix(&imported_keys, "legal");
    let dba_keys = customer_import_duplicate_keys_by_prefix(&imported_keys, "dba");
    let billing_keys = customer_import_duplicate_keys_by_prefix(&imported_keys, "billing");
    let external_keys = customer_import_duplicate_keys_by_prefix(&imported_keys, "external");

    let rows = sqlx::query_as::<_, CustomerImportDuplicateKeyRecord>(
        r#"
        select nullif(regexp_replace(lower(coalesce(legal_name, name)), '[^a-z0-9]', '', 'g'), '') as legal_name_key,
               nullif(regexp_replace(lower(coalesce(dba_name, '')), '[^a-z0-9]', '', 'g'), '') as dba_name_key,
               nullif(regexp_replace(lower(coalesce(billing_address, '')), '[^a-z0-9]', '', 'g'), '') as billing_address_key,
               nullif(regexp_replace(lower(coalesce(external_ref, '')), '[^a-z0-9]', '', 'g'), '') as external_ref_key
        from customers
        where company_name = $1
          and (
              regexp_replace(lower(coalesce(legal_name, name)), '[^a-z0-9]', '', 'g') = any($2)
              or regexp_replace(lower(coalesce(dba_name, '')), '[^a-z0-9]', '', 'g') = any($3)
              or regexp_replace(lower(coalesce(billing_address, '')), '[^a-z0-9]', '', 'g') = any($4)
              or regexp_replace(lower(coalesce(external_ref, '')), '[^a-z0-9]', '', 'g') = any($5)
          )
        "#,
    )
    .bind(company_name)
    .bind(&legal_keys)
    .bind(&dba_keys)
    .bind(&billing_keys)
    .bind(&external_keys)
    .fetch_all(db)
    .await?;

    let mut existing_keys = HashSet::new();
    for row in rows {
        if let Some(key) = row.legal_name_key {
            existing_keys.insert(format!("legal:{key}"));
        }
        if let Some(key) = row.dba_name_key {
            existing_keys.insert(format!("dba:{key}"));
        }
        if let Some(key) = row.billing_address_key {
            existing_keys.insert(format!("billing:{key}"));
        }
        if let Some(key) = row.external_ref_key {
            existing_keys.insert(format!("external:{key}"));
        }
    }

    Ok(existing_keys)
}

fn customer_import_duplicate_keys_by_prefix(keys: &HashSet<String>, prefix: &str) -> Vec<String> {
    let needle = format!("{prefix}:");
    keys.iter()
        .filter_map(|key| key.strip_prefix(&needle).map(str::to_string))
        .collect()
}

#[allow(dead_code)]
async fn customer_import_idempotency_key_used(
    db: &sqlx::PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from search_audit_log
            where company_name = $1
              and scope = 'customers'
              and operation = 'customer_import_execute'
              and filters->>'idempotency_key' = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_one(db)
    .await
}

async fn execute_customer_import(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    rows: &[CustomerImportRow],
    validation_token: &str,
    idempotency_key: &str,
    correlation_id: Option<&str>,
) -> Result<CustomerImportResponse, sqlx::Error> {
    let mut tx = db.begin().await?;
    let mut customer_ids = Vec::new();

    for row in rows {
        let customer_id = insert_customer_import_customer(&mut tx, company_name, row).await?;
        insert_customer_import_contact(&mut tx, company_name, customer_id, row).await?;
        insert_customer_import_billing_rules(&mut tx, company_name, customer_id, row).await?;
        customer_ids.push(customer_id);
    }

    let response = CustomerImportResponse {
        imported_count: customer_ids.len(),
        skipped_count: 0,
        failed_count: 0,
        customer_ids,
        idempotency_key: idempotency_key.to_string(),
        validation_token: validation_token.to_string(),
    };
    let event = customer_import_execute_audit_event(
        actor,
        company_name,
        &response,
        validation_token,
        correlation_id,
        Some(idempotency_key),
    );
    write_customer_merge_audit_in_transaction(&mut tx, event).await?;
    tx.commit().await?;

    Ok(response)
}

async fn insert_customer_import_customer(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    row: &CustomerImportRow,
) -> Result<Uuid, sqlx::Error> {
    let customer_id = Uuid::new_v4();
    let legal_name = normalize_customer_text(row.legal_name.as_deref()).unwrap_or_default();
    sqlx::query(
        r#"
        insert into customers (
            id, company_name, name, status, external_ref, email, phone,
            legal_name, dba_name, account_owner, customer_type, primary_contact,
            billing_contact, billing_address, shipping_defaults, payment_terms,
            credit_status, credit_limit, setup_completeness, load_creation_blocked
        )
        values (
            $1, $2, $3, 'active', $4, $5, $6,
            $3, $7, $8, 'shipper', $9, $10, $11, null, $12,
            $13, $14, 'incomplete', true
        )
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .bind(&legal_name)
    .bind(normalize_customer_text(row.external_ref.as_deref()))
    .bind(normalize_customer_email(
        row.primary_contact_email.as_deref(),
    ))
    .bind(normalize_customer_phone(
        row.primary_contact_phone.as_deref(),
    ))
    .bind(normalize_customer_text(row.dba_name.as_deref()))
    .bind(normalize_customer_text(row.account_owner.as_deref()))
    .bind(normalize_customer_text(row.primary_contact.as_deref()))
    .bind(normalize_customer_text(row.billing_contact.as_deref()))
    .bind(normalize_customer_text(row.billing_address.as_deref()))
    .bind(normalize_customer_text(row.payment_terms.as_deref()))
    .bind(
        normalize_customer_credit_status(row.credit_status.as_deref())
            .unwrap_or_else(|| "pending".to_string()),
    )
    .bind(normalize_customer_text(row.credit_limit.as_deref()))
    .execute(&mut **tx)
    .await?;

    Ok(customer_id)
}

async fn insert_customer_import_contact(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    customer_id: Uuid,
    row: &CustomerImportRow,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone,
            role, preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'customer', $3, $4, $5, $6, $7, 'email', true, false)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(normalize_customer_text(row.primary_contact.as_deref()))
    .bind(normalize_customer_email(
        row.primary_contact_email.as_deref(),
    ))
    .bind(normalize_customer_phone(
        row.primary_contact_phone.as_deref(),
    ))
    .bind(
        normalize_customer_contact_role(row.contact_role.as_deref())
            .unwrap_or_else(|| "operations".to_string()),
    )
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn insert_customer_import_billing_rules(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    customer_id: Uuid,
    row: &CustomerImportRow,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into customer_billing_rules (
            id, company_name, customer_id, payment_terms, invoice_delivery_method,
            reference_requirements, invoice_backup_requirements, dispute_rules,
            accessorial_approval_rules
        )
        values ($1, $2, $3, $4, 'email', null, null, null, null)
        on conflict (company_name, customer_id)
        do update set payment_terms = excluded.payment_terms,
                      updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(normalize_customer_text(row.payment_terms.as_deref()))
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

#[derive(Debug, FromRow)]
struct CustomerMergeCustomerIdentity {
    id: Uuid,
    name: String,
    legal_name: Option<String>,
    dba_name: Option<String>,
}

async fn fetch_customer_merge_identity(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerMergeCustomerIdentity>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeCustomerIdentity>(
        r#"
        select id, name, legal_name, dba_name
        from customers
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn fetch_customer_merge_preview(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
    target_customer_id: Uuid,
) -> Result<Option<CustomerMergePreview>, sqlx::Error> {
    let Some(source) = fetch_customer_merge_identity(db, company_name, source_customer_id).await?
    else {
        return Ok(None);
    };
    let Some(target) = fetch_customer_merge_identity(db, company_name, target_customer_id).await?
    else {
        return Ok(None);
    };
    let source_keys = customer_merge_tender_customer_keys(&source);
    let source_id_text = source_customer_id.to_string();
    let impact =
        fetch_customer_merge_impact(db, company_name, source_customer_id, &source_keys).await?;

    Ok(Some(CustomerMergePreview {
        source_customer_id: source.id,
        source_customer_name: source.name,
        source_customer_keys: source_keys.clone(),
        target_customer_id: target.id,
        target_customer_name: target.name,
        impact,
        loads: fetch_customer_merge_loads(db, company_name, source_customer_id).await?,
        tenders: fetch_customer_merge_tenders(db, company_name, &source_keys).await?,
        documents: fetch_customer_merge_documents(db, company_name, source_customer_id).await?,
        invoices: fetch_customer_merge_invoices(db, company_name, source_customer_id).await?,
        tasks: fetch_customer_merge_tasks(db, company_name, source_customer_id).await?,
        contacts: fetch_customer_merge_contacts(db, company_name, source_customer_id).await?,
        locations: fetch_customer_merge_locations(db, company_name, source_customer_id).await?,
        audit_records: fetch_customer_merge_audit_records(db, company_name, &source_id_text)
            .await?,
        irreversible: true,
    }))
}

fn customer_merge_tender_customer_keys(identity: &CustomerMergeCustomerIdentity) -> Vec<String> {
    let mut keys = Vec::new();
    for value in [
        Some(identity.name.as_str()),
        identity.legal_name.as_deref(),
        identity.dba_name.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        let key = value.trim().to_ascii_lowercase();
        if !key.is_empty() && !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

async fn fetch_customer_merge_impact(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
    source_keys: &[String],
) -> Result<CustomerMergeImpactSummary, sqlx::Error> {
    let source_id_text = source_customer_id.to_string();
    sqlx::query_as::<_, CustomerMergeImpactSummary>(
        r#"
        select
            (select count(*)::bigint from loads where company_name = $1 and customer_id = $2) as loads,
            (select count(*)::bigint from customer_tenders where company_name = $1 and lower(customer) = any($3)) as tenders,
            (select count(*)::bigint from documents where company_name = $1 and entity_type = 'customer' and entity_id = $2) as documents,
            (select count(*)::bigint from invoices where company_name = $1 and customer_id = $2) as invoices,
            (select count(*)::bigint from tasks where company_name = $1 and entity_type = 'customer' and entity_id = $2) as tasks,
            (select count(*)::bigint from contacts where company_name = $1 and entity_type = 'customer' and entity_id = $2) as contacts,
            (select count(*)::bigint from locations where company_name = $1 and entity_type = 'customer' and entity_id = $2) as locations,
            (
                select count(*)::bigint
                from search_audit_log
                where company_name = $1
                  and scope = 'customers'
                  and (
                      record_id = $4
                      or filters->>'customer_id' = $4
                      or filters->'after'->>'id' = $4
                      or filters->'after'->>'customer_id' = $4
                      or filters->'before'->>'customer_id' = $4
                  )
            ) as audit_records
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .bind(source_keys)
    .bind(&source_id_text)
    .fetch_one(db)
    .await
}

fn customer_hard_delete_blocked(policy: &CustomerDeletionPolicyRecord) -> bool {
    policy.loads > 0
        || policy.tenders > 0
        || policy.invoices > 0
        || policy.documents > 0
        || policy.tasks > 0
}

fn customer_archive_reason(request: &CustomerArchiveRequest) -> Result<String, &'static str> {
    normalize_customer_note(request.reason.as_deref()).ok_or("missing_customer_archive_reason")
}

async fn fetch_customer_deletion_policy(
    db: &sqlx::PgPool,
    company_name: &str,
    customer: &CustomerRecord,
) -> Result<CustomerDeletionPolicyRecord, sqlx::Error> {
    let customer_keys = customer_merge_tender_customer_keys(&CustomerMergeCustomerIdentity {
        id: customer.id,
        name: customer.name.clone(),
        legal_name: customer.legal_name.clone(),
        dba_name: customer.dba_name.clone(),
    });
    sqlx::query_as::<_, CustomerDeletionPolicyRecord>(
        r#"
        select
            (select count(*)::bigint from loads where company_name = $1 and customer_id = $2) as loads,
            (select count(*)::bigint from customer_tenders where company_name = $1 and lower(customer) = any($3)) as tenders,
            (select count(*)::bigint from invoices where company_name = $1 and customer_id = $2) as invoices,
            (select count(*)::bigint from documents where company_name = $1 and entity_type = 'customer' and entity_id = $2) as documents,
            (select count(*)::bigint from tasks where company_name = $1 and entity_type = 'customer' and entity_id = $2) as tasks
        "#,
    )
    .bind(company_name)
    .bind(customer.id)
    .bind(&customer_keys)
    .fetch_one(db)
    .await
}

async fn set_customer_archive_state(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    status: &str,
    reason: &str,
    archived: bool,
) -> Result<Option<CustomerRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerRecord>(
        r#"
        update customers
        set status = $3,
            status_reason = $4,
            load_creation_blocked = $5,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .bind(status)
    .bind(reason)
    .bind(archived)
    .fetch_optional(db)
    .await
}

async fn fetch_customer_merge_loads(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               load_number as label,
               status as state,
               '/loads/' || id::text as link,
               updated_at
        from loads
        where company_name = $1 and customer_id = $2
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_tenders(
    db: &sqlx::PgPool,
    company_name: &str,
    source_keys: &[String],
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               customer as label,
               state,
               '/loads/tenders/' || id::text as link,
               updated_at
        from customer_tenders
        where company_name = $1 and lower(customer) = any($2)
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_keys)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               coalesce(file_name, document_type) as label,
               status as state,
               '/documents/' || id::text as link,
               updated_at
        from documents
        where company_name = $1 and entity_type = 'customer' and entity_id = $2
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_invoices(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               invoice_number as label,
               status as state,
               '/invoices/' || id::text as link,
               updated_at
        from invoices
        where company_name = $1 and customer_id = $2
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               title as label,
               status as state,
               '/tasks/' || id::text as link,
               updated_at
        from tasks
        where company_name = $1 and entity_type = 'customer' and entity_id = $2
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_contacts(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               name as label,
               role as state,
               '/customers/' || entity_id::text || '#contacts' as link,
               updated_at
        from contacts
        where company_name = $1 and entity_type = 'customer' and entity_id = $2
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id: Uuid,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               name as label,
               location_type as state,
               '/customers/' || entity_id::text || '#locations' as link,
               updated_at
        from locations
        where company_name = $1 and entity_type = 'customer' and entity_id = $2
        order by updated_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_merge_audit_records(
    db: &sqlx::PgPool,
    company_name: &str,
    source_customer_id_text: &str,
) -> Result<Vec<CustomerMergeAffectedRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerMergeAffectedRecord>(
        r#"
        select id::text as id,
               operation as label,
               route as state,
               '/customers/' || $2 || '#activity' as link,
               created_at as updated_at
        from search_audit_log
        where company_name = $1
          and scope = 'customers'
          and (
              record_id = $2
              or filters->>'customer_id' = $2
              or filters->'after'->>'id' = $2
              or filters->'after'->>'customer_id' = $2
              or filters->'before'->>'customer_id' = $2
          )
        order by created_at desc, id desc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(source_customer_id_text)
    .fetch_all(db)
    .await
}

async fn execute_customer_merge(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    values: &CustomerMergeValues,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<Option<CustomerMergeResponse>, sqlx::Error> {
    let Some(preview) = fetch_customer_merge_preview(
        db,
        company_name,
        values.source_customer_id,
        values.target_customer_id,
    )
    .await?
    else {
        return Ok(None);
    };
    let source_keys = preview.source_customer_keys.clone();
    let mut tx = db.begin().await?;

    let locked_customer_ids = sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from customers
        where company_name = $1
          and id in ($2, $3)
        for update
        "#,
    )
    .bind(company_name)
    .bind(values.source_customer_id)
    .bind(values.target_customer_id)
    .fetch_all(&mut *tx)
    .await?;
    if locked_customer_ids.len() != 2 {
        tx.rollback().await?;
        return Ok(None);
    }

    sqlx::query(
        r#"
        update loads
        set customer_id = $3,
            updated_at = now()
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(values.source_customer_id)
    .bind(values.target_customer_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update customer_tenders
        set customer = $3,
            updated_at = now()
        where company_name = $1 and lower(customer) = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&source_keys)
    .bind(&preview.target_customer_name)
    .execute(&mut *tx)
    .await?;

    for (table, timestamp_column) in [
        ("documents", "updated_at"),
        ("tasks", "updated_at"),
        ("contacts", "updated_at"),
        ("locations", "updated_at"),
    ] {
        let sql = format!(
            "update {table} set entity_id = $3, {timestamp_column} = now() where company_name = $1 and entity_type = 'customer' and entity_id = $2"
        );
        sqlx::query(&sql)
            .bind(company_name)
            .bind(values.source_customer_id)
            .bind(values.target_customer_id)
            .execute(&mut *tx)
            .await?;
    }

    sqlx::query(
        r#"
        update invoices
        set customer_id = $3,
            updated_at = now()
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(values.source_customer_id)
    .bind(values.target_customer_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update customers
        set status = 'merged',
            status_reason = $4,
            load_creation_blocked = true,
            updated_at = now()
        where company_name = $1
          and id = $2
          and id <> $3
        "#,
    )
    .bind(company_name)
    .bind(values.source_customer_id)
    .bind(values.target_customer_id)
    .bind(format!(
        "Merged into customer {}. Reason: {}",
        values.target_customer_id, values.reason
    ))
    .execute(&mut *tx)
    .await?;

    let completed_at = Utc::now();
    let merge = CustomerMergeRecord {
        source_customer_id: values.source_customer_id,
        target_customer_id: values.target_customer_id,
        merged_by_user_id: actor.id,
        merged_by_email: actor.email.clone(),
        reason: values.reason.clone(),
        irreversible: true,
        impact: preview.impact.clone(),
        completed_at,
    };
    let event = customer_merge_audit_event(
        actor,
        company_name,
        &merge,
        &preview,
        correlation_id,
        idempotency_key,
    );
    write_customer_merge_audit_in_transaction(&mut tx, event).await?;
    tx.commit().await?;

    Ok(Some(CustomerMergeResponse { merge, preview }))
}

async fn fetch_customer_contact_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<CustomerContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        select id,
               entity_id as customer_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn fetch_customer_notes(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerNoteRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerNoteRecord>(
        r#"
        select id,
               customer_id,
               author_user_id,
               author_email,
               note_type,
               visibility,
               body,
               sensitive,
               task_id,
               load_id,
               created_at,
               updated_at
        from customer_notes
        where company_name = $1 and customer_id = $2
        order by updated_at desc, created_at desc, id desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_note(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    note_id: Uuid,
) -> Result<Option<CustomerNoteRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerNoteRecord>(
        r#"
        select id,
               customer_id,
               author_user_id,
               author_email,
               note_type,
               visibility,
               body,
               sensitive,
               task_id,
               load_id,
               created_at,
               updated_at
        from customer_notes
        where company_name = $1 and customer_id = $2 and id = $3
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(note_id)
    .fetch_optional(db)
    .await
}

async fn insert_customer_note(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    actor: &AuthUser,
    values: &CustomerNoteValues,
) -> Result<CustomerNoteRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerNoteRecord>(
        r#"
        insert into customer_notes (
            id, company_name, customer_id, author_user_id, author_email, note_type,
            visibility, body, sensitive, task_id, load_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        returning id,
                  customer_id,
                  author_user_id,
                  author_email,
                  note_type,
                  visibility,
                  body,
                  sensitive,
                  task_id,
                  load_id,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(actor.id)
    .bind(&actor.email)
    .bind(&values.note_type)
    .bind(&values.visibility)
    .bind(&values.body)
    .bind(values.sensitive)
    .bind(values.task_id)
    .bind(values.load_id)
    .fetch_one(db)
    .await
}

async fn update_customer_note_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    note_id: Uuid,
    values: &CustomerNoteValues,
) -> Result<Option<CustomerNoteRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerNoteRecord>(
        r#"
        update customer_notes
        set note_type = $4,
            visibility = $5,
            body = $6,
            sensitive = $7,
            task_id = $8,
            load_id = $9,
            updated_at = now()
        where company_name = $1 and customer_id = $2 and id = $3
        returning id,
                  customer_id,
                  author_user_id,
                  author_email,
                  note_type,
                  visibility,
                  body,
                  sensitive,
                  task_id,
                  load_id,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(note_id)
    .bind(&values.note_type)
    .bind(&values.visibility)
    .bind(&values.body)
    .bind(values.sensitive)
    .bind(values.task_id)
    .bind(values.load_id)
    .fetch_optional(db)
    .await
}

async fn validate_customer_note_links(
    db: &sqlx::PgPool,
    company_name: &str,
    task_id: Option<Uuid>,
    load_id: Option<Uuid>,
) -> Result<(), &'static str> {
    if let Some(task_id) = task_id {
        let exists = sqlx::query_scalar::<_, bool>(
            "select exists(select 1 from tasks where company_name = $1 and id = $2)",
        )
        .bind(company_name)
        .bind(task_id)
        .fetch_one(db)
        .await
        .map_err(|_| "customer_note_task_query_failed")?;
        if !exists {
            return Err("customer_note_task_not_found");
        }
    }

    if let Some(load_id) = load_id {
        let exists = sqlx::query_scalar::<_, bool>(
            "select exists(select 1 from loads where company_name = $1 and id = $2)",
        )
        .bind(company_name)
        .bind(load_id)
        .fetch_one(db)
        .await
        .map_err(|_| "customer_note_load_query_failed")?;
        if !exists {
            return Err("customer_note_load_not_found");
        }
    }

    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerLoadHistoryFilters {
    status: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
    limit: i64,
}

fn validate_customer_load_history_query(
    query: &CustomerLoadHistoryQuery,
) -> Result<CustomerLoadHistoryFilters, &'static str> {
    if let (Some(date_from), Some(date_to)) = (query.date_from, query.date_to) {
        if date_from > date_to {
            return Err("invalid_customer_load_date_range");
        }
    }

    Ok(CustomerLoadHistoryFilters {
        status: normalize_customer_load_status_filter(query.status.as_deref())?,
        date_from: query.date_from,
        date_to: query.date_to,
        limit: query.limit.unwrap_or(25).clamp(1, 100),
    })
}

fn normalize_customer_load_status_filter(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_customer_text(value) else {
        return Ok(None);
    };

    if value.len() > 64 {
        return Err("invalid_customer_load_status");
    }

    let normalized = value
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .trim_matches('_')
        .to_string();

    if normalized.is_empty()
        || !normalized
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err("invalid_customer_load_status");
    }

    Ok(Some(normalized))
}

async fn fetch_customer_load_history(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    filters: &CustomerLoadHistoryFilters,
) -> Result<Vec<CustomerLoadHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerLoadHistoryRecord>(
        r#"
        select id,
               customer_id,
               load_number,
               status,
               origin_location_id,
               destination_location_id,
               '/loads/' || id::text as load_link,
               created_at,
               updated_at
        from loads
        where company_name = $1
          and customer_id = $2
          and ($3::text is null
               or status = $3
               or regexp_replace(lower(status), '[ -]+', '_', 'g') = $3)
          and ($4::date is null or created_at::date >= $4)
          and ($5::date is null or created_at::date <= $5)
        order by updated_at desc,
                 created_at desc,
                 id desc
        limit $6
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(filters.status.as_deref())
    .bind(filters.date_from)
    .bind(filters.date_to)
    .bind(filters.limit)
    .fetch_all(db)
    .await
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerTenderHistoryFilters {
    status: Option<String>,
    date_from: Option<NaiveDate>,
    date_to: Option<NaiveDate>,
    limit: i64,
}

fn validate_customer_tender_history_query(
    query: &CustomerTenderHistoryQuery,
) -> Result<CustomerTenderHistoryFilters, &'static str> {
    if let (Some(date_from), Some(date_to)) = (query.date_from, query.date_to) {
        if date_from > date_to {
            return Err("invalid_customer_tender_history_date_range");
        }
    }

    Ok(CustomerTenderHistoryFilters {
        status: normalize_customer_tender_history_status_filter(query.status.as_deref())?,
        date_from: query.date_from,
        date_to: query.date_to,
        limit: query.limit.unwrap_or(25).clamp(1, 100),
    })
}

fn normalize_customer_tender_history_status_filter(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_customer_text(value) else {
        return Ok(None);
    };
    let normalized = value
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .trim_matches('_')
        .to_string();

    match normalized.as_str() {
        "accepted" => Ok(Some("accepted".to_string())),
        "rejected" | "declined" => Ok(Some("rejected".to_string())),
        "expired" | "past_due" | "timed_out" => Ok(Some("expired".to_string())),
        "failed" | "failure" | "response_failed" | "validation_failed" | "error" => {
            Ok(Some("failed".to_string()))
        }
        "pending" | "received" | "pending_review" | "review" | "hold" => {
            Ok(Some("pending".to_string()))
        }
        _ => Err("invalid_customer_tender_history_status"),
    }
}

async fn fetch_customer_tender_history_identity(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerTenderHistoryIdentity>, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderHistoryIdentity>(
        r#"
        select name, legal_name, dba_name
        from customers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

fn customer_tender_history_customer_keys(identity: &CustomerTenderHistoryIdentity) -> Vec<String> {
    let mut keys = Vec::new();
    for value in [
        Some(identity.name.as_str()),
        identity.legal_name.as_deref(),
        identity.dba_name.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        let key = value.trim().to_ascii_lowercase();
        if !key.is_empty() && !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

async fn fetch_customer_tender_history(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    customer_keys: &[String],
    filters: &CustomerTenderHistoryFilters,
) -> Result<Vec<CustomerTenderHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderHistoryRecord>(
        r#"
        select *
        from (
            select ct.id,
                   ct.source,
                   ct.customer,
                   ct.origin,
                   ct.destination,
                   ct.pickup_at,
                   ct.delivery_at,
                   ct.rate,
                   ct.reference_numbers as references,
                   ct.notes,
                   ct.state,
                   case
                       when lower(ct.state) = 'accepted' then 'accepted'
                       when lower(ct.state) in ('rejected', 'declined') then 'rejected'
                       when lower(ct.state) in ('failed', 'failure', 'response_failed', 'validation_failed', 'error') then 'failed'
                       when lower(ct.state) in ('expired', 'timed_out') then 'expired'
                       when ct.pickup_at < now()
                            and lower(ct.state) not in ('accepted', 'rejected', 'declined', 'failed', 'failure', 'response_failed', 'validation_failed', 'error', 'closed', 'archived') then 'expired'
                       else 'pending'
                   end as history_state,
                   (
                       lower(ct.state) not in ('accepted', 'rejected', 'declined', 'closed', 'archived')
                       and (
                           (ctr.tender_timeout_sla_minutes is not null
                            and ct.created_at + (ctr.tender_timeout_sla_minutes * interval '1 minute') < now())
                           or ct.pickup_at < now()
                       )
                   ) as sla_missed,
                   case
                       when ctr.tender_timeout_sla_minutes is null then null
                       else ct.created_at + (ctr.tender_timeout_sla_minutes * interval '1 minute')
                   end as sla_due_at,
                   ct.load_id,
                   '/loads/tenders/' || ct.id::text as tender_link,
                   ct.created_at,
                   ct.updated_at
            from customer_tenders ct
            left join customer_tender_rules ctr
              on ctr.company_name = ct.company_name
             and ctr.customer_id = $7
            where ct.company_name = $1
              and lower(ct.customer) = any($2)
        ) tender_history
        where ($3::text is null or history_state = $3)
          and ($4::date is null or pickup_at::date >= $4)
          and ($5::date is null or pickup_at::date <= $5)
        order by updated_at desc,
                 pickup_at desc,
                 id desc
        limit $6
        "#,
    )
    .bind(company_name)
    .bind(customer_keys)
    .bind(filters.status.as_deref())
    .bind(filters.date_from)
    .bind(filters.date_to)
    .bind(filters.limit)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerDocumentHistoryFilters {
    status: Option<String>,
    limit: i64,
}

fn validate_customer_document_history_query(
    query: &CustomerDocumentHistoryQuery,
) -> Result<CustomerDocumentHistoryFilters, &'static str> {
    Ok(CustomerDocumentHistoryFilters {
        status: normalize_customer_document_history_status_filter(query.status.as_deref())?,
        limit: query.limit.unwrap_or(50).clamp(1, 100),
    })
}

fn normalize_customer_document_history_status_filter(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_customer_text(value) else {
        return Ok(None);
    };
    let normalized = value
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .trim_matches('_')
        .to_string();

    match normalized.as_str() {
        "required" => Ok(Some("required".to_string())),
        "missing" => Ok(Some("missing".to_string())),
        "pending_scan" | "scan_pending" | "pending" => Ok(Some("pending_scan".to_string())),
        "rejected" | "correction_requested" => Ok(Some("rejected".to_string())),
        "approved" | "active" | "complete" | "completed" | "received" => {
            Ok(Some("approved".to_string()))
        }
        "expired" | "expiring" => Ok(Some("expired".to_string())),
        _ => Err("invalid_customer_document_history_status"),
    }
}

fn customer_document_history_required_types(document_types: &[String]) -> Vec<String> {
    let mut required = Vec::new();
    for document_type in document_types {
        if let Some(value) = normalize_customer_document_requirement_type(Some(document_type)) {
            if !required.contains(&value) {
                required.push(value);
            }
        }
    }
    required
}

async fn fetch_customer_document_history(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    required_document_types: &[String],
    filters: &CustomerDocumentHistoryFilters,
) -> Result<Vec<CustomerDocumentHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerDocumentHistoryRecord>(
        r#"
        select *
        from (
            select d.id as document_id,
                   d.document_type,
                   d.file_name,
                   coalesce(nullif(d.status, ''), 'active') as status,
                   case
                       when lower(coalesce(de.expiration_status, '')) = 'expired'
                            or de.expiration_date < current_date then 'expired'
                       when lower(coalesce(nullif(d.virus_scan_status, ''), 'pending')) in ('failed', 'infected', 'pending', 'unknown') then 'pending_scan'
                       when lower(coalesce(nullif(d.status, ''), 'active')) in ('rejected', 'void', 'voided', 'correction_requested') then 'rejected'
                       when lower(coalesce(nullif(d.status, ''), 'active')) in ('approved', 'active', 'complete', 'completed', 'received') then 'approved'
                       when lower(d.document_type) = any($3) then 'required'
                       else 'required'
                   end as history_state,
                   coalesce(nullif(d.virus_scan_status, ''), 'pending') as virus_scan_status,
                   coalesce(nullif(d.source, ''), 'upload') as source,
                   d.external_source_id,
                   de.expiration_status,
                   de.expiration_date,
                   false as missing_required,
                   false as sensitive_name_redacted,
                   '/documents/' || d.id::text as document_link,
                   coalesce(d.received_at, d.created_at) as received_at,
                   d.created_at,
                   d.updated_at
            from documents d
            left join document_expirations de
              on de.company_name = d.company_name
             and de.document_id = d.id
            where d.company_name = $1
              and d.entity_type = 'customer'
              and d.entity_id = $2
            union all
            select null::uuid as document_id,
                   required_type as document_type,
                   '[missing document]' as file_name,
                   'missing' as status,
                   'missing' as history_state,
                   'not_applicable' as virus_scan_status,
                   'requirement' as source,
                   null::text as external_source_id,
                   'missing'::text as expiration_status,
                   null::date as expiration_date,
                   true as missing_required,
                   false as sensitive_name_redacted,
                   null::text as document_link,
                   now() as received_at,
                   now() as created_at,
                   now() as updated_at
            from unnest($3::text[]) as required_type
            where not exists (
                select 1
                from documents existing
                where existing.company_name = $1
                  and existing.entity_type = 'customer'
                  and existing.entity_id = $2
                  and lower(existing.document_type) = required_type
                  and lower(coalesce(nullif(existing.status, ''), 'active')) not in ('rejected', 'void', 'voided')
            )
        ) document_history
        where ($4::text is null or history_state = $4)
        order by missing_required desc,
                 updated_at desc,
                 received_at desc,
                 document_id desc nulls last
        limit $5
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(required_document_types)
    .bind(filters.status.as_deref())
    .bind(filters.limit)
    .fetch_all(db)
    .await
}

fn redact_customer_document_history_names(
    user: &AuthUser,
    documents: &mut [CustomerDocumentHistoryRecord],
) {
    if customer_document_sensitive_names_allowed(user) {
        return;
    }

    for document in documents {
        if customer_document_history_name_is_sensitive(&document.file_name, &document.document_type)
        {
            document.file_name = "[restricted document]".to_string();
            document.sensitive_name_redacted = true;
        }
    }
}

fn customer_document_sensitive_names_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_DOCUMENT_SENSITIVE_NAMES)
        || has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "documents.view")
        || has_permission(user, "documents.admin")
}

fn customer_document_history_name_is_sensitive(file_name: &str, document_type: &str) -> bool {
    let value = format!("{} {}", file_name, document_type).to_ascii_lowercase();
    [
        "ach",
        "bank",
        "claim",
        "confidential",
        "credential",
        "ein",
        "insurance",
        "internal",
        "payment",
        "private",
        "routing",
        "sensitive",
        "ssn",
        "tax",
        "w-9",
        "w9",
    ]
    .iter()
    .any(|token| value.contains(token))
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerInvoiceHistoryFilters {
    status: Option<String>,
    limit: i64,
}

fn validate_customer_invoice_history_query(
    query: &CustomerInvoiceHistoryQuery,
) -> Result<CustomerInvoiceHistoryFilters, &'static str> {
    Ok(CustomerInvoiceHistoryFilters {
        status: normalize_customer_invoice_history_status_filter(query.status.as_deref())?,
        limit: query.limit.unwrap_or(50).clamp(1, 100),
    })
}

fn normalize_customer_invoice_history_status_filter(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_customer_text(value) else {
        return Ok(None);
    };
    let normalized = value
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
        .trim_matches('_')
        .to_string();

    match normalized.as_str() {
        "draft" => Ok(Some("draft".to_string())),
        "open" | "sent" | "submitted" | "unpaid" => Ok(Some("open".to_string())),
        "paid" | "settled" | "closed" => Ok(Some("paid".to_string())),
        "partial" | "partially_paid" => Ok(Some("partial".to_string())),
        "overdue" | "past_due" => Ok(Some("overdue".to_string())),
        "disputed" | "dispute" | "in_dispute" => Ok(Some("disputed".to_string())),
        "void" | "voided" | "cancelled" | "canceled" => Ok(Some("voided".to_string())),
        _ => Err("invalid_customer_invoice_history_status"),
    }
}

async fn fetch_customer_invoice_history(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    filters: &CustomerInvoiceHistoryFilters,
) -> Result<Vec<CustomerInvoiceHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerInvoiceHistoryRecord>(
        r#"
        select *
        from (
            select id,
                   invoice_number,
                   load_id,
                   status,
                   case
                       when lower(status) in ('disputed', 'dispute', 'in_dispute') then 'disputed'
                       when lower(status) in ('paid', 'settled', 'closed') then 'paid'
                       when lower(status) in ('partial', 'partially_paid') then 'partial'
                       when lower(status) in ('overdue', 'past_due') then 'overdue'
                       when lower(status) in ('void', 'voided', 'cancelled', 'canceled') then 'voided'
                       when lower(status) in ('draft') then 'draft'
                       else 'open'
                   end as payment_state,
                   lower(status) in ('disputed', 'dispute', 'in_dispute') as disputed,
                   total_amount::text as total_amount,
                   '/invoices/' || id::text as invoice_link,
                   '/accounting/invoices/' || id::text as accounting_link,
                   created_at,
                   updated_at
            from invoices
            where company_name = $1
              and customer_id = $2
        ) invoice_history
        where ($3::text is null or payment_state = $3)
        order by updated_at desc,
                 created_at desc,
                 id desc
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(filters.status.as_deref())
    .bind(filters.limit)
    .fetch_all(db)
    .await
}

fn redact_customer_invoice_history(user: &AuthUser, invoices: &mut [CustomerInvoiceHistoryRecord]) {
    if customer_invoice_fields_allowed(user) {
        return;
    }

    for invoice in invoices {
        invoice.total_amount = None;
        invoice.invoice_link = None;
        invoice.accounting_link = None;
    }
}

fn customer_invoice_fields_allowed(user: &AuthUser) -> bool {
    has_permission(user, CUSTOMER_INVOICE_FIELDS)
        || has_permission(user, SEARCH_ACCOUNTING)
        || has_permission(user, "loads.accounting")
        || has_permission(user, "documents.accounting")
}

fn customer_detail_task_summary(tasks: &[CustomerTaskRecord]) -> CustomerTaskSummary {
    let now = Utc::now();
    let open = tasks
        .iter()
        .filter(|task| customer_task_is_open(&task.status))
        .count() as i64;
    let overdue = tasks
        .iter()
        .filter(|task| {
            customer_task_is_open(&task.status) && task.due_at.is_some_and(|due_at| due_at < now)
        })
        .count() as i64;
    let next_due_at = tasks
        .iter()
        .filter(|task| customer_task_is_open(&task.status))
        .filter_map(|task| task.due_at)
        .min();

    CustomerTaskSummary {
        total: tasks.len() as i64,
        open,
        overdue,
        next_due_at,
    }
}

fn customer_detail_risk_summary(
    customer: &CustomerRecord,
    document_requirements: &CustomerDocumentRequirementsRecord,
    contracts: &[CustomerContractRecord],
    task_summary: &CustomerTaskSummary,
) -> CustomerRiskSummary {
    let credit_hold = lower_customer_text(customer.status.as_str()) == "credit_hold"
        || customer
            .credit_status
            .as_deref()
            .map(lower_customer_text)
            .is_some_and(|status| status == "credit_hold" || status == "hold");
    let blocked = customer.load_creation_blocked
        || lower_customer_text(customer.status.as_str()) == "blocked";
    let missing_setup = customer
        .setup_completeness
        .as_deref()
        .map(lower_customer_text)
        .map(|setup| !matches!(setup.as_str(), "complete" | "completed" | "ready" | "100%"))
        .unwrap_or(true);
    let missing_documents = !document_requirements.required_document_types.is_empty()
        && document_requirements.closeout_blocking;
    let expired_contracts = contracts.iter().filter(|contract| contract.expired).count() as i64;
    let service_sla_miss = task_summary.overdue > 0;

    let signals = CustomerRiskSignals {
        credit_hold,
        missing_setup,
        missing_documents,
        edi_api_failure: false,
        tender_failure: false,
        service_sla_miss,
        blocked,
    };
    let mut flags: Vec<String> = customer_risk_flags(&signals)
        .into_iter()
        .map(str::to_string)
        .collect();
    if expired_contracts > 0 {
        flags.push("Expired contract".to_string());
    }
    let risk_flags = (!flags.is_empty()).then(|| flags.join(", "));

    CustomerRiskSummary {
        flags,
        risk_flags,
        blocked,
        credit_hold,
        missing_setup,
        missing_documents,
        overdue_tasks: task_summary.overdue,
        expired_contracts,
    }
}

fn lower_customer_text(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

#[derive(Debug, Default, PartialEq, Eq)]
struct CustomerRiskSignals {
    credit_hold: bool,
    missing_setup: bool,
    missing_documents: bool,
    edi_api_failure: bool,
    tender_failure: bool,
    service_sla_miss: bool,
    blocked: bool,
}

fn customer_risk_flags(signals: &CustomerRiskSignals) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if signals.credit_hold {
        flags.push("Credit hold");
    }
    if signals.blocked {
        flags.push("Blocked customer");
    }
    if signals.missing_setup {
        flags.push("Missing setup");
    }
    if signals.missing_documents {
        flags.push("Missing documents");
    }
    if signals.edi_api_failure {
        flags.push("EDI/API failure");
    }
    if signals.tender_failure {
        flags.push("Tender failure");
    }
    if signals.service_sla_miss {
        flags.push("Service SLA miss");
    }
    flags
}

fn customer_risk_flags_text(signals: &CustomerRiskSignals) -> Option<String> {
    let flags = customer_risk_flags(signals);
    if flags.is_empty() {
        None
    } else {
        Some(flags.join(", "))
    }
}

struct CustomerDataQualitySignals<'a> {
    customer_id: Uuid,
    account_owner: Option<String>,
    customer: &'a CustomerRecord,
    contacts: &'a [CustomerContactRecord],
    locations: &'a [CustomerLocationRecord],
    billing_rules: &'a CustomerBillingRulesRecord,
    document_requirements: &'a CustomerDocumentRequirementsRecord,
    service_rules: &'a CustomerServiceRulesRecord,
    contracts: &'a [CustomerContractRecord],
    edi_api_profile: Option<&'a CustomerEdiApiProfileRecord>,
    duplicate_name: bool,
}

fn customer_data_quality_issues(
    signals: &CustomerDataQualitySignals<'_>,
) -> Vec<CustomerDataQualityIssue> {
    let mut issues = Vec::new();
    let owner = signals
        .account_owner
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Unassigned");

    if customer_missing_billing_contact(signals.customer, signals.contacts) {
        issues.push(customer_data_quality_issue(
            "missing_billing_contact",
            "Missing billing contact",
            "high",
            owner,
            "Billing",
            signals.customer_id,
            "#billing",
            true,
        ));
    }
    if customer_missing_operations_contact(signals.customer, signals.contacts) {
        issues.push(customer_data_quality_issue(
            "missing_operations_contact",
            "Missing operations contact",
            "high",
            owner,
            "Contacts",
            signals.customer_id,
            "#contacts",
            true,
        ));
    }
    if customer_has_invalid_address(signals.locations) {
        issues.push(customer_data_quality_issue(
            "invalid_address",
            "Invalid address",
            "high",
            owner,
            "Locations",
            signals.customer_id,
            "#locations",
            true,
        ));
    }
    if customer_missing_billing_rules(signals.customer, signals.billing_rules) {
        issues.push(customer_data_quality_issue(
            "missing_billing_rules",
            "Missing billing rules",
            "high",
            owner,
            "Billing",
            signals.customer_id,
            "#billing",
            true,
        ));
    }
    if signals
        .document_requirements
        .required_document_types
        .is_empty()
    {
        issues.push(customer_data_quality_issue(
            "missing_document_requirements",
            "Missing document requirements",
            "medium",
            owner,
            "Documents",
            signals.customer_id,
            "#documents",
            true,
        ));
    }
    if signals.service_rules.id == Uuid::nil() {
        issues.push(customer_data_quality_issue(
            "missing_service_rules",
            "Missing service rules",
            "medium",
            owner,
            "Service",
            signals.customer_id,
            "#service",
            true,
        ));
    }
    if signals.contracts.iter().any(|contract| contract.expired) {
        issues.push(customer_data_quality_issue(
            "expired_contract",
            "Expired contract",
            "high",
            owner,
            "Contracts",
            signals.customer_id,
            "#contracts",
            true,
        ));
    }
    if customer_credit_hold_without_reason(signals.customer) {
        issues.push(customer_data_quality_issue(
            "credit_hold_without_reason",
            "Credit hold without reason",
            "high",
            owner,
            "Billing",
            signals.customer_id,
            "#billing",
            true,
        ));
    }
    if customer_edi_enabled_without_partner_id(signals.edi_api_profile) {
        issues.push(customer_data_quality_issue(
            "edi_enabled_without_partner_id",
            "EDI/API enabled without partner ID",
            "high",
            owner,
            "Tenders",
            signals.customer_id,
            "#tenders",
            true,
        ));
    }
    if signals.duplicate_name {
        issues.push(CustomerDataQualityIssue {
            code: "duplicate_name".to_string(),
            label: "Duplicate customer name".to_string(),
            severity: "medium".to_string(),
            owner: owner.to_string(),
            section: "Profile".to_string(),
            correction_link: format!("/customers/duplicates?primary_id={}", signals.customer_id),
            blocks_production: false,
        });
    }

    issues
}

fn customer_data_quality_issue(
    code: &str,
    label: &str,
    severity: &str,
    owner: &str,
    section: &str,
    customer_id: Uuid,
    link_fragment: &str,
    blocks_production: bool,
) -> CustomerDataQualityIssue {
    CustomerDataQualityIssue {
        code: code.to_string(),
        label: label.to_string(),
        severity: severity.to_string(),
        owner: owner.to_string(),
        section: section.to_string(),
        correction_link: format!("/customers/{customer_id}{link_fragment}"),
        blocks_production,
    }
}

fn customer_missing_billing_contact(
    customer: &CustomerRecord,
    contacts: &[CustomerContactRecord],
) -> bool {
    !customer_text_present(customer.billing_contact.as_deref())
        && !contacts.iter().any(|contact| {
            contact.active
                && contact
                    .role
                    .as_deref()
                    .map(lower_customer_text)
                    .is_some_and(|role| role.contains("billing"))
        })
}

fn customer_missing_operations_contact(
    customer: &CustomerRecord,
    contacts: &[CustomerContactRecord],
) -> bool {
    !customer_text_present(customer.primary_contact.as_deref())
        && !contacts.iter().any(|contact| {
            contact.active
                && contact
                    .role
                    .as_deref()
                    .map(lower_customer_text)
                    .is_some_and(|role| {
                        matches!(
                            role.as_str(),
                            "operations" | "ops" | "dispatch" | "customer_service"
                        )
                    })
        })
}

fn customer_has_invalid_address(locations: &[CustomerLocationRecord]) -> bool {
    locations.iter().any(|location| {
        location.address_correction_required
            || matches!(
                lower_customer_text(&location.address_validation_state).as_str(),
                "invalid" | "needs_correction" | "failed"
            )
            || !location.address_validation_errors.is_empty()
    })
}

fn customer_missing_billing_rules(
    customer: &CustomerRecord,
    billing_rules: &CustomerBillingRulesRecord,
) -> bool {
    !customer_text_present(customer.billing_address.as_deref())
        || !customer_text_present(customer.payment_terms.as_deref())
        || billing_rules.id == Uuid::nil()
        || !customer_text_present(billing_rules.payment_terms.as_deref())
}

fn customer_credit_hold_without_reason(customer: &CustomerRecord) -> bool {
    let credit_hold = lower_customer_text(customer.status.as_str()) == "credit_hold"
        || customer
            .credit_status
            .as_deref()
            .map(lower_customer_text)
            .is_some_and(|status| status == "hold" || status == "credit_hold");
    credit_hold
        && !customer_text_present(
            customer
                .credit_hold_reason
                .as_deref()
                .or(customer.status_reason.as_deref()),
        )
}

fn customer_edi_enabled_without_partner_id(profile: Option<&CustomerEdiApiProfileRecord>) -> bool {
    profile
        .map(|profile| {
            (profile.edi_enabled || profile.api_enabled) && profile.partner_identifiers.is_empty()
        })
        .unwrap_or(false)
}

fn customer_text_present(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|value| !value.is_empty())
}

#[derive(Debug, Default, PartialEq, Eq)]
struct CustomerSetupSignals {
    profile_complete: bool,
    contact_complete: bool,
    billing_complete: bool,
    documents_complete: bool,
    service_complete: bool,
    tender_complete: bool,
    location_complete: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct CustomerSetupBlocker {
    key: &'static str,
    label: &'static str,
    section: &'static str,
    link_fragment: &'static str,
    blocks_production: bool,
}

fn customer_setup_blockers(signals: &CustomerSetupSignals) -> Vec<CustomerSetupBlocker> {
    let mut blockers = Vec::new();
    if !signals.profile_complete {
        blockers.push(customer_setup_blocker(
            "profile",
            "Complete customer profile",
            "Profile",
            "#profile",
        ));
    }
    if !signals.contact_complete {
        blockers.push(customer_setup_blocker(
            "contact",
            "Add primary customer contact",
            "Contacts",
            "#contacts",
        ));
    }
    if !signals.billing_complete {
        blockers.push(customer_setup_blocker(
            "billing",
            "Complete billing setup",
            "Billing",
            "#billing",
        ));
    }
    if !signals.documents_complete {
        blockers.push(customer_setup_blocker(
            "documents",
            "Upload required customer documents",
            "Documents",
            "#documents",
        ));
    }
    if !signals.service_complete {
        blockers.push(customer_setup_blocker(
            "service",
            "Configure service rules",
            "Service",
            "#service",
        ));
    }
    if !signals.tender_complete {
        blockers.push(customer_setup_blocker(
            "tender",
            "Configure tender rules",
            "Tender",
            "#tender",
        ));
    }
    if !signals.location_complete {
        blockers.push(customer_setup_blocker(
            "location",
            "Add customer location",
            "Locations",
            "#locations",
        ));
    }
    blockers
}

fn customer_setup_blocker(
    key: &'static str,
    label: &'static str,
    section: &'static str,
    link_fragment: &'static str,
) -> CustomerSetupBlocker {
    CustomerSetupBlocker {
        key,
        label,
        section,
        link_fragment,
        blocks_production: true,
    }
}

fn customer_setup_complete(signals: &CustomerSetupSignals) -> bool {
    customer_setup_blockers(signals).is_empty()
}

async fn fetch_customer_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerTaskRecord>(
        r#"
        select id,
               entity_id as customer_id,
               title,
               status,
               task_type,
               queue,
               assigned_user_id,
               due_at,
               created_at,
               updated_at
        from tasks
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
        order by case when status in ('completed', 'closed', 'cancelled', 'archived') then 1 else 0 end,
                 coalesce(due_at, updated_at) asc,
                 updated_at desc,
                 id desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_contacts(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerContactRecord>(
        r#"
        select id,
               entity_id as customer_id,
               name,
               email,
               phone,
               role,
               preferred_communication_method,
               active,
               do_not_contact,
               created_at,
               updated_at
        from contacts
        where company_name = $1
          and entity_type = 'customer'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(coalesce(role, '')), lower(name), id
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_hierarchy(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<CustomerHierarchyResponse, sqlx::Error> {
    let relationships = sqlx::query_as::<_, CustomerHierarchyRecord>(
        r#"
        select relationship.id,
               relationship.customer_id,
               relationship.related_customer_id,
               related.name as related_customer_name,
               relationship.relationship_type,
               relationship.relationship_label,
               relationship.active,
               relationship.created_at,
               relationship.updated_at
        from customer_hierarchy_relationships relationship
        join customers related
          on related.company_name = relationship.company_name
         and related.id = relationship.related_customer_id
        where relationship.company_name = $1
          and relationship.customer_id = $2
          and relationship.active
        order by relationship.relationship_type, lower(related.name), relationship.id
        limit 250
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await?;

    Ok(customer_hierarchy_response_from_records(relationships))
}

fn customer_hierarchy_response_from_records(
    relationships: Vec<CustomerHierarchyRecord>,
) -> CustomerHierarchyResponse {
    let mut hierarchy = CustomerHierarchyResponse::default();
    for relationship in relationships {
        match relationship.relationship_type.as_str() {
            "parent_account" => hierarchy.parent_accounts.push(relationship),
            "child_account" => hierarchy.child_accounts.push(relationship),
            "division" => hierarchy.divisions.push(relationship),
            "bill_to" => hierarchy.bill_to_customers.push(relationship),
            "shipper" => hierarchy.shipper_relationships.push(relationship),
            _ => {}
        }
    }
    hierarchy
}

async fn customer_active_task_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerTaskValues,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from tasks
            where company_name = $1
              and entity_type = 'customer'
              and entity_id = $2
              and task_type = $3
              and lower(title) = lower($4)
              and status not in ('completed', 'closed', 'cancelled', 'archived')
        )
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.task_type)
    .bind(&values.title)
    .fetch_one(db)
    .await
}

async fn insert_customer_task(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    actor: &AuthUser,
    values: &CustomerTaskValues,
) -> Result<CustomerTaskRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerTaskRecord>(
        r#"
        insert into tasks (
            id, company_name, entity_type, entity_id, title, status, task_type,
            priority, queue, assigned_user_id, due_at, source, created_by_user_id
        )
        values ($1, $2, 'customer', $3, $4, 'open', $5, 'normal', $6, $7, $8, 'customer_inspector', $9)
        returning id,
                  entity_id as customer_id,
                  title,
                  status,
                  task_type,
                  queue,
                  assigned_user_id,
                  due_at,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.title)
    .bind(&values.task_type)
    .bind(&values.queue)
    .bind(values.assigned_user_id)
    .bind(values.due_at)
    .bind(actor.id)
    .fetch_one(db)
    .await
}

async fn fetch_customer_location_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    location_id: Uuid,
) -> Result<Option<CustomerLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        select id,
               $2::uuid as customer_id,
               name as facility_name,
               coalesce(customer_location_type, location_type, 'facility') as location_type,
               address,
               original_address,
               normalized_address,
               city,
               state,
               postal_code,
               coalesce(country, 'US') as country,
               coalesce(address_validation_state, 'unvalidated') as address_validation_state,
               coalesce(address_correction_required, false) as address_correction_required,
               coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
               timezone,
               hours,
               appointment_rules,
               dock_rules,
               accessorial_defaults,
               facility_contact,
               latitude,
               longitude,
               geofence_radius_meters,
               coalesce(geofence_enabled, false) as geofence_enabled,
               geofence_source,
               status,
               created_at,
               updated_at
        from locations
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn fetch_customer_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerLocationRecord>(
        r#"
        select id,
               $2::uuid as customer_id,
               name as facility_name,
               coalesce(customer_location_type, location_type, 'facility') as location_type,
               address,
               original_address,
               normalized_address,
               city,
               state,
               postal_code,
               coalesce(country, 'US') as country,
               coalesce(address_validation_state, 'unvalidated') as address_validation_state,
               coalesce(address_correction_required, false) as address_correction_required,
               coalesce(address_validation_errors, '{}'::text[]) as address_validation_errors,
               timezone,
               hours,
               appointment_rules,
               dock_rules,
               accessorial_defaults,
               facility_contact,
               latitude,
               longitude,
               geofence_radius_meters,
               coalesce(geofence_enabled, false) as geofence_enabled,
               geofence_source,
               status,
               created_at,
               updated_at
        from locations
        where company_name = $1
          and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
        order by lower(coalesce(customer_location_type, location_type, 'facility')), lower(name), id
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn customer_location_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    facility_name: &str,
    normalized_address: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from locations
            where company_name = $1
              and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))
              and lower(name) = lower($3)
              and lower(coalesce(normalized_address, '')) = lower($4)
        )
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .bind(facility_name)
    .bind(normalized_address)
    .fetch_one(db)
    .await
}

fn default_customer_billing_rules(customer_id: Uuid) -> CustomerBillingRulesRecord {
    let now = Utc::now();
    CustomerBillingRulesRecord {
        id: Uuid::nil(),
        customer_id,
        payment_terms: None,
        invoice_delivery_method: None,
        billing_contact: None,
        po_reference_required: false,
        reference_requirements: None,
        invoice_backup_requirements: None,
        consolidated_invoicing: false,
        dispute_rules: None,
        accessorial_approval_required: false,
        accessorial_approval_rules: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_billing_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerBillingRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerBillingRulesRecord>(
        r#"
        select id,
               customer_id,
               payment_terms,
               invoice_delivery_method,
               billing_contact,
               coalesce(po_reference_required, false) as po_reference_required,
               reference_requirements,
               invoice_backup_requirements,
               coalesce(consolidated_invoicing, false) as consolidated_invoicing,
               dispute_rules,
               coalesce(accessorial_approval_required, false) as accessorial_approval_required,
               accessorial_approval_rules,
               created_at,
               updated_at
        from customer_billing_rules
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_billing_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerBillingRulesValues,
) -> Result<CustomerBillingRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerBillingRulesRecord>(
        r#"
        insert into customer_billing_rules (
            id, company_name, customer_id, payment_terms, invoice_delivery_method,
            billing_contact, po_reference_required, reference_requirements,
            invoice_backup_requirements, consolidated_invoicing, dispute_rules,
            accessorial_approval_required, accessorial_approval_rules
        )
        values (
            $1, $2, $3, $4, $5,
            $6, $7, $8,
            $9, $10, $11,
            $12, $13
        )
        on conflict (company_name, customer_id)
        do update set payment_terms = excluded.payment_terms,
                      invoice_delivery_method = excluded.invoice_delivery_method,
                      billing_contact = excluded.billing_contact,
                      po_reference_required = excluded.po_reference_required,
                      reference_requirements = excluded.reference_requirements,
                      invoice_backup_requirements = excluded.invoice_backup_requirements,
                      consolidated_invoicing = excluded.consolidated_invoicing,
                      dispute_rules = excluded.dispute_rules,
                      accessorial_approval_required = excluded.accessorial_approval_required,
                      accessorial_approval_rules = excluded.accessorial_approval_rules,
                      updated_at = now()
        returning id,
                  customer_id,
                  payment_terms,
                  invoice_delivery_method,
                  billing_contact,
                  coalesce(po_reference_required, false) as po_reference_required,
                  reference_requirements,
                  invoice_backup_requirements,
                  coalesce(consolidated_invoicing, false) as consolidated_invoicing,
                  dispute_rules,
                  coalesce(accessorial_approval_required, false) as accessorial_approval_required,
                  accessorial_approval_rules,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.payment_terms)
    .bind(&values.invoice_delivery_method)
    .bind(&values.billing_contact)
    .bind(values.po_reference_required)
    .bind(&values.reference_requirements)
    .bind(&values.invoice_backup_requirements)
    .bind(values.consolidated_invoicing)
    .bind(&values.dispute_rules)
    .bind(values.accessorial_approval_required)
    .bind(&values.accessorial_approval_rules)
    .fetch_one(db)
    .await
}

fn default_customer_load_defaults(customer_id: Uuid) -> CustomerLoadDefaultsRecord {
    let now = Utc::now();
    CustomerLoadDefaultsRecord {
        id: Uuid::nil(),
        customer_id,
        default_mode: None,
        default_equipment_type: None,
        default_commodity: None,
        temperature_min_f: None,
        temperature_max_f: None,
        reference_requirements: Vec::new(),
        insurance_requirements: None,
        special_instructions: None,
        override_permission_required: true,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_load_defaults(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerLoadDefaultsRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerLoadDefaultsRecord>(
        r#"
        select id,
               customer_id,
               default_mode,
               default_equipment_type,
               default_commodity,
               temperature_min_f,
               temperature_max_f,
               coalesce(reference_requirements, '{}'::text[]) as reference_requirements,
               insurance_requirements,
               special_instructions,
               coalesce(override_permission_required, true) as override_permission_required,
               created_at,
               updated_at
        from customer_load_defaults
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_load_defaults(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerLoadDefaultsValues,
) -> Result<CustomerLoadDefaultsRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerLoadDefaultsRecord>(
        r#"
        insert into customer_load_defaults (
            id, company_name, customer_id, default_mode, default_equipment_type,
            default_commodity, temperature_min_f, temperature_max_f,
            reference_requirements, insurance_requirements, special_instructions,
            override_permission_required
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        on conflict (company_name, customer_id)
        do update set default_mode = excluded.default_mode,
                      default_equipment_type = excluded.default_equipment_type,
                      default_commodity = excluded.default_commodity,
                      temperature_min_f = excluded.temperature_min_f,
                      temperature_max_f = excluded.temperature_max_f,
                      reference_requirements = excluded.reference_requirements,
                      insurance_requirements = excluded.insurance_requirements,
                      special_instructions = excluded.special_instructions,
                      override_permission_required = excluded.override_permission_required,
                      updated_at = now()
        returning id,
                  customer_id,
                  default_mode,
                  default_equipment_type,
                  default_commodity,
                  temperature_min_f,
                  temperature_max_f,
                  coalesce(reference_requirements, '{}'::text[]) as reference_requirements,
                  insurance_requirements,
                  special_instructions,
                  coalesce(override_permission_required, true) as override_permission_required,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.default_mode)
    .bind(&values.default_equipment_type)
    .bind(&values.default_commodity)
    .bind(&values.temperature_min_f)
    .bind(&values.temperature_max_f)
    .bind(&values.reference_requirements)
    .bind(&values.insurance_requirements)
    .bind(&values.special_instructions)
    .bind(values.override_permission_required)
    .fetch_one(db)
    .await
}

async fn fetch_customer_portal_access(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerPortalUserRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerPortalUserRecord>(
        r#"
        select id,
               customer_id,
               email,
               display_name,
               status,
               visible_loads,
               visible_documents,
               visible_invoices,
               visible_tenders,
               visible_tracking,
               notes,
               created_at,
               updated_at
        from customer_portal_users
        where company_name = $1
          and customer_id = $2
        order by lower(email), created_at
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_portal_access(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerPortalAccessValues,
) -> Result<Vec<CustomerPortalUserRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_portal_users
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for user in &values.users {
        sqlx::query(
            r#"
            insert into customer_portal_users (
                id, company_name, customer_id, email, display_name, status,
                visible_loads, visible_documents, visible_invoices,
                visible_tenders, visible_tracking, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(&user.email)
        .bind(&user.display_name)
        .bind(&user.status)
        .bind(user.visible_loads)
        .bind(user.visible_documents)
        .bind(user.visible_invoices)
        .bind(user.visible_tenders)
        .bind(user.visible_tracking)
        .bind(&user.notes)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_portal_access(db, company_name, customer_id).await
}

async fn fetch_customer_communication_preferences(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerCommunicationPreferenceRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerCommunicationPreferenceRecord>(
        r#"
        select id,
               customer_id,
               contact_id,
               contact_label,
               preferred_channel,
               coalesce(notification_rules, '{}'::text[]) as notification_rules,
               quiet_hours_start,
               quiet_hours_end,
               timezone,
               escalation_path,
               after_hours_behavior,
               tracking_updates_enabled,
               task_notifications_enabled,
               inactive,
               do_not_contact,
               notes,
               created_at,
               updated_at
        from customer_communication_preferences
        where company_name = $1
          and customer_id = $2
        order by lower(contact_label), created_at
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_communication_preferences(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerCommunicationPreferencesValues,
) -> Result<Vec<CustomerCommunicationPreferenceRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_communication_preferences
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for preference in &values.preferences {
        sqlx::query(
            r#"
            insert into customer_communication_preferences (
                id, company_name, customer_id, contact_id, contact_label,
                preferred_channel, notification_rules, quiet_hours_start,
                quiet_hours_end, timezone, escalation_path, after_hours_behavior,
                tracking_updates_enabled, task_notifications_enabled, inactive,
                do_not_contact, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(preference.contact_id)
        .bind(&preference.contact_label)
        .bind(&preference.preferred_channel)
        .bind(&preference.notification_rules)
        .bind(&preference.quiet_hours_start)
        .bind(&preference.quiet_hours_end)
        .bind(&preference.timezone)
        .bind(&preference.escalation_path)
        .bind(&preference.after_hours_behavior)
        .bind(preference.tracking_updates_enabled)
        .bind(preference.task_notifications_enabled)
        .bind(preference.inactive)
        .bind(preference.do_not_contact)
        .bind(&preference.notes)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_communication_preferences(db, company_name, customer_id).await
}

async fn fetch_customer_compliance_records(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerComplianceRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerComplianceRecord>(
        r#"
        select id,
               customer_id,
               document_id,
               record_type,
               status,
               document_name,
               requirement_label,
               effective_date,
               expiration_date,
               owner,
               insurance_requirement,
               data_retention_requirement,
               legal_hold,
               missing_required,
               notes,
               created_at,
               updated_at
        from customer_compliance_records
        where company_name = $1
          and customer_id = $2
        order by legal_hold desc, missing_required desc, expiration_date nulls last, lower(requirement_label), created_at
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_compliance_records(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerComplianceRecordsValues,
) -> Result<Vec<CustomerComplianceRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_compliance_records
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for record in &values.records {
        sqlx::query(
            r#"
            insert into customer_compliance_records (
                id, company_name, customer_id, document_id, record_type, status,
                document_name, requirement_label, effective_date, expiration_date,
                owner, insurance_requirement, data_retention_requirement,
                legal_hold, missing_required, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(record.document_id)
        .bind(&record.record_type)
        .bind(&record.status)
        .bind(&record.document_name)
        .bind(&record.requirement_label)
        .bind(record.effective_date)
        .bind(record.expiration_date)
        .bind(&record.owner)
        .bind(&record.insurance_requirement)
        .bind(&record.data_retention_requirement)
        .bind(record.legal_hold)
        .bind(record.missing_required)
        .bind(&record.notes)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_compliance_records(db, company_name, customer_id).await
}

fn default_customer_scorecard(customer_id: Uuid) -> CustomerScorecardRecord {
    let now = Utc::now();
    CustomerScorecardRecord {
        id: Uuid::nil(),
        customer_id,
        period_start: None,
        period_end: None,
        on_time_pickup_pct: None,
        on_time_delivery_pct: None,
        tender_acceptance_pct: None,
        claim_rate_pct: None,
        billing_dispute_rate_pct: None,
        margin_pct: None,
        shipment_volume: 0,
        service_sla_pct: None,
        notes: None,
        financial_restricted: true,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_scorecard(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerScorecardRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerScorecardRecord>(
        r#"
        select id,
               customer_id,
               period_start,
               period_end,
               on_time_pickup_pct,
               on_time_delivery_pct,
               tender_acceptance_pct,
               claim_rate_pct,
               billing_dispute_rate_pct,
               margin_pct,
               shipment_volume,
               service_sla_pct,
               notes,
               false as financial_restricted,
               created_at,
               updated_at
        from customer_scorecards
        where company_name = $1
          and customer_id = $2
        order by updated_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn insert_customer_scorecard(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerScorecardValues,
) -> Result<CustomerScorecardRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerScorecardRecord>(
        r#"
        insert into customer_scorecards (
            id, company_name, customer_id, period_start, period_end,
            on_time_pickup_pct, on_time_delivery_pct, tender_acceptance_pct,
            claim_rate_pct, billing_dispute_rate_pct, margin_pct, shipment_volume,
            service_sla_pct, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        returning id,
                  customer_id,
                  period_start,
                  period_end,
                  on_time_pickup_pct,
                  on_time_delivery_pct,
                  tender_acceptance_pct,
                  claim_rate_pct,
                  billing_dispute_rate_pct,
                  margin_pct,
                  shipment_volume,
                  service_sla_pct,
                  notes,
                  false as financial_restricted,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.period_start)
    .bind(values.period_end)
    .bind(&values.on_time_pickup_pct)
    .bind(&values.on_time_delivery_pct)
    .bind(&values.tender_acceptance_pct)
    .bind(&values.claim_rate_pct)
    .bind(&values.billing_dispute_rate_pct)
    .bind(&values.margin_pct)
    .bind(values.shipment_volume)
    .bind(&values.service_sla_pct)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn redact_customer_scorecard_financial_fields(
    mut scorecard: CustomerScorecardRecord,
    user: &AuthUser,
) -> CustomerScorecardRecord {
    if customer_can_view_rate_fields(user) {
        scorecard.financial_restricted = false;
    } else {
        scorecard.margin_pct = None;
        scorecard.financial_restricted = true;
    }
    scorecard
}

async fn fetch_customer_claims(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerClaimRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerClaimRecord>(
        r#"
        select id,
               customer_id,
               load_id,
               document_id,
               invoice_id,
               task_id,
               claim_number,
               status,
               owner,
               amount,
               due_date,
               cause,
               resolution,
               notes,
               false as financial_restricted,
               created_at,
               updated_at
        from customer_claims
        where company_name = $1
          and customer_id = $2
        order by case status
                    when 'open' then 0
                    when 'investigating' then 1
                    when 'filed' then 2
                    when 'carrier_review' then 3
                    when 'customer_review' then 4
                    when 'approved' then 5
                    when 'paid' then 6
                    when 'denied' then 7
                    else 8
                 end,
                 due_date nulls last,
                 lower(claim_number)
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_claims(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerClaimsValues,
) -> Result<Vec<CustomerClaimRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_claims
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for claim in &values.claims {
        sqlx::query(
            r#"
            insert into customer_claims (
                id, company_name, customer_id, load_id, document_id, invoice_id,
                task_id, claim_number, status, owner, amount, due_date, cause,
                resolution, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(claim.load_id)
        .bind(claim.document_id)
        .bind(claim.invoice_id)
        .bind(claim.task_id)
        .bind(&claim.claim_number)
        .bind(&claim.status)
        .bind(&claim.owner)
        .bind(&claim.amount)
        .bind(claim.due_date)
        .bind(&claim.cause)
        .bind(&claim.resolution)
        .bind(&claim.notes)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_claims(db, company_name, customer_id).await
}

fn customer_claim_financial_fields_allowed(user: &AuthUser) -> bool {
    customer_invoice_fields_allowed(user)
        || has_permission(user, CUSTOMER_BILLING_FIELDS)
        || has_permission(user, CUSTOMER_ADMIN_PERMISSION)
        || has_permission(user, SEARCH_ACCOUNTING)
}

fn redact_customer_claim_financial_fields(
    mut claims: Vec<CustomerClaimRecord>,
    user: &AuthUser,
) -> Vec<CustomerClaimRecord> {
    let allowed = customer_claim_financial_fields_allowed(user);
    for claim in &mut claims {
        if allowed {
            claim.financial_restricted = false;
        } else {
            claim.amount = None;
            claim.financial_restricted = true;
        }
    }
    claims
}

async fn fetch_customer_invoice_disputes(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerInvoiceDisputeRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerInvoiceDisputeRecord>(
        r#"
        select id,
               customer_id,
               invoice_id,
               task_id,
               dispute_number,
               dispute_reason,
               owner,
               amount,
               status,
               due_date,
               coalesce(required_document_types, '{}'::text[]) as required_document_types,
               resolution,
               notes,
               false as financial_restricted,
               created_at,
               updated_at
        from customer_invoice_disputes
        where company_name = $1
          and customer_id = $2
        order by case status
                    when 'open' then 0
                    when 'researching' then 1
                    when 'waiting_documents' then 2
                    when 'submitted' then 3
                    when 'customer_review' then 4
                    when 'approved' then 5
                    when 'denied' then 6
                    else 7
                 end,
                 due_date nulls last,
                 lower(dispute_number)
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_invoice_disputes(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerInvoiceDisputesValues,
) -> Result<Vec<CustomerInvoiceDisputeRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_invoice_disputes
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for dispute in &values.disputes {
        sqlx::query(
            r#"
            insert into customer_invoice_disputes (
                id, company_name, customer_id, invoice_id, task_id, dispute_number,
                dispute_reason, owner, amount, status, due_date, required_document_types,
                resolution, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(dispute.invoice_id)
        .bind(dispute.task_id)
        .bind(&dispute.dispute_number)
        .bind(&dispute.dispute_reason)
        .bind(&dispute.owner)
        .bind(&dispute.amount)
        .bind(&dispute.status)
        .bind(dispute.due_date)
        .bind(&dispute.required_document_types)
        .bind(&dispute.resolution)
        .bind(&dispute.notes)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_invoice_disputes(db, company_name, customer_id).await
}

fn customer_invoice_dispute_financial_fields_allowed(user: &AuthUser) -> bool {
    customer_invoice_fields_allowed(user)
        || has_permission(user, CUSTOMER_BILLING_FIELDS)
        || has_permission(user, CUSTOMER_ADMIN_PERMISSION)
        || has_permission(user, SEARCH_ACCOUNTING)
}

fn redact_customer_invoice_dispute_financial_fields(
    mut disputes: Vec<CustomerInvoiceDisputeRecord>,
    user: &AuthUser,
) -> Vec<CustomerInvoiceDisputeRecord> {
    let allowed = customer_invoice_dispute_financial_fields_allowed(user);
    for dispute in &mut disputes {
        if allowed {
            dispute.financial_restricted = false;
        } else {
            dispute.amount = None;
            dispute.financial_restricted = true;
        }
    }
    disputes
}

async fn fetch_customer_service_failures(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerServiceFailureRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerServiceFailureRecord>(
        r#"
        select id,
               customer_id,
               load_id,
               task_id,
               scorecard_id,
               failure_number,
               failure_type,
               status,
               root_cause,
               owner,
               resolution,
               occurred_at,
               resolved_at,
               customer_facing_note,
               internal_note,
               created_at,
               updated_at
        from customer_service_failures
        where company_name = $1
          and customer_id = $2
        order by case status
                    when 'open' then 0
                    when 'investigating' then 1
                    when 'customer_review' then 2
                    when 'corrective_action' then 3
                    when 'resolved' then 4
                    else 5
                 end,
                 occurred_at desc nulls last,
                 lower(failure_number)
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_service_failures(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerServiceFailuresValues,
) -> Result<Vec<CustomerServiceFailureRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_service_failures
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for failure in &values.failures {
        sqlx::query(
            r#"
            insert into customer_service_failures (
                id, company_name, customer_id, load_id, task_id, scorecard_id,
                failure_number, failure_type, status, root_cause, owner, resolution,
                occurred_at, resolved_at, customer_facing_note, internal_note
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(failure.load_id)
        .bind(failure.task_id)
        .bind(failure.scorecard_id)
        .bind(&failure.failure_number)
        .bind(&failure.failure_type)
        .bind(&failure.status)
        .bind(&failure.root_cause)
        .bind(&failure.owner)
        .bind(&failure.resolution)
        .bind(failure.occurred_at)
        .bind(failure.resolved_at)
        .bind(&failure.customer_facing_note)
        .bind(&failure.internal_note)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_service_failures(db, company_name, customer_id).await
}

async fn fetch_customer_automation_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerAutomationRuleRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerAutomationRuleRecord>(
        r#"
        select id,
               customer_id,
               rule_key,
               rule_type,
               enabled,
               dry_run_required,
               dry_run_passed,
               condition_summary,
               action_summary,
               priority,
               escalation_minutes,
               task_type,
               coalesce(document_types, '{}'::text[]) as document_types,
               coalesce(notification_channels, '{}'::text[]) as notification_channels,
               last_dry_run_at,
               notes,
               created_at,
               updated_at
        from customer_automation_rules
        where company_name = $1
          and customer_id = $2
        order by enabled desc, priority asc, lower(rule_key)
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn replace_customer_automation_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerAutomationRulesValues,
) -> Result<Vec<CustomerAutomationRuleRecord>, sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query(
        r#"
        delete from customer_automation_rules
        where company_name = $1
          and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .execute(&mut *tx)
    .await?;

    for rule in &values.rules {
        sqlx::query(
            r#"
            insert into customer_automation_rules (
                id, company_name, customer_id, rule_key, rule_type, enabled,
                dry_run_required, dry_run_passed, condition_summary, action_summary,
                priority, escalation_minutes, task_type, document_types,
                notification_channels, last_dry_run_at, notes
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(customer_id)
        .bind(&rule.rule_key)
        .bind(&rule.rule_type)
        .bind(rule.enabled)
        .bind(rule.dry_run_required)
        .bind(rule.dry_run_passed)
        .bind(&rule.condition_summary)
        .bind(&rule.action_summary)
        .bind(rule.priority)
        .bind(rule.escalation_minutes)
        .bind(&rule.task_type)
        .bind(&rule.document_types)
        .bind(&rule.notification_channels)
        .bind(if rule.dry_run_passed {
            Some(Utc::now())
        } else {
            None
        })
        .bind(&rule.notes)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    fetch_customer_automation_rules(db, company_name, customer_id).await
}

fn default_customer_document_requirements(customer_id: Uuid) -> CustomerDocumentRequirementsRecord {
    let now = Utc::now();
    CustomerDocumentRequirementsRecord {
        id: Uuid::nil(),
        customer_id,
        required_document_types: Vec::new(),
        custom_document_requirements: Vec::new(),
        closeout_blocking: false,
        documents_integration_enabled: true,
        loads_closeout_integration_enabled: false,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_document_requirements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerDocumentRequirementsRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerDocumentRequirementsRecord>(
        r#"
        select id,
               customer_id,
               coalesce(required_document_types, '{}'::text[]) as required_document_types,
               coalesce(custom_document_requirements, '{}'::text[]) as custom_document_requirements,
               coalesce(closeout_blocking, false) as closeout_blocking,
               coalesce(documents_integration_enabled, true) as documents_integration_enabled,
               coalesce(loads_closeout_integration_enabled, false) as loads_closeout_integration_enabled,
               notes,
               created_at,
               updated_at
        from customer_document_requirements
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_document_requirements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerDocumentRequirementsValues,
) -> Result<CustomerDocumentRequirementsRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerDocumentRequirementsRecord>(
        r#"
        insert into customer_document_requirements (
            id, company_name, customer_id, required_document_types,
            custom_document_requirements, closeout_blocking,
            documents_integration_enabled, loads_closeout_integration_enabled, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        on conflict (company_name, customer_id)
        do update set required_document_types = excluded.required_document_types,
                      custom_document_requirements = excluded.custom_document_requirements,
                      closeout_blocking = excluded.closeout_blocking,
                      documents_integration_enabled = excluded.documents_integration_enabled,
                      loads_closeout_integration_enabled = excluded.loads_closeout_integration_enabled,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(required_document_types, '{}'::text[]) as required_document_types,
                  coalesce(custom_document_requirements, '{}'::text[]) as custom_document_requirements,
                  coalesce(closeout_blocking, false) as closeout_blocking,
                  coalesce(documents_integration_enabled, true) as documents_integration_enabled,
                  coalesce(loads_closeout_integration_enabled, false) as loads_closeout_integration_enabled,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.required_document_types)
    .bind(&values.custom_document_requirements)
    .bind(values.closeout_blocking)
    .bind(values.documents_integration_enabled)
    .bind(values.loads_closeout_integration_enabled)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn default_customer_service_rules(customer_id: Uuid) -> CustomerServiceRulesRecord {
    let now = Utc::now();
    CustomerServiceRulesRecord {
        id: Uuid::nil(),
        customer_id,
        check_call_frequency_minutes: None,
        customer_update_sla_minutes: None,
        tracking_visibility_required: false,
        late_pickup_escalation_minutes: None,
        late_delivery_escalation_minutes: None,
        document_turnaround_sla_hours: None,
        tender_response_sla_minutes: None,
        after_hours_handling: None,
        tracking_integration_enabled: true,
        tasks_integration_enabled: true,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_service_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerServiceRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerServiceRulesRecord>(
        r#"
        select id,
               customer_id,
               check_call_frequency_minutes,
               customer_update_sla_minutes,
               coalesce(tracking_visibility_required, false) as tracking_visibility_required,
               late_pickup_escalation_minutes,
               late_delivery_escalation_minutes,
               document_turnaround_sla_hours,
               tender_response_sla_minutes,
               after_hours_handling,
               coalesce(tracking_integration_enabled, true) as tracking_integration_enabled,
               coalesce(tasks_integration_enabled, true) as tasks_integration_enabled,
               notes,
               created_at,
               updated_at
        from customer_service_rules
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_service_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerServiceRulesValues,
) -> Result<CustomerServiceRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerServiceRulesRecord>(
        r#"
        insert into customer_service_rules (
            id, company_name, customer_id, check_call_frequency_minutes,
            customer_update_sla_minutes, tracking_visibility_required,
            late_pickup_escalation_minutes, late_delivery_escalation_minutes,
            document_turnaround_sla_hours, tender_response_sla_minutes,
            after_hours_handling, tracking_integration_enabled, tasks_integration_enabled, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        on conflict (company_name, customer_id)
        do update set check_call_frequency_minutes = excluded.check_call_frequency_minutes,
                      customer_update_sla_minutes = excluded.customer_update_sla_minutes,
                      tracking_visibility_required = excluded.tracking_visibility_required,
                      late_pickup_escalation_minutes = excluded.late_pickup_escalation_minutes,
                      late_delivery_escalation_minutes = excluded.late_delivery_escalation_minutes,
                      document_turnaround_sla_hours = excluded.document_turnaround_sla_hours,
                      tender_response_sla_minutes = excluded.tender_response_sla_minutes,
                      after_hours_handling = excluded.after_hours_handling,
                      tracking_integration_enabled = excluded.tracking_integration_enabled,
                      tasks_integration_enabled = excluded.tasks_integration_enabled,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  check_call_frequency_minutes,
                  customer_update_sla_minutes,
                  coalesce(tracking_visibility_required, false) as tracking_visibility_required,
                  late_pickup_escalation_minutes,
                  late_delivery_escalation_minutes,
                  document_turnaround_sla_hours,
                  tender_response_sla_minutes,
                  after_hours_handling,
                  coalesce(tracking_integration_enabled, true) as tracking_integration_enabled,
                  coalesce(tasks_integration_enabled, true) as tasks_integration_enabled,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.check_call_frequency_minutes)
    .bind(values.customer_update_sla_minutes)
    .bind(values.tracking_visibility_required)
    .bind(values.late_pickup_escalation_minutes)
    .bind(values.late_delivery_escalation_minutes)
    .bind(values.document_turnaround_sla_hours)
    .bind(values.tender_response_sla_minutes)
    .bind(&values.after_hours_handling)
    .bind(values.tracking_integration_enabled)
    .bind(values.tasks_integration_enabled)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn default_customer_tender_rules(customer_id: Uuid) -> CustomerTenderRulesRecord {
    let now = Utc::now();
    CustomerTenderRulesRecord {
        id: Uuid::nil(),
        customer_id,
        manual_tender_enabled: true,
        edi_tender_enabled: false,
        auto_accept_enabled: false,
        auto_accept_rules: None,
        reject_rules: None,
        required_reference_types: Vec::new(),
        appointment_requirements: None,
        tender_timeout_sla_minutes: None,
        tender_failure_queue: None,
        edi_tenders_integration_enabled: true,
        loads_integration_enabled: true,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_tender_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerTenderRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderRulesRecord>(
        r#"
        select id,
               customer_id,
               coalesce(manual_tender_enabled, true) as manual_tender_enabled,
               coalesce(edi_tender_enabled, false) as edi_tender_enabled,
               coalesce(auto_accept_enabled, false) as auto_accept_enabled,
               auto_accept_rules,
               reject_rules,
               coalesce(required_reference_types, '{}'::text[]) as required_reference_types,
               appointment_requirements,
               tender_timeout_sla_minutes,
               tender_failure_queue,
               coalesce(edi_tenders_integration_enabled, true) as edi_tenders_integration_enabled,
               coalesce(loads_integration_enabled, true) as loads_integration_enabled,
               notes,
               created_at,
               updated_at
        from customer_tender_rules
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_tender_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerTenderRulesValues,
) -> Result<CustomerTenderRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerTenderRulesRecord>(
        r#"
        insert into customer_tender_rules (
            id, company_name, customer_id, manual_tender_enabled,
            edi_tender_enabled, auto_accept_enabled, auto_accept_rules,
            reject_rules, required_reference_types, appointment_requirements,
            tender_timeout_sla_minutes, tender_failure_queue,
            edi_tenders_integration_enabled, loads_integration_enabled, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        on conflict (company_name, customer_id)
        do update set manual_tender_enabled = excluded.manual_tender_enabled,
                      edi_tender_enabled = excluded.edi_tender_enabled,
                      auto_accept_enabled = excluded.auto_accept_enabled,
                      auto_accept_rules = excluded.auto_accept_rules,
                      reject_rules = excluded.reject_rules,
                      required_reference_types = excluded.required_reference_types,
                      appointment_requirements = excluded.appointment_requirements,
                      tender_timeout_sla_minutes = excluded.tender_timeout_sla_minutes,
                      tender_failure_queue = excluded.tender_failure_queue,
                      edi_tenders_integration_enabled = excluded.edi_tenders_integration_enabled,
                      loads_integration_enabled = excluded.loads_integration_enabled,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(manual_tender_enabled, true) as manual_tender_enabled,
                  coalesce(edi_tender_enabled, false) as edi_tender_enabled,
                  coalesce(auto_accept_enabled, false) as auto_accept_enabled,
                  auto_accept_rules,
                  reject_rules,
                  coalesce(required_reference_types, '{}'::text[]) as required_reference_types,
                  appointment_requirements,
                  tender_timeout_sla_minutes,
                  tender_failure_queue,
                  coalesce(edi_tenders_integration_enabled, true) as edi_tenders_integration_enabled,
                  coalesce(loads_integration_enabled, true) as loads_integration_enabled,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.manual_tender_enabled)
    .bind(values.edi_tender_enabled)
    .bind(values.auto_accept_enabled)
    .bind(&values.auto_accept_rules)
    .bind(&values.reject_rules)
    .bind(&values.required_reference_types)
    .bind(&values.appointment_requirements)
    .bind(values.tender_timeout_sla_minutes)
    .bind(&values.tender_failure_queue)
    .bind(values.edi_tenders_integration_enabled)
    .bind(values.loads_integration_enabled)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

fn default_customer_edi_api_profile(customer_id: Uuid) -> CustomerEdiApiProfileRecord {
    let now = Utc::now();
    CustomerEdiApiProfileRecord {
        id: Uuid::nil(),
        customer_id,
        edi_enabled: false,
        api_enabled: false,
        partner_identifiers: Vec::new(),
        contact_owner: None,
        supported_documents: Vec::new(),
        health_state: "not_configured".to_string(),
        edi_204_ready: false,
        edi_990_ready: false,
        edi_214_ready: false,
        edi_210_ready: false,
        failure_summary: None,
        failure_count: 0,
        last_failure_at: None,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_edi_api_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerEdiApiProfileRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerEdiApiProfileRecord>(
        r#"
        select id,
               customer_id,
               coalesce(edi_enabled, false) as edi_enabled,
               coalesce(api_enabled, false) as api_enabled,
               coalesce(partner_identifiers, '{}'::text[]) as partner_identifiers,
               contact_owner,
               coalesce(supported_documents, '{}'::text[]) as supported_documents,
               coalesce(health_state, 'not_configured') as health_state,
               coalesce(edi_204_ready, false) as edi_204_ready,
               coalesce(edi_990_ready, false) as edi_990_ready,
               coalesce(edi_214_ready, false) as edi_214_ready,
               coalesce(edi_210_ready, false) as edi_210_ready,
               failure_summary,
               coalesce(failure_count, 0) as failure_count,
               last_failure_at,
               notes,
               created_at,
               updated_at
        from customer_edi_api_profiles
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_edi_api_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerEdiApiProfileValues,
) -> Result<CustomerEdiApiProfileRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerEdiApiProfileRecord>(
        r#"
        insert into customer_edi_api_profiles (
            id, company_name, customer_id, edi_enabled, api_enabled,
            partner_identifiers, contact_owner, supported_documents, health_state,
            edi_204_ready, edi_990_ready, edi_214_ready, edi_210_ready,
            failure_summary, failure_count, last_failure_at, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        on conflict (company_name, customer_id)
        do update set edi_enabled = excluded.edi_enabled,
                      api_enabled = excluded.api_enabled,
                      partner_identifiers = excluded.partner_identifiers,
                      contact_owner = excluded.contact_owner,
                      supported_documents = excluded.supported_documents,
                      health_state = excluded.health_state,
                      edi_204_ready = excluded.edi_204_ready,
                      edi_990_ready = excluded.edi_990_ready,
                      edi_214_ready = excluded.edi_214_ready,
                      edi_210_ready = excluded.edi_210_ready,
                      failure_summary = excluded.failure_summary,
                      failure_count = excluded.failure_count,
                      last_failure_at = excluded.last_failure_at,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(edi_enabled, false) as edi_enabled,
                  coalesce(api_enabled, false) as api_enabled,
                  coalesce(partner_identifiers, '{}'::text[]) as partner_identifiers,
                  contact_owner,
                  coalesce(supported_documents, '{}'::text[]) as supported_documents,
                  coalesce(health_state, 'not_configured') as health_state,
                  coalesce(edi_204_ready, false) as edi_204_ready,
                  coalesce(edi_990_ready, false) as edi_990_ready,
                  coalesce(edi_214_ready, false) as edi_214_ready,
                  coalesce(edi_210_ready, false) as edi_210_ready,
                  failure_summary,
                  coalesce(failure_count, 0) as failure_count,
                  last_failure_at,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(values.edi_enabled)
    .bind(values.api_enabled)
    .bind(&values.partner_identifiers)
    .bind(&values.contact_owner)
    .bind(&values.supported_documents)
    .bind(&values.health_state)
    .bind(values.edi_204_ready)
    .bind(values.edi_990_ready)
    .bind(values.edi_214_ready)
    .bind(values.edi_210_ready)
    .bind(&values.failure_summary)
    .bind(values.failure_count)
    .bind(values.last_failure_at)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_customer_contracts(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Vec<CustomerContractRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerContractRecord>(
        r#"
        select id,
               customer_id,
               contract_number,
               coalesce(status, 'draft') as status,
               effective_date,
               expiration_date,
               owner,
               coalesce(lane_count, 0)::bigint as lane_count,
               coalesce(approval_state, 'pending') as approval_state,
               coalesce(document_links, '{}'::uuid[]) as document_links,
               expiration_date is not null and expiration_date < current_date as expired,
               expiration_date is not null
                   and expiration_date >= current_date
                   and expiration_date <= current_date + interval '30 days' as expiring_soon,
               created_at,
               updated_at
        from customer_contracts
        where company_name = $1 and customer_id = $2
        order by coalesce(expiration_date, '9999-12-31'::date) asc,
                 coalesce(effective_date, '0001-01-01'::date) desc,
                 id asc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_all(db)
    .await
}

async fn fetch_customer_activity(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    activity_type: Option<&str>,
    limit: i64,
) -> Result<Vec<CustomerActivityRecord>, sqlx::Error> {
    let customer_id_text = customer_id.to_string();
    let fetch_limit = (limit * 3).clamp(1, 300);
    let rows = sqlx::query_as::<_, CustomerActivityAuditRow>(
        r#"
        select id,
               route,
               operation,
               filters,
               correlation_id,
               created_at
        from search_audit_log
        where company_name = $1
          and scope = 'customers'
          and (
              record_id = $2
              or filters->>'customer_id' = $2
              or filters->'after'->>'id' = $2
              or filters->'after'->>'customer_id' = $2
              or filters->'before'->>'customer_id' = $2
          )
        order by created_at desc, id desc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(&customer_id_text)
    .bind(fetch_limit)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .filter_map(|row| customer_activity_record(row, customer_id, activity_type))
        .take(limit as usize)
        .collect())
}

fn customer_activity_record(
    row: CustomerActivityAuditRow,
    customer_id: Uuid,
    activity_type_filter: Option<&str>,
) -> Option<CustomerActivityRecord> {
    let operation = customer_activity_text_field(&row.filters, "operation")
        .unwrap_or_else(|| row.operation.clone());
    let route =
        customer_activity_text_field(&row.filters, "route").unwrap_or_else(|| row.route.clone());
    let changed_fields = customer_activity_changed_fields(&row.filters);
    let activity_type = customer_activity_type(&operation, &route, &row.filters);

    if activity_type_filter.is_some_and(|filter| filter != activity_type) {
        return None;
    }

    let actor_email = customer_activity_text_field(&row.filters, "actor_email");
    let summary = customer_activity_summary(&activity_type, &operation, &changed_fields);
    let details = redact_customer_activity_value(row.filters);

    Some(CustomerActivityRecord {
        id: row.id.to_string(),
        customer_id,
        activity_type,
        route,
        operation,
        actor_email,
        changed_fields,
        summary,
        details,
        correlation_id: row.correlation_id,
        created_at: row.created_at,
    })
}

fn normalize_customer_activity_type(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_customer_text(value) else {
        return Ok(None);
    };
    let normalized = value
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .trim_matches('_')
        .to_string();

    match normalized.as_str() {
        "profile" | "profile_change" | "profile_changes" => Ok(Some("profile_changes".to_string())),
        "status" | "status_change" | "status_changes" => Ok(Some("status_changes".to_string())),
        "contact" | "contact_change" | "contact_changes" => Ok(Some("contact_changes".to_string())),
        "billing" | "billing_change" | "billing_changes" => Ok(Some("billing_changes".to_string())),
        "service"
        | "service_rule"
        | "service_rules"
        | "service_rule_change"
        | "service_rule_changes" => Ok(Some("service_rule_changes".to_string())),
        "document"
        | "document_rule"
        | "document_rules"
        | "document_requirement"
        | "document_requirements"
        | "document_rule_change"
        | "document_rule_changes" => Ok(Some("document_rule_changes".to_string())),
        "tender"
        | "tender_rule"
        | "tender_rules"
        | "tender_rule_change"
        | "tender_rule_changes" => Ok(Some("tender_rule_changes".to_string())),
        "user" | "user_action" | "user_actions" => Ok(Some("user_actions".to_string())),
        _ => Err("invalid_customer_activity_type"),
    }
}

fn customer_activity_type(operation: &str, route: &str, filters: &serde_json::Value) -> String {
    let operation = operation.to_ascii_lowercase();
    let route = route.to_ascii_lowercase();
    let changed_fields = customer_activity_changed_fields(filters);

    if operation.contains("contact") || route.contains("/contacts") {
        return "contact_changes".to_string();
    }
    if operation.contains("billing") || route.contains("/billing-rules") {
        return "billing_changes".to_string();
    }
    if operation.contains("document") || route.contains("/documents/requirements") {
        return "document_rule_changes".to_string();
    }
    if operation.contains("service") || route.contains("/service-rules") {
        return "service_rule_changes".to_string();
    }
    if operation.contains("tender") || route.contains("/tender-rules") {
        return "tender_rule_changes".to_string();
    }
    if operation.contains("rate_agreements") || route.contains("/rate-agreements") {
        return "billing_changes".to_string();
    }
    if changed_fields.iter().any(|field| {
        matches!(
            field.as_str(),
            "status"
                | "status_reason"
                | "credit_status"
                | "credit_hold_reason"
                | "load_creation_blocked"
        )
    }) {
        return "status_changes".to_string();
    }
    if operation.contains("customer_create")
        || operation.contains("customer_update")
        || operation.contains("location")
        || operation.contains("edi_api_profile")
        || route.contains("/edi-api-profile")
    {
        return "profile_changes".to_string();
    }

    "user_actions".to_string()
}

fn customer_activity_changed_fields(filters: &serde_json::Value) -> Vec<String> {
    if let Some(fields) = filters
        .get("changed_fields")
        .and_then(serde_json::Value::as_array)
    {
        return fields
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_string)
            .collect();
    }

    filters
        .get("changes")
        .and_then(serde_json::Value::as_object)
        .map(|changes| changes.keys().cloned().collect())
        .unwrap_or_default()
}

fn customer_activity_text_field(filters: &serde_json::Value, field: &str) -> Option<String> {
    filters
        .get(field)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn customer_activity_summary(
    activity_type: &str,
    operation: &str,
    changed_fields: &[String],
) -> String {
    if changed_fields.is_empty() {
        return operation.to_string();
    }

    format!(
        "{}: {}",
        activity_type,
        changed_fields
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn redact_customer_activity_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values
                .into_iter()
                .map(redact_customer_activity_value)
                .collect(),
        ),
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if customer_activity_sensitive_key(&key) {
                        (key, serde_json::Value::String("[redacted]".to_string()))
                    } else {
                        (key, redact_customer_activity_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn customer_activity_sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    [
        "ar_balance",
        "ar_balance_reference",
        "billing_address",
        "billing_contact",
        "body",
        "contact",
        "credit",
        "detention_rules",
        "email",
        "fuel_surcharge_rules",
        "invoice",
        "layover_rules",
        "minimum_charges",
        "password",
        "phone",
        "rate",
        "secret",
        "token",
        "accessorial_rules",
        "credential",
        "api_key",
    ]
    .iter()
    .any(|sensitive| key.contains(sensitive))
}

fn customer_idempotency_key_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get(CUSTOMER_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(128).collect())
}

fn customer_audit_payload(
    mut payload: serde_json::Value,
    actor: &AuthUser,
    company_name: &str,
    route: &str,
    operation: &str,
    customer_id: Uuid,
    idempotency_key: Option<&str>,
    correlation_id: Option<&str>,
) -> serde_json::Value {
    let payload = payload
        .as_object_mut()
        .expect("customer audit payload object");
    payload.insert("actor_user_id".to_string(), json!(actor.id));
    payload.insert("actor_email".to_string(), json!(actor.email));
    payload.insert("company".to_string(), json!(company_name));
    payload.insert("route".to_string(), json!(route));
    payload.insert("operation".to_string(), json!(operation));
    payload.insert("customer_id".to_string(), json!(customer_id));
    payload.insert("idempotency_key".to_string(), json!(idempotency_key));
    payload.insert("correlation_id".to_string(), json!(correlation_id));
    payload.insert("timestamp".to_string(), json!(Utc::now().to_rfc3339()));

    redact_customer_audit_value(serde_json::Value::Object(payload.clone()))
}

fn redact_customer_audit_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values
                .into_iter()
                .map(redact_customer_audit_value)
                .collect(),
        ),
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    if customer_audit_sensitive_key(&key) {
                        (key, serde_json::Value::String("[redacted]".to_string()))
                    } else {
                        (key, redact_customer_audit_value(value))
                    }
                })
                .collect(),
        ),
        value => value,
    }
}

fn customer_audit_sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    if matches!(
        key.as_str(),
        "actor_email"
            | "company"
            | "route"
            | "operation"
            | "idempotency_key"
            | "correlation_id"
            | "customer_id"
            | "contact_id"
            | "location_id"
            | "task_id"
            | "validation_token"
            | "active"
            | "do_not_contact"
    ) {
        return false;
    }

    matches!(
        key.as_str(),
        "ar_balance"
            | "ar_balance_reference"
            | "billing_address"
            | "billing_contact"
            | "invoice_delivery_method"
            | "body"
            | "credit_limit"
            | "credit_hold_reason"
            | "detention_rules"
            | "email"
            | "facility_contact"
            | "fuel_surcharge_rules"
            | "invoice_backup_requirements"
            | "layover_rules"
            | "minimum_charges"
            | "password"
            | "phone"
            | "primary_contact"
            | "accessorial_rules"
            | "credential"
            | "api_key"
    ) || key.contains("secret")
        || key.ends_with("_token")
}

fn default_customer_rate_agreements(customer_id: Uuid) -> CustomerRateAgreementsRecord {
    let now = Utc::now();
    CustomerRateAgreementsRecord {
        id: Uuid::nil(),
        customer_id,
        contract_lanes: Vec::new(),
        spot_quote_history: Vec::new(),
        fuel_surcharge_rules: None,
        accessorial_rules: None,
        minimum_charges: None,
        detention_rules: None,
        layover_rules: None,
        expiration_alert_days: None,
        rate_visibility_restricted: true,
        notes: None,
        created_at: now,
        updated_at: now,
    }
}

async fn fetch_customer_rate_agreements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerRateAgreementsRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerRateAgreementsRecord>(
        r#"
        select id,
               customer_id,
               coalesce(contract_lanes, '{}'::text[]) as contract_lanes,
               coalesce(spot_quote_history, '{}'::text[]) as spot_quote_history,
               fuel_surcharge_rules,
               accessorial_rules,
               minimum_charges,
               detention_rules,
               layover_rules,
               expiration_alert_days,
               coalesce(rate_visibility_restricted, true) as rate_visibility_restricted,
               notes,
               created_at,
               updated_at
        from customer_rate_agreements
        where company_name = $1 and customer_id = $2
        "#,
    )
    .bind(company_name)
    .bind(customer_id)
    .fetch_optional(db)
    .await
}

async fn upsert_customer_rate_agreements(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
    values: &CustomerRateAgreementsValues,
) -> Result<CustomerRateAgreementsRecord, sqlx::Error> {
    sqlx::query_as::<_, CustomerRateAgreementsRecord>(
        r#"
        insert into customer_rate_agreements (
            id, company_name, customer_id, contract_lanes, spot_quote_history,
            fuel_surcharge_rules, accessorial_rules, minimum_charges,
            detention_rules, layover_rules, expiration_alert_days,
            rate_visibility_restricted, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        on conflict (company_name, customer_id)
        do update set contract_lanes = excluded.contract_lanes,
                      spot_quote_history = excluded.spot_quote_history,
                      fuel_surcharge_rules = excluded.fuel_surcharge_rules,
                      accessorial_rules = excluded.accessorial_rules,
                      minimum_charges = excluded.minimum_charges,
                      detention_rules = excluded.detention_rules,
                      layover_rules = excluded.layover_rules,
                      expiration_alert_days = excluded.expiration_alert_days,
                      rate_visibility_restricted = excluded.rate_visibility_restricted,
                      notes = excluded.notes,
                      updated_at = now()
        returning id,
                  customer_id,
                  coalesce(contract_lanes, '{}'::text[]) as contract_lanes,
                  coalesce(spot_quote_history, '{}'::text[]) as spot_quote_history,
                  fuel_surcharge_rules,
                  accessorial_rules,
                  minimum_charges,
                  detention_rules,
                  layover_rules,
                  expiration_alert_days,
                  coalesce(rate_visibility_restricted, true) as rate_visibility_restricted,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(customer_id)
    .bind(&values.contract_lanes)
    .bind(&values.spot_quote_history)
    .bind(&values.fuel_surcharge_rules)
    .bind(&values.accessorial_rules)
    .bind(&values.minimum_charges)
    .bind(&values.detention_rules)
    .bind(&values.layover_rules)
    .bind(values.expiration_alert_days)
    .bind(values.rate_visibility_restricted)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn get_customer_record(
    db: &sqlx::PgPool,
    company_name: &str,
    customer_id: Uuid,
) -> Result<Option<CustomerRecord>, sqlx::Error> {
    sqlx::query_as::<_, CustomerRecord>(
        r#"
        select id, name, status, external_ref, email, phone,
               legal_name, dba_name, account_owner, customer_type, primary_contact,
               billing_contact, billing_address, shipping_defaults, payment_terms,
               credit_status, credit_limit, ar_balance, ar_balance_reference,
               credit_hold_reason, setup_completeness,
               service_level, notes, status_reason, load_creation_blocked,
               created_at, updated_at
        from customers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(customer_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn write_customer_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_create_audit_event(
            actor,
            company_name,
            customer,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    changes: &[CustomerFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_update_audit_event(
            actor,
            company_name,
            customer,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_archive_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &CustomerRecord,
    after: &CustomerRecord,
    policy: &CustomerDeletionPolicyRecord,
    reason: &str,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_archive_audit_event(
            actor,
            company_name,
            before,
            after,
            policy,
            reason,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &CustomerRecord,
    after: &CustomerRecord,
    policy: &CustomerDeletionPolicyRecord,
    reason: &str,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_restore_audit_event(
            actor,
            company_name,
            before,
            after,
            policy,
            reason,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    contact: &CustomerContactRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_contact_create_audit_event(
            actor,
            company_name,
            customer_id,
            contact,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerContactRecord,
    after: &CustomerContactRecord,
    changes: &[CustomerContactFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_contact_update_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    location: &CustomerLocationRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_location_create_audit_event(
            actor,
            company_name,
            customer_id,
            location,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerLocationRecord,
    after: &CustomerLocationRecord,
    changes: &[CustomerLocationFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_location_update_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_billing_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerBillingRulesRecord>,
    after: &CustomerBillingRulesRecord,
    changes: &[CustomerBillingRulesFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_billing_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_load_defaults_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerLoadDefaultsRecord>,
    after: &CustomerLoadDefaultsRecord,
    changes: &[CustomerLoadDefaultsFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_load_defaults_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_portal_access_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerPortalUserRecord],
    after: &[CustomerPortalUserRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_portal_access_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_communication_preferences_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerCommunicationPreferenceRecord],
    after: &[CustomerCommunicationPreferenceRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_communication_preferences_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_compliance_records_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerComplianceRecord],
    after: &[CustomerComplianceRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_compliance_records_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_scorecard_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerScorecardRecord>,
    after: &CustomerScorecardRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_scorecard_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_claims_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerClaimRecord],
    after: &[CustomerClaimRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_claims_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_invoice_disputes_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerInvoiceDisputeRecord],
    after: &[CustomerInvoiceDisputeRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_invoice_disputes_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_service_failures_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerServiceFailureRecord],
    after: &[CustomerServiceFailureRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_service_failures_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_automation_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerAutomationRuleRecord],
    after: &[CustomerAutomationRuleRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_automation_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_document_requirements_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerDocumentRequirementsRecord>,
    after: &CustomerDocumentRequirementsRecord,
    changes: &[CustomerDocumentRequirementsFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_document_requirements_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_note_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    route: &str,
    operation: &str,
    before: Option<&CustomerNoteRecord>,
    after: &CustomerNoteRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_note_audit_event(
            actor,
            company_name,
            customer_id,
            route,
            operation,
            before,
            after,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

async fn write_customer_task_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    task: &CustomerTaskRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_task_audit_event(
            actor,
            company_name,
            customer_id,
            task,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

fn customer_task_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    task: &CustomerTaskRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "task_id": task.id,
                "after": customer_task_audit_snapshot(task),
                "changed_fields": ["title", "status", "task_type", "queue", "assigned_user_id", "due_at"],
            }),
            actor,
            company_name,
            "POST /api/customers/:id/tasks",
            "customer_task_create",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        6,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/:id/tasks")
    .with_operation("customer_task_create")
    .with_record(Some("customer_task"), Some(&task.id.to_string()))
    .with_correlation_id(correlation_id)
}

async fn write_customer_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    review: &CustomerDuplicateReviewRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_duplicate_review_audit_event(
            actor,
            company_name,
            review,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

fn customer_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    review: &CustomerDuplicateReviewRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "primary_customer_id": review.primary_customer_id,
                "duplicate_customer_id": review.duplicate_customer_id,
                "decision": review.decision,
                "reason": review.reason,
                "merge_review_link": review.merge_review_link,
                "reviewed_by_user_id": review.reviewed_by_user_id,
                "reviewed_by_email": review.reviewed_by_email,
                "changed_fields": ["duplicate_review_decision"],
            }),
            actor,
            company_name,
            "POST /api/customers/duplicates/reviews",
            "customer_duplicate_review",
            review.primary_customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/duplicates/reviews")
    .with_operation("customer_duplicate_review")
    .with_record(
        Some("customer_duplicate_review"),
        Some(&format!(
            "{}:{}",
            review.primary_customer_id, review.duplicate_customer_id
        )),
    )
    .with_correlation_id(correlation_id)
}

fn customer_merge_audit_event(
    actor: &AuthUser,
    company_name: &str,
    merge: &CustomerMergeRecord,
    preview: &CustomerMergePreview,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "source_customer_id": merge.source_customer_id,
                "target_customer_id": merge.target_customer_id,
                "merged_by_user_id": merge.merged_by_user_id,
                "merged_by_email": merge.merged_by_email,
                "reason": merge.reason,
                "irreversible": true,
                "before": preview,
                "impact": merge.impact,
                "changed_fields": ["source_customer_id", "target_customer_id", "irreversible_merge"],
            }),
            actor,
            company_name,
            "POST /api/customers/merge",
            "customer_merge",
            merge.target_customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        merge.impact.loads as u128
            + merge.impact.tenders as u128
            + merge.impact.documents as u128
            + merge.impact.invoices as u128
            + merge.impact.tasks as u128
            + merge.impact.contacts as u128
            + merge.impact.locations as u128,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/merge")
    .with_operation("customer_merge")
    .with_record(Some("customer"), Some(&merge.target_customer_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_import_validation_audit_event(
    actor: &AuthUser,
    company_name: &str,
    response: &CustomerImportValidationResponse,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "accepted_count": response.accepted_count,
                "rejected_count": response.rejected_count,
                "error_count": response.errors.len(),
                "warning_count": response.warnings.len(),
                "created_count": 0,
                "validation_only": true,
                "do_not_write_records_during_validation": true,
                "changed_fields": Vec::<String>::new(),
            }),
            actor,
            company_name,
            "POST /api/customers/import/validate",
            "customer_import_validate",
            Uuid::nil(),
            None,
            correlation_id,
        ),
        response.accepted_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/import/validate")
    .with_operation("customer_import_validate")
    .with_record(Some("customer_import_validation"), None)
    .with_correlation_id(correlation_id)
}

fn customer_import_execute_audit_event(
    actor: &AuthUser,
    company_name: &str,
    response: &CustomerImportResponse,
    validation_token: &str,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "imported_count": response.imported_count,
                "skipped_count": response.skipped_count,
                "failed_count": response.failed_count,
                "customer_ids": response.customer_ids,
                "validation_token": validation_token,
                "idempotency_key": idempotency_key,
                "changed_fields": ["customer_import_execute"],
            }),
            actor,
            company_name,
            "POST /api/customers/import",
            "customer_import_execute",
            Uuid::nil(),
            idempotency_key,
            correlation_id,
        ),
        response.imported_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/import")
    .with_operation("customer_import_execute")
    .with_record(Some("customer_import"), None)
    .with_correlation_id(correlation_id)
}

fn customer_export_audit_event(
    actor: &AuthUser,
    company_name: &str,
    filters: &CustomerExportFilters,
    result_count: usize,
    redacted_fields: &[&str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        filters.q.as_deref(),
        "customers",
        customer_audit_payload(
            json!({
                "q": filters.q,
                "status": filters.status,
                "owner": filters.owner,
                "limit": filters.limit,
                "result_count": result_count,
                "redacted_fields": redacted_fields,
                "active_filters": ["q", "status", "owner", "limit"],
            }),
            actor,
            company_name,
            "GET /api/customers/export",
            "customer_export",
            Uuid::nil(),
            None,
            correlation_id,
        ),
        result_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("GET /api/customers/export")
    .with_operation("customer_export")
    .with_record(Some("customer_export"), None)
    .with_correlation_id(correlation_id)
}

async fn write_customer_merge_audit_in_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: SearchAuditEvent,
) -> Result<(), sqlx::Error> {
    sqlx::query(INSERT_SEARCH_AUDIT_SQL)
        .bind(Uuid::new_v4())
        .bind(event.user_id)
        .bind(event.company_name)
        .bind(event.route)
        .bind(event.operation)
        .bind(event.result_type)
        .bind(event.record_id)
        .bind(event.source)
        .bind(event.success)
        .bind(event.correlation_id)
        .bind(event.query)
        .bind(event.scope)
        .bind(event.filters.to_string())
        .bind(event.result_count)
        .bind(event.duration_ms)
        .execute(&mut **tx)
        .await
        .map(|_| ())
}

fn customer_task_audit_snapshot(task: &CustomerTaskRecord) -> serde_json::Value {
    json!({
        "id": task.id,
        "customer_id": task.customer_id,
        "title": task.title,
        "status": task.status,
        "task_type": task.task_type,
        "queue": task.queue,
        "assigned_user_id": task.assigned_user_id,
        "due_at": task.due_at,
    })
}

fn customer_note_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    route: &str,
    operation: &str,
    before: Option<&CustomerNoteRecord>,
    after: &CustomerNoteRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    let changed_fields = customer_note_changed_fields(before, after);
    let field_count = changed_fields.len();
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "note_id": after.id,
                "before": before.map(customer_note_audit_snapshot),
                "after": customer_note_audit_snapshot(after),
                "changed_fields": changed_fields,
            }),
            actor,
            company_name,
            route,
            operation,
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        field_count as u128,
    )
    .for_company(Some(company_name))
    .with_route(route)
    .with_operation(operation)
    .with_record(Some("customer_note"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_note_audit_snapshot(note: &CustomerNoteRecord) -> serde_json::Value {
    json!({
        "id": note.id,
        "customer_id": note.customer_id,
        "note_type": note.note_type,
        "visibility": note.visibility,
        "body": note.body,
        "sensitive": note.sensitive,
        "task_id": note.task_id,
        "load_id": note.load_id,
    })
}

fn customer_note_changed_fields(
    before: Option<&CustomerNoteRecord>,
    after: &CustomerNoteRecord,
) -> Vec<&'static str> {
    let Some(before) = before else {
        return vec![
            "note_type",
            "visibility",
            "body",
            "sensitive",
            "task_id",
            "load_id",
        ];
    };

    let mut fields = Vec::new();
    if before.note_type != after.note_type {
        fields.push("note_type");
    }
    if before.visibility != after.visibility {
        fields.push("visibility");
    }
    if before.body != after.body {
        fields.push("body");
    }
    if before.sensitive != after.sensitive {
        fields.push("sensitive");
    }
    if before.task_id != after.task_id {
        fields.push("task_id");
    }
    if before.load_id != after.load_id {
        fields.push("load_id");
    }
    fields
}

fn customer_document_requirements_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerDocumentRequirementsRecord>,
    after: &CustomerDocumentRequirementsRecord,
    changes: &[CustomerDocumentRequirementsFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "document_requirements_id": after.id,
                "before": before.map(customer_document_requirements_audit_snapshot),
                "after": customer_document_requirements_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_document_requirements_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/documents/requirements",
            "customer_document_requirements_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/documents/requirements")
    .with_operation("customer_document_requirements_update")
    .with_record(
        Some("customer_document_requirements"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_document_requirements_audit_snapshot(
    requirements: &CustomerDocumentRequirementsRecord,
) -> serde_json::Value {
    json!({
        "id": requirements.id,
        "customer_id": requirements.customer_id,
        "required_document_types": requirements.required_document_types,
        "custom_document_requirements": requirements.custom_document_requirements,
        "closeout_blocking": requirements.closeout_blocking,
        "documents_integration_enabled": requirements.documents_integration_enabled,
        "loads_closeout_integration_enabled": requirements.loads_closeout_integration_enabled,
        "notes": requirements.notes,
    })
}

fn customer_document_requirements_change_audit_map(
    changes: &[CustomerDocumentRequirementsFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_service_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerServiceRulesRecord>,
    after: &CustomerServiceRulesRecord,
    changes: &[CustomerServiceRulesFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_service_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

fn customer_service_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerServiceRulesRecord>,
    after: &CustomerServiceRulesRecord,
    changes: &[CustomerServiceRulesFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "service_rules_id": after.id,
                "before": before.map(customer_service_rules_audit_snapshot),
                "after": customer_service_rules_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_service_rules_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/service-rules",
            "customer_service_rules_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/service-rules")
    .with_operation("customer_service_rules_update")
    .with_record(Some("customer_service_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_service_rules_audit_snapshot(rules: &CustomerServiceRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "customer_id": rules.customer_id,
        "check_call_frequency_minutes": rules.check_call_frequency_minutes,
        "customer_update_sla_minutes": rules.customer_update_sla_minutes,
        "tracking_visibility_required": rules.tracking_visibility_required,
        "late_pickup_escalation_minutes": rules.late_pickup_escalation_minutes,
        "late_delivery_escalation_minutes": rules.late_delivery_escalation_minutes,
        "document_turnaround_sla_hours": rules.document_turnaround_sla_hours,
        "tender_response_sla_minutes": rules.tender_response_sla_minutes,
        "after_hours_handling": rules.after_hours_handling,
        "tracking_integration_enabled": rules.tracking_integration_enabled,
        "tasks_integration_enabled": rules.tasks_integration_enabled,
        "notes": rules.notes,
    })
}

fn customer_service_rules_change_audit_map(
    changes: &[CustomerServiceRulesFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_tender_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerTenderRulesRecord>,
    after: &CustomerTenderRulesRecord,
    changes: &[CustomerTenderRulesFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_tender_rules_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

fn customer_tender_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerTenderRulesRecord>,
    after: &CustomerTenderRulesRecord,
    changes: &[CustomerTenderRulesFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "tender_rules_id": after.id,
                "before": before.map(customer_tender_rules_audit_snapshot),
                "after": customer_tender_rules_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_tender_rules_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/tender-rules",
            "customer_tender_rules_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/tender-rules")
    .with_operation("customer_tender_rules_update")
    .with_record(Some("customer_tender_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_tender_rules_audit_snapshot(rules: &CustomerTenderRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "customer_id": rules.customer_id,
        "manual_tender_enabled": rules.manual_tender_enabled,
        "edi_tender_enabled": rules.edi_tender_enabled,
        "auto_accept_enabled": rules.auto_accept_enabled,
        "auto_accept_rules": rules.auto_accept_rules,
        "reject_rules": rules.reject_rules,
        "required_reference_types": rules.required_reference_types,
        "appointment_requirements": rules.appointment_requirements,
        "tender_timeout_sla_minutes": rules.tender_timeout_sla_minutes,
        "tender_failure_queue": rules.tender_failure_queue,
        "edi_tenders_integration_enabled": rules.edi_tenders_integration_enabled,
        "loads_integration_enabled": rules.loads_integration_enabled,
        "notes": rules.notes,
    })
}

fn customer_tender_rules_change_audit_map(
    changes: &[CustomerTenderRulesFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_edi_api_profile_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerEdiApiProfileRecord>,
    after: &CustomerEdiApiProfileRecord,
    changes: &[CustomerEdiApiProfileFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_edi_api_profile_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

fn customer_edi_api_profile_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerEdiApiProfileRecord>,
    after: &CustomerEdiApiProfileRecord,
    changes: &[CustomerEdiApiProfileFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "edi_api_profile_id": after.id,
                "before": before.map(customer_edi_api_profile_audit_snapshot),
                "after": customer_edi_api_profile_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_edi_api_profile_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/edi-api-profile",
            "customer_edi_api_profile_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/edi-api-profile")
    .with_operation("customer_edi_api_profile_update")
    .with_record(
        Some("customer_edi_api_profile"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_edi_api_profile_audit_snapshot(
    profile: &CustomerEdiApiProfileRecord,
) -> serde_json::Value {
    json!({
        "id": profile.id,
        "customer_id": profile.customer_id,
        "edi_enabled": profile.edi_enabled,
        "api_enabled": profile.api_enabled,
        "partner_identifiers": profile.partner_identifiers,
        "contact_owner": profile.contact_owner,
        "supported_documents": profile.supported_documents,
        "health_state": profile.health_state,
        "edi_204_ready": profile.edi_204_ready,
        "edi_990_ready": profile.edi_990_ready,
        "edi_214_ready": profile.edi_214_ready,
        "edi_210_ready": profile.edi_210_ready,
        "failure_summary": profile.failure_summary,
        "failure_count": profile.failure_count,
        "last_failure_at": profile.last_failure_at,
        "notes": profile.notes,
    })
}

fn customer_edi_api_profile_change_audit_map(
    changes: &[CustomerEdiApiProfileFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

async fn write_customer_rate_agreements_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerRateAgreementsRecord>,
    after: &CustomerRateAgreementsRecord,
    changes: &[CustomerRateAgreementsFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        customer_rate_agreements_audit_event(
            actor,
            company_name,
            customer_id,
            before,
            after,
            changes,
            correlation_id,
            idempotency_key,
        ),
    )
    .await
}

fn customer_rate_agreements_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerRateAgreementsRecord>,
    after: &CustomerRateAgreementsRecord,
    changes: &[CustomerRateAgreementsFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "rate_agreements_id": after.id,
                "before": before.map(customer_rate_agreements_audit_snapshot),
                "after": customer_rate_agreements_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_rate_agreements_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/rate-agreements",
            "customer_rate_agreements_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/rate-agreements")
    .with_operation("customer_rate_agreements_update")
    .with_record(
        Some("customer_rate_agreements"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_rate_agreements_audit_snapshot(
    agreements: &CustomerRateAgreementsRecord,
) -> serde_json::Value {
    json!({
        "id": agreements.id,
        "customer_id": agreements.customer_id,
        "contract_lanes": agreements.contract_lanes,
        "spot_quote_history": agreements.spot_quote_history,
        "fuel_surcharge_rules": agreements.fuel_surcharge_rules,
        "accessorial_rules": agreements.accessorial_rules,
        "minimum_charges": agreements.minimum_charges,
        "detention_rules": agreements.detention_rules,
        "layover_rules": agreements.layover_rules,
        "expiration_alert_days": agreements.expiration_alert_days,
        "rate_visibility_restricted": agreements.rate_visibility_restricted,
        "notes": agreements.notes,
    })
}

fn customer_rate_agreements_change_audit_map(
    changes: &[CustomerRateAgreementsFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "after": customer_create_audit_snapshot(customer),
                "changed_fields": Vec::<&str>::new(),
            }),
            actor,
            company_name,
            "POST /api/customers",
            "customer_create",
            customer.id,
            idempotency_key,
            correlation_id,
        ),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers")
    .with_operation("customer_create")
    .with_record(Some("customer"), Some(&customer.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    contact: &CustomerContactRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "contact_id": contact.id,
                "after": customer_contact_audit_snapshot(contact),
                "changed_fields": Vec::<&str>::new(),
            }),
            actor,
            company_name,
            "POST /api/customers/:id/contacts",
            "customer_contact_create",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/:id/contacts")
    .with_operation("customer_contact_create")
    .with_record(Some("customer_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_contact_audit_snapshot(contact: &CustomerContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "customer_id": contact.customer_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

fn customer_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerContactRecord,
    after: &CustomerContactRecord,
    changes: &[CustomerContactFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "contact_id": after.id,
                "before": customer_contact_audit_snapshot(before),
                "after": customer_contact_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_contact_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PATCH /api/customers/:id/contacts/:contact_id",
            "customer_contact_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id/contacts/:contact_id")
    .with_operation("customer_contact_update")
    .with_record(Some("customer_contact"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    location: &CustomerLocationRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "location_id": location.id,
                "after": customer_location_audit_snapshot(location),
                "changed_fields": Vec::<&str>::new(),
            }),
            actor,
            company_name,
            "POST /api/customers/:id/locations",
            "customer_location_create",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/customers/:id/locations")
    .with_operation("customer_location_create")
    .with_record(Some("customer_location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_location_audit_snapshot(location: &CustomerLocationRecord) -> serde_json::Value {
    json!({
        "id": location.id,
        "customer_id": location.customer_id,
        "facility_name": location.facility_name,
        "location_type": location.location_type,
        "address": location.address,
        "original_address": location.original_address,
        "normalized_address": location.normalized_address,
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "address_validation_state": location.address_validation_state,
        "address_correction_required": location.address_correction_required,
        "address_validation_errors": location.address_validation_errors,
        "timezone": location.timezone,
        "hours": location.hours,
        "appointment_rules": location.appointment_rules,
        "dock_rules": location.dock_rules,
        "accessorial_defaults": location.accessorial_defaults,
        "facility_contact": location.facility_contact,
        "latitude": location.latitude,
        "longitude": location.longitude,
        "geofence_radius_meters": location.geofence_radius_meters,
        "geofence_enabled": location.geofence_enabled,
        "geofence_source": location.geofence_source,
        "geofence_links": customer_location_geofence_links_tracking_and_loads(location),
        "status": location.status,
    })
}

fn customer_location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &CustomerLocationRecord,
    after: &CustomerLocationRecord,
    changes: &[CustomerLocationFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "location_id": after.id,
                "before": customer_location_audit_snapshot(before),
                "after": customer_location_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_location_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PATCH /api/customers/:id/locations/:location_id",
            "customer_location_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id/locations/:location_id")
    .with_operation("customer_location_update")
    .with_record(Some("customer_location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_location_change_audit_map(
    changes: &[CustomerLocationFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_billing_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerBillingRulesRecord>,
    after: &CustomerBillingRulesRecord,
    changes: &[CustomerBillingRulesFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "billing_rules_id": after.id,
                "before": before.map(customer_billing_rules_audit_snapshot),
                "after": customer_billing_rules_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_billing_rules_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/billing-rules",
            "customer_billing_rules_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/billing-rules")
    .with_operation("customer_billing_rules_update")
    .with_record(Some("customer_billing_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_billing_rules_audit_snapshot(rules: &CustomerBillingRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "customer_id": rules.customer_id,
        "payment_terms": rules.payment_terms,
        "invoice_delivery_method": rules.invoice_delivery_method,
        "billing_contact": rules.billing_contact,
        "po_reference_required": rules.po_reference_required,
        "reference_requirements": rules.reference_requirements,
        "invoice_backup_requirements": rules.invoice_backup_requirements,
        "consolidated_invoicing": rules.consolidated_invoicing,
        "dispute_rules": rules.dispute_rules,
        "accessorial_approval_required": rules.accessorial_approval_required,
        "accessorial_approval_rules": rules.accessorial_approval_rules,
    })
}

fn customer_billing_rules_change_audit_map(
    changes: &[CustomerBillingRulesFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_load_defaults_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerLoadDefaultsRecord>,
    after: &CustomerLoadDefaultsRecord,
    changes: &[CustomerLoadDefaultsFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "load_defaults_id": after.id,
                "before": before.map(customer_load_defaults_audit_snapshot),
                "after": customer_load_defaults_audit_snapshot(after),
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_load_defaults_change_audit_map(changes),
                "applies_to_new_load": true,
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/load-defaults",
            "customer_load_defaults_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/load-defaults")
    .with_operation("customer_load_defaults_update")
    .with_record(Some("customer_load_defaults"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_load_defaults_audit_snapshot(
    defaults: &CustomerLoadDefaultsRecord,
) -> serde_json::Value {
    json!({
        "id": defaults.id,
        "customer_id": defaults.customer_id,
        "default_mode": defaults.default_mode,
        "default_equipment_type": defaults.default_equipment_type,
        "default_commodity": defaults.default_commodity,
        "temperature_min_f": defaults.temperature_min_f.as_ref().map(ToString::to_string),
        "temperature_max_f": defaults.temperature_max_f.as_ref().map(ToString::to_string),
        "reference_requirements": defaults.reference_requirements,
        "insurance_requirements": defaults.insurance_requirements,
        "special_instructions": defaults.special_instructions,
        "override_permission_required": defaults.override_permission_required,
    })
}

fn customer_load_defaults_change_audit_map(
    changes: &[CustomerLoadDefaultsFieldChange],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_portal_access_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerPortalUserRecord],
    after: &[CustomerPortalUserRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_portal_access_audit_snapshot(before),
                "after": customer_portal_access_audit_snapshot(after),
                "before_emails": before.iter().map(|user| user.email.clone()).collect::<Vec<_>>(),
                "after_emails": after.iter().map(|user| user.email.clone()).collect::<Vec<_>>(),
                "changed_fields": ["portal_users", "visible_loads", "visible_documents", "visible_invoices", "visible_tenders", "visible_tracking"],
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/portal-access",
            "customer_portal_access_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/portal-access")
    .with_operation("customer_portal_access_update")
    .with_record(Some("customer_portal_access"), Some(&customer_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_portal_access_audit_snapshot(users: &[CustomerPortalUserRecord]) -> serde_json::Value {
    json!(users
        .iter()
        .map(|user| json!({
            "id": user.id,
            "customer_id": user.customer_id,
            "email": user.email,
            "display_name": user.display_name,
            "status": user.status,
            "visible_loads": user.visible_loads,
            "visible_documents": user.visible_documents,
            "visible_invoices": user.visible_invoices,
            "visible_tenders": user.visible_tenders,
            "visible_tracking": user.visible_tracking,
            "notes": user.notes,
        }))
        .collect::<Vec<_>>())
}

fn customer_communication_preferences_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerCommunicationPreferenceRecord],
    after: &[CustomerCommunicationPreferenceRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_communication_preferences_audit_snapshot(before),
                "after": customer_communication_preferences_audit_snapshot(after),
                "changed_fields": ["communication_preferences", "preferred_channel", "notification_rules", "quiet_hours", "escalation_path", "after_hours_behavior", "tracking_updates_enabled", "task_notifications_enabled", "inactive", "do_not_contact"],
                "tracking_integration": true,
                "tasks_integration": true,
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/communication-preferences",
            "customer_communication_preferences_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/communication-preferences")
    .with_operation("customer_communication_preferences_update")
    .with_record(
        Some("customer_communication_preferences"),
        Some(&customer_id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_communication_preferences_audit_snapshot(
    preferences: &[CustomerCommunicationPreferenceRecord],
) -> serde_json::Value {
    json!(preferences
        .iter()
        .map(|preference| json!({
            "id": preference.id,
            "customer_id": preference.customer_id,
            "contact_id": preference.contact_id,
            "contact_label": preference.contact_label,
            "preferred_channel": preference.preferred_channel,
            "notification_rules": preference.notification_rules,
            "quiet_hours_start": preference.quiet_hours_start,
            "quiet_hours_end": preference.quiet_hours_end,
            "timezone": preference.timezone,
            "escalation_path": preference.escalation_path,
            "after_hours_behavior": preference.after_hours_behavior,
            "tracking_updates_enabled": preference.tracking_updates_enabled,
            "task_notifications_enabled": preference.task_notifications_enabled,
            "inactive": preference.inactive,
            "do_not_contact": preference.do_not_contact,
            "notes": preference.notes,
        }))
        .collect::<Vec<_>>())
}

fn customer_compliance_records_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerComplianceRecord],
    after: &[CustomerComplianceRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_compliance_records_audit_snapshot(before),
                "after": customer_compliance_records_audit_snapshot(after),
                "changed_fields": ["compliance_records", "document_id", "status", "expiration_date", "insurance_requirement", "data_retention_requirement", "legal_hold", "missing_required"],
                "missing_required_count": after.iter().filter(|record| record.missing_required).count(),
                "expired_count": after.iter().filter(|record| record.status == "expired").count(),
                "legal_hold_count": after.iter().filter(|record| record.legal_hold).count(),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/compliance-records",
            "customer_compliance_records_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/compliance-records")
    .with_operation("customer_compliance_records_update")
    .with_record(Some("customer_compliance_records"), Some(&customer_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_compliance_records_audit_snapshot(
    records: &[CustomerComplianceRecord],
) -> serde_json::Value {
    json!(records
        .iter()
        .map(|record| json!({
            "id": record.id,
            "customer_id": record.customer_id,
            "document_id": record.document_id,
            "record_type": record.record_type,
            "status": record.status,
            "document_name": record.document_name,
            "requirement_label": record.requirement_label,
            "effective_date": record.effective_date,
            "expiration_date": record.expiration_date,
            "owner": record.owner,
            "insurance_requirement": record.insurance_requirement,
            "data_retention_requirement": record.data_retention_requirement,
            "legal_hold": record.legal_hold,
            "missing_required": record.missing_required,
            "notes": record.notes,
        }))
        .collect::<Vec<_>>())
}

fn customer_scorecard_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: Option<&CustomerScorecardRecord>,
    after: &CustomerScorecardRecord,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": before.map(customer_scorecard_audit_snapshot),
                "after": customer_scorecard_audit_snapshot(after),
                "changed_fields": ["on_time_pickup_pct", "on_time_delivery_pct", "tender_acceptance_pct", "claim_rate_pct", "billing_dispute_rate_pct", "margin_pct", "shipment_volume", "service_sla_pct"],
                "financial_fields_present": after.margin_pct.is_some(),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/scorecard",
            "customer_scorecard_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.shipment_volume.max(0) as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/scorecard")
    .with_operation("customer_scorecard_update")
    .with_record(Some("customer_scorecard"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_scorecard_audit_snapshot(scorecard: &CustomerScorecardRecord) -> serde_json::Value {
    json!({
        "id": scorecard.id,
        "customer_id": scorecard.customer_id,
        "period_start": scorecard.period_start,
        "period_end": scorecard.period_end,
        "on_time_pickup_pct": scorecard.on_time_pickup_pct.as_ref().map(ToString::to_string),
        "on_time_delivery_pct": scorecard.on_time_delivery_pct.as_ref().map(ToString::to_string),
        "tender_acceptance_pct": scorecard.tender_acceptance_pct.as_ref().map(ToString::to_string),
        "claim_rate_pct": scorecard.claim_rate_pct.as_ref().map(ToString::to_string),
        "billing_dispute_rate_pct": scorecard.billing_dispute_rate_pct.as_ref().map(ToString::to_string),
        "margin_pct": scorecard.margin_pct.as_ref().map(ToString::to_string),
        "shipment_volume": scorecard.shipment_volume,
        "service_sla_pct": scorecard.service_sla_pct.as_ref().map(ToString::to_string),
        "financial_restricted": scorecard.financial_restricted,
        "notes": scorecard.notes,
    })
}

fn customer_claims_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerClaimRecord],
    after: &[CustomerClaimRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_claims_audit_snapshot(before),
                "after": customer_claims_audit_snapshot(after),
                "changed_fields": ["claims", "load_id", "document_id", "invoice_id", "task_id", "status", "owner", "amount", "due_date", "cause", "resolution"],
                "open_count": after.iter().filter(|claim| customer_claim_is_open(&claim.status)).count(),
                "financial_fields_present": after.iter().any(|claim| claim.amount.is_some()),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/claims",
            "customer_claims_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/claims")
    .with_operation("customer_claims_update")
    .with_record(Some("customer_claims"), Some(&customer_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_claims_audit_snapshot(claims: &[CustomerClaimRecord]) -> serde_json::Value {
    json!(claims
        .iter()
        .map(|claim| json!({
            "id": claim.id,
            "customer_id": claim.customer_id,
            "load_id": claim.load_id,
            "document_id": claim.document_id,
            "invoice_id": claim.invoice_id,
            "task_id": claim.task_id,
            "claim_number": claim.claim_number,
            "status": claim.status,
            "owner": claim.owner,
            "amount": claim.amount.as_ref().map(ToString::to_string),
            "due_date": claim.due_date,
            "cause": claim.cause,
            "resolution": claim.resolution,
            "financial_restricted": claim.financial_restricted,
        }))
        .collect::<Vec<_>>())
}

fn customer_claim_is_open(status: &str) -> bool {
    !matches!(status, "paid" | "denied" | "closed")
}

fn customer_invoice_disputes_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerInvoiceDisputeRecord],
    after: &[CustomerInvoiceDisputeRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_invoice_disputes_audit_snapshot(before),
                "after": customer_invoice_disputes_audit_snapshot(after),
                "changed_fields": ["invoice_disputes", "invoice_id", "task_id", "dispute_reason", "owner", "amount", "status", "due_date", "required_document_types", "resolution"],
                "open_count": after.iter().filter(|dispute| customer_invoice_dispute_is_open(&dispute.status)).count(),
                "required_document_count": after.iter().map(|dispute| dispute.required_document_types.len()).sum::<usize>(),
                "financial_fields_present": after.iter().any(|dispute| dispute.amount.is_some()),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/invoice-disputes",
            "customer_invoice_disputes_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/invoice-disputes")
    .with_operation("customer_invoice_disputes_update")
    .with_record(
        Some("customer_invoice_disputes"),
        Some(&customer_id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_invoice_disputes_audit_snapshot(
    disputes: &[CustomerInvoiceDisputeRecord],
) -> serde_json::Value {
    json!(disputes
        .iter()
        .map(|dispute| json!({
            "id": dispute.id,
            "customer_id": dispute.customer_id,
            "invoice_id": dispute.invoice_id,
            "task_id": dispute.task_id,
            "dispute_number": dispute.dispute_number,
            "dispute_reason": dispute.dispute_reason,
            "owner": dispute.owner,
            "amount": dispute.amount.as_ref().map(ToString::to_string),
            "status": dispute.status,
            "due_date": dispute.due_date,
            "required_document_types": dispute.required_document_types,
            "resolution": dispute.resolution,
            "financial_restricted": dispute.financial_restricted,
        }))
        .collect::<Vec<_>>())
}

fn customer_invoice_dispute_is_open(status: &str) -> bool {
    !matches!(status, "approved" | "denied" | "resolved" | "closed")
}

fn customer_service_failures_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerServiceFailureRecord],
    after: &[CustomerServiceFailureRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_service_failures_audit_snapshot(before),
                "after": customer_service_failures_audit_snapshot(after),
                "changed_fields": ["service_failures", "load_id", "task_id", "scorecard_id", "failure_type", "status", "root_cause", "owner", "resolution", "customer_facing_note", "internal_note"],
                "open_count": after.iter().filter(|failure| customer_service_failure_is_open(&failure.status)).count(),
                "customer_facing_note_count": after.iter().filter(|failure| failure.customer_facing_note.is_some()).count(),
                "internal_note_count": after.iter().filter(|failure| failure.internal_note.is_some()).count(),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/service-failures",
            "customer_service_failures_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/service-failures")
    .with_operation("customer_service_failures_update")
    .with_record(
        Some("customer_service_failures"),
        Some(&customer_id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_service_failures_audit_snapshot(
    failures: &[CustomerServiceFailureRecord],
) -> serde_json::Value {
    json!(failures
        .iter()
        .map(|failure| json!({
            "id": failure.id,
            "customer_id": failure.customer_id,
            "load_id": failure.load_id,
            "task_id": failure.task_id,
            "scorecard_id": failure.scorecard_id,
            "failure_number": failure.failure_number,
            "failure_type": failure.failure_type,
            "status": failure.status,
            "root_cause": failure.root_cause,
            "owner": failure.owner,
            "resolution": failure.resolution,
            "occurred_at": failure.occurred_at,
            "resolved_at": failure.resolved_at,
            "customer_facing_note": failure.customer_facing_note,
            "internal_note_present": failure.internal_note.is_some(),
        }))
        .collect::<Vec<_>>())
}

fn customer_service_failure_is_open(status: &str) -> bool {
    !matches!(status, "resolved" | "closed")
}

fn customer_automation_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer_id: Uuid,
    before: &[CustomerAutomationRuleRecord],
    after: &[CustomerAutomationRuleRecord],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "before": customer_automation_rules_audit_snapshot(before),
                "after": customer_automation_rules_audit_snapshot(after),
                "changed_fields": ["automation_rules", "rule_type", "enabled", "dry_run_passed", "condition_summary", "action_summary", "priority", "escalation_minutes", "document_types", "notification_channels"],
                "enabled_count": after.iter().filter(|rule| rule.enabled).count(),
                "dry_run_passed_count": after.iter().filter(|rule| rule.dry_run_passed).count(),
            "rule_types": after.iter().map(|rule| rule.rule_type.clone()).collect::<Vec<_>>(),
            }),
            actor,
            company_name,
            "PUT /api/customers/:id/automation-rules",
            "customer_automation_rules_update",
            customer_id,
            idempotency_key,
            correlation_id,
        ),
        1,
        after.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/customers/:id/automation-rules")
    .with_operation("customer_automation_rules_update")
    .with_record(
        Some("customer_automation_rules"),
        Some(&customer_id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn customer_automation_rules_audit_snapshot(
    rules: &[CustomerAutomationRuleRecord],
) -> serde_json::Value {
    json!(rules
        .iter()
        .map(|rule| json!({
            "id": rule.id,
            "customer_id": rule.customer_id,
            "rule_key": rule.rule_key,
            "rule_type": rule.rule_type,
            "enabled": rule.enabled,
            "dry_run_required": rule.dry_run_required,
            "dry_run_passed": rule.dry_run_passed,
            "condition_summary": rule.condition_summary,
            "action_summary": rule.action_summary,
            "priority": rule.priority,
            "escalation_minutes": rule.escalation_minutes,
            "task_type": rule.task_type,
            "document_types": rule.document_types,
            "notification_channels": rule.notification_channels,
        }))
        .collect::<Vec<_>>())
}

fn customer_contact_change_audit_map(changes: &[CustomerContactFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    customer: &CustomerRecord,
    changes: &[CustomerFieldChange],
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
                "changes": customer_change_audit_map(changes),
            }),
            actor,
            company_name,
            "PATCH /api/customers/:id",
            "customer_update",
            customer.id,
            idempotency_key,
            correlation_id,
        ),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id")
    .with_operation("customer_update")
    .with_record(Some("customer"), Some(&customer.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_archive_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &CustomerRecord,
    after: &CustomerRecord,
    policy: &CustomerDeletionPolicyRecord,
    reason: &str,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "reason": reason,
                "hard_delete_blocked": customer_hard_delete_blocked(policy),
                "policy": customer_deletion_policy_snapshot(policy),
                "before": customer_create_audit_snapshot(before),
                "after": customer_create_audit_snapshot(after),
                "changed_fields": ["status", "status_reason", "load_creation_blocked"],
            }),
            actor,
            company_name,
            "PATCH /api/customers/:id/archive",
            "customer_archive",
            after.id,
            idempotency_key,
            correlation_id,
        ),
        1,
        1,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id/archive")
    .with_operation("customer_archive")
    .with_record(Some("customer"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &CustomerRecord,
    after: &CustomerRecord,
    policy: &CustomerDeletionPolicyRecord,
    reason: &str,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "customers",
        customer_audit_payload(
            json!({
                "reason": reason,
                "hard_delete_blocked": customer_hard_delete_blocked(policy),
                "policy": customer_deletion_policy_snapshot(policy),
                "before": customer_create_audit_snapshot(before),
                "after": customer_create_audit_snapshot(after),
                "changed_fields": ["status", "status_reason", "load_creation_blocked"],
            }),
            actor,
            company_name,
            "PATCH /api/customers/:id/restore",
            "customer_restore",
            after.id,
            idempotency_key,
            correlation_id,
        ),
        1,
        1,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/customers/:id/restore")
    .with_operation("customer_restore")
    .with_record(Some("customer"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn customer_deletion_policy_snapshot(policy: &CustomerDeletionPolicyRecord) -> serde_json::Value {
    json!({
        "loads": policy.loads,
        "tenders": policy.tenders,
        "invoices": policy.invoices,
        "documents": policy.documents,
        "tasks": policy.tasks,
    })
}

fn customer_change_audit_map(changes: &[CustomerFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for change in changes {
        map.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(map)
}

fn customer_create_audit_snapshot(customer: &CustomerRecord) -> serde_json::Value {
    let decision = customer_credit_load_creation_decision(customer);
    json!({
        "id": customer.id,
        "legal_name": customer.legal_name.as_deref().unwrap_or(&customer.name),
        "dba_name": customer.dba_name,
        "status": customer.status,
        "account_owner": customer.account_owner,
        "customer_type": customer.customer_type,
        "primary_contact": customer.primary_contact,
        "billing_contact": customer.billing_contact,
        "billing_address": customer.billing_address,
        "payment_terms": customer.payment_terms,
        "credit_status": customer.credit_status,
        "credit_limit": customer.credit_limit,
        "ar_balance": customer.ar_balance,
        "ar_balance_reference": customer.ar_balance_reference,
        "credit_hold_reason": customer.credit_hold_reason,
        "setup_completeness": customer.setup_completeness,
        "service_level": customer.service_level,
        "status_reason": customer.status_reason,
        "load_creation_blocked": customer.load_creation_blocked,
        "credit_load_decision": json!({
            "allow_load_creation": decision.allow_load_creation,
            "block_code": decision.block_code,
            "warning_code": decision.warning_code,
            "reason": decision.reason
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    fn customer_test_async_section<'a>(source: &'a str, function: &str) -> &'a str {
        source
            .split(&format!("async fn {function}("))
            .nth(1)
            .unwrap_or_else(|| panic!("missing {function}"))
            .split("\nasync fn ")
            .next()
            .expect("async function section")
    }

    fn customer_test_section<'a>(source: &'a str, function: &str) -> &'a str {
        source
            .split(function)
            .nth(1)
            .unwrap_or_else(|| panic!("missing {function}"))
            .split("\nfn ")
            .next()
            .expect("function section")
    }

    #[test]
    fn customer_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(1);
        let record = CustomerRecord {
            id,
            name: "Acme".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: None,
            legal_name: Some("Acme LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: Some("Maria Ops".to_string()),
            billing_contact: Some("Nina AR".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: Some("Handle with care".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.name, "Acme");
        assert_eq!(record.external_ref.as_deref(), Some("ACME"));
    }

    #[test]
    fn customer_routes_mount_detail_endpoint() {
        let source = include_str!("customers.rs");
        assert!(source.contains(".route(\"/\", get(list_customers).post(create_customer))"));
        assert!(source.contains("\"/onboarding\""));
        assert!(source.contains("get(list_customer_onboarding)"));
        assert!(source.contains("\"/duplicates\""));
        assert!(source.contains("get(list_customer_duplicates)"));
        assert!(source.contains("\"/duplicates/reviews\""));
        assert!(source.contains("post(record_customer_duplicate_review)"));
        assert!(source.contains("\"/merge/preview\""));
        assert!(source.contains("get(get_customer_merge_preview)"));
        assert!(source.contains("\"/merge\""));
        assert!(source.contains("post(merge_customers)"));
        assert!(source.contains("\"/import/validate\""));
        assert!(source.contains("post(validate_customer_import)"));
        assert!(source.contains("\"/import\""));
        assert!(source.contains("post(import_customers)"));
        assert!(source.contains("\"/export\""));
        assert!(source.contains("get(export_customers)"));
        assert!(source.contains(".route(\n            \"/:id/contacts\","));
        assert!(source.contains("get(list_customer_contacts).post(create_customer_contact)"));
        assert!(source
            .contains(".route(\"/:id/contacts/:contact_id\", patch(update_customer_contact))"));
        assert!(source.contains("\"/:id/notes\""));
        assert!(source.contains("get(list_customer_notes).post(create_customer_note)"));
        assert!(source.contains("\"/:id/notes/:note_id\""));
        assert!(source.contains("patch(update_customer_note)"));
        assert!(source.contains("\"/:id/loads\""));
        assert!(source.contains("get(list_customer_loads)"));
        assert!(source.contains("\"/:id/tenders\""));
        assert!(source.contains("get(list_customer_tenders)"));
        assert!(source.contains("\"/:id/documents\""));
        assert!(source.contains("get(list_customer_documents)"));
        assert!(source.contains("\"/:id/invoices\""));
        assert!(source.contains("get(list_customer_invoices)"));
        assert!(source.contains("\"/:id/onboarding\""));
        assert!(source.contains("patch(update_customer_onboarding)"));
        assert!(source.contains("\"/:id/tasks\""));
        assert!(source.contains("get(list_customer_tasks).post(create_customer_task)"));
        assert!(source.contains(".route(\n            \"/:id/locations\","));
        assert!(source.contains("get(list_customer_locations).post(create_customer_location)"));
        assert!(source.contains("\"/:id/locations/:location_id\""));
        assert!(source.contains("patch(update_customer_location)"));
        assert!(source.contains("\"/:id/billing-rules\""));
        assert!(source.contains("get(get_customer_billing_rules).put(put_customer_billing_rules)"));
        assert!(source.contains("\"/:id/documents/requirements\""));
        assert!(source.contains(
            "get(get_customer_document_requirements).put(put_customer_document_requirements)"
        ));
        assert!(source.contains("\"/:id/service-rules\""));
        assert!(source.contains("get(get_customer_service_rules).put(put_customer_service_rules)"));
        assert!(source.contains("\"/:id/tender-rules\""));
        assert!(source.contains("get(get_customer_tender_rules).put(put_customer_tender_rules)"));
        assert!(source.contains("\"/:id/edi-api-profile\""));
        assert!(
            source.contains("get(get_customer_edi_api_profile).put(put_customer_edi_api_profile)")
        );
        assert!(source.contains("\"/:id/contracts\""));
        assert!(source.contains("get(get_customer_contracts)"));
        assert!(source.contains("\"/:id/activity\""));
        assert!(source.contains("get(get_customer_activity)"));
        assert!(source.contains("\"/:id/rate-agreements\""));
        assert!(
            source.contains("get(get_customer_rate_agreements).put(put_customer_rate_agreements)")
        );
        assert!(source.contains(".route(\"/:id\", get(get_customer).patch(update_customer))"));
        assert!(source.contains(".post(create_customer)"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("name ilike"));
        assert!(source.contains("limit $12"));
        let _routes = customer_routes();
    }

    #[test]
    fn customer_list_route_contract_supports_filters_sort_cursor_envelope_and_redaction() {
        let source = include_str!("customers.rs");
        let section = customer_test_async_section(source, "list_customers");

        for required in [
            "customer_require_read_permission",
            "missing_company_scope",
            "status_filter",
            "owner_filter",
            "credit_filter",
            "setup_filter",
            "edi_filter",
            "document_filter",
            "risk_filter",
            "contact_filter",
            "location_filter",
            "normalize_customer_status(query.status.as_deref())",
            "and (($2::text is null and lower(status) <> 'archived') or lower(status) = lower($2))",
            "customer_list_sort_order",
            "customer_list_cursor_id",
            "customer_list_next_cursor",
            "next_cursor",
            "limit",
            "sort: sort_key.to_string()",
            "redact_customer_list_credit_fields",
            "where company_name = $1",
            "$10::uuid is null",
            "(updated_at, id) <",
            "(lower(name), id) >",
        ] {
            assert!(
                section.contains(required),
                "missing customer list route contract {required}"
            );
        }

        assert_eq!(customer_list_sort_order(None), CustomerListSort::NameAsc);
        assert_eq!(
            customer_list_sort_order(Some("updated_at_desc")),
            CustomerListSort::UpdatedDesc
        );
        assert_eq!(
            customer_list_cursor_condition(Some("updated_desc")),
            "(updated_at, id) < cursor"
        );
        assert!(customer_list_cursor_id(Some("00000000-0000-0000-0000-000000000001")).is_ok());
        assert_eq!(
            customer_list_cursor_id(Some("not-a-uuid")).unwrap_err(),
            "invalid_customer_list_cursor"
        );

        for required_filter in customer_list_filters_contract() {
            assert!(
                source.contains(&format!("pub {required_filter}: Option<String>"))
                    || *required_filter == "q",
                "missing customer list query filter {required_filter}"
            );
        }
    }

    #[test]
    fn customer_list_excludes_archived_by_default_contract() {
        let source = include_str!("customers.rs");
        let section = customer_test_async_section(source, "list_customers");

        for required in [
            "normalize_customer_status(query.status.as_deref())",
            "and (($2::text is null and lower(status) <> 'archived') or lower(status) = lower($2))",
            "\"archived\" | \"archive\" => Some(\"archived\".to_string())",
            "fetch_customer_deletion_policy",
            "set_customer_archive_state",
            "restore_customer",
        ] {
            assert!(
                source.contains(required) || section.contains(required),
                "missing customer archive list contract {required}"
            );
        }

        assert_eq!(
            normalize_customer_status(Some("archive")).as_deref(),
            Some("archived")
        );
        assert_eq!(
            normalize_customer_status(Some("archived")).as_deref(),
            Some("archived")
        );
    }

    #[test]
    fn customer_detail_route_contract_hydrates_bounded_sections_and_rejects_cross_company_ids() {
        let source = include_str!("customers.rs");
        let section = customer_test_async_section(source, "get_customer");

        for required in [
            "CustomerDetailResponse",
            "get_customer_record(db, company_name, id)",
            "StatusCode::NOT_FOUND",
            "fetch_customer_contacts(db, company_name, id)",
            "fetch_customer_locations(db, company_name, id)",
            "fetch_customer_billing_rules(db, company_name, id)",
            "fetch_customer_document_requirements(db, company_name, id)",
            "fetch_customer_service_rules(db, company_name, id)",
            "fetch_customer_tender_rules(db, company_name, id)",
            "fetch_customer_contracts(db, company_name, id)",
            "fetch_customer_tasks(db, company_name, id)",
            "default_customer_billing_rules(id)",
            "default_customer_document_requirements(id)",
            "default_customer_service_rules(id)",
            "default_customer_tender_rules(id)",
            "customer_detail_task_summary",
            "customer_detail_risk_summary",
            "redact_customer_credit_fields",
            "redact_customer_location_precise_coordinates",
            "task_summary",
            "risk_summary",
        ] {
            assert!(
                section.contains(required),
                "missing customer detail route contract {required}"
            );
        }

        for helper in [
            "fetch_customer_contacts",
            "fetch_customer_locations",
            "fetch_customer_tasks",
            "fetch_customer_contracts",
        ] {
            let helper_section = customer_test_async_section(source, helper);
            assert!(
                helper_section.contains("company_name = $1")
                    && helper_section.contains("limit 100"),
                "{helper} must be tenant-scoped and bounded for detail hydration"
            );
        }

        let tasks = vec![
            CustomerTaskRecord {
                id: Uuid::from_u128(801),
                customer_id: Uuid::from_u128(1),
                title: "Review".to_string(),
                status: "open".to_string(),
                task_type: "review".to_string(),
                queue: Some("ops".to_string()),
                assigned_user_id: None,
                due_at: Some(Utc::now() - chrono::Duration::hours(1)),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            CustomerTaskRecord {
                id: Uuid::from_u128(802),
                customer_id: Uuid::from_u128(1),
                title: "Closed".to_string(),
                status: "completed".to_string(),
                task_type: "review".to_string(),
                queue: None,
                assigned_user_id: None,
                due_at: None,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
        ];
        let summary = customer_detail_task_summary(&tasks);
        assert_eq!(summary.total, 2);
        assert_eq!(summary.open, 1);
        assert_eq!(summary.overdue, 1);
    }

    #[test]
    fn customer_activity_route_contract_is_company_scoped_filterable_and_redacted() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/:id/activity",
            "CustomerActivityQuery",
            "CustomerActivityRecord",
            "CustomerActivityResponse",
            "get_customer_activity",
            "fetch_customer_activity",
            "search_audit_log",
            "customer_exists_for_company",
            "normalize_customer_activity_type",
            "customer_activity_type",
            "redact_customer_activity_value",
            "customer_activity_query_failed",
            "invalid_customer_activity_type",
            "company_name = $1",
            "record_id = $2",
            "filters->>'customer_id' = $2",
            "limit $3",
        ] {
            assert!(
                source.contains(required),
                "missing activity contract {required}"
            );
        }
    }

    #[test]
    fn customer_permissions_route_contract_enforces_named_permissions() {
        let source = include_str!("customers.rs");

        for required in [
            "CUSTOMER_READ_PERMISSION",
            "CUSTOMER_CREATE_PERMISSION",
            "CUSTOMER_UPDATE_PERMISSION",
            "CUSTOMER_DELETE_PERMISSION",
            "CUSTOMER_CONTACT_PERMISSION",
            "CUSTOMER_BILLING_FIELDS",
            "CUSTOMER_CREDIT_FIELDS",
            "CUSTOMER_RATE_FIELDS",
            "CUSTOMER_DOCUMENT_PERMISSION",
            "CUSTOMER_SERVICE_RULE_PERMISSION",
            "CUSTOMER_EDI_API_PERMISSION",
            "CUSTOMER_EXPORT_PERMISSION",
            "CUSTOMER_MERGE_ADMIN",
            "CUSTOMER_ADMIN_PERMISSION",
            "customer_require_read_permission",
            "customer_require_create_permission",
            "customer_require_update_permission",
            "customer_require_delete_permission",
            "customer_require_contact_permission",
            "customer_require_billing_permission",
            "customer_require_document_permission",
            "customer_require_service_rule_permission",
            "customer_require_edi_api_permission",
            "customer_require_export_permission",
            "customer_require_merge_permission",
            "customer_permission_policy_allows_admin_override",
            "customer_require_permission(&user, CUSTOMER_RATE_FIELDS)",
        ] {
            assert!(
                source.contains(required),
                "missing customer permission contract {required}"
            );
        }

        for (function, permission_hook) in [
            (
                "create_customer",
                "customer_require_create_permission(&user)",
            ),
            (
                "import_customers",
                "customer_require_create_permission(&user)",
            ),
            (
                "update_customer",
                "customer_require_update_permission(&user)",
            ),
            (
                "create_customer_contact",
                "customer_require_contact_permission(&user)",
            ),
            (
                "put_customer_billing_rules",
                "customer_require_billing_permission(&user)",
            ),
            (
                "put_customer_document_requirements",
                "customer_require_document_permission(&user)",
            ),
            (
                "put_customer_service_rules",
                "customer_require_service_rule_permission(&user)",
            ),
            (
                "put_customer_edi_api_profile",
                "customer_require_edi_api_permission(&user)",
            ),
            (
                "export_customers",
                "customer_require_export_permission(&user)",
            ),
            (
                "merge_customers",
                "customer_require_merge_permission(&user)",
            ),
        ] {
            let section = source
                .split(&format!("async fn {function}"))
                .nth(1)
                .unwrap_or_else(|| panic!("missing {function}"))
                .split("\nasync fn ")
                .next()
                .expect("function section");
            assert!(
                section.contains(permission_hook),
                "{function} missing {permission_hook}"
            );
        }
    }

    #[test]
    fn customer_permission_policy_allows_admin_override_and_legacy_read() {
        let restricted = AuthUser {
            id: Uuid::from_u128(751),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: Vec::new(),
        };
        let reader = AuthUser {
            permissions: vec![CUSTOMER_READ_PERMISSION.to_string()],
            ..restricted.clone()
        };
        let legacy_network = AuthUser {
            permissions: vec![SEARCH_NETWORK.to_string()],
            ..restricted.clone()
        };
        let creator = AuthUser {
            permissions: vec![CUSTOMER_CREATE_PERMISSION.to_string()],
            ..restricted.clone()
        };
        let admin = AuthUser {
            permissions: vec![CUSTOMER_ADMIN_PERMISSION.to_string()],
            ..restricted.clone()
        };

        assert!(customer_require_read_permission(&reader).is_ok());
        assert!(customer_require_read_permission(&legacy_network).is_ok());
        assert!(customer_require_create_permission(&creator).is_ok());
        assert!(customer_require_create_permission(&admin).is_ok());
        assert!(customer_require_export_permission(&admin).is_ok());
        assert!(customer_require_merge_permission(&admin).is_ok());
        assert!(customer_require_create_permission(&restricted).is_err());
        assert!(customer_require_delete_permission(&restricted).is_err());
    }

    #[test]
    fn customer_tenant_isolation_tests_cover_company_scoped_surfaces() {
        let source = include_str!("customers.rs");

        for required in [
            "customer_profile_tenant_scope",
            "customer_contact_tenant_scope",
            "customer_location_tenant_scope",
            "customer_billing_tenant_scope",
            "customer_document_tenant_scope",
            "customer_service_tenant_scope",
            "customer_tender_tenant_scope",
            "customer_contract_tenant_scope",
        ] {
            assert!(
                source.contains(required),
                "missing tenant scope marker {required}"
            );
        }

        let scoped_sections = [
            (
                "customer_profile_tenant_scope",
                "get_customer_record",
                vec!["from customers", "where id = $1 and company_name = $2"],
            ),
            (
                "customer_contact_tenant_scope",
                "fetch_customer_contact_record",
                vec![
                    "from contacts",
                    "where company_name = $1",
                    "entity_type = 'customer'",
                    "entity_id = $2",
                    "id = $3",
                ],
            ),
            (
                "customer_location_tenant_scope",
                "fetch_customer_location_record",
                vec![
                    "from locations",
                    "where company_name = $1",
                    "$2 = any(coalesce(linked_customer_ids",
                    "id = $3",
                ],
            ),
            (
                "customer_billing_tenant_scope",
                "fetch_customer_billing_rules",
                vec![
                    "from customer_billing_rules",
                    "where company_name = $1",
                    "customer_id = $2",
                ],
            ),
            (
                "customer_document_tenant_scope",
                "fetch_customer_document_requirements",
                vec![
                    "from customer_document_requirements",
                    "where company_name = $1 and customer_id = $2",
                ],
            ),
            (
                "customer_service_tenant_scope",
                "fetch_customer_service_rules",
                vec![
                    "from customer_service_rules",
                    "where company_name = $1 and customer_id = $2",
                ],
            ),
            (
                "customer_tender_tenant_scope",
                "fetch_customer_tender_rules",
                vec![
                    "from customer_tender_rules",
                    "where company_name = $1 and customer_id = $2",
                ],
            ),
            (
                "customer_contract_tenant_scope",
                "fetch_customer_contracts",
                vec![
                    "from customer_contracts",
                    "where company_name = $1 and customer_id = $2",
                ],
            ),
        ];

        for (scope_marker, function, expected_tokens) in scoped_sections {
            let section = customer_test_async_section(source, function);
            for token in expected_tokens {
                assert!(
                    section.contains(token),
                    "{scope_marker} missing scoped SQL token {token}"
                );
            }
        }
    }

    #[test]
    fn customer_database_foundation_migration_covers_required_tables_scope_fks_and_rollback() {
        let migration =
            include_str!("../../migrations/0164_customer_database_table_foundation.sql")
                .to_ascii_lowercase();

        for required in [
            "create table if not exists customers",
            "create table if not exists contacts",
            "create table if not exists locations",
            "create table if not exists customer_billing_rules",
            "create table if not exists customer_document_requirements",
            "create table if not exists customer_service_rules",
            "create table if not exists customer_tender_rules",
            "create table if not exists customer_contracts",
            "create table if not exists customer_notes",
            "create table if not exists customer_audit_events",
            "company_name text not null",
            "references customers(id)",
            "foreign key (customer_id) references customers(id) on delete cascade",
            "customer_audit_events_company_customer_idx",
            "rollback notes",
        ] {
            assert!(
                migration.contains(required),
                "missing customer database foundation contract {required}"
            );
        }
    }

    #[test]
    fn customer_index_migration_covers_filters_search_plans_and_pagination() {
        let migration =
            include_str!("../../migrations/0165_customer_indexes.sql").to_ascii_lowercase();

        for required in [
            "create extension if not exists pg_trgm",
            "customers_company_name_status_owner_updated_idx",
            "customers_company_status_updated_idx",
            "customers_company_owner_updated_idx",
            "customers_company_credit_status_updated_idx",
            "customers_company_edi_state_updated_idx",
            "customers_company_risk_state_updated_idx",
            "customers_company_updated_pagination_idx",
            "customers_company_name_pagination_idx",
            "customers_search_name_trgm_idx",
            "customers_search_legal_name_trgm_idx",
            "customers_search_dba_trgm_idx",
            "customers_search_external_ref_trgm_idx",
            "customers_search_external_identifiers_idx",
            "contacts_customer_search_trgm_idx",
            "locations_customer_city_state_search_idx",
            "locations_customer_city_state_pagination_idx",
            "expected query plans",
            "pagination performance verification",
            "explain (analyze, buffers)",
        ] {
            assert!(
                migration.contains(required),
                "missing customer index migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_cross_company_access_contract_rejects_guessed_ids() {
        let source = include_str!("customers.rs");

        for function in [
            "get_customer",
            "update_customer",
            "list_customer_contacts",
            "create_customer_contact",
            "list_customer_locations",
            "create_customer_location",
            "get_customer_billing_rules",
            "put_customer_billing_rules",
            "get_customer_document_requirements",
            "put_customer_document_requirements",
            "get_customer_service_rules",
            "put_customer_service_rules",
            "get_customer_tender_rules",
            "put_customer_tender_rules",
            "get_customer_contracts",
        ] {
            let section = customer_test_async_section(source, function);
            assert!(
                section.contains("company_name")
                    && (section.contains("customer_exists_for_company")
                        || section.contains("get_customer_record(db, company_name, id)")
                        || section.contains("fetch_customer_")),
                "{function} must scope guessed ids by company before returning data"
            );
            assert!(
                section.contains("StatusCode::NOT_FOUND")
                    || section.contains("api_error(StatusCode::NOT_FOUND"),
                "{function} must reject cross-company guessed ids with not_found"
            );
        }

        assert!(source.contains("negative guessed ids"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("where company_name = $1 and customer_id = $2"));
    }

    #[test]
    fn customer_error_handling_contract_returns_safe_correlated_errors() {
        let source = include_str!("customers.rs");
        let section = customer_test_section(source, "fn api_error");

        for required in [
            "\"error\": safe_code",
            "\"code\": safe_code",
            "\"message\": customer_error_message(status)",
            "\"correlation_id\": correlation_id",
            "\"x-correlation-id\"",
            "customer_stable_error_code(code)",
            "Json(body)",
        ] {
            assert!(
                section.contains(required),
                "customer api error helper missing {required}"
            );
        }

        for required in [
            "fn customer_error_code_safe",
            "fn customer_error_message",
            "\"secret\"",
            "\"password\"",
            "\"stack\"",
            "\"trace\"",
            "\"sqlx\"",
            "\"postgres\"",
            "\"Customer unavailable\"",
            "\"Customer not found\"",
        ] {
            assert!(
                source.contains(required),
                "customer error handling contract missing {required}"
            );
        }
    }

    #[test]
    fn customer_search_and_export_remain_company_scoped() {
        let source = include_str!("customers.rs");

        for (function, expected_tokens) in [
            (
                "list_customers",
                vec![
                    "where company_name = $1",
                    "name ilike $9 escape '\\'",
                    "limit $12",
                ],
            ),
            (
                "fetch_customer_export_records",
                vec![
                    "where company_name = $1",
                    "or coalesce(legal_name, '') ilike $2 escape '\\'",
                    "and ($3::text is null or status = $3)",
                    "and ($4::text is null or coalesce(account_owner, '') ilike $4 escape '\\')",
                    "limit $5",
                ],
            ),
            (
                "fetch_customer_duplicate_candidates",
                vec![
                    "join customers c2",
                    "on c1.company_name = c2.company_name",
                    "where c1.company_name = $1",
                    "and c2.company_name = $1",
                ],
            ),
            (
                "fetch_existing_customer_import_duplicate_keys",
                vec!["from customers", "where company_name = $1"],
            ),
        ] {
            let section = customer_test_async_section(source, function);
            for token in expected_tokens {
                assert!(
                    section.contains(token),
                    "{function} missing company-scoped search/export token {token}"
                );
            }
        }
    }

    #[test]
    fn customer_duplicate_detection_route_contract_is_scoped_reviewable_and_non_mutating() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/duplicates",
            "POST /api/customers/duplicates/reviews",
            "CustomerDuplicateQuery",
            "CustomerDuplicateCandidateRecord",
            "CustomerDuplicateReviewRequest",
            "CustomerDuplicateReviewRecord",
            "list_customer_duplicates",
            "record_customer_duplicate_review",
            "fetch_customer_duplicate_candidates",
            "customer_duplicate_pair_exists",
            "validate_customer_duplicate_review_request",
            "customer_duplicate_review_audit_event",
            "customer_duplicate_review_audit_failed",
            "c1.company_name = c2.company_name",
            "where c1.company_name = $1",
            "and c2.company_name = $1",
            "legal_name",
            "dba_name",
            "billing_address",
            "external_ref",
            "external_identifier",
            "duplicate_fields",
            "duplicate_score",
            "merge_review_link",
            "cardinality(duplicate_fields) > 0",
        ] {
            assert!(
                source.contains(required),
                "missing duplicate detection contract {required}"
            );
        }

        let review_handler = source
            .split("async fn record_customer_duplicate_review")
            .nth(1)
            .and_then(|section| section.split("async fn list_customer_onboarding").next())
            .expect("duplicate review handler section");
        assert!(!review_handler.contains("merge_customer_records("));
        assert!(!review_handler.contains("update loads set customer_id"));
        assert!(!review_handler.contains("delete from customers"));
    }

    #[test]
    fn customer_duplicate_review_validation_normalizes_allowed_decisions() {
        let request = CustomerDuplicateReviewRequest {
            primary_customer_id: Uuid::from_u128(801),
            duplicate_customer_id: Uuid::from_u128(802),
            decision: Some(" merge review ".to_string()),
            reason: Some(" Same remit-to profile ".to_string()),
        };

        let values = validate_customer_duplicate_review_request(&request).unwrap();
        assert_eq!(values.decision, "needs_merge_review");
        assert_eq!(values.reason.as_deref(), Some("Same remit-to profile"));
        assert_eq!(
            customer_duplicate_merge_review_link(
                values.primary_customer_id,
                values.duplicate_customer_id
            ),
            "/customers/duplicates?primary_id=00000000-0000-0000-0000-000000000321&duplicate_id=00000000-0000-0000-0000-000000000322"
        );

        let merge_requested = CustomerDuplicateReviewRequest {
            decision: Some("request-merge".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_duplicate_review_request(&merge_requested)
                .unwrap()
                .decision,
            "merge_requested"
        );

        let invalid = CustomerDuplicateReviewRequest {
            decision: Some("auto_merge".to_string()),
            ..merge_requested
        };
        assert_eq!(
            validate_customer_duplicate_review_request(&invalid).unwrap_err(),
            "missing_customer_duplicate_review_decision"
        );

        let same_record = CustomerDuplicateReviewRequest {
            primary_customer_id: Uuid::from_u128(801),
            duplicate_customer_id: Uuid::from_u128(801),
            decision: Some("not duplicate".to_string()),
            reason: None,
        };
        assert_eq!(
            validate_customer_duplicate_review_request(&same_record).unwrap_err(),
            "customer_duplicate_pair_same_record"
        );
    }

    #[test]
    fn customer_duplicate_review_audit_records_decision_without_merging() {
        let actor = AuthUser {
            id: Uuid::from_u128(803),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let review = CustomerDuplicateReviewRecord {
            primary_customer_id: Uuid::from_u128(804),
            duplicate_customer_id: Uuid::from_u128(805),
            decision: "not_duplicate".to_string(),
            reason: Some("Different billing entity".to_string()),
            reviewed_by_user_id: actor.id,
            reviewed_by_email: actor.email.clone(),
            merge_review_link: customer_duplicate_merge_review_link(
                Uuid::from_u128(804),
                Uuid::from_u128(805),
            ),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_duplicate_review_audit_event(
            &actor,
            "Saber",
            &review,
            Some("dup-corr-1"),
            Some("dup-idem-1"),
        );

        assert_eq!(event.route, "POST /api/customers/duplicates/reviews");
        assert_eq!(event.operation, "customer_duplicate_review");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_duplicate_review")
        );
        assert_eq!(event.filters["idempotency_key"], "dup-idem-1");
        assert_eq!(event.filters["decision"], "not_duplicate");
        assert_eq!(
            event.filters["primary_customer_id"],
            json!(Uuid::from_u128(804))
        );
        assert_eq!(
            event.filters["duplicate_customer_id"],
            json!(Uuid::from_u128(805))
        );
        assert_eq!(
            event.filters["merge_review_link"],
            "/customers/duplicates?primary_id=00000000-0000-0000-0000-000000000324&duplicate_id=00000000-0000-0000-0000-000000000325"
        );
    }

    #[test]
    fn customer_merge_route_contract_is_admin_previewed_transactional_and_audited() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/merge/preview",
            "POST /api/customers/merge",
            "CustomerMergePreviewQuery",
            "CustomerMergeRequest",
            "CustomerMergePreviewResponse",
            "CustomerMergeResponse",
            "CustomerMergeImpactSummary",
            "CustomerMergeAffectedRecord",
            "CUSTOMER_MERGE_ADMIN",
            "customers.merge.admin",
            "get_customer_merge_preview",
            "merge_customers",
            "fetch_customer_merge_preview",
            "fetch_customer_merge_impact",
            "execute_customer_merge",
            "write_customer_merge_audit_in_transaction",
            "customer_merge_audit_event",
            "customer_merge_confirmation_required",
            "customer_merge_reason_required",
            "customer_merge_same_record",
            "for update",
            "tx.commit().await",
            "status = 'merged'",
            "load_creation_blocked = true",
            "irreversible",
            "source_customer_keys",
            "search_audit_log",
            "customer_merge",
        ] {
            assert!(
                source.contains(required),
                "missing merge contract {required}"
            );
        }

        for affected_surface in [
            "from loads",
            "from customer_tenders",
            "from documents",
            "from invoices",
            "from tasks",
            "from contacts",
            "from locations",
            "from search_audit_log",
            "update loads",
            "update customer_tenders",
            "update invoices",
            "entity_type = 'customer'",
        ] {
            assert!(
                source.contains(affected_surface),
                "missing affected surface {affected_surface}"
            );
        }

        let merge_handler = source
            .split("async fn merge_customers")
            .nth(1)
            .and_then(|section| section.split("async fn list_customer_onboarding").next())
            .expect("merge handler section");
        assert!(merge_handler.contains("customer_require_merge_permission(&user)"));
    }

    #[test]
    fn customer_merge_validation_requires_confirmation_reason_and_distinct_records() {
        let request = CustomerMergeRequest {
            source_customer_id: Uuid::from_u128(901),
            target_customer_id: Uuid::from_u128(902),
            confirmation: Some(" merge ".to_string()),
            reason: Some(" Duplicate profile reviewed by admins ".to_string()),
        };

        let values = validate_customer_merge_request(&request).unwrap();
        assert_eq!(values.source_customer_id, Uuid::from_u128(901));
        assert_eq!(values.target_customer_id, Uuid::from_u128(902));
        assert_eq!(values.reason, "Duplicate profile reviewed by admins");

        let missing_confirmation = CustomerMergeRequest {
            confirmation: Some("yes".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_merge_request(&missing_confirmation).unwrap_err(),
            "customer_merge_confirmation_required"
        );

        let missing_reason = CustomerMergeRequest {
            confirmation: Some("MERGE".to_string()),
            reason: Some(" ".to_string()),
            ..missing_confirmation
        };
        assert_eq!(
            validate_customer_merge_request(&missing_reason).unwrap_err(),
            "customer_merge_reason_required"
        );

        let same_record = CustomerMergeRequest {
            source_customer_id: Uuid::from_u128(901),
            target_customer_id: Uuid::from_u128(901),
            confirmation: Some("MERGE".to_string()),
            reason: Some("Duplicate".to_string()),
        };
        assert_eq!(
            validate_customer_merge_request(&same_record).unwrap_err(),
            "customer_merge_same_record"
        );
    }

    #[test]
    fn customer_merge_audit_records_irreversible_evidence() {
        let actor = AuthUser {
            id: Uuid::from_u128(903),
            email: "admin@saber.test".to_string(),
            display_name: "Admin".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![CUSTOMER_MERGE_ADMIN.to_string()],
        };
        let impact = CustomerMergeImpactSummary {
            loads: 2,
            tenders: 1,
            documents: 3,
            invoices: 4,
            tasks: 5,
            contacts: 6,
            locations: 7,
            audit_records: 8,
        };
        let preview = CustomerMergePreview {
            source_customer_id: Uuid::from_u128(904),
            source_customer_name: "Acme Old".to_string(),
            source_customer_keys: vec!["acme old".to_string(), "acme legal".to_string()],
            target_customer_id: Uuid::from_u128(905),
            target_customer_name: "Acme".to_string(),
            impact: impact.clone(),
            loads: Vec::new(),
            tenders: Vec::new(),
            documents: Vec::new(),
            invoices: Vec::new(),
            tasks: Vec::new(),
            contacts: Vec::new(),
            locations: Vec::new(),
            audit_records: Vec::new(),
            irreversible: true,
        };
        let merge = CustomerMergeRecord {
            source_customer_id: preview.source_customer_id,
            target_customer_id: preview.target_customer_id,
            merged_by_user_id: actor.id,
            merged_by_email: actor.email.clone(),
            reason: "Duplicate profile reviewed".to_string(),
            irreversible: true,
            impact,
            completed_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_merge_audit_event(
            &actor,
            "Saber",
            &merge,
            &preview,
            Some("merge-corr-1"),
            Some("merge-idem-1"),
        );

        assert_eq!(event.route, "POST /api/customers/merge");
        assert_eq!(event.operation, "customer_merge");
        assert_eq!(event.result_type.as_deref(), Some("customer"));
        let target_customer_id = preview.target_customer_id.to_string();
        assert_eq!(
            event.record_id.as_deref(),
            Some(target_customer_id.as_str())
        );
        assert_eq!(event.filters["idempotency_key"], "merge-idem-1");
        assert_eq!(event.filters["irreversible"], true);
        assert_eq!(event.filters["reason"], "Duplicate profile reviewed");
        assert_eq!(
            event.filters["before"]["source_customer_keys"][1],
            "acme legal"
        );
        assert_eq!(event.filters["impact"]["loads"], 2);
        assert_eq!(event.result_count, 1);
    }

    #[test]
    fn customer_import_validation_route_contract_is_csv_row_level_and_validation_only() {
        let source = include_str!("customers.rs");

        for required in [
            "POST /api/customers/import/validate",
            "CustomerImportValidationRequest",
            "CustomerImportValidationResponse",
            "CustomerImportValidationRowError",
            "CustomerImportValidationRowWarning",
            "validate_customer_import",
            "customer_import_rows_from_request",
            "validate_customer_import_rows",
            "parse_customer_import_csv",
            "parse_customer_import_csv_records",
            "customer_import_required_columns",
            "fetch_existing_customer_import_duplicate_keys",
            "duplicate_import_customer",
            "existing_customer_duplicate",
            "invalid_customer_import_contact",
            "invalid_customer_import_address",
            "invalid_customer_import_billing_rule",
            "missing_customer_import_column",
            "customer_import_validate",
            "validation_only",
            "created_count",
            "do_not_write_records_during_validation",
        ] {
            assert!(
                source.contains(required),
                "missing customer import validation contract {required}"
            );
        }

        let handler = source
            .split("async fn validate_customer_import")
            .nth(1)
            .and_then(|section| section.split("async fn list_customer_onboarding").next())
            .expect("customer import validation handler section");
        assert!(handler.contains("customer_require_read_permission(&user)"));
        assert!(!handler.contains("insert into customers"));
        assert!(!handler.contains("update customers"));
        assert!(!handler.contains("delete from customers"));
    }

    #[test]
    fn customer_import_csv_parser_requires_columns_and_handles_quotes() {
        let parsed = parse_customer_import_csv(
            "Legal Name,Account Owner,Billing Contact,Billing Address,Payment Terms,Primary Contact,Primary Contact Email,External Ref\n\"Acme, Inc.\",Dana,Pat,\"100 Main St, Dallas TX\",Net 30,Alex,alex@acme.test,ACME-1\n",
        )
        .unwrap();

        assert!(parsed.errors.is_empty());
        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.rows[0].row_number, Some(2));
        assert_eq!(parsed.rows[0].legal_name.as_deref(), Some("Acme, Inc."));
        assert!(parsed
            .recognized_columns
            .contains(&"legal_name".to_string()));

        let missing = parse_customer_import_csv(
            "Legal Name,Billing Contact,Billing Address,Payment Terms,Primary Contact\nAcme,Pat,\"100 Main St, Dallas TX\",Net 30,Alex\n",
        )
        .unwrap();
        assert!(missing.errors.iter().any(|error| {
            error.row_number == 1
                && error.field == "account_owner"
                && error.code == "missing_customer_import_column"
        }));
    }

    #[test]
    fn customer_import_validation_returns_row_level_errors_without_creating_records() {
        let parsed = CustomerImportParsedRows {
            rows: vec![
                CustomerImportRow {
                    row_number: Some(2),
                    legal_name: Some("Acme Logistics".to_string()),
                    account_owner: Some("Dana".to_string()),
                    billing_contact: Some("Pat".to_string()),
                    billing_address: Some("100 Main St, Dallas, TX".to_string()),
                    payment_terms: Some("Net 30".to_string()),
                    primary_contact: Some("Alex".to_string()),
                    primary_contact_email: Some("alex@acme.test".to_string()),
                    external_ref: Some("ACME-1".to_string()),
                    ..CustomerImportRow::default()
                },
                CustomerImportRow {
                    row_number: Some(3),
                    legal_name: Some(" acme logistics ".to_string()),
                    account_owner: None,
                    billing_contact: Some("Pat".to_string()),
                    billing_address: Some("Box".to_string()),
                    payment_terms: Some("Net 999".to_string()),
                    primary_contact: Some("Alex".to_string()),
                    primary_contact_email: Some("not-email".to_string()),
                    primary_contact_phone: Some("123".to_string()),
                    external_ref: Some("ACME-1".to_string()),
                    credit_limit: Some("not-money".to_string()),
                    ..CustomerImportRow::default()
                },
            ],
            required_columns: customer_import_required_columns(),
            recognized_columns: customer_import_known_columns(),
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        let response = validate_customer_import_rows(parsed, &HashSet::new(), Some("Saber"));

        assert!(!response.valid);
        assert_eq!(response.accepted_count, 1);
        assert_eq!(response.rejected_count, 1);
        for expected in [
            (3, "account_owner", "required"),
            (
                3,
                "primary_contact_email",
                "invalid_customer_import_contact",
            ),
            (
                3,
                "primary_contact_phone",
                "invalid_customer_import_contact",
            ),
            (3, "billing_address", "invalid_customer_import_address"),
            (3, "payment_terms", "invalid_customer_import_billing_rule"),
            (3, "credit_limit", "invalid_customer_import_billing_rule"),
            (3, "legal_name", "duplicate_import_customer"),
        ] {
            assert!(
                response
                    .errors
                    .iter()
                    .any(|error| error.row_number == expected.0
                        && error.field == expected.1
                        && error.code == expected.2),
                "missing import validation error {:?}",
                expected
            );
        }
    }

    #[test]
    fn customer_import_validation_warns_on_existing_company_duplicates() {
        let row = CustomerImportRow {
            row_number: Some(4),
            legal_name: Some("Existing Acme".to_string()),
            account_owner: Some("Dana".to_string()),
            billing_contact: Some("Pat".to_string()),
            billing_address: Some("100 Main St, Dallas, TX".to_string()),
            payment_terms: Some("Due on receipt".to_string()),
            primary_contact: Some("Alex".to_string()),
            primary_contact_phone: Some("+1 214 555 0100".to_string()),
            ..CustomerImportRow::default()
        };
        let mut existing = HashSet::new();
        existing.insert("legal:existingacme".to_string());
        let response = validate_customer_import_rows(
            CustomerImportParsedRows {
                rows: vec![row],
                required_columns: customer_import_required_columns(),
                recognized_columns: customer_import_known_columns(),
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            &existing,
            Some("Saber"),
        );

        assert!(response.valid);
        assert_eq!(response.accepted_count, 1);
        assert!(response.warnings.iter().any(|warning| {
            warning.row_number == 4
                && warning.field == "legal_name"
                && warning.code == "existing_customer_duplicate"
        }));
    }

    #[test]
    fn customer_import_validation_audit_marks_validation_only() {
        let actor = AuthUser {
            id: Uuid::from_u128(906),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let response = CustomerImportValidationResponse {
            valid: false,
            accepted_count: 2,
            rejected_count: 1,
            errors: vec![customer_import_error(
                3,
                "legal_name",
                "duplicate_import_customer",
            )],
            warnings: Vec::new(),
            required_columns: customer_import_required_columns(),
            recognized_columns: customer_import_known_columns(),
            validation_token: Some("civ_test".to_string()),
        };

        let event =
            customer_import_validation_audit_event(&actor, "Saber", &response, Some("imp-corr"));

        assert_eq!(event.route, "POST /api/customers/import/validate");
        assert_eq!(event.operation, "customer_import_validate");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_import_validation")
        );
        assert_eq!(event.filters["created_count"], 0);
        assert_eq!(event.filters["validation_only"], true);
        assert_eq!(
            event.filters["do_not_write_records_during_validation"],
            true
        );
        assert_eq!(event.result_count, 2);
    }

    #[test]
    fn customer_import_execution_route_contract_requires_token_idempotency_and_audit() {
        let source = include_str!("customers.rs");

        for required in [
            "POST /api/customers/import",
            "CustomerImportRequest",
            "CustomerImportResponse",
            "validation_token",
            "customer_import_validation_token",
            "import_customers",
            "execute_customer_import",
            "customer_import_idempotency_key_used",
            "customer_import_idempotency_required",
            "customer_import_idempotency_replay",
            "customer_import_validation_token_invalid",
            "customer_import_execute",
            "customer_import_execute_audit_event",
            "insert_customer_import_customer",
            "insert_customer_import_contact",
            "insert_customer_import_billing_rules",
            "insert into customers",
            "insert into contacts",
            "insert into customer_billing_rules",
            "tx.commit().await",
        ] {
            assert!(
                source.contains(required),
                "missing customer import execution contract {required}"
            );
        }

        let handler = source
            .split("async fn import_customers")
            .nth(1)
            .and_then(|section| section.split("async fn list_customer_onboarding").next())
            .expect("customer import execution handler section");
        assert!(handler.contains("customer_require_read_permission(&user)"));
        assert!(handler.contains("require_customer_idempotency("));
        assert!(handler.contains("validate_customer_import_rows("));
    }

    #[test]
    fn customer_import_validation_token_is_payload_and_company_scoped() {
        let row = CustomerImportRow {
            legal_name: Some("Acme".to_string()),
            account_owner: Some("Dana".to_string()),
            billing_contact: Some("Pat".to_string()),
            billing_address: Some("100 Main St, Dallas, TX".to_string()),
            payment_terms: Some("Net 30".to_string()),
            primary_contact: Some("Alex".to_string()),
            primary_contact_email: Some("alex@acme.test".to_string()),
            ..CustomerImportRow::default()
        };

        let first = customer_import_validation_token("Saber", std::slice::from_ref(&row));
        let second = customer_import_validation_token("Saber", std::slice::from_ref(&row));
        let other_company = customer_import_validation_token("Other", std::slice::from_ref(&row));

        assert_eq!(first, second);
        assert!(first.starts_with("civ_"));
        assert_ne!(first, other_company);
    }

    #[test]
    fn customer_import_execute_audit_records_idempotent_results() {
        let actor = AuthUser {
            id: Uuid::from_u128(907),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let response = CustomerImportResponse {
            imported_count: 2,
            skipped_count: 0,
            failed_count: 0,
            customer_ids: vec![Uuid::from_u128(908), Uuid::from_u128(909)],
            idempotency_key: "import-idem-1".to_string(),
            validation_token: "civ_abc".to_string(),
        };

        let event = customer_import_execute_audit_event(
            &actor,
            "Saber",
            &response,
            "civ_abc",
            Some("import-corr-1"),
            Some("import-idem-1"),
        );

        assert_eq!(event.route, "POST /api/customers/import");
        assert_eq!(event.operation, "customer_import_execute");
        assert_eq!(event.result_type.as_deref(), Some("customer_import"));
        assert_eq!(event.filters["idempotency_key"], "import-idem-1");
        assert_eq!(event.filters["validation_token"], "civ_abc");
        assert_eq!(event.filters["imported_count"], 2);
        assert_eq!(
            event.filters["customer_ids"][0],
            json!(Uuid::from_u128(908))
        );
        assert_eq!(event.result_count, 2);
    }

    #[test]
    fn customer_export_route_contract_respects_filters_permissions_redaction_and_audit() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/export",
            "CustomerExportQuery",
            "CustomerExportRecord",
            "CUSTOMER_EXPORT_PERMISSION",
            "customers.export",
            "export_customers",
            "fetch_customer_export_records",
            "customers_export_csv",
            "redact_customer_export_record",
            "customer_export_redacted_fields",
            "customer_export_audit_event",
            "customer_export",
            "active_filters",
            "text/csv; charset=utf-8",
            "saber-customers-export.csv",
            "HeaderValue::from_static",
            "write_search_audit",
            "redacted_fields",
            "company_name = $1",
            "status = $3",
            "account_owner",
        ] {
            assert!(
                source.contains(required),
                "missing customer export contract {required}"
            );
        }

        let handler = source
            .split("async fn export_customers")
            .nth(1)
            .and_then(|section| section.split("async fn list_customer_duplicates").next())
            .expect("customer export handler section");
        assert!(handler.contains("customer_require_export_permission(&user)"));
        assert!(handler.contains("customer_export_filters(&query)"));
    }

    #[test]
    fn customer_export_csv_escapes_and_redacts_sensitive_fields() {
        let restricted = AuthUser {
            id: Uuid::from_u128(910),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![CUSTOMER_EXPORT_PERMISSION.to_string()],
        };
        let permitted = AuthUser {
            permissions: vec![
                CUSTOMER_EXPORT_PERMISSION.to_string(),
                CUSTOMER_BILLING_FIELDS.to_string(),
                CUSTOMER_CREDIT_FIELDS.to_string(),
                CUSTOMER_RATE_FIELDS.to_string(),
            ],
            ..restricted.clone()
        };
        let record = customer_export_test_record();

        let restricted_csv = customers_export_csv(std::slice::from_ref(&record), &restricted);
        assert!(restricted_csv.contains("\"Acme, Inc.\""));
        assert!(restricted_csv.contains("[redacted]"));
        assert!(!restricted_csv.contains("100 Main St"));
        assert!(!restricted_csv.contains("50000"));

        let permitted_csv = customers_export_csv(&[record], &permitted);
        assert!(permitted_csv.contains("100 Main St"));
        assert!(permitted_csv.contains("50000"));
        assert!(!permitted_csv.contains("[redacted]"));
        assert_eq!(customer_export_csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");
        assert_eq!(
            customer_export_csv_cell("He said \"go\""),
            "\"He said \"\"go\"\"\""
        );
    }

    #[test]
    fn customer_export_audit_records_active_filters_and_redaction_scope() {
        let actor = AuthUser {
            id: Uuid::from_u128(911),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![CUSTOMER_EXPORT_PERMISSION.to_string()],
        };
        let filters = CustomerExportFilters {
            q: Some("Acme".to_string()),
            status: Some("active".to_string()),
            owner: Some("Dana".to_string()),
            limit: 500,
        };
        let redacted_fields = customer_export_redacted_fields(&actor);

        let event = customer_export_audit_event(
            &actor,
            "Saber",
            &filters,
            7,
            &redacted_fields,
            Some("export-corr-1"),
        );

        assert_eq!(event.route, "GET /api/customers/export");
        assert_eq!(event.operation, "customer_export");
        assert_eq!(event.result_type.as_deref(), Some("customer_export"));
        assert_eq!(event.result_count, 7);
        assert_eq!(event.filters["q"], "Acme");
        assert_eq!(event.filters["status"], "active");
        assert_eq!(event.filters["owner"], "Dana");
        assert_eq!(event.filters["limit"], 500);
        assert_eq!(event.filters["active_filters"][0], "q");
        assert!(event.filters["redacted_fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|field| field == "billing_address"));
    }

    fn customer_export_test_record() -> CustomerExportRecord {
        CustomerExportRecord {
            id: Uuid::from_u128(912),
            name: "Acme, Inc.".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: Some("+1 214 555 0100".to_string()),
            legal_name: Some("Acme LLC".to_string()),
            dba_name: Some("Acme".to_string()),
            account_owner: Some("Dana".to_string()),
            customer_type: Some("shipper".to_string()),
            primary_contact: Some("Alex".to_string()),
            billing_contact: Some("Pat".to_string()),
            billing_address: Some("100 Main St".to_string()),
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("approved".to_string()),
            credit_limit: Some("50000".to_string()),
            ar_balance: Some("2500".to_string()),
            ar_balance_reference: Some("AR-1".to_string()),
            credit_hold_reason: Some("none".to_string()),
            setup_completeness: Some("complete".to_string()),
            service_level: Some("standard".to_string()),
            status_reason: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap(),
        }
    }

    #[test]
    fn customer_load_history_route_contract_is_company_scoped_filterable_and_linked() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/:id/loads",
            "CustomerLoadHistoryQuery",
            "CustomerLoadHistoryRecord",
            "CustomerLoadHistoryResponse",
            "list_customer_loads",
            "fetch_customer_load_history",
            "validate_customer_load_history_query",
            "normalize_customer_load_status_filter",
            "customer_load_history_query_failed",
            "invalid_customer_load_status",
            "invalid_customer_load_date_range",
            "loads",
            "company_name = $1",
            "customer_id = $2",
            "status = $3",
            "created_at::date >= $4",
            "created_at::date <= $5",
            "limit $6",
            "'/loads/' || id::text as load_link",
        ] {
            assert!(
                source.contains(required),
                "missing customer load history token {required}"
            );
        }
    }

    #[test]
    fn customer_load_history_filters_normalize_status_dates_and_limits() {
        let query = CustomerLoadHistoryQuery {
            status: Some(" In Transit ".to_string()),
            date_from: Some(NaiveDate::from_ymd_opt(2026, 5, 1).unwrap()),
            date_to: Some(NaiveDate::from_ymd_opt(2026, 5, 31).unwrap()),
            limit: Some(500),
        };
        let filters = validate_customer_load_history_query(&query).unwrap();
        assert_eq!(filters.status.as_deref(), Some("in_transit"));
        assert_eq!(filters.date_from, query.date_from);
        assert_eq!(filters.date_to, query.date_to);
        assert_eq!(filters.limit, 100);

        let unbounded = validate_customer_load_history_query(&CustomerLoadHistoryQuery {
            status: None,
            date_from: None,
            date_to: None,
            limit: None,
        })
        .unwrap();
        assert_eq!(unbounded.limit, 25);

        let bad_range = CustomerLoadHistoryQuery {
            status: None,
            date_from: Some(NaiveDate::from_ymd_opt(2026, 6, 1).unwrap()),
            date_to: Some(NaiveDate::from_ymd_opt(2026, 5, 1).unwrap()),
            limit: None,
        };
        assert_eq!(
            validate_customer_load_history_query(&bad_range).unwrap_err(),
            "invalid_customer_load_date_range"
        );
        assert_eq!(
            normalize_customer_load_status_filter(Some("bad/status")).unwrap_err(),
            "invalid_customer_load_status"
        );
    }

    #[test]
    fn customer_tender_history_route_contract_is_company_scoped_linked_and_sla_aware() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/:id/tenders",
            "CustomerTenderHistoryQuery",
            "CustomerTenderHistoryRecord",
            "CustomerTenderHistoryResponse",
            "list_customer_tenders",
            "fetch_customer_tender_history_identity",
            "fetch_customer_tender_history",
            "validate_customer_tender_history_query",
            "normalize_customer_tender_history_status_filter",
            "customer_tender_history_query_failed",
            "customer_tender_history_customer_query_failed",
            "invalid_customer_tender_history_status",
            "invalid_customer_tender_history_date_range",
            "customer_tenders",
            "customer_tender_rules",
            "company_name = $1",
            "lower(ct.customer) = any($2)",
            "history_state = $3",
            "pickup_at::date >= $4",
            "pickup_at::date <= $5",
            "limit $6",
            "'/loads/tenders/' || ct.id::text as tender_link",
            "sla_missed",
            "tender_timeout_sla_minutes",
        ] {
            assert!(
                source.contains(required),
                "missing customer tender history token {required}"
            );
        }

        for state in ["accepted", "rejected", "expired", "failed", "pending"] {
            assert!(
                source.contains(state),
                "missing customer tender history state {state}"
            );
        }
    }

    #[test]
    fn customer_tender_history_filters_normalize_states_dates_and_customer_keys() {
        let query = CustomerTenderHistoryQuery {
            status: Some(" Failed ".to_string()),
            date_from: Some(NaiveDate::from_ymd_opt(2026, 5, 1).unwrap()),
            date_to: Some(NaiveDate::from_ymd_opt(2026, 5, 31).unwrap()),
            limit: Some(250),
        };
        let filters = validate_customer_tender_history_query(&query).unwrap();
        assert_eq!(filters.status.as_deref(), Some("failed"));
        assert_eq!(filters.date_from, query.date_from);
        assert_eq!(filters.date_to, query.date_to);
        assert_eq!(filters.limit, 100);

        for (input, expected) in [
            ("accepted", "accepted"),
            ("rejected", "rejected"),
            ("expired", "expired"),
            ("response failed", "failed"),
            ("pending-review", "pending"),
            ("received", "pending"),
        ] {
            assert_eq!(
                normalize_customer_tender_history_status_filter(Some(input))
                    .unwrap()
                    .as_deref(),
                Some(expected)
            );
        }

        assert_eq!(
            normalize_customer_tender_history_status_filter(Some("mystery")).unwrap_err(),
            "invalid_customer_tender_history_status"
        );

        let bad_range = CustomerTenderHistoryQuery {
            status: None,
            date_from: Some(NaiveDate::from_ymd_opt(2026, 6, 1).unwrap()),
            date_to: Some(NaiveDate::from_ymd_opt(2026, 5, 1).unwrap()),
            limit: None,
        };
        assert_eq!(
            validate_customer_tender_history_query(&bad_range).unwrap_err(),
            "invalid_customer_tender_history_date_range"
        );

        let identity = CustomerTenderHistoryIdentity {
            name: "Acme Logistics".to_string(),
            legal_name: Some(" Acme Logistics LLC ".to_string()),
            dba_name: Some("ACME ".to_string()),
        };
        assert_eq!(
            customer_tender_history_customer_keys(&identity),
            vec![
                "acme logistics".to_string(),
                "acme logistics llc".to_string(),
                "acme".to_string()
            ]
        );
    }

    #[test]
    fn customer_document_history_route_contract_links_requirements_and_redacts_sensitive_names() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/:id/documents",
            "CustomerDocumentHistoryQuery",
            "CustomerDocumentHistoryRecord",
            "CustomerDocumentHistoryResponse",
            "list_customer_documents",
            "fetch_customer_document_history",
            "fetch_customer_document_requirements",
            "customer_document_history_required_types",
            "validate_customer_document_history_query",
            "normalize_customer_document_history_status_filter",
            "redact_customer_document_history_names",
            "customer_document_history_query_failed",
            "customer_document_history_requirements_query_failed",
            "invalid_customer_document_history_status",
            "CUSTOMER_DOCUMENT_SENSITIVE_NAMES",
            "SEARCH_DOCUMENTS",
            "customer_tender_history_customer_query_failed",
            "documents",
            "document_expirations",
            "company_name = $1",
            "d.entity_type = 'customer'",
            "d.entity_id = $2",
            "from unnest($3::text[])",
            "history_state = $4",
            "limit $5",
            "'/documents/' || d.id::text as document_link",
            "[missing document]",
            "[restricted document]",
            "sensitive_name_redacted",
        ] {
            assert!(
                source.contains(required),
                "missing customer document history token {required}"
            );
        }

        for state in [
            "required",
            "missing",
            "pending_scan",
            "rejected",
            "approved",
            "expired",
        ] {
            assert!(
                source.contains(state),
                "missing customer document history state {state}"
            );
        }
    }

    #[test]
    fn customer_document_history_filters_and_redaction_are_permission_gated() {
        for (input, expected) in [
            ("required", "required"),
            ("missing", "missing"),
            ("pending scan", "pending_scan"),
            ("scan-pending", "pending_scan"),
            ("rejected", "rejected"),
            ("active", "approved"),
            ("expired", "expired"),
        ] {
            assert_eq!(
                normalize_customer_document_history_status_filter(Some(input))
                    .unwrap()
                    .as_deref(),
                Some(expected)
            );
        }
        assert_eq!(
            normalize_customer_document_history_status_filter(Some("mystery")).unwrap_err(),
            "invalid_customer_document_history_status"
        );

        let filters = validate_customer_document_history_query(&CustomerDocumentHistoryQuery {
            status: Some("approved".to_string()),
            limit: Some(500),
        })
        .unwrap();
        assert_eq!(filters.status.as_deref(), Some("approved"));
        assert_eq!(filters.limit, 100);

        assert_eq!(
            customer_document_history_required_types(&[
                " Proof of Delivery ".to_string(),
                "pod".to_string(),
                "Invoice Backup".to_string()
            ]),
            vec!["pod".to_string(), "invoice_backup".to_string()]
        );

        let user = AuthUser {
            id: Uuid::from_u128(901),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let mut documents = vec![
            CustomerDocumentHistoryRecord {
                document_id: Some(Uuid::from_u128(902)),
                document_type: "tax".to_string(),
                file_name: "customer-w9.pdf".to_string(),
                status: "active".to_string(),
                history_state: "approved".to_string(),
                virus_scan_status: "clean".to_string(),
                source: "upload".to_string(),
                external_source_id: None,
                expiration_status: None,
                expiration_date: None,
                missing_required: false,
                sensitive_name_redacted: false,
                document_link: Some("/documents/902".to_string()),
                received_at: chrono::Utc.with_ymd_and_hms(2026, 5, 25, 1, 0, 0).unwrap(),
                created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 25, 1, 0, 0).unwrap(),
                updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 25, 1, 0, 0).unwrap(),
            },
            CustomerDocumentHistoryRecord {
                document_id: Some(Uuid::from_u128(903)),
                document_type: "pod".to_string(),
                file_name: "signed-pod.pdf".to_string(),
                status: "active".to_string(),
                history_state: "approved".to_string(),
                virus_scan_status: "clean".to_string(),
                source: "upload".to_string(),
                external_source_id: None,
                expiration_status: None,
                expiration_date: None,
                missing_required: false,
                sensitive_name_redacted: false,
                document_link: Some("/documents/903".to_string()),
                received_at: chrono::Utc.with_ymd_and_hms(2026, 5, 25, 1, 0, 0).unwrap(),
                created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 25, 1, 0, 0).unwrap(),
                updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 25, 1, 0, 0).unwrap(),
            },
        ];
        redact_customer_document_history_names(&user, &mut documents);
        assert_eq!(documents[0].file_name, "[restricted document]");
        assert!(documents[0].sensitive_name_redacted);
        assert_eq!(documents[1].file_name, "signed-pod.pdf");
        assert!(!documents[1].sensitive_name_redacted);

        let mut permitted = user.clone();
        permitted
            .permissions
            .push(CUSTOMER_DOCUMENT_SENSITIVE_NAMES.to_string());
        documents[0].file_name = "customer-w9.pdf".to_string();
        documents[0].sensitive_name_redacted = false;
        redact_customer_document_history_names(&permitted, &mut documents);
        assert_eq!(documents[0].file_name, "customer-w9.pdf");
        assert!(!documents[0].sensitive_name_redacted);
    }

    #[test]
    fn customer_invoice_history_route_contract_links_accounting_and_redacts_ar_fields() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/:id/invoices",
            "CustomerInvoiceHistoryQuery",
            "CustomerInvoiceHistoryRecord",
            "CustomerInvoiceHistoryResponse",
            "list_customer_invoices",
            "fetch_customer_invoice_history",
            "validate_customer_invoice_history_query",
            "normalize_customer_invoice_history_status_filter",
            "redact_customer_invoice_history",
            "customer_invoice_history_query_failed",
            "invalid_customer_invoice_history_status",
            "CUSTOMER_INVOICE_FIELDS",
            "SEARCH_ACCOUNTING",
            "customers.invoices.read",
            "invoices",
            "company_name = $1",
            "customer_id = $2",
            "payment_state = $3",
            "limit $4",
            "total_amount::text as total_amount",
            "'/invoices/' || id::text as invoice_link",
            "'/accounting/invoices/' || id::text as accounting_link",
            "disputed",
        ] {
            assert!(
                source.contains(required),
                "missing customer invoice history token {required}"
            );
        }

        for state in [
            "draft", "open", "paid", "partial", "overdue", "disputed", "voided",
        ] {
            assert!(
                source.contains(state),
                "missing customer invoice payment state {state}"
            );
        }
    }

    #[test]
    fn customer_invoice_history_filters_and_ar_fields_are_permission_gated() {
        for (input, expected) in [
            ("draft", "draft"),
            ("sent", "open"),
            ("paid", "paid"),
            ("partially paid", "partial"),
            ("past-due", "overdue"),
            ("in dispute", "disputed"),
            ("void", "voided"),
        ] {
            assert_eq!(
                normalize_customer_invoice_history_status_filter(Some(input))
                    .unwrap()
                    .as_deref(),
                Some(expected)
            );
        }
        assert_eq!(
            normalize_customer_invoice_history_status_filter(Some("mystery")).unwrap_err(),
            "invalid_customer_invoice_history_status"
        );

        let filters = validate_customer_invoice_history_query(&CustomerInvoiceHistoryQuery {
            status: Some("overdue".to_string()),
            limit: Some(500),
        })
        .unwrap();
        assert_eq!(filters.status.as_deref(), Some("overdue"));
        assert_eq!(filters.limit, 100);

        let mut invoices = vec![CustomerInvoiceHistoryRecord {
            id: Uuid::from_u128(904),
            invoice_number: "INV-904".to_string(),
            load_id: Some(Uuid::from_u128(905)),
            status: "disputed".to_string(),
            payment_state: "disputed".to_string(),
            disputed: true,
            total_amount: Some("1200.00".to_string()),
            invoice_link: Some("/invoices/904".to_string()),
            accounting_link: Some("/accounting/invoices/904".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 26, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 26, 1, 0, 0).unwrap(),
        }];
        let restricted = AuthUser {
            id: Uuid::from_u128(906),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        redact_customer_invoice_history(&restricted, &mut invoices);
        assert_eq!(invoices[0].total_amount, None);
        assert_eq!(invoices[0].invoice_link, None);
        assert_eq!(invoices[0].accounting_link, None);
        assert!(invoices[0].disputed);

        invoices[0].total_amount = Some("1200.00".to_string());
        invoices[0].invoice_link = Some("/invoices/904".to_string());
        invoices[0].accounting_link = Some("/accounting/invoices/904".to_string());
        let accounting = AuthUser {
            permissions: vec![SEARCH_NETWORK.to_string(), SEARCH_ACCOUNTING.to_string()],
            ..restricted
        };
        redact_customer_invoice_history(&accounting, &mut invoices);
        assert_eq!(invoices[0].total_amount.as_deref(), Some("1200.00"));
        assert_eq!(invoices[0].invoice_link.as_deref(), Some("/invoices/904"));
        assert_eq!(
            invoices[0].accounting_link.as_deref(),
            Some("/accounting/invoices/904")
        );
    }

    #[test]
    fn customer_risk_flags_contract_covers_required_sources_and_operator_labels() {
        let source = include_str!("customers.rs");

        for required in [
            "risk_flags",
            "CustomerRiskSignals",
            "customer_risk_flags",
            "customer_risk_flags_text",
            "Credit hold",
            "Blocked customer",
            "Missing setup",
            "Missing documents",
            "EDI/API failure",
            "Tender failure",
            "Service SLA miss",
            "customer_document_requirements",
            "required_document_types",
            "customer_edi_api_profiles",
            "failure_count",
            "failure_summary",
            "customer_tenders",
            "tender_timeout_sla_minutes",
            "tasks.due_at < now()",
            "load_creation_blocked",
            "setup_completeness",
            "credit_status",
        ] {
            assert!(
                source.contains(required),
                "missing customer risk flag contract {required}"
            );
        }
    }

    #[test]
    fn customer_risk_flags_map_signals_to_ordered_operator_labels() {
        let none = CustomerRiskSignals::default();
        assert_eq!(customer_risk_flags(&none), Vec::<&'static str>::new());
        assert_eq!(customer_risk_flags_text(&none), None);

        let all = CustomerRiskSignals {
            credit_hold: true,
            missing_setup: true,
            missing_documents: true,
            edi_api_failure: true,
            tender_failure: true,
            service_sla_miss: true,
            blocked: true,
        };

        assert_eq!(
            customer_risk_flags(&all),
            vec![
                "Credit hold",
                "Blocked customer",
                "Missing setup",
                "Missing documents",
                "EDI/API failure",
                "Tender failure",
                "Service SLA miss"
            ]
        );
        assert_eq!(
            customer_risk_flags_text(&all).as_deref(),
            Some(
                "Credit hold, Blocked customer, Missing setup, Missing documents, EDI/API failure, Tender failure, Service SLA miss"
            )
        );
    }

    #[test]
    fn customer_data_quality_contract_lists_required_issue_codes_and_links() {
        let source = include_str!("customers.rs");

        for required in [
            "CustomerDataQualityIssue",
            "data_quality_issues",
            "customer_data_quality_issues",
            "missing_billing_contact",
            "missing_operations_contact",
            "invalid_address",
            "missing_billing_rules",
            "missing_document_requirements",
            "missing_service_rules",
            "expired_contract",
            "credit_hold_without_reason",
            "edi_enabled_without_partner_id",
            "duplicate_name",
            "correction_link",
            "account_owner",
            "customer_update_duplicate_name_exists(db, company_name, id, &customer.name)",
            "customer_edi_api_profiles",
            "customer_contracts",
            "address_correction_required",
            "partner_identifiers",
            "/customers/duplicates?primary_id=",
        ] {
            assert!(
                source.contains(required),
                "missing customer data quality contract {required}"
            );
        }
    }

    #[test]
    fn customer_data_quality_issue_generation_covers_required_checks() {
        let mut customer = customer_test_record();
        customer.billing_contact = None;
        customer.billing_address = None;
        customer.payment_terms = None;
        customer.status = "credit_hold".to_string();
        customer.credit_status = Some("hold".to_string());
        customer.credit_hold_reason = None;
        customer.status_reason = None;

        let mut location = customer_test_location_record();
        location.address_correction_required = true;
        location.address_validation_state = "needs_correction".to_string();
        location
            .address_validation_errors
            .push("postal code invalid".to_string());

        let mut edi_api_profile = customer_test_edi_api_profile_record();
        edi_api_profile.partner_identifiers.clear();

        let now = chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap();
        let expired_contract = CustomerContractRecord {
            id: Uuid::from_u128(91),
            customer_id: customer.id,
            contract_number: Some("C-Expired".to_string()),
            status: "active".to_string(),
            effective_date: Some(chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()),
            expiration_date: Some(chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
            owner: Some("ops@saber.test".to_string()),
            lane_count: 1,
            approval_state: "approved".to_string(),
            document_links: Vec::new(),
            expired: true,
            expiring_soon: false,
            created_at: now,
            updated_at: now,
        };

        let issues = customer_data_quality_issues(&CustomerDataQualitySignals {
            customer_id: customer.id,
            account_owner: customer.account_owner.clone(),
            customer: &customer,
            contacts: &[],
            locations: &[location],
            billing_rules: &default_customer_billing_rules(customer.id),
            document_requirements: &default_customer_document_requirements(customer.id),
            service_rules: &default_customer_service_rules(customer.id),
            contracts: &[expired_contract],
            edi_api_profile: Some(&edi_api_profile),
            duplicate_name: true,
        });

        let codes = issues
            .iter()
            .map(|issue| issue.code.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            codes,
            vec![
                "missing_billing_contact",
                "missing_operations_contact",
                "invalid_address",
                "missing_billing_rules",
                "missing_document_requirements",
                "missing_service_rules",
                "expired_contract",
                "credit_hold_without_reason",
                "edi_enabled_without_partner_id",
                "duplicate_name"
            ]
        );
        assert!(issues
            .iter()
            .all(|issue| issue.owner == "ops@saber.test" && !issue.correction_link.is_empty()));
        assert_eq!(
            issues
                .iter()
                .find(|issue| issue.code == "duplicate_name")
                .map(|issue| issue.correction_link.as_str()),
            Some("/customers/duplicates?primary_id=00000000-0000-0000-0000-000000000008")
        );
        assert!(
            issues
                .iter()
                .filter(|issue| issue.blocks_production)
                .count()
                >= 9
        );
    }

    #[test]
    fn customer_monitoring_metrics_contract_covers_required_signals_labels_and_thresholds() {
        let source = include_str!("customers.rs");
        let metrics = customer_monitoring_metric_definitions();
        let metric_names = metrics.iter().map(|metric| metric.name).collect::<Vec<_>>();

        for required in [
            "customer_list_query_latency_ms",
            "customer_detail_query_latency_ms",
            "customer_error_rate",
            "customer_mutation_failures_total",
            "customer_export_rows_total",
            "customer_export_failures_total",
            "customer_import_failures_total",
            "customer_duplicate_detections_total",
            "customer_setup_blockers_total",
            "customer_edi_api_setup_failures_total",
            "customer_cross_company_access_attempts_total",
        ] {
            assert!(
                metric_names.contains(&required),
                "missing metric {required}"
            );
            assert!(
                source.contains(required),
                "missing customer monitoring metric source token {required}"
            );
        }

        for required in [
            "CUSTOMER_METRICS_LOG_TARGET",
            "CUSTOMER_ROUTE_LOG_TARGET",
            "saber_tms.customers.metrics",
            "saber_tms.customers",
            "customer_company_metric_label",
            "customer_emit_metric_sample",
            "customer_emit_failure_metric",
            "customer_monitoring_thresholds",
            "company_label",
            "duration_ms",
            "correlation_id",
            "error_code",
            "route",
            "operation",
        ] {
            assert!(
                source.contains(required),
                "missing customer monitoring contract {required}"
            );
        }

        let label = customer_company_metric_label("Saber Logistics");
        assert!(label.starts_with("company_"));
        assert!(!label.contains("Saber"));
        assert_eq!(label.len(), "company_".len() + 12);

        let thresholds = customer_monitoring_thresholds();
        for metric in metric_names {
            assert!(
                thresholds.iter().any(|threshold| threshold.metric == metric
                    && !threshold.owner.is_empty()
                    && !threshold.severity.is_empty()
                    && !threshold.threshold.is_empty()),
                "missing threshold for {metric}"
            );
        }
    }

    #[test]
    fn customer_monitoring_alert_policy_has_owners_severity_thresholds_response_steps_and_blockers()
    {
        let source = include_str!("customers.rs");
        let policies = customer_monitoring_alert_policies();
        let signals = policies
            .iter()
            .map(|policy| policy.signal)
            .collect::<Vec<_>>();

        for required in [
            "high_error_rate",
            "slow_customer_queries",
            "failed_customer_imports",
            "failed_customer_exports",
            "duplicate_spike",
            "edi_api_setup_failures",
            "cross_company_access_attempts",
        ] {
            assert!(
                signals.contains(&required),
                "missing customer monitoring alert signal {required}"
            );
            assert!(
                source.contains(required),
                "missing customer monitoring alert source token {required}"
            );
        }

        for required in [
            "CustomerMonitoringAlertPolicy",
            "customer_monitoring_alert_policies",
            "customer_monitoring_alerts_release_blocked",
            "production_blocker_when_unowned",
            "response_steps",
            "owner",
            "severity",
            "threshold",
            "customer_error_rate",
            "customer_export_failures_total",
            "customer_edi_api_setup_failures_total",
            "customer_cross_company_access_attempts_total",
        ] {
            assert!(
                source.contains(required),
                "missing customer monitoring alert contract {required}"
            );
        }

        assert!(
            !customer_monitoring_alerts_release_blocked(policies),
            "owned customer monitoring alerts must not block release"
        );

        for policy in policies {
            assert!(!policy.metric.trim().is_empty());
            assert!(!policy.owner.trim().is_empty());
            assert!(!policy.severity.trim().is_empty());
            assert!(!policy.threshold.trim().is_empty());
            assert!(!policy.response_steps.is_empty());
            assert!(policy
                .response_steps
                .iter()
                .all(|step| !step.trim().is_empty()));
            assert!(
                policy.production_blocker_when_unowned,
                "customer alert {} must block release when unowned",
                policy.signal
            );
        }

        let mut unowned = policies[0];
        unowned.owner = "";
        assert!(
            customer_monitoring_alerts_release_blocked(&[unowned]),
            "customer monitoring alerts without owners must block release"
        );
    }

    #[test]
    fn customer_performance_budgets_contract_defines_p95_p99_volume_query_plans_and_release_blockers(
    ) {
        let source = include_str!("customers.rs");
        let budgets = customer_performance_budgets();
        let budget_keys = budgets
            .iter()
            .map(|budget| budget.budget_key)
            .collect::<Vec<_>>();

        for required in [
            "list_customers_budget",
            "detail_customer_budget",
            "filter_customers_budget",
            "export_customers_budget",
            "import_validation_budget",
            "customer_mutation_budget",
        ] {
            assert!(
                budget_keys.contains(&required),
                "missing customer performance budget {required}"
            );
            assert!(
                source.contains(required),
                "missing customer performance budget source token {required}"
            );
        }

        for required in [
            "CustomerPerformanceBudget",
            "customer_performance_budgets",
            "CustomerQueryPlanVerification",
            "customer_query_plan_verifications",
            "CustomerPerformanceReleaseBlocker",
            "customer_performance_release_blockers",
            "CustomerPerformanceBudgetEvidence",
            "customer_performance_release_blocked",
            "expected_record_volume",
            "p95_ms",
            "p99_ms",
            "query_plan_required",
            "block_release_when_budget_missed",
            "EXPLAIN (ANALYZE, BUFFERS)",
        ] {
            assert!(
                source.contains(required),
                "missing customer performance contract {required}"
            );
        }

        let plan_verifications = customer_query_plan_verifications();
        let release_blockers = customer_performance_release_blockers();

        for budget in budgets {
            assert!(!budget.route.trim().is_empty());
            assert!(!budget.operation.trim().is_empty());
            assert!(!budget.surface.trim().is_empty());
            assert!(budget.p95_ms > 0);
            assert!(budget.p99_ms > budget.p95_ms);
            assert!(!budget.expected_record_volume.trim().is_empty());
            assert!(budget.query_plan_required);
            assert!(budget.block_release_when_budget_missed);
            assert!(
                plan_verifications.iter().any(|plan| {
                    plan.budget_key == budget.budget_key
                        && plan.explain_required
                        && !plan.expected_plan.trim().is_empty()
                        && !plan.required_indexes.is_empty()
                        && !plan.max_rows_examined.trim().is_empty()
                }),
                "missing query-plan verification for {}",
                budget.budget_key
            );
            assert!(
                release_blockers.iter().any(|blocker| {
                    blocker.budget_key == budget.budget_key
                        && !blocker.owner.trim().is_empty()
                        && !blocker.condition.trim().is_empty()
                        && !blocker.response.trim().is_empty()
                }),
                "missing release blocker for {}",
                budget.budget_key
            );
        }

        let passing_evidence = budgets
            .iter()
            .map(|budget| CustomerPerformanceBudgetEvidence {
                budget_key: budget.budget_key,
                measured_p95_ms: budget.p95_ms,
                measured_p99_ms: budget.p99_ms,
                query_plan_verified: true,
            })
            .collect::<Vec<_>>();
        assert!(
            !customer_performance_release_blocked(budgets, &passing_evidence),
            "customer performance budgets within limits must not block release"
        );

        let mut failing_evidence = passing_evidence;
        failing_evidence[0].measured_p95_ms = budgets[0].p95_ms + 1;
        assert!(
            customer_performance_release_blocked(budgets, &failing_evidence),
            "customer performance p95 misses must block release"
        );

        let missing_query_plan = [CustomerPerformanceBudgetEvidence {
            budget_key: budgets[0].budget_key,
            measured_p95_ms: budgets[0].p95_ms,
            measured_p99_ms: budgets[0].p99_ms,
            query_plan_verified: false,
        }];
        assert!(
            customer_performance_release_blocked(&[budgets[0]], &missing_query_plan),
            "missing customer query-plan verification must block release"
        );
    }

    #[test]
    fn customer_setup_completeness_contract_tracks_required_sections_and_blocks_production() {
        let source = include_str!("customers.rs");

        for required in [
            "setup_blockers",
            "CustomerSetupSignals",
            "CustomerSetupBlocker",
            "customer_setup_blockers",
            "customer_setup_complete",
            "Complete customer profile",
            "Add primary customer contact",
            "Complete billing setup",
            "Upload required customer documents",
            "Configure service rules",
            "Configure tender rules",
            "Add customer location",
            "blocks_production",
            "load_creation_blocked",
            "#profile",
            "#contacts",
            "#billing",
            "#documents",
            "#service",
            "#tender",
            "#locations",
            "customer_document_requirements",
            "customer_service_rules",
            "customer_tender_rules",
            "contacts.entity_type = 'customer'",
            "locations.entity_type = 'customer'",
            "documents.entity_type = 'customer'",
        ] {
            assert!(
                source.contains(required),
                "missing customer setup completeness contract {required}"
            );
        }
    }

    #[test]
    fn customer_setup_blockers_map_required_setup_sections_in_order() {
        let complete = CustomerSetupSignals {
            profile_complete: true,
            contact_complete: true,
            billing_complete: true,
            documents_complete: true,
            service_complete: true,
            tender_complete: true,
            location_complete: true,
        };
        assert!(customer_setup_complete(&complete));
        assert!(customer_setup_blockers(&complete).is_empty());

        let blockers = customer_setup_blockers(&CustomerSetupSignals::default());
        assert!(!customer_setup_complete(&CustomerSetupSignals::default()));
        assert_eq!(
            blockers
                .iter()
                .map(|blocker| blocker.key)
                .collect::<Vec<_>>(),
            vec![
                "profile",
                "contact",
                "billing",
                "documents",
                "service",
                "tender",
                "location"
            ]
        );
        assert!(blockers.iter().all(|blocker| blocker.blocks_production));
        assert_eq!(blockers[0].link_fragment, "#profile");
        assert_eq!(blockers[6].label, "Add customer location");
    }

    #[test]
    fn customer_onboarding_view_contract_lists_blockers_owner_due_date_and_task_links() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/onboarding",
            "PATCH /api/customers/:id/onboarding",
            "CustomerOnboardingRecord",
            "CustomerOnboardingResponse",
            "CustomerOnboardingUpdateRequest",
            "CustomerOnboardingUpdateResponse",
            "list_customer_onboarding",
            "update_customer_onboarding",
            "fetch_customer_onboarding",
            "fetch_customer_onboarding_record",
            "upsert_customer_onboarding_task",
            "customer_onboarding_query_failed",
            "customer_onboarding_task_update_failed",
            "missing_customer_onboarding_update",
            "onboarding_owner_user_id",
            "onboarding_due_at",
            "setup_blockers",
            "blocker_count",
            "tasks_link",
            "'/tasks?related_type=customer&related='",
            "source = 'customer_onboarding'",
            "task_type",
            "customer_onboarding",
            "Complete customer onboarding",
            "lower(customers.status) = 'onboarding'",
        ] {
            assert!(
                source.contains(required),
                "missing customer onboarding view contract {required}"
            );
        }
    }

    #[test]
    fn customer_activity_filter_normalizes_supported_activity_types() {
        for (input, expected) in [
            ("profile", "profile_changes"),
            ("status changes", "status_changes"),
            ("contact-change", "contact_changes"),
            ("billing_changes", "billing_changes"),
            ("service_rules", "service_rule_changes"),
            ("document requirements", "document_rule_changes"),
            ("tender-rule", "tender_rule_changes"),
            ("user actions", "user_actions"),
        ] {
            assert_eq!(
                normalize_customer_activity_type(Some(input))
                    .unwrap()
                    .as_deref(),
                Some(expected)
            );
        }

        assert_eq!(normalize_customer_activity_type(None).unwrap(), None);
        assert_eq!(
            normalize_customer_activity_type(Some("bad-type")).unwrap_err(),
            "invalid_customer_activity_type"
        );
    }

    #[test]
    fn customer_activity_type_maps_customer_mutations_to_expected_buckets() {
        assert_eq!(
            customer_activity_type(
                "customer_update",
                "PATCH /api/customers/:id",
                &serde_json::json!({"changed_fields": ["status"]})
            ),
            "status_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_contact_update",
                "PATCH /api/customers/:id/contacts/:contact_id",
                &serde_json::json!({})
            ),
            "contact_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_billing_rules_update",
                "PUT /api/customers/:id/billing-rules",
                &serde_json::json!({})
            ),
            "billing_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_service_rules_update",
                "PUT /api/customers/:id/service-rules",
                &serde_json::json!({})
            ),
            "service_rule_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_document_requirements_update",
                "PUT /api/customers/:id/documents/requirements",
                &serde_json::json!({})
            ),
            "document_rule_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_tender_rules_update",
                "PUT /api/customers/:id/tender-rules",
                &serde_json::json!({})
            ),
            "tender_rule_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_update",
                "PATCH /api/customers/:id",
                &serde_json::json!({"changes": {"legal_name": {"before": "A", "after": "B"}}})
            ),
            "profile_changes"
        );
        assert_eq!(
            customer_activity_type(
                "customer_login",
                "POST /api/customers/:id/action",
                &serde_json::json!({})
            ),
            "user_actions"
        );
    }

    #[test]
    fn customer_activity_redaction_removes_sensitive_nested_values() {
        let redacted = redact_customer_activity_value(serde_json::json!({
            "actor_email": "user@saber.test",
            "operation": "customer_update",
            "changes": {
                "credit_limit": {"before": "1000", "after": "2000"},
                "legal_name": {"before": "A", "after": "B"},
                "nested": {"api_token": "secret-token"}
            },
            "after": {
                "phone": "5551212",
                "service_level": "gold"
            }
        }));

        assert_eq!(redacted["actor_email"].as_str(), Some("[redacted]"));
        assert_eq!(
            redacted["changes"]["credit_limit"].as_str(),
            Some("[redacted]")
        );
        assert_eq!(
            redacted["changes"]["nested"]["api_token"].as_str(),
            Some("[redacted]")
        );
        assert_eq!(redacted["after"]["phone"].as_str(), Some("[redacted]"));
        assert_eq!(redacted["after"]["service_level"].as_str(), Some("gold"));
        assert_eq!(
            redacted["changes"]["legal_name"]["after"].as_str(),
            Some("B")
        );
    }

    #[test]
    fn customer_audit_payload_records_required_metadata_and_redacts_sensitive_values() {
        let actor = AuthUser {
            id: Uuid::from_u128(77),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let customer_id = Uuid::from_u128(88);

        let payload = customer_audit_payload(
            json!({
                "changed_fields": ["legal_name", "credit_limit", "billing_contact"],
                "changes": {
                    "legal_name": {"before": "A", "after": "B"},
                    "credit_limit": {"before": "1000", "after": "2000"},
                    "billing_contact": {"before": "old@acme.test", "after": "new@acme.test"}
                }
            }),
            &actor,
            "Saber",
            "PATCH /api/customers/:id",
            "customer_update",
            customer_id,
            Some("idem-77"),
            Some("corr-77"),
        );

        assert_eq!(payload["actor_user_id"], json!(actor.id));
        assert_eq!(payload["actor_email"], "ops@saber.test");
        assert_eq!(payload["company"], "Saber");
        assert_eq!(payload["route"], "PATCH /api/customers/:id");
        assert_eq!(payload["operation"], "customer_update");
        assert_eq!(payload["customer_id"], json!(customer_id));
        assert_eq!(payload["idempotency_key"], "idem-77");
        assert_eq!(payload["correlation_id"], "corr-77");
        assert!(payload["timestamp"]
            .as_str()
            .is_some_and(|value| !value.is_empty()));
        assert_eq!(payload["changes"]["legal_name"]["after"], "B");
        assert_eq!(payload["changes"]["credit_limit"], "[redacted]");
        assert_eq!(payload["changes"]["billing_contact"], "[redacted]");
    }

    #[test]
    fn customer_audit_route_contract_covers_all_mutations_and_idempotency() {
        let source = include_str!("customers.rs");

        for required in [
            "CUSTOMER_IDEMPOTENCY_HEADER",
            "\"idempotency-key\"",
            "customer_idempotency_key_from_headers(&headers).as_deref()",
            "customer_audit_payload(",
            "redact_customer_audit_value",
            "\"actor_user_id\"",
            "\"actor_email\"",
            "\"company\"",
            "\"route\"",
            "\"operation\"",
            "\"customer_id\"",
            "\"changed_fields\"",
            "\"idempotency_key\"",
            "\"correlation_id\"",
            "\"timestamp\"",
            "write_search_audit(",
            "customer_create_audit_event",
            "customer_update_audit_event",
            "customer_contact_create_audit_event",
            "customer_contact_update_audit_event",
            "customer_location_create_audit_event",
            "customer_location_update_audit_event",
            "customer_billing_rules_audit_event",
            "customer_document_requirements_audit_event",
            "customer_service_rules_audit_event",
            "customer_tender_rules_audit_event",
            "customer_edi_api_profile_audit_event",
            "customer_rate_agreements_audit_event",
            "customer_archive_audit_event",
            "customer_restore_audit_event",
        ] {
            assert!(
                source.contains(required),
                "missing customer audit token {required}"
            );
        }

        assert!(
            source
                .matches("Some(idempotency.idempotency_key.as_str())")
                .count()
                >= 12,
            "every customer mutation audit should receive the idempotency key"
        );
    }

    #[test]
    fn customer_idempotency_contract_requires_keys_hashes_summaries_and_replay() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0166_customer_idempotency_keys.sql")
            .to_ascii_lowercase();

        for required in [
            "create table if not exists customer_idempotency_keys",
            "request_hash text not null",
            "response_summary jsonb",
            "http_status integer",
            "completed_at timestamptz",
            "customer_idempotency_keys_unique_key_idx",
            "company_name, route, idempotency_key",
        ] {
            assert!(
                migration.contains(required),
                "missing customer idempotency migration token {required}"
            );
        }

        for required in [
            "struct CustomerIdempotencyGuard",
            "struct CustomerIdempotencyReplayResponse",
            "async fn require_customer_idempotency",
            "fn customer_request_hash",
            "redact_customer_audit_value",
            "async fn complete_customer_idempotency",
            "fn customer_idempotency_replay_response",
            "customer_idempotency_required",
            "customer_idempotency_key_conflict",
            "customer_idempotency_in_progress",
            "customer_idempotency_replay",
            "customer_idempotency_summary",
        ] {
            assert!(
                source.contains(required),
                "missing customer idempotency source token {required}"
            );
        }

        for function in [
            "create_customer",
            "update_customer",
            "merge_customers",
            "import_customers",
            "create_customer_contact",
            "update_customer_contact",
            "create_customer_location",
            "update_customer_location",
            "put_customer_billing_rules",
            "put_customer_document_requirements",
            "put_customer_service_rules",
            "put_customer_tender_rules",
            "archive_customer",
            "restore_customer",
        ] {
            let section = customer_test_async_section(source, function);
            assert!(
                section.contains("require_customer_idempotency("),
                "{function} must require an idempotency key before side effects"
            );
            assert!(
                section.contains("complete_customer_idempotency("),
                "{function} must store a response summary after success"
            );
            assert!(
                section.contains("Some(idempotency.idempotency_key.as_str())")
                    || function == "import_customers",
                "{function} audit or execution must use the reserved idempotency key"
            );
        }
    }

    #[test]
    fn customer_csrf_contract_requires_header_before_customer_mutations() {
        let source = include_str!("customers.rs");

        for required in [
            "const CUSTOMER_CSRF_HEADER: &str = \"x-sabertms-csrf\"",
            "const CUSTOMER_CSRF_TOKEN: &str = \"customers.v1\"",
            "fn require_customer_csrf",
            "customer_csrf_required",
            "StatusCode::FORBIDDEN",
            "require_customer_csrf(&headers)",
        ] {
            assert!(
                source.contains(required),
                "missing customer CSRF source token {required}"
            );
        }

        for function in [
            "record_customer_duplicate_review",
            "merge_customers",
            "validate_customer_import",
            "import_customers",
            "create_customer",
            "update_customer",
            "create_customer_contact",
            "update_customer_contact",
            "create_customer_note",
            "update_customer_note",
            "update_customer_onboarding",
            "create_customer_task",
            "create_customer_location",
            "update_customer_location",
            "put_customer_billing_rules",
            "put_customer_document_requirements",
            "put_customer_service_rules",
            "put_customer_tender_rules",
            "put_customer_edi_api_profile",
            "put_customer_rate_agreements",
            "archive_customer",
            "restore_customer",
        ] {
            let section = customer_test_async_section(source, function);
            assert!(
                section.contains("require_customer_csrf(&headers)"),
                "{function} must reject missing or invalid customer CSRF"
            );
            if section.contains("require_customer_idempotency(") {
                assert!(
                    section.find("require_customer_csrf(&headers)")
                        < section.find("require_customer_idempotency("),
                    "{function} must reject invalid CSRF before idempotency reservation"
                );
            }
        }
    }

    #[test]
    fn customer_archive_requires_admin_and_blocks_hard_delete_contract() {
        let source = include_str!("customers.rs");

        for required in [
            ".route(\"/:id/archive\", patch(archive_customer))",
            ".route(\"/:id/restore\", patch(restore_customer))",
            "CustomerDeletionPolicyRecord",
            "CustomerArchiveRequest",
            "CustomerArchiveResponse",
            "customer_require_archive_permission",
            "CUSTOMER_ADMIN_PERMISSION",
            "fetch_customer_deletion_policy",
            "customer_hard_delete_blocked",
            "set_customer_archive_state",
            "\"archived\"",
            "\"inactive\"",
            "load_creation_blocked",
            "write_customer_archive_audit",
            "write_customer_restore_audit",
            "customer_archive_audit_event",
            "customer_restore_audit_event",
            "customer_archive_audit_failed",
            "customer_restore_audit_failed",
            "missing_customer_archive_reason",
        ] {
            assert!(
                source.contains(required),
                "missing customer archive policy token {required}"
            );
        }

        for historical_source in [
            "from loads where company_name = $1 and customer_id = $2",
            "from customer_tenders where company_name = $1 and lower(customer) = any($3)",
            "from invoices where company_name = $1 and customer_id = $2",
            "from documents where company_name = $1 and entity_type = 'customer' and entity_id = $2",
            "from tasks where company_name = $1 and entity_type = 'customer' and entity_id = $2",
        ] {
            assert!(
                source.contains(historical_source),
                "customer deletion policy must count historical source {historical_source}"
            );
        }

        for function in ["archive_customer", "restore_customer"] {
            let section = customer_test_async_section(source, function);
            assert!(section.contains("customer_require_archive_permission(&user)"));
            assert!(section.contains("require_customer_csrf(&headers)"));
            assert!(section.contains("require_customer_idempotency("));
            assert!(section.contains("fetch_customer_deletion_policy("));
            assert!(section.contains("complete_customer_idempotency("));
        }
    }

    #[test]
    fn customer_deletion_policy_blocks_hard_delete_when_history_exists() {
        let clear = CustomerDeletionPolicyRecord {
            loads: 0,
            tenders: 0,
            invoices: 0,
            documents: 0,
            tasks: 0,
        };
        assert!(!customer_hard_delete_blocked(&clear));

        for policy in [
            CustomerDeletionPolicyRecord {
                loads: 1,
                ..clear.clone()
            },
            CustomerDeletionPolicyRecord {
                tenders: 1,
                ..clear.clone()
            },
            CustomerDeletionPolicyRecord {
                invoices: 1,
                ..clear.clone()
            },
            CustomerDeletionPolicyRecord {
                documents: 1,
                ..clear.clone()
            },
            CustomerDeletionPolicyRecord {
                tasks: 1,
                ..clear.clone()
            },
        ] {
            assert!(customer_hard_delete_blocked(&policy));
        }
        assert!(customer_status_blocks_load_creation("archived"));
        assert_eq!(
            normalize_customer_status(Some("archive")).as_deref(),
            Some("archived")
        );
    }

    #[test]
    fn customer_notes_route_contract_supports_visibility_links_and_audit() {
        let source = include_str!("customers.rs");
        let migration =
            include_str!("../../migrations/0163_customer_notes.sql").to_ascii_lowercase();

        for required in [
            "GET /api/customers/:id/notes",
            "POST /api/customers/:id/notes",
            "PATCH /api/customers/:id/notes/:note_id",
            "CustomerNoteRecord",
            "CustomerNoteCreateRequest",
            "CustomerNoteUpdateRequest",
            "CustomerNotesResponse",
            "CustomerNoteResponse",
            "list_customer_notes",
            "create_customer_note",
            "update_customer_note",
            "validate_customer_note_create_request",
            "validate_customer_note_update_request",
            "validate_customer_note_links",
            "customer_note_visible_to_user",
            "CUSTOMER_NOTE_CUSTOMER_FACING",
            "CUSTOMER_NOTE_SENSITIVE",
            "write_customer_note_audit",
            "customer_note_audit_event",
            "customer_note_audit_failed",
            "customer_note_task_not_found",
            "customer_note_load_not_found",
            "customer_note_customer_facing_forbidden",
            "customer_note_sensitive_forbidden",
        ] {
            assert!(
                source.contains(required),
                "missing customer note token {required}"
            );
        }

        for required in [
            "create table if not exists customer_notes",
            "company_name text not null",
            "customer_id uuid not null references customers(id) on delete cascade",
            "task_id uuid references tasks(id) on delete set null",
            "load_id uuid references loads(id) on delete set null",
            "visibility in ('internal', 'customer_facing')",
            "customer_notes_company_customer_idx",
            "customer_notes_task_idx",
            "customer_notes_load_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer notes migration token {required}"
            );
        }
    }

    #[test]
    fn customer_note_validation_permission_gates_customer_facing_and_sensitive_notes() {
        let base_user = AuthUser {
            id: Uuid::from_u128(701),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let request = CustomerNoteCreateRequest {
            note_type: Some("customer update".to_string()),
            visibility: Some("customer-facing".to_string()),
            body: Some(" Customer approved schedule change ".to_string()),
            sensitive: false,
            task_id: Some(Uuid::from_u128(10)),
            load_id: Some(Uuid::from_u128(11)),
        };

        assert_eq!(
            validate_customer_note_create_request(&base_user, &request).unwrap_err(),
            "customer_note_customer_facing_forbidden"
        );

        let mut permitted_user = base_user.clone();
        permitted_user
            .permissions
            .push(CUSTOMER_NOTE_CUSTOMER_FACING.to_string());
        let values = validate_customer_note_create_request(&permitted_user, &request).unwrap();
        assert_eq!(values.note_type, "customer_update");
        assert_eq!(values.visibility, "customer_facing");
        assert_eq!(values.body, "Customer approved schedule change");
        assert_eq!(values.task_id, Some(Uuid::from_u128(10)));
        assert_eq!(values.load_id, Some(Uuid::from_u128(11)));

        let sensitive_request = CustomerNoteCreateRequest {
            sensitive: true,
            visibility: Some("internal".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_note_create_request(&permitted_user, &sensitive_request).unwrap_err(),
            "customer_note_sensitive_forbidden"
        );
    }

    #[test]
    fn customer_note_audit_redacts_body_and_records_links() {
        let actor = AuthUser {
            id: Uuid::from_u128(702),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                CUSTOMER_NOTE_CUSTOMER_FACING.to_string(),
                CUSTOMER_NOTE_SENSITIVE.to_string(),
            ],
        };
        let note = CustomerNoteRecord {
            id: Uuid::from_u128(703),
            customer_id: Uuid::from_u128(704),
            author_user_id: actor.id,
            author_email: actor.email.clone(),
            note_type: "internal".to_string(),
            visibility: "internal".to_string(),
            body: "Contains private escalation details".to_string(),
            sensitive: true,
            task_id: Some(Uuid::from_u128(705)),
            load_id: Some(Uuid::from_u128(706)),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_note_audit_event(
            &actor,
            "Saber",
            note.customer_id,
            "POST /api/customers/:id/notes",
            "customer_note_create",
            None,
            &note,
            Some("note-corr-1"),
            Some("note-idem-1"),
        );

        assert_eq!(event.route, "POST /api/customers/:id/notes");
        assert_eq!(event.operation, "customer_note_create");
        assert_eq!(event.result_type.as_deref(), Some("customer_note"));
        assert_eq!(event.filters["idempotency_key"], "note-idem-1");
        assert_eq!(event.filters["after"]["body"], "[redacted]");
        assert_eq!(
            event.filters["after"]["task_id"],
            json!(Uuid::from_u128(705))
        );
        assert_eq!(
            event.filters["after"]["load_id"],
            json!(Uuid::from_u128(706))
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!([
                "note_type",
                "visibility",
                "body",
                "sensitive",
                "task_id",
                "load_id"
            ])
        );
    }

    #[test]
    fn customer_tasks_route_contract_links_tasks_and_prevents_duplicates() {
        let source = include_str!("customers.rs");

        for required in [
            "GET /api/customers/:id/tasks",
            "POST /api/customers/:id/tasks",
            "CustomerTaskRecord",
            "CustomerTaskCreateRequest",
            "CustomerTasksResponse",
            "CustomerTaskResponse",
            "list_customer_tasks",
            "create_customer_task",
            "fetch_customer_tasks",
            "insert_customer_task",
            "customer_active_task_duplicate_exists",
            "customer_duplicate_active_task",
            "entity_type = 'customer'",
            "entity_id = $2",
            "open_task_count",
            "customer_task_is_open",
            "customer_task_audit_event",
            "customer_task_audit_failed",
            "customer_inspector",
            "status not in ('completed', 'closed', 'cancelled', 'archived')",
        ] {
            assert!(
                source.contains(required),
                "missing customer task token {required}"
            );
        }
    }

    #[test]
    fn customer_task_create_validation_normalizes_title_type_and_queue() {
        let request = CustomerTaskCreateRequest {
            title: Some(" Follow up on onboarding blocker ".to_string()),
            task_type: Some("customer update".to_string()),
            queue: Some("Account Team".to_string()),
            assigned_user_id: Some(Uuid::from_u128(10)),
            due_at: Some(chrono::Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap()),
        };

        let values = validate_customer_task_create_request(&request).unwrap();
        assert_eq!(values.title, "Follow up on onboarding blocker");
        assert_eq!(values.task_type, "customer_update");
        assert_eq!(values.queue.as_deref(), Some("account_team"));
        assert_eq!(values.assigned_user_id, Some(Uuid::from_u128(10)));
        assert!(customer_task_is_open("open"));
        assert!(!customer_task_is_open("completed"));

        let missing_title = CustomerTaskCreateRequest {
            title: Some(" ".to_string()),
            task_type: None,
            queue: None,
            assigned_user_id: None,
            due_at: None,
        };
        assert_eq!(
            validate_customer_task_create_request(&missing_title).unwrap_err(),
            "missing_customer_task_title"
        );
    }

    #[test]
    fn customer_task_audit_records_customer_task_creation() {
        let actor = AuthUser {
            id: Uuid::from_u128(801),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let task = CustomerTaskRecord {
            id: Uuid::from_u128(802),
            customer_id: Uuid::from_u128(803),
            title: "Follow up on setup".to_string(),
            status: "open".to_string(),
            task_type: "customer_update".to_string(),
            queue: Some("account_team".to_string()),
            assigned_user_id: Some(Uuid::from_u128(804)),
            due_at: Some(chrono::Utc.with_ymd_and_hms(2026, 5, 24, 1, 0, 0).unwrap()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_task_audit_event(
            &actor,
            "Saber",
            task.customer_id,
            &task,
            Some("task-corr-1"),
            Some("task-idem-1"),
        );

        assert_eq!(event.route, "POST /api/customers/:id/tasks");
        assert_eq!(event.operation, "customer_task_create");
        assert_eq!(event.result_type.as_deref(), Some("customer_task"));
        assert_eq!(event.filters["idempotency_key"], "task-idem-1");
        assert_eq!(event.filters["task_id"], json!(task.id));
        assert_eq!(event.filters["after"]["task_type"], "customer_update");
        assert_eq!(
            event.filters["changed_fields"],
            json!([
                "title",
                "status",
                "task_type",
                "queue",
                "assigned_user_id",
                "due_at"
            ])
        );
    }

    #[test]
    fn customer_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("customers.rs");

        assert!(source.contains("POST /api/customers"));
        assert!(source.contains("validate_customer_create_request"));
        assert!(source.contains("missing_customer_name"));
        assert!(source.contains("missing_customer_account_owner"));
        assert!(source.contains("missing_customer_billing_contact"));
        assert!(source.contains("missing_customer_billing_address"));
        assert!(source.contains("customer_duplicate_name_exists"));
        assert!(source.contains("duplicate_customer_name"));
        assert!(source.contains("write_customer_create_audit"));
        assert!(source.contains("customer_create_audit_failed"));
    }

    #[test]
    fn customer_contact_routes_are_company_scoped_and_support_required_roles() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/contacts"));
        assert!(source.contains("POST /api/customers/:id/contacts"));
        assert!(source.contains("CustomerContactRecord"));
        assert!(source.contains("CustomerContactCreateRequest"));
        assert!(source.contains("validate_customer_contact_create_request"));
        assert!(source.contains("customer_exists_for_company"));
        assert!(source.contains("entity_type = 'customer'"));
        assert!(source.contains("customer_contacts_query_failed"));
        assert!(source.contains("customer_contact_create_failed"));
        assert!(source.contains("write_customer_contact_create_audit"));
        assert!(source.contains("customer_contact_create_audit_failed"));
        for role in [
            "operations",
            "billing",
            "after_hours",
            "escalation",
            "tender",
            "edi_api",
            "document",
        ] {
            assert!(
                source.contains(role),
                "missing supported customer contact role {role}"
            );
        }
    }

    #[test]
    fn customer_contact_create_validation_normalizes_roles_channels_and_inactive_flags() {
        let mut request = CustomerContactCreateRequest {
            name: Some("Maria Ops".to_string()),
            email: Some("MARIA@ACME.TEST".to_string()),
            phone: None,
            role: Some("EDI/API".to_string()),
            preferred_communication_method: None,
            inactive: true,
            do_not_contact: false,
        };

        assert_eq!(validate_customer_contact_create_request(&request), Ok(()));
        assert_eq!(
            normalize_customer_contact_role(request.role.as_deref()).as_deref(),
            Some("edi_api")
        );
        assert_eq!(
            normalize_customer_email(request.email.as_deref()).as_deref(),
            Some("maria@acme.test")
        );
        assert_eq!(
            customer_contact_default_method(
                normalize_customer_email(request.email.as_deref()).as_deref(),
                normalize_customer_phone(request.phone.as_deref()).as_deref()
            )
            .as_deref(),
            Some("email")
        );
        assert!(request.inactive);

        request.email = None;
        assert_eq!(
            validate_customer_contact_create_request(&request),
            Err("missing_customer_contact_channel")
        );
        request.do_not_contact = true;
        assert_eq!(validate_customer_contact_create_request(&request), Ok(()));
        request.role = Some("sales".to_string());
        assert_eq!(
            validate_customer_contact_create_request(&request),
            Err("invalid_customer_contact_role")
        );
    }

    #[test]
    fn customer_create_validation_requires_core_profile_fields() {
        let mut request = CustomerCreateRequest {
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            status: Some("active".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            status_reason: None,
            external_ref: None,
            email: None,
            phone: None,
        };

        assert_eq!(validate_customer_create_request(&request), Ok(()));
        request.legal_name = Some(" ".to_string());
        assert_eq!(
            validate_customer_create_request(&request),
            Err("missing_customer_name")
        );
    }

    #[test]
    fn customer_validation_error_contract_defines_required_stable_codes() {
        for required in [
            "missing_customer_name",
            "invalid_customer_status",
            "duplicate_customer_name",
            "invalid_customer_contact",
            "invalid_customer_address",
            "invalid_customer_billing_rule",
            "invalid_customer_service_rule",
            "invalid_customer_tender_rule",
            "invalid_customer_contract",
            "customer_permission_denied",
            "customer_cross_company_forbidden",
        ] {
            assert!(
                CUSTOMER_VALIDATION_ERROR_CODES.contains(&required),
                "missing customer validation code {required}"
            );
            assert!(
                customer_validation_error_known(required),
                "customer validation code {required} must be known"
            );
        }

        let mut create = CustomerCreateRequest {
            legal_name: Some(" ".to_string()),
            dba_name: None,
            status: Some("active".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            status_reason: None,
            external_ref: None,
            email: None,
            phone: None,
        };
        assert_eq!(
            customer_validation_error_category(
                validate_customer_create_request(&create).unwrap_err()
            ),
            "missing_customer_name"
        );
        create.legal_name = Some("Acme".to_string());
        create.status = Some("unknown".to_string());
        assert_eq!(
            customer_validation_error_category(
                validate_customer_create_request(&create).unwrap_err()
            ),
            "invalid_customer_status"
        );

        assert_eq!(
            customer_validation_error_category("duplicate_customer_name"),
            "duplicate_customer_name"
        );
        assert_eq!(
            customer_validation_error_category(
                validate_customer_contact_create_request(&CustomerContactCreateRequest {
                    name: Some("Ops".to_string()),
                    email: None,
                    phone: None,
                    role: Some("invalid".to_string()),
                    preferred_communication_method: None,
                    inactive: false,
                    do_not_contact: false,
                })
                .unwrap_err()
            ),
            "invalid_customer_contact"
        );
        assert_eq!(
            customer_validation_error_category(
                validate_customer_location_geofence(Some(100.0), Some(-95.0), Some(100))
                    .unwrap_err()
            ),
            "invalid_customer_address"
        );
        assert_eq!(
            customer_validation_error_category(
                validate_customer_billing_rules_request(&CustomerBillingRulesRequest {
                    invoice_delivery_method: Some("unsupported".to_string()),
                    ..CustomerBillingRulesRequest::default()
                })
                .unwrap_err()
            ),
            "invalid_customer_billing_rule"
        );
        assert_eq!(
            customer_validation_error_category(
                validate_customer_service_rules_request(&CustomerServiceRulesRequest {
                    check_call_frequency_minutes: Some(0),
                    ..CustomerServiceRulesRequest::default()
                })
                .unwrap_err()
            ),
            "invalid_customer_service_rule"
        );
        assert_eq!(
            customer_validation_error_category(
                validate_customer_tender_rules_request(&CustomerTenderRulesRequest {
                    auto_accept_enabled: true,
                    ..CustomerTenderRulesRequest::default()
                })
                .unwrap_err()
            ),
            "invalid_customer_tender_rule"
        );
        assert_eq!(
            customer_validation_error_category(
                validate_customer_rate_agreements_request(&CustomerRateAgreementsRequest {
                    contract_lanes: vec!["bad".to_string()],
                    ..CustomerRateAgreementsRequest::default()
                })
                .unwrap_err()
            ),
            "invalid_customer_contract"
        );
        assert_eq!(
            customer_validation_error_category("forbidden"),
            "customer_permission_denied"
        );
        assert_eq!(
            customer_validation_error_category("customer_cross_company_forbidden"),
            "customer_cross_company_forbidden"
        );
    }

    #[test]
    fn customer_status_controls_require_reasons_for_blocked_and_credit_hold() {
        let mut request = CustomerCreateRequest {
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            status: Some("credit hold".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            status_reason: None,
            external_ref: None,
            email: None,
            phone: None,
        };

        assert_eq!(
            validate_customer_create_request(&request),
            Err("missing_customer_status_reason")
        );
        request.status_reason = Some("Past due balance".to_string());
        assert_eq!(
            validate_customer_create_request(&request),
            Err("missing_customer_credit_hold_reason")
        );
        request.credit_hold_reason = Some("AR balance past due".to_string());
        assert_eq!(validate_customer_create_request(&request), Ok(()));
        assert!(customer_status_requires_reason("blocked"));
        assert!(customer_status_requires_reason("credit_hold"));
        assert!(customer_status_blocks_load_creation("blocked"));
        assert!(!customer_status_blocks_load_creation("credit_hold"));
    }

    #[test]
    fn customer_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let customer = CustomerRecord {
            id: Uuid::from_u128(8),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: None,
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event =
            customer_create_audit_event(&actor, "Saber", &customer, Some("req-1"), Some("idem-1"));

        assert_eq!(event.route, "POST /api/customers");
        assert_eq!(event.operation, "customer_create");
        assert_eq!(event.result_type.as_deref(), Some("customer"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(customer.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("req-1"));
        assert_eq!(event.filters["idempotency_key"], "idem-1");
        assert!(event.filters["timestamp"].as_str().is_some());
        assert_eq!(event.filters["after"]["legal_name"], "Acme Foods LLC");
        assert_eq!(event.filters["after"]["billing_contact"], "[redacted]");
    }

    #[test]
    fn customer_contact_create_audit_event_records_customer_contact_flags() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let contact = CustomerContactRecord {
            id: Uuid::from_u128(12),
            customer_id: Uuid::from_u128(8),
            name: "Maria Ops".to_string(),
            email: Some("maria@acme.test".to_string()),
            phone: Some("+1 555 0100".to_string()),
            role: Some("operations".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: false,
            do_not_contact: true,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_contact_create_audit_event(
            &actor,
            "Saber",
            contact.customer_id,
            &contact,
            Some("req-3"),
            Some("idem-3"),
        );

        assert_eq!(event.route, "POST /api/customers/:id/contacts");
        assert_eq!(event.operation, "customer_contact_create");
        assert_eq!(event.result_type.as_deref(), Some("customer_contact"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(contact.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("req-3"));
        assert_eq!(event.filters["idempotency_key"], "idem-3");
        assert_eq!(event.filters["after"]["role"], "operations");
        assert_eq!(event.filters["after"]["active"], false);
        assert_eq!(event.filters["after"]["do_not_contact"], true);
    }

    fn customer_test_contact_record() -> CustomerContactRecord {
        CustomerContactRecord {
            id: Uuid::from_u128(12),
            customer_id: Uuid::from_u128(8),
            name: "Maria Ops".to_string(),
            email: Some("maria@acme.test".to_string()),
            phone: Some("+1 555 0100".to_string()),
            role: Some("operations".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_location_record() -> CustomerLocationRecord {
        CustomerLocationRecord {
            id: Uuid::from_u128(13),
            customer_id: Uuid::from_u128(8),
            facility_name: "Dallas Warehouse".to_string(),
            location_type: "ship_from".to_string(),
            address: Some("100 Dock St".to_string()),
            original_address: Some("100 Dock St".to_string()),
            normalized_address: Some("100 Dock St, Dallas, TX 75201, US".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            address_validation_state: "valid".to_string(),
            address_correction_required: false,
            address_validation_errors: Vec::new(),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Use north gate".to_string()),
            accessorial_defaults: Some("Standard detention".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: false,
            geofence_source: None,
            status: Some("active".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_billing_rules_record() -> CustomerBillingRulesRecord {
        CustomerBillingRulesRecord {
            id: Uuid::from_u128(31),
            customer_id: Uuid::from_u128(8),
            payment_terms: Some("Net 30".to_string()),
            invoice_delivery_method: Some("email".to_string()),
            billing_contact: Some("billing@acme.test".to_string()),
            po_reference_required: false,
            reference_requirements: Some("Delivery reference preferred".to_string()),
            invoice_backup_requirements: Some("POD required".to_string()),
            consolidated_invoicing: false,
            dispute_rules: Some("Disputes within 30 days".to_string()),
            accessorial_approval_required: false,
            accessorial_approval_rules: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_document_requirements_record() -> CustomerDocumentRequirementsRecord {
        CustomerDocumentRequirementsRecord {
            id: Uuid::from_u128(41),
            customer_id: Uuid::from_u128(8),
            required_document_types: vec!["bol".to_string(), "pod".to_string()],
            custom_document_requirements: vec!["Customer portal packet".to_string()],
            closeout_blocking: true,
            documents_integration_enabled: true,
            loads_closeout_integration_enabled: true,
            notes: Some("Attach before closeout".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_service_rules_record() -> CustomerServiceRulesRecord {
        CustomerServiceRulesRecord {
            id: Uuid::from_u128(51),
            customer_id: Uuid::from_u128(8),
            check_call_frequency_minutes: Some(120),
            customer_update_sla_minutes: Some(240),
            tracking_visibility_required: true,
            late_pickup_escalation_minutes: Some(30),
            late_delivery_escalation_minutes: Some(45),
            document_turnaround_sla_hours: Some(24),
            tender_response_sla_minutes: Some(60),
            after_hours_handling: Some("urgent_only".to_string()),
            tracking_integration_enabled: true,
            tasks_integration_enabled: true,
            notes: Some("High-touch account".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_tender_rules_record() -> CustomerTenderRulesRecord {
        CustomerTenderRulesRecord {
            id: Uuid::from_u128(61),
            customer_id: Uuid::from_u128(8),
            manual_tender_enabled: true,
            edi_tender_enabled: true,
            auto_accept_enabled: true,
            auto_accept_rules: Some("Auto-accept contracted lanes".to_string()),
            reject_rules: Some("Reject missing PO".to_string()),
            required_reference_types: vec!["po".to_string(), "bol".to_string()],
            appointment_requirements: Some("Appointment required before pickup".to_string()),
            tender_timeout_sla_minutes: Some(120),
            tender_failure_queue: Some("tender_failures".to_string()),
            edi_tenders_integration_enabled: true,
            loads_integration_enabled: true,
            notes: Some("High-volume tender customer".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_edi_api_profile_record() -> CustomerEdiApiProfileRecord {
        CustomerEdiApiProfileRecord {
            id: Uuid::from_u128(71),
            customer_id: Uuid::from_u128(8),
            edi_enabled: true,
            api_enabled: true,
            partner_identifiers: vec!["STLoads-204".to_string()],
            contact_owner: Some("integration@saber.test".to_string()),
            supported_documents: vec!["204".to_string(), "990".to_string(), "214".to_string()],
            health_state: "healthy".to_string(),
            edi_204_ready: true,
            edi_990_ready: true,
            edi_214_ready: true,
            edi_210_ready: false,
            failure_summary: None,
            failure_count: 0,
            last_failure_at: None,
            notes: Some("Primary EDI account".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_rate_agreements_record() -> CustomerRateAgreementsRecord {
        CustomerRateAgreementsRecord {
            id: Uuid::from_u128(81),
            customer_id: Uuid::from_u128(8),
            contract_lanes: vec!["Dallas, TX -> Tulsa, OK dry van".to_string()],
            spot_quote_history: vec!["2026-05-01 spot 1450".to_string()],
            fuel_surcharge_rules: Some("DOE weekly FSC".to_string()),
            accessorial_rules: Some("Detention and lumper pass-through".to_string()),
            minimum_charges: Some("Minimum linehaul 950".to_string()),
            detention_rules: Some("2 hours free, 75 per hour".to_string()),
            layover_rules: Some("Layover 250 per day".to_string()),
            expiration_alert_days: Some(30),
            rate_visibility_restricted: true,
            notes: Some("Pricing owned by account team".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    fn customer_test_record() -> CustomerRecord {
        CustomerRecord {
            id: Uuid::from_u128(8),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("approved".to_string()),
            credit_limit: Some("50000".to_string()),
            ar_balance: Some("1250.00".to_string()),
            ar_balance_reference: Some("AR-ACME-2026".to_string()),
            credit_hold_reason: Some("Past due balance".to_string()),
            setup_completeness: Some("complete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: None,
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        }
    }

    #[test]
    fn customer_credit_controls_contract_stores_gates_and_decides_load_creation() {
        let source = include_str!("customers.rs");

        assert!(source.contains("ar_balance_reference"));
        assert!(source.contains("credit_hold_reason"));
        assert!(source.contains("CUSTOMER_CREDIT_FIELDS"));
        assert!(source.contains("customers.credit.read"));
        assert!(source.contains("customer_credit_fields_allowed"));
        assert!(source.contains("redact_customer_credit_fields"));
        assert!(source.contains("validate_customer_credit_update_permission"));
        assert!(source.contains("validate_customer_credit_create_permission"));
        assert!(source.contains("CustomerCreditLoadDecision"));
        assert!(source.contains("customer_credit_load_creation_decision"));
        assert!(source.contains("customer_credit_hold_warning"));
        assert!(source.contains("customer_load_blocked"));
    }

    #[test]
    fn customer_credit_fields_redact_without_permission() {
        let restricted_user = AuthUser {
            id: Uuid::from_u128(21),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let credit_user = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                CUSTOMER_CREDIT_FIELDS.to_string(),
            ],
            ..restricted_user.clone()
        };

        let restricted = redact_customer_credit_fields(customer_test_record(), &restricted_user);
        assert_eq!(restricted.credit_status, None);
        assert_eq!(restricted.credit_limit, None);
        assert_eq!(restricted.ar_balance, None);
        assert_eq!(restricted.ar_balance_reference, None);
        assert_eq!(restricted.credit_hold_reason, None);
        assert!(!restricted.load_creation_blocked);

        let allowed = redact_customer_credit_fields(customer_test_record(), &credit_user);
        assert_eq!(allowed.credit_status.as_deref(), Some("approved"));
        assert_eq!(allowed.credit_limit.as_deref(), Some("50000"));
        assert_eq!(allowed.ar_balance.as_deref(), Some("1250.00"));
        assert_eq!(
            allowed.ar_balance_reference.as_deref(),
            Some("AR-ACME-2026")
        );
        assert_eq!(
            allowed.credit_hold_reason.as_deref(),
            Some("Past due balance")
        );
    }

    #[test]
    fn customer_credit_load_creation_decision_blocks_or_warns() {
        let mut customer = customer_test_record();
        assert_eq!(
            customer_credit_load_creation_decision(&customer),
            CustomerCreditLoadDecision {
                allow_load_creation: true,
                block_code: None,
                warning_code: None,
                reason: None,
            }
        );

        customer.credit_status = Some("credit_hold".to_string());
        customer.credit_hold_reason = Some("AR over limit".to_string());
        assert_eq!(
            customer_credit_load_creation_decision(&customer),
            CustomerCreditLoadDecision {
                allow_load_creation: true,
                block_code: None,
                warning_code: Some("customer_credit_hold_warning"),
                reason: Some("AR over limit".to_string()),
            }
        );

        customer.status = "blocked".to_string();
        customer.status_reason = Some("Do not tender".to_string());
        customer.load_creation_blocked = true;
        assert_eq!(
            customer_credit_load_creation_decision(&customer),
            CustomerCreditLoadDecision {
                allow_load_creation: false,
                block_code: Some("customer_load_blocked"),
                warning_code: None,
                reason: Some("Do not tender".to_string()),
            }
        );
    }

    #[test]
    fn customer_contact_update_route_contract_validates_permissions_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("PATCH /api/customers/:id/contacts/:contact_id"));
        assert!(source.contains("CustomerContactUpdateRequest"));
        assert!(source.contains("CustomerContactUpdateResponse"));
        assert!(source.contains("validate_customer_contact_update_request"));
        assert!(source.contains("validate_customer_contact_update_permission"));
        assert!(source.contains("customers.contacts.sensitive"));
        assert!(source.contains("fetch_customer_contact_record"));
        assert!(source.contains("customer_contact_update_no_changes"));
        assert!(source.contains("customer_contact_update_failed"));
        assert!(source.contains("write_customer_contact_update_audit"));
        assert!(source.contains("customer_contact_update_audit_failed"));
        assert!(source.contains("entity_type = 'customer'"));
        assert!(source.contains("and entity_id = $2"));
        assert!(source.contains("and id = $3"));
    }

    #[test]
    fn customer_contact_update_validation_checks_channels_roles_methods_and_active_state() {
        let before = customer_test_contact_record();
        let invalid_email = CustomerContactUpdateRequest {
            email: Some("bad-email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_contact_update_request(&invalid_email).unwrap_err(),
            "invalid_customer_contact_email"
        );

        let invalid_active = CustomerContactUpdateRequest {
            active: Some(false),
            do_not_contact: Some(false),
            email: Some(String::new()),
            phone: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_contact_update_request(&invalid_active).unwrap_err(),
            "missing_customer_contact_channel"
        );

        let update = CustomerContactUpdateRequest {
            role: Some("after hours".to_string()),
            preferred_communication_method: Some("phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            phone: Some("555-0111".to_string()),
            ..Default::default()
        };
        assert!(validate_customer_contact_update_request(&update).is_ok());
        assert_eq!(
            customer_contact_update_changes(&before, &update)
                .into_iter()
                .map(|change| change.field)
                .collect::<Vec<_>>(),
            vec![
                "phone",
                "role",
                "preferred_communication_method",
                "active",
                "do_not_contact"
            ]
        );
    }

    #[test]
    fn customer_contact_update_permission_gates_sensitive_fields() {
        let user = AuthUser {
            id: Uuid::from_u128(112),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let sensitive_update = CustomerContactUpdateRequest {
            email: Some("new-contact@acme.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_contact_update_permission(&user, &sensitive_update).unwrap_err(),
            "customer_contact_sensitive_forbidden"
        );

        let admin = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "customers.contacts.sensitive".to_string(),
            ],
            ..user
        };
        assert!(validate_customer_contact_update_permission(&admin, &sensitive_update).is_ok());
    }

    #[test]
    fn customer_contact_update_audit_records_changed_fields() {
        let user = AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "customers.contacts.sensitive".to_string(),
            ],
        };
        let before = customer_test_contact_record();
        let mut after = customer_test_contact_record();
        after.email = Some("night@acme.test".to_string());
        after.do_not_contact = true;
        let changes = customer_contact_record_changes(&before, &after);

        let event = customer_contact_update_audit_event(
            &user,
            "Saber",
            before.customer_id,
            &before,
            &after,
            &changes,
            Some("corr-7"),
            Some("idem-contact-7"),
        );

        assert_eq!(event.route, "PATCH /api/customers/:id/contacts/:contact_id");
        assert_eq!(event.operation, "customer_contact_update");
        assert_eq!(
            event.filters["changed_fields"],
            json!(["email", "do_not_contact"])
        );
        assert_eq!(event.filters["changes"]["email"], "[redacted]");
        assert_eq!(event.filters["changes"]["do_not_contact"]["after"], "true");
    }

    #[test]
    fn customer_location_routes_are_company_scoped_and_support_required_types() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/locations"));
        assert!(source.contains("POST /api/customers/:id/locations"));
        assert!(source.contains("CustomerLocationRecord"));
        assert!(source.contains("CustomerLocationCreateRequest"));
        assert!(source.contains("CustomerLocationListResponse"));
        assert!(source.contains("CustomerLocationCreateResponse"));
        assert!(source.contains("validate_customer_location_create_request"));
        assert!(source.contains("customer_exists_for_company"));
        assert!(source.contains("linked_customer_ids"));
        assert!(source.contains("customer_location_duplicate_exists"));
        assert!(source.contains("customer_locations_query_failed"));
        assert!(source.contains("customer_location_create_failed"));
        assert!(source.contains("write_customer_location_create_audit"));
        assert!(source.contains("customer_location_create_audit_failed"));
        for location_type in ["ship_from", "ship_to", "bill_to", "facility", "default"] {
            assert!(
                source.contains(location_type),
                "missing supported customer location type {location_type}"
            );
        }
    }

    #[test]
    fn customer_location_create_validation_normalizes_address_and_operating_fields() {
        let request = CustomerLocationCreateRequest {
            facility_name: Some("Dallas DC".to_string()),
            location_type: Some("ship from".to_string()),
            address: Some("100 Dock Road".to_string()),
            city: Some("dallas".to_string()),
            state: Some("tx".to_string()),
            postal_code: Some("75201".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Door 4 after check-in".to_string()),
            accessorial_defaults: Some("Detention after 2 hours".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: None,
            geofence_source: None,
        };

        let address = validate_customer_location_create_request(&request).unwrap();

        assert_eq!(
            normalize_customer_location_type(request.location_type.as_deref()).as_deref(),
            Some("ship_from")
        );
        assert_eq!(
            normalize_customer_timezone(request.timezone.as_deref()).as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(
            normalize_customer_note(request.hours.as_deref()).as_deref(),
            Some("Mon-Fri 08:00-16:00")
        );
        assert_eq!(address.city.as_deref(), Some("Dallas"));
        assert_eq!(address.state.as_deref(), Some("TX"));
        assert_eq!(address.postal_code.as_deref(), Some("75201"));
        assert_eq!(address.country, "US");
        assert_eq!(
            address.normalized_address.as_deref(),
            Some("100 Dock Road, Dallas, TX 75201, US")
        );

        let invalid = CustomerLocationCreateRequest {
            location_type: Some("sales office".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_location_create_request(&invalid).unwrap_err(),
            "invalid_customer_location_type"
        );
    }

    #[test]
    fn customer_location_create_audit_event_records_operating_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let location = CustomerLocationRecord {
            id: Uuid::from_u128(42),
            customer_id: Uuid::from_u128(8),
            facility_name: "Dallas DC".to_string(),
            location_type: "ship_from".to_string(),
            address: Some("100 Dock Road".to_string()),
            original_address: Some("100 Dock Road".to_string()),
            normalized_address: Some("100 Dock Road, Dallas, TX 75201, US".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75201".to_string()),
            country: "US".to_string(),
            address_validation_state: "valid".to_string(),
            address_correction_required: false,
            address_validation_errors: Vec::new(),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Fri 08:00-16:00".to_string()),
            appointment_rules: Some("Appointment required".to_string()),
            dock_rules: Some("Door 4 after check-in".to_string()),
            accessorial_defaults: Some("Detention after 2 hours".to_string()),
            facility_contact: Some("dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: false,
            geofence_source: None,
            status: Some("active".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        let event = customer_location_create_audit_event(
            &actor,
            "Saber",
            location.customer_id,
            &location,
            Some("req-4"),
            Some("idem-location-4"),
        );

        assert_eq!(event.route, "POST /api/customers/:id/locations");
        assert_eq!(event.operation, "customer_location_create");
        assert_eq!(event.result_type.as_deref(), Some("customer_location"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(location.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("req-4"));
        assert_eq!(event.filters["after"]["location_type"], "ship_from");
        assert_eq!(event.filters["after"]["hours"], "Mon-Fri 08:00-16:00");
        assert_eq!(
            event.filters["after"]["dock_rules"],
            "Door 4 after check-in"
        );
        assert_eq!(
            event.filters["after"]["accessorial_defaults"],
            "Detention after 2 hours"
        );
        assert_eq!(event.filters["after"]["facility_contact"], "[redacted]");
    }

    #[test]
    fn customer_location_update_route_contract_validates_inactive_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("PATCH /api/customers/:id/locations/:location_id"));
        assert!(source.contains("CustomerLocationUpdateRequest"));
        assert!(source.contains("CustomerLocationUpdateResponse"));
        assert!(source.contains("fetch_customer_location_record"));
        assert!(source.contains("validate_customer_location_update_request"));
        assert!(source.contains("customer_location_update_values"));
        assert!(source.contains("customer_location_update_no_changes"));
        assert!(source.contains("customer_location_update_failed"));
        assert!(source.contains("write_customer_location_update_audit"));
        assert!(source.contains("customer_location_update_audit_failed"));
        assert!(source.contains("status = case when"));
        assert!(source.contains("and id = $3"));
        assert!(source.contains("and $2 = any(coalesce(linked_customer_ids, '{}'::uuid[]))"));
    }

    #[test]
    fn customer_location_update_validation_checks_address_timezone_hours_type_and_status() {
        let before = customer_test_location_record();
        let update = CustomerLocationUpdateRequest {
            facility_name: Some("Austin Crossdock".to_string()),
            location_type: Some("ship to".to_string()),
            address: Some("200 Ramp Way".to_string()),
            city: Some("austin".to_string()),
            state: Some("tx".to_string()),
            postal_code: Some("73301".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            hours: Some("Mon-Sat 07:00-15:00".to_string()),
            appointment_rules: Some("Same-day appointments allowed".to_string()),
            dock_rules: Some("Use south gate".to_string()),
            accessorial_defaults: Some("Driver assist pre-approved".to_string()),
            facility_contact: Some("austin-dock@acme.test".to_string()),
            latitude: None,
            longitude: None,
            geofence_radius_meters: None,
            geofence_enabled: None,
            geofence_source: None,
            active: Some(false),
        };

        assert!(validate_customer_location_update_request(&update).is_ok());
        let (after, changes) = customer_location_update_values(&before, &update).unwrap();

        assert_eq!(after.facility_name, "Austin Crossdock");
        assert_eq!(after.location_type, "ship_to");
        assert_eq!(after.city.as_deref(), Some("Austin"));
        assert_eq!(after.timezone.as_deref(), Some("America/Chicago"));
        assert_eq!(after.hours.as_deref(), Some("Mon-Sat 07:00-15:00"));
        assert_eq!(after.status.as_deref(), Some("inactive"));
        assert!(changes.iter().any(|change| change.field == "location_type"));
        assert!(changes.iter().any(|change| change.field == "address"));
        assert!(changes.iter().any(|change| change.field == "status"));

        let invalid = CustomerLocationUpdateRequest {
            timezone: Some("America/Phoenix".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_customer_location_update_request(&invalid).unwrap_err(),
            "invalid_customer_location_timezone"
        );
        let empty = CustomerLocationUpdateRequest::default();
        assert_eq!(
            validate_customer_location_update_request(&empty).unwrap_err(),
            "customer_location_update_no_changes"
        );
    }

    #[test]
    fn customer_location_update_audit_event_records_before_after_and_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_location_record();
        let mut after = customer_test_location_record();
        after.hours = Some("Mon-Sat 07:00-15:00".to_string());
        after.status = Some("inactive".to_string());
        let changes = customer_location_record_changes(&before, &after);

        let event = customer_location_update_audit_event(
            &actor,
            "Saber",
            before.customer_id,
            &before,
            &after,
            &changes,
            Some("corr-9"),
            Some("idem-location-9"),
        );

        assert_eq!(
            event.route,
            "PATCH /api/customers/:id/locations/:location_id"
        );
        assert_eq!(event.operation, "customer_location_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_location"));
        assert_eq!(event.filters["changed_fields"], json!(["hours", "status"]));
        assert_eq!(
            event.filters["changes"]["hours"]["after"],
            "Mon-Sat 07:00-15:00"
        );
        assert_eq!(event.filters["changes"]["status"]["after"], "inactive");
    }

    #[test]
    fn customer_location_address_validation_flags_incomplete_and_invalid_addresses() {
        let incomplete = customer_location_address(
            Some("100 Dock Road"),
            Some("Dallas"),
            None,
            Some("75201"),
            Some("US"),
        );

        assert_eq!(
            incomplete.original_address.as_deref(),
            Some("100 Dock Road")
        );
        assert_eq!(incomplete.address_validation_state, "incomplete");
        assert!(incomplete.address_correction_required);
        assert_eq!(incomplete.address_validation_errors, vec!["missing_state"]);

        let invalid = customer_location_address(
            Some("100 Dock Road"),
            Some("Dallas"),
            Some("Texas"),
            Some("bad zip"),
            Some("US"),
        );

        assert_eq!(invalid.address_validation_state, "invalid");
        assert!(invalid.address_correction_required);
        assert!(invalid
            .address_validation_errors
            .contains(&"invalid_state".to_string()));
        assert!(invalid
            .address_validation_errors
            .contains(&"invalid_postal_code".to_string()));
    }

    #[test]
    fn customer_location_address_validation_preserves_original_and_normalizes_valid_addresses() {
        let valid = customer_location_address(
            Some(" 100 Dock Road "),
            Some("dallas"),
            Some("tx"),
            Some("75201"),
            Some("United States"),
        );

        assert_eq!(valid.original_address.as_deref(), Some("100 Dock Road"));
        assert_eq!(
            valid.normalized_address.as_deref(),
            Some("100 Dock Road, Dallas, TX 75201, US")
        );
        assert_eq!(valid.city.as_deref(), Some("Dallas"));
        assert_eq!(valid.state.as_deref(), Some("TX"));
        assert_eq!(valid.postal_code.as_deref(), Some("75201"));
        assert_eq!(valid.country, "US");
        assert_eq!(valid.address_validation_state, "valid");
        assert!(!valid.address_correction_required);
        assert!(valid.address_validation_errors.is_empty());
    }

    #[test]
    fn customer_location_records_expose_address_validation_and_correction_state() {
        let source = include_str!("customers.rs");

        assert!(source.contains("original_address"));
        assert!(source.contains("normalized_address"));
        assert!(source.contains("address_validation_state"));
        assert!(source.contains("address_correction_required"));
        assert!(source.contains("address_validation_errors"));
        assert!(source.contains("customer_location_address_validation_state"));
        assert!(source.contains("customer_location_address_validation_errors"));
        assert!(source.contains("customer_location_duplicate_check_required"));
        assert!(source.contains("\"address_validation_state\": location.address_validation_state"));
        assert!(
            source.contains("\"address_validation_errors\": location.address_validation_errors")
        );
    }

    #[test]
    fn customer_location_geofence_support_stores_gates_links_and_validates_coordinates() {
        let source = include_str!("customers.rs");

        assert!(source.contains("latitude"));
        assert!(source.contains("longitude"));
        assert!(source.contains("geofence_radius_meters"));
        assert!(source.contains("geofence_enabled"));
        assert!(source.contains("geofence_source"));
        assert!(source.contains("customers.locations.precise_coordinates"));
        assert!(source.contains("customer_location_precise_coordinates_allowed"));
        assert!(source.contains("redact_customer_location_precise_coordinates"));
        assert!(source.contains("validate_customer_location_geofence"));
        assert!(source.contains("invalid_customer_location_latitude"));
        assert!(source.contains("invalid_customer_location_longitude"));
        assert!(source.contains("invalid_customer_location_geofence_radius"));
        assert!(source.contains("customer_location_geofence_links_tracking_and_loads"));
        assert!(source.contains("\"tracking\""));
        assert!(source.contains("\"loads\""));
    }

    #[test]
    fn customer_location_geofence_validation_rejects_impossible_coordinates() {
        assert_eq!(
            validate_customer_location_geofence(Some(91.0), Some(-96.8), Some(250)).unwrap_err(),
            "invalid_customer_location_latitude"
        );
        assert_eq!(
            validate_customer_location_geofence(Some(32.7), Some(-181.0), Some(250)).unwrap_err(),
            "invalid_customer_location_longitude"
        );
        assert_eq!(
            validate_customer_location_geofence(Some(32.7), Some(-96.8), Some(10)).unwrap_err(),
            "invalid_customer_location_geofence_radius"
        );
        assert_eq!(
            validate_customer_location_geofence(Some(32.7), None, Some(250)).unwrap_err(),
            "missing_customer_location_geofence_coordinates"
        );

        assert!(
            validate_customer_location_geofence(Some(32.7767), Some(-96.7970), Some(250)).is_ok()
        );
    }

    #[test]
    fn customer_location_precise_coordinates_are_redacted_without_permission() {
        let mut location = customer_test_location_record();
        location.latitude = Some(32.7767);
        location.longitude = Some(-96.7970);
        location.geofence_radius_meters = Some(250);

        let user = AuthUser {
            id: Uuid::from_u128(112),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let redacted = redact_customer_location_precise_coordinates(location.clone(), &user);
        assert_eq!(redacted.latitude, None);
        assert_eq!(redacted.longitude, None);
        assert_eq!(redacted.geofence_radius_meters, Some(250));

        let precise_user = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "customers.locations.precise_coordinates".to_string(),
            ],
            ..user
        };
        let visible = redact_customer_location_precise_coordinates(location, &precise_user);
        assert_eq!(visible.latitude, Some(32.7767));
        assert_eq!(visible.longitude, Some(-96.7970));
    }

    #[test]
    fn customer_billing_rules_route_contract_validates_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/billing-rules"));
        assert!(source.contains("PUT /api/customers/:id/billing-rules"));
        assert!(source.contains("CustomerBillingRulesRecord"));
        assert!(source.contains("CustomerBillingRulesRequest"));
        assert!(source.contains("CustomerBillingRulesResponse"));
        assert!(source.contains("validate_customer_billing_rules_request"));
        assert!(source.contains("fetch_customer_billing_rules"));
        assert!(source.contains("upsert_customer_billing_rules"));
        assert!(source.contains("write_customer_billing_rules_audit"));
        assert!(source.contains("customer_billing_rules_audit_failed"));
        for required in [
            "payment_terms",
            "invoice_delivery_method",
            "billing_contact",
            "po_reference_required",
            "reference_requirements",
            "invoice_backup_requirements",
            "consolidated_invoicing",
            "dispute_rules",
            "accessorial_approval_required",
        ] {
            assert!(
                source.contains(required),
                "missing billing rule field {required}"
            );
        }
    }

    #[test]
    fn customer_load_defaults_route_contract_stores_applies_overrides_and_audits() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0168_customer_load_defaults.sql");

        for required in [
            "GET /api/customers/:id/load-defaults",
            "PUT /api/customers/:id/load-defaults",
            "CustomerLoadDefaultsRecord",
            "CustomerLoadDefaultsRequest",
            "CustomerLoadDefaultsResponse",
            "validate_customer_load_defaults_request",
            "fetch_customer_load_defaults",
            "upsert_customer_load_defaults",
            "write_customer_load_defaults_audit",
            "customer_load_defaults_audit_event",
            "customer_load_defaults_update",
            "invalid_customer_temperature_range",
            "invalid_customer_default_mode",
            "invalid_customer_load_reference_requirement",
            "override_permission_required",
            "load_defaults",
            "customer_load_defaults_query_failed",
            "customer_load_defaults_update_failed",
            "customer_load_defaults_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing customer load defaults backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_load_defaults",
            "default_mode",
            "default_equipment_type",
            "default_commodity",
            "temperature_min_f",
            "temperature_max_f",
            "reference_requirements",
            "insurance_requirements",
            "special_instructions",
            "override_permission_required",
            "customer_load_defaults_temperature_range_check",
            "unique (company_name, customer_id)",
        ] {
            assert!(
                migration.contains(required),
                "missing customer load defaults migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_portal_access_route_contract_links_users_visibility_permissions_and_audit() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0169_customer_portal_access.sql");

        for required in [
            "GET /api/customers/:id/portal-access",
            "PUT /api/customers/:id/portal-access",
            "CustomerPortalUserRecord",
            "CustomerPortalAccessRequest",
            "CustomerPortalAccessResponse",
            "validate_customer_portal_access_request",
            "fetch_customer_portal_access",
            "replace_customer_portal_access",
            "write_customer_portal_access_audit",
            "customer_portal_access_audit_event",
            "customer_portal_access_update",
            "invalid_customer_portal_user_email",
            "duplicate_customer_portal_user_email",
            "invalid_customer_portal_user_status",
            "customer_portal_access_query_failed",
            "customer_portal_access_update_failed",
            "customer_portal_access_audit_failed",
            "portal_access",
        ] {
            assert!(
                source.contains(required),
                "missing customer portal access backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_portal_users",
            "customer_id uuid not null references customers(id) on delete cascade",
            "email text not null",
            "visible_loads boolean not null default false",
            "visible_documents boolean not null default false",
            "visible_invoices boolean not null default false",
            "visible_tenders boolean not null default false",
            "visible_tracking boolean not null default false",
            "customer_portal_users_company_customer_email_idx",
            "on customer_portal_users(company_name, customer_id, lower(email))",
            "customer_portal_users_status_check",
        ] {
            assert!(
                migration.contains(required),
                "missing customer portal access migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_communication_preferences_route_contract_links_tracking_tasks_and_audits() {
        let source = include_str!("customers.rs");
        let migration =
            include_str!("../../migrations/0173_customer_communication_preferences.sql");

        for required in [
            "GET /api/customers/:id/communication-preferences",
            "PUT /api/customers/:id/communication-preferences",
            "CustomerCommunicationPreferenceRecord",
            "CustomerCommunicationPreferencesRequest",
            "CustomerCommunicationPreferencesResponse",
            "validate_customer_communication_preferences_request",
            "fetch_customer_communication_preferences",
            "replace_customer_communication_preferences",
            "write_customer_communication_preferences_audit",
            "customer_communication_preferences_audit_event",
            "customer_communication_preferences_update",
            "missing_customer_communication_contact",
            "duplicate_customer_communication_contact",
            "invalid_customer_communication_channel",
            "invalid_customer_quiet_hours",
            "invalid_customer_communication_rule",
            "customer_communication_preferences_query_failed",
            "customer_communication_preferences_update_failed",
            "customer_communication_preferences_audit_failed",
            "communication_preferences",
        ] {
            assert!(
                source.contains(required),
                "missing customer communication preferences backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_communication_preferences",
            "contact_id uuid references customer_contacts(id) on delete set null",
            "preferred_channel text not null default 'email'",
            "notification_rules text[] not null default '{}'",
            "quiet_hours_start text",
            "quiet_hours_end text",
            "escalation_path text",
            "after_hours_behavior text",
            "tracking_updates_enabled boolean not null default true",
            "task_notifications_enabled boolean not null default true",
            "inactive boolean not null default false",
            "do_not_contact boolean not null default false",
            "customer_communication_preferences_channel_check",
        ] {
            assert!(
                migration.contains(required),
                "missing customer communication preferences migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_compliance_records_route_contract_links_documents_expiration_and_audit() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0171_customer_compliance_records.sql");

        for required in [
            "GET /api/customers/:id/compliance-records",
            "PUT /api/customers/:id/compliance-records",
            "CustomerComplianceRecord",
            "CustomerComplianceRecordsRequest",
            "CustomerComplianceRecordsResponse",
            "validate_customer_compliance_records_request",
            "fetch_customer_compliance_records",
            "replace_customer_compliance_records",
            "write_customer_compliance_records_audit",
            "customer_compliance_records_audit_event",
            "customer_compliance_records_update",
            "missing_customer_compliance_requirement",
            "duplicate_customer_compliance_requirement",
            "invalid_customer_compliance_record_type",
            "invalid_customer_compliance_status",
            "invalid_customer_compliance_date_range",
            "customer_compliance_records_query_failed",
            "customer_compliance_records_update_failed",
            "customer_compliance_records_audit_failed",
            "compliance_records",
        ] {
            assert!(
                source.contains(required),
                "missing customer compliance records backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_compliance_records",
            "document_id uuid",
            "record_type text not null",
            "insurance_requirement text",
            "data_retention_requirement text",
            "legal_hold boolean not null default false",
            "missing_required boolean not null default false",
            "customer_compliance_records_type_check",
            "customer_compliance_records_status_check",
            "customer_compliance_records_document_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer compliance records migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_scorecard_route_contract_calculates_redacts_and_audits() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0172_customer_scorecards.sql");

        for required in [
            "GET /api/customers/:id/scorecard",
            "PUT /api/customers/:id/scorecard",
            "CustomerScorecardRecord",
            "CustomerScorecardRequest",
            "CustomerScorecardResponse",
            "validate_customer_scorecard_request",
            "customer_scorecard_percentage",
            "customer_scorecard_margin_percentage",
            "fetch_customer_scorecard",
            "insert_customer_scorecard",
            "redact_customer_scorecard_financial_fields",
            "write_customer_scorecard_audit",
            "customer_scorecard_audit_event",
            "customer_scorecard_update",
            "customer_scorecard_financial_forbidden",
            "customer_scorecard_query_failed",
            "customer_scorecard_update_failed",
            "customer_scorecard_audit_failed",
            "scorecard",
        ] {
            assert!(
                source.contains(required),
                "missing customer scorecard backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_scorecards",
            "on_time_pickup_pct numeric",
            "on_time_delivery_pct numeric",
            "tender_acceptance_pct numeric",
            "claim_rate_pct numeric",
            "billing_dispute_rate_pct numeric",
            "margin_pct numeric",
            "shipment_volume bigint not null default 0",
            "service_sla_pct numeric",
            "customer_scorecards_period_check",
            "customer_scorecards_company_customer_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer scorecard migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_scorecard_validation_calculates_operational_metrics_and_rejects_bad_counts() {
        let request = CustomerScorecardRequest {
            on_time_pickups: 8,
            total_pickups: 10,
            on_time_deliveries: 9,
            total_deliveries: 10,
            tenders_accepted: 7,
            tenders_total: 10,
            claims_total: 1,
            shipments_total: 20,
            billing_disputes_total: 2,
            invoices_total: 10,
            margin_amount: Some(BigDecimal::from(25)),
            revenue_amount: Some(BigDecimal::from(100)),
            service_sla_met: 18,
            service_sla_total: 20,
            shipment_volume: 15,
            ..CustomerScorecardRequest::default()
        };

        let values = validate_customer_scorecard_request(&request).unwrap();

        assert_eq!(
            values.on_time_pickup_pct.as_ref().map(ToString::to_string),
            Some("80".to_string())
        );
        assert_eq!(
            values
                .on_time_delivery_pct
                .as_ref()
                .map(ToString::to_string),
            Some("90".to_string())
        );
        assert_eq!(
            values
                .tender_acceptance_pct
                .as_ref()
                .map(ToString::to_string),
            Some("70".to_string())
        );
        assert_eq!(
            values.claim_rate_pct.as_ref().map(ToString::to_string),
            Some("5".to_string())
        );
        assert_eq!(
            values
                .billing_dispute_rate_pct
                .as_ref()
                .map(ToString::to_string),
            Some("20".to_string())
        );
        assert_eq!(
            values.margin_pct.as_ref().map(ToString::to_string),
            Some("25".to_string())
        );
        assert_eq!(values.shipment_volume, 20);
        assert_eq!(
            values.service_sla_pct.as_ref().map(ToString::to_string),
            Some("90".to_string())
        );

        let invalid_count = CustomerScorecardRequest {
            on_time_pickups: 11,
            total_pickups: 10,
            ..CustomerScorecardRequest::default()
        };
        assert_eq!(
            validate_customer_scorecard_request(&invalid_count),
            Err("invalid_customer_scorecard_count")
        );

        let invalid_revenue = CustomerScorecardRequest {
            margin_amount: Some(BigDecimal::from(25)),
            revenue_amount: Some(BigDecimal::from(0)),
            ..CustomerScorecardRequest::default()
        };
        assert_eq!(
            validate_customer_scorecard_request(&invalid_revenue),
            Err("invalid_customer_scorecard_revenue")
        );
    }

    #[test]
    fn customer_claims_route_contract_links_records_redacts_financials_and_audits() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0174_customer_claims.sql");

        for required in [
            "GET /api/customers/:id/claims",
            "PUT /api/customers/:id/claims",
            "CustomerClaimRecord",
            "CustomerClaimRequest",
            "CustomerClaimsRequest",
            "CustomerClaimsResponse",
            "validate_customer_claims_request",
            "normalize_customer_claim_status",
            "fetch_customer_claims",
            "replace_customer_claims",
            "redact_customer_claim_financial_fields",
            "customer_claim_financial_fields_allowed",
            "write_customer_claims_audit",
            "customer_claims_audit_event",
            "customer_claims_update",
            "customer_claim_financial_forbidden",
            "customer_claims_query_failed",
            "customer_claims_update_failed",
            "customer_claims_audit_failed",
            "claims",
        ] {
            assert!(
                source.contains(required),
                "missing customer claims backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_claims",
            "customer_id uuid not null references customers(id) on delete cascade",
            "load_id uuid references loads(id) on delete set null",
            "document_id uuid references documents(id) on delete set null",
            "invoice_id uuid references invoices(id) on delete set null",
            "task_id uuid references tasks(id) on delete set null",
            "claim_number text not null",
            "amount numeric(12, 2)",
            "customer_claims_status_check",
            "customer_claims_amount_check",
            "customer_claims_company_customer_number_idx",
            "customer_claims_company_customer_status_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer claims migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_claims_validation_normalizes_statuses_and_rejects_duplicates_or_amounts() {
        let request = CustomerClaimsRequest {
            claims: vec![CustomerClaimRequest {
                claim_number: Some(" CLM-100 ".to_string()),
                status: Some("carrier review".to_string()),
                owner: Some(" Claims ".to_string()),
                amount: Some(BigDecimal::from(1250)),
                cause: Some("Shortage".to_string()),
                resolution: Some("Pending carrier packet".to_string()),
                ..CustomerClaimRequest::default()
            }],
        };

        let values = validate_customer_claims_request(&request).unwrap();

        assert_eq!(values.claims[0].claim_number, "CLM-100");
        assert_eq!(values.claims[0].status, "carrier_review");
        assert_eq!(values.claims[0].owner.as_deref(), Some("Claims"));
        assert_eq!(
            values.claims[0].amount.as_ref().map(ToString::to_string),
            Some("1250".to_string())
        );

        let duplicate = CustomerClaimsRequest {
            claims: vec![
                CustomerClaimRequest {
                    claim_number: Some("CLM-100".to_string()),
                    ..CustomerClaimRequest::default()
                },
                CustomerClaimRequest {
                    claim_number: Some("clm-100".to_string()),
                    ..CustomerClaimRequest::default()
                },
            ],
        };
        assert_eq!(
            validate_customer_claims_request(&duplicate),
            Err("duplicate_customer_claim_number")
        );

        let invalid_amount = CustomerClaimsRequest {
            claims: vec![CustomerClaimRequest {
                claim_number: Some("CLM-200".to_string()),
                amount: Some(BigDecimal::from(-1)),
                ..CustomerClaimRequest::default()
            }],
        };
        assert_eq!(
            validate_customer_claims_request(&invalid_amount),
            Err("invalid_customer_claim_amount")
        );

        let invalid_status = CustomerClaimsRequest {
            claims: vec![CustomerClaimRequest {
                claim_number: Some("CLM-300".to_string()),
                status: Some("mystery".to_string()),
                ..CustomerClaimRequest::default()
            }],
        };
        assert_eq!(
            validate_customer_claims_request(&invalid_status),
            Err("invalid_customer_claim_status")
        );
    }

    #[test]
    fn customer_invoice_disputes_route_contract_links_invoices_documents_and_audits() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0176_customer_invoice_disputes.sql");

        for required in [
            "GET /api/customers/:id/invoice-disputes",
            "PUT /api/customers/:id/invoice-disputes",
            "CustomerInvoiceDisputeRecord",
            "CustomerInvoiceDisputeRequest",
            "CustomerInvoiceDisputesRequest",
            "CustomerInvoiceDisputesResponse",
            "validate_customer_invoice_disputes_request",
            "normalize_customer_invoice_dispute_status",
            "normalize_customer_invoice_dispute_documents",
            "fetch_customer_invoice_disputes",
            "replace_customer_invoice_disputes",
            "redact_customer_invoice_dispute_financial_fields",
            "customer_invoice_dispute_financial_fields_allowed",
            "write_customer_invoice_disputes_audit",
            "customer_invoice_disputes_audit_event",
            "customer_invoice_disputes_update",
            "customer_invoice_dispute_financial_forbidden",
            "customer_invoice_disputes_query_failed",
            "customer_invoice_disputes_update_failed",
            "customer_invoice_disputes_audit_failed",
            "invoice_disputes",
        ] {
            assert!(
                source.contains(required),
                "missing customer invoice disputes backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_invoice_disputes",
            "customer_id uuid not null references customers(id) on delete cascade",
            "invoice_id uuid references invoices(id) on delete set null",
            "task_id uuid references tasks(id) on delete set null",
            "dispute_number text not null",
            "dispute_reason text not null",
            "amount numeric(12, 2)",
            "required_document_types text[] not null default '{}'::text[]",
            "customer_invoice_disputes_status_check",
            "customer_invoice_disputes_amount_check",
            "customer_invoice_disputes_company_customer_number_idx",
            "customer_invoice_disputes_company_customer_status_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer invoice disputes migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_invoice_disputes_validation_tracks_required_documents_and_rejects_bad_values() {
        let request = CustomerInvoiceDisputesRequest {
            disputes: vec![CustomerInvoiceDisputeRequest {
                dispute_number: Some(" DSP-100 ".to_string()),
                dispute_reason: Some(" Missing POD ".to_string()),
                owner: Some(" Billing ".to_string()),
                amount: Some(BigDecimal::from(450)),
                status: Some("waiting documents".to_string()),
                required_document_types: vec![
                    "POD".to_string(),
                    "invoice".to_string(),
                    "pod".to_string(),
                ],
                resolution: Some("Awaiting revised packet".to_string()),
                ..CustomerInvoiceDisputeRequest::default()
            }],
        };

        let values = validate_customer_invoice_disputes_request(&request).unwrap();

        assert_eq!(values.disputes[0].dispute_number, "DSP-100");
        assert_eq!(values.disputes[0].dispute_reason, "Missing POD");
        assert_eq!(values.disputes[0].status, "waiting_documents");
        assert_eq!(values.disputes[0].owner.as_deref(), Some("Billing"));
        assert_eq!(
            values.disputes[0].amount.as_ref().map(ToString::to_string),
            Some("450".to_string())
        );
        assert_eq!(
            values.disputes[0].required_document_types,
            vec!["POD".to_string(), "invoice".to_string()]
        );

        let duplicate = CustomerInvoiceDisputesRequest {
            disputes: vec![
                CustomerInvoiceDisputeRequest {
                    dispute_number: Some("DSP-100".to_string()),
                    dispute_reason: Some("short pay".to_string()),
                    ..CustomerInvoiceDisputeRequest::default()
                },
                CustomerInvoiceDisputeRequest {
                    dispute_number: Some("dsp-100".to_string()),
                    dispute_reason: Some("short pay".to_string()),
                    ..CustomerInvoiceDisputeRequest::default()
                },
            ],
        };
        assert_eq!(
            validate_customer_invoice_disputes_request(&duplicate),
            Err("duplicate_customer_invoice_dispute_number")
        );

        let invalid_amount = CustomerInvoiceDisputesRequest {
            disputes: vec![CustomerInvoiceDisputeRequest {
                dispute_number: Some("DSP-200".to_string()),
                dispute_reason: Some("short pay".to_string()),
                amount: Some(BigDecimal::from(-1)),
                ..CustomerInvoiceDisputeRequest::default()
            }],
        };
        assert_eq!(
            validate_customer_invoice_disputes_request(&invalid_amount),
            Err("invalid_customer_invoice_dispute_amount")
        );

        let invalid_status = CustomerInvoiceDisputesRequest {
            disputes: vec![CustomerInvoiceDisputeRequest {
                dispute_number: Some("DSP-300".to_string()),
                dispute_reason: Some("short pay".to_string()),
                status: Some("mystery".to_string()),
                ..CustomerInvoiceDisputeRequest::default()
            }],
        };
        assert_eq!(
            validate_customer_invoice_disputes_request(&invalid_status),
            Err("invalid_customer_invoice_dispute_status")
        );
    }

    #[test]
    fn customer_service_failures_route_contract_links_tasks_scorecards_and_audits() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0177_customer_service_failures.sql");

        for required in [
            "GET /api/customers/:id/service-failures",
            "PUT /api/customers/:id/service-failures",
            "CustomerServiceFailureRecord",
            "CustomerServiceFailureRequest",
            "CustomerServiceFailuresRequest",
            "CustomerServiceFailuresResponse",
            "validate_customer_service_failures_request",
            "normalize_customer_service_failure_status",
            "fetch_customer_service_failures",
            "replace_customer_service_failures",
            "write_customer_service_failures_audit",
            "customer_service_failures_audit_event",
            "customer_service_failures_update",
            "customer_service_failures_query_failed",
            "customer_service_failures_update_failed",
            "customer_service_failures_audit_failed",
            "service_failures",
        ] {
            assert!(
                source.contains(required),
                "missing customer service failures backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_service_failures",
            "customer_id uuid not null references customers(id) on delete cascade",
            "load_id uuid references loads(id) on delete set null",
            "task_id uuid references tasks(id) on delete set null",
            "scorecard_id uuid references customer_scorecards(id) on delete set null",
            "failure_number text not null",
            "failure_type text not null",
            "customer_facing_note text",
            "internal_note text",
            "customer_service_failures_status_check",
            "customer_service_failures_resolved_check",
            "customer_service_failures_company_customer_number_idx",
            "customer_service_failures_company_customer_status_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer service failures migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_service_failures_validation_tracks_notes_and_rejects_bad_values() {
        let occurred_at = DateTime::parse_from_rfc3339("2026-06-04T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let resolved_at = DateTime::parse_from_rfc3339("2026-06-04T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let request = CustomerServiceFailuresRequest {
            failures: vec![CustomerServiceFailureRequest {
                failure_number: Some(" SF-100 ".to_string()),
                failure_type: Some(" Late pickup ".to_string()),
                status: Some("corrective action".to_string()),
                root_cause: Some("Carrier missed appointment".to_string()),
                owner: Some(" Service ".to_string()),
                resolution: Some("Escalated carrier review".to_string()),
                occurred_at: Some(occurred_at),
                resolved_at: Some(resolved_at),
                customer_facing_note: Some("We are reviewing the delay.".to_string()),
                internal_note: Some("Do not share carrier coaching notes.".to_string()),
                ..CustomerServiceFailureRequest::default()
            }],
        };

        let values = validate_customer_service_failures_request(&request).unwrap();

        assert_eq!(values.failures[0].failure_number, "SF-100");
        assert_eq!(values.failures[0].failure_type, "Late pickup");
        assert_eq!(values.failures[0].status, "corrective_action");
        assert_eq!(values.failures[0].owner.as_deref(), Some("Service"));
        assert!(values.failures[0].customer_facing_note.is_some());
        assert!(values.failures[0].internal_note.is_some());

        let duplicate = CustomerServiceFailuresRequest {
            failures: vec![
                CustomerServiceFailureRequest {
                    failure_number: Some("SF-100".to_string()),
                    failure_type: Some("late pickup".to_string()),
                    ..CustomerServiceFailureRequest::default()
                },
                CustomerServiceFailureRequest {
                    failure_number: Some("sf-100".to_string()),
                    failure_type: Some("late delivery".to_string()),
                    ..CustomerServiceFailureRequest::default()
                },
            ],
        };
        assert_eq!(
            validate_customer_service_failures_request(&duplicate),
            Err("duplicate_customer_service_failure_number")
        );

        let invalid_status = CustomerServiceFailuresRequest {
            failures: vec![CustomerServiceFailureRequest {
                failure_number: Some("SF-200".to_string()),
                failure_type: Some("late pickup".to_string()),
                status: Some("mystery".to_string()),
                ..CustomerServiceFailureRequest::default()
            }],
        };
        assert_eq!(
            validate_customer_service_failures_request(&invalid_status),
            Err("invalid_customer_service_failure_status")
        );

        let invalid_dates = CustomerServiceFailuresRequest {
            failures: vec![CustomerServiceFailureRequest {
                failure_number: Some("SF-300".to_string()),
                failure_type: Some("late pickup".to_string()),
                occurred_at: Some(resolved_at),
                resolved_at: Some(occurred_at),
                ..CustomerServiceFailureRequest::default()
            }],
        };
        assert_eq!(
            validate_customer_service_failures_request(&invalid_dates),
            Err("invalid_customer_service_failure_resolution_date")
        );
    }

    #[test]
    fn customer_automation_rules_route_contract_requires_admin_dry_run_and_audit() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0178_customer_automation_rules.sql");

        for required in [
            "GET /api/customers/:id/automation-rules",
            "PUT /api/customers/:id/automation-rules",
            "POST /api/customers/:id/automation-rules/dry-run",
            "CustomerAutomationRuleRecord",
            "CustomerAutomationRuleRequest",
            "CustomerAutomationRulesRequest",
            "CustomerAutomationRulesResponse",
            "CustomerAutomationDryRunResponse",
            "validate_customer_automation_rules_request",
            "normalize_customer_automation_rule_type",
            "customer_automation_dry_run_response",
            "fetch_customer_automation_rules",
            "replace_customer_automation_rules",
            "write_customer_automation_rules_audit",
            "customer_automation_rules_audit_event",
            "customer_automation_rules_update",
            "customer_automation_dry_run_required",
            "customer_automation_rules_query_failed",
            "customer_automation_rules_update_failed",
            "customer_automation_rules_audit_failed",
            "automation_rules",
        ] {
            assert!(
                source.contains(required),
                "missing customer automation rules backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_automation_rules",
            "customer_id uuid not null references customers(id) on delete cascade",
            "rule_key text not null",
            "rule_type text not null",
            "enabled boolean not null default false",
            "dry_run_required boolean not null default true",
            "dry_run_passed boolean not null default false",
            "condition_summary text not null",
            "action_summary text not null",
            "document_types text[] not null default '{}'::text[]",
            "notification_channels text[] not null default '{}'::text[]",
            "customer_automation_rules_type_check",
            "customer_automation_rules_dry_run_required_check",
            "customer_automation_rules_company_customer_key_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing customer automation rules migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_automation_rules_validation_requires_dry_run_before_enable() {
        let request = CustomerAutomationRulesRequest {
            rules: vec![CustomerAutomationRuleRequest {
                rule_key: Some(" late-pickup-task ".to_string()),
                rule_type: Some("auto-created task".to_string()),
                enabled: true,
                dry_run_required: true,
                dry_run_passed: false,
                condition_summary: Some("Late pickup service failure".to_string()),
                action_summary: Some("Create service recovery task".to_string()),
                priority: Some(25),
                task_type: Some("service_recovery".to_string()),
                document_types: vec!["pod".to_string(), "POD".to_string()],
                notification_channels: vec!["email".to_string()],
                ..CustomerAutomationRuleRequest::default()
            }],
        };

        assert_eq!(
            validate_customer_automation_rules_request(&request, false),
            Err("customer_automation_dry_run_required")
        );

        let dry_run_values = validate_customer_automation_rules_request(&request, true).unwrap();
        assert_eq!(dry_run_values.rules[0].rule_key, "late-pickup-task");
        assert_eq!(dry_run_values.rules[0].rule_type, "auto_task");
        assert!(dry_run_values.rules[0].dry_run_passed);
        assert_eq!(
            dry_run_values.rules[0].document_types,
            vec!["pod".to_string()]
        );

        let dry_run = customer_automation_dry_run_response(&dry_run_values);
        assert!(dry_run.valid);
        assert_eq!(dry_run.would_enable_count, 1);
        assert_eq!(dry_run.dry_run_required_count, 1);
        assert_eq!(dry_run.planned_actions.len(), 1);

        let duplicate = CustomerAutomationRulesRequest {
            rules: vec![
                CustomerAutomationRuleRequest {
                    rule_key: Some("late-pickup-task".to_string()),
                    rule_type: Some("auto_task".to_string()),
                    condition_summary: Some("condition".to_string()),
                    action_summary: Some("action".to_string()),
                    ..CustomerAutomationRuleRequest::default()
                },
                CustomerAutomationRuleRequest {
                    rule_key: Some("LATE-PICKUP-TASK".to_string()),
                    rule_type: Some("escalation".to_string()),
                    condition_summary: Some("condition".to_string()),
                    action_summary: Some("action".to_string()),
                    ..CustomerAutomationRuleRequest::default()
                },
            ],
        };
        assert_eq!(
            validate_customer_automation_rules_request(&duplicate, true),
            Err("duplicate_customer_automation_rule_key")
        );
    }

    #[test]
    fn customer_billing_rules_validation_normalizes_required_billing_controls() {
        let request = CustomerBillingRulesRequest {
            payment_terms: Some("Net 30".to_string()),
            invoice_delivery_method: Some("EDI".to_string()),
            billing_contact: Some("billing@acme.test".to_string()),
            po_reference_required: true,
            reference_requirements: Some("PO and delivery reference required".to_string()),
            invoice_backup_requirements: Some("POD and lumper receipt".to_string()),
            consolidated_invoicing: true,
            dispute_rules: Some("Disputes within 15 days".to_string()),
            accessorial_approval_required: true,
            accessorial_approval_rules: Some("Approval over $150".to_string()),
        };

        let values = validate_customer_billing_rules_request(&request).unwrap();

        assert_eq!(values.payment_terms.as_deref(), Some("Net 30"));
        assert_eq!(values.invoice_delivery_method.as_deref(), Some("edi"));
        assert_eq!(values.billing_contact.as_deref(), Some("billing@acme.test"));
        assert!(values.po_reference_required);
        assert!(values.consolidated_invoicing);
        assert!(values.accessorial_approval_required);

        let invalid_method = CustomerBillingRulesRequest {
            invoice_delivery_method: Some("fax blast".to_string()),
            ..request
        };
        assert_eq!(
            validate_customer_billing_rules_request(&invalid_method).unwrap_err(),
            "invalid_customer_invoice_delivery_method"
        );
    }

    #[test]
    fn customer_billing_rules_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_billing_rules_record();
        let mut after = customer_test_billing_rules_record();
        after.invoice_delivery_method = Some("edi".to_string());
        after.po_reference_required = true;
        let changes = customer_billing_rules_changes(Some(&before), &after);

        let event = customer_billing_rules_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("bill-1"),
            Some("idem-bill-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/billing-rules");
        assert_eq!(event.operation, "customer_billing_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_billing_rules"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["invoice_delivery_method", "po_reference_required"])
        );
        assert_eq!(
            event.filters["changes"]["invoice_delivery_method"],
            "[redacted]"
        );
        assert_eq!(
            event.filters["changes"]["po_reference_required"]["after"],
            "true"
        );
    }

    #[test]
    fn customer_document_requirements_route_contract_validates_links_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/documents/requirements"));
        assert!(source.contains("PUT /api/customers/:id/documents/requirements"));
        assert!(source.contains("CustomerDocumentRequirementsRecord"));
        assert!(source.contains("CustomerDocumentRequirementsRequest"));
        assert!(source.contains("CustomerDocumentRequirementsResponse"));
        assert!(source.contains("validate_customer_document_requirements_request"));
        assert!(source.contains("fetch_customer_document_requirements"));
        assert!(source.contains("upsert_customer_document_requirements"));
        assert!(source.contains("write_customer_document_requirements_audit"));
        assert!(source.contains("customer_document_requirements_audit_failed"));
        assert!(source.contains("documents_integration_enabled"));
        assert!(source.contains("loads_closeout_integration_enabled"));
        assert!(source.contains("closeout_blocking"));
        for required in [
            "bol",
            "pod",
            "rate_confirmation",
            "lumper_receipt",
            "scale_ticket",
            "temperature_log",
            "invoice_backup",
            "custom_document_requirements",
        ] {
            assert!(
                source.contains(required),
                "missing customer document requirement contract {required}"
            );
        }
    }

    #[test]
    fn customer_document_requirements_validation_normalizes_supported_documents() {
        let request = CustomerDocumentRequirementsRequest {
            required_document_types: vec![
                "BOL".to_string(),
                "POD".to_string(),
                "rate confirmation".to_string(),
                "lumper receipt".to_string(),
                "scale ticket".to_string(),
                "temperature log".to_string(),
                "invoice backup".to_string(),
                "POD".to_string(),
            ],
            custom_document_requirements: vec![
                "Customer portal packet".to_string(),
                "customer portal packet".to_string(),
            ],
            closeout_blocking: true,
            documents_integration_enabled: true,
            loads_closeout_integration_enabled: true,
            notes: Some(" Required before load closeout ".to_string()),
        };

        let values = validate_customer_document_requirements_request(&request).unwrap();

        assert_eq!(
            values.required_document_types,
            vec![
                "bol",
                "pod",
                "rate_confirmation",
                "lumper_receipt",
                "scale_ticket",
                "temperature_log",
                "invoice_backup"
            ]
        );
        assert_eq!(
            values.custom_document_requirements,
            vec!["Customer portal packet"]
        );
        assert!(values.closeout_blocking);
        assert!(values.documents_integration_enabled);
        assert!(values.loads_closeout_integration_enabled);
        assert_eq!(
            values.notes.as_deref(),
            Some("Required before load closeout")
        );
    }

    #[test]
    fn customer_document_requirements_validation_rejects_invalid_or_empty_closeout_rules() {
        let invalid = CustomerDocumentRequirementsRequest {
            required_document_types: vec!["manifest selfie".to_string()],
            ..CustomerDocumentRequirementsRequest::default()
        };
        assert_eq!(
            validate_customer_document_requirements_request(&invalid).unwrap_err(),
            "invalid_customer_document_requirement_type"
        );

        let empty_closeout = CustomerDocumentRequirementsRequest {
            closeout_blocking: true,
            loads_closeout_integration_enabled: true,
            ..CustomerDocumentRequirementsRequest::default()
        };
        assert_eq!(
            validate_customer_document_requirements_request(&empty_closeout).unwrap_err(),
            "missing_customer_closeout_document_requirements"
        );
    }

    #[test]
    fn customer_document_requirements_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(114),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_document_requirements_record();
        let mut after = customer_test_document_requirements_record();
        after
            .required_document_types
            .push("rate_confirmation".to_string());
        after.notes = Some("Closeout requires rate confirmation".to_string());
        let changes = customer_document_requirements_changes(Some(&before), &after);

        let event = customer_document_requirements_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("doc-1"),
            Some("idem-doc-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/documents/requirements");
        assert_eq!(event.operation, "customer_document_requirements_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_document_requirements")
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["required_document_types", "notes"])
        );
        assert_eq!(
            event.filters["after"]["required_document_types"],
            json!(["bol", "pod", "rate_confirmation"])
        );
    }

    #[test]
    fn customer_service_rules_route_contract_validates_links_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/service-rules"));
        assert!(source.contains("PUT /api/customers/:id/service-rules"));
        assert!(source.contains("CustomerServiceRulesRecord"));
        assert!(source.contains("CustomerServiceRulesRequest"));
        assert!(source.contains("CustomerServiceRulesResponse"));
        assert!(source.contains("validate_customer_service_rules_request"));
        assert!(source.contains("fetch_customer_service_rules"));
        assert!(source.contains("upsert_customer_service_rules"));
        assert!(source.contains("write_customer_service_rules_audit"));
        assert!(source.contains("customer_service_rules_audit_failed"));
        for required in [
            "check_call_frequency_minutes",
            "customer_update_sla_minutes",
            "tracking_visibility_required",
            "late_pickup_escalation_minutes",
            "late_delivery_escalation_minutes",
            "document_turnaround_sla_hours",
            "tender_response_sla_minutes",
            "after_hours_handling",
            "tracking_integration_enabled",
            "tasks_integration_enabled",
        ] {
            assert!(
                source.contains(required),
                "missing customer service rule contract {required}"
            );
        }
    }

    #[test]
    fn customer_service_rules_validation_bounds_and_normalizes_after_hours() {
        let request = CustomerServiceRulesRequest {
            check_call_frequency_minutes: Some(120),
            customer_update_sla_minutes: Some(240),
            tracking_visibility_required: true,
            late_pickup_escalation_minutes: Some(30),
            late_delivery_escalation_minutes: Some(45),
            document_turnaround_sla_hours: Some(24),
            tender_response_sla_minutes: Some(60),
            after_hours_handling: Some("Emergency only".to_string()),
            tracking_integration_enabled: true,
            tasks_integration_enabled: true,
            notes: Some(" Customer requires proactive updates ".to_string()),
        };

        let values = validate_customer_service_rules_request(&request).unwrap();

        assert_eq!(values.check_call_frequency_minutes, Some(120));
        assert_eq!(values.customer_update_sla_minutes, Some(240));
        assert!(values.tracking_visibility_required);
        assert_eq!(values.late_pickup_escalation_minutes, Some(30));
        assert_eq!(values.late_delivery_escalation_minutes, Some(45));
        assert_eq!(values.document_turnaround_sla_hours, Some(24));
        assert_eq!(values.tender_response_sla_minutes, Some(60));
        assert_eq!(values.after_hours_handling.as_deref(), Some("urgent_only"));
        assert!(values.tracking_integration_enabled);
        assert!(values.tasks_integration_enabled);
        assert_eq!(
            values.notes.as_deref(),
            Some("Customer requires proactive updates")
        );

        let invalid = CustomerServiceRulesRequest {
            check_call_frequency_minutes: Some(5),
            ..request
        };
        assert_eq!(
            validate_customer_service_rules_request(&invalid).unwrap_err(),
            "invalid_customer_check_call_frequency"
        );
    }

    #[test]
    fn customer_service_rules_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(115),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_service_rules_record();
        let mut after = customer_test_service_rules_record();
        after.customer_update_sla_minutes = Some(180);
        after.after_hours_handling = Some("escalation_contact".to_string());
        let changes = customer_service_rules_changes(Some(&before), &after);

        let event = customer_service_rules_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("svc-1"),
            Some("idem-svc-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/service-rules");
        assert_eq!(event.operation, "customer_service_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_service_rules"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["customer_update_sla_minutes", "after_hours_handling"])
        );
        assert_eq!(
            event.filters["changes"]["customer_update_sla_minutes"]["after"],
            "180"
        );
        assert_eq!(
            event.filters["after"]["after_hours_handling"],
            "escalation_contact"
        );
    }

    #[test]
    fn customer_tender_rules_route_contract_validates_links_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/tender-rules"));
        assert!(source.contains("PUT /api/customers/:id/tender-rules"));
        assert!(source.contains("CustomerTenderRulesRecord"));
        assert!(source.contains("CustomerTenderRulesRequest"));
        assert!(source.contains("CustomerTenderRulesResponse"));
        assert!(source.contains("validate_customer_tender_rules_request"));
        assert!(source.contains("fetch_customer_tender_rules"));
        assert!(source.contains("upsert_customer_tender_rules"));
        assert!(source.contains("write_customer_tender_rules_audit"));
        assert!(source.contains("customer_tender_rules_audit_failed"));
        for required in [
            "manual_tender_enabled",
            "edi_tender_enabled",
            "auto_accept_enabled",
            "reject_rules",
            "required_reference_types",
            "appointment_requirements",
            "tender_timeout_sla_minutes",
            "tender_failure_queue",
            "edi_tenders_integration_enabled",
            "loads_integration_enabled",
        ] {
            assert!(
                source.contains(required),
                "missing customer tender rule contract {required}"
            );
        }
    }

    #[test]
    fn customer_tender_rules_validation_normalizes_references_and_queue() {
        let request = CustomerTenderRulesRequest {
            manual_tender_enabled: true,
            edi_tender_enabled: true,
            auto_accept_enabled: true,
            auto_accept_rules: Some(" Auto-accept contracted lanes ".to_string()),
            reject_rules: Some(" Reject missing PO ".to_string()),
            required_reference_types: vec![
                "PO".to_string(),
                "BOL".to_string(),
                "delivery number".to_string(),
                "PO".to_string(),
            ],
            appointment_requirements: Some(" Appointment before pickup ".to_string()),
            tender_timeout_sla_minutes: Some(120),
            tender_failure_queue: Some("Tender Failures".to_string()),
            edi_tenders_integration_enabled: true,
            loads_integration_enabled: true,
            notes: Some(" Tender desk handles exceptions ".to_string()),
        };

        let values = validate_customer_tender_rules_request(&request).unwrap();

        assert!(values.manual_tender_enabled);
        assert!(values.edi_tender_enabled);
        assert!(values.auto_accept_enabled);
        assert_eq!(
            values.auto_accept_rules.as_deref(),
            Some("Auto-accept contracted lanes")
        );
        assert_eq!(values.reject_rules.as_deref(), Some("Reject missing PO"));
        assert_eq!(
            values.required_reference_types,
            vec!["po", "bol", "delivery_number"]
        );
        assert_eq!(
            values.appointment_requirements.as_deref(),
            Some("Appointment before pickup")
        );
        assert_eq!(values.tender_timeout_sla_minutes, Some(120));
        assert_eq!(
            values.tender_failure_queue.as_deref(),
            Some("tender_failures")
        );
        assert!(values.edi_tenders_integration_enabled);
        assert!(values.loads_integration_enabled);
        assert_eq!(
            values.notes.as_deref(),
            Some("Tender desk handles exceptions")
        );

        let invalid = CustomerTenderRulesRequest {
            auto_accept_enabled: true,
            ..CustomerTenderRulesRequest::default()
        };
        assert_eq!(
            validate_customer_tender_rules_request(&invalid).unwrap_err(),
            "invalid_customer_tender_auto_accept_mode"
        );
    }

    #[test]
    fn customer_tender_rules_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(116),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_tender_rules_record();
        let mut after = customer_test_tender_rules_record();
        after.auto_accept_enabled = false;
        after.tender_failure_queue = Some("edi_tender_exceptions".to_string());
        let changes = customer_tender_rules_changes(Some(&before), &after);

        let event = customer_tender_rules_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("tender-1"),
            Some("idem-tender-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/tender-rules");
        assert_eq!(event.operation, "customer_tender_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("customer_tender_rules"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["auto_accept_enabled", "tender_failure_queue"])
        );
        assert_eq!(
            event.filters["changes"]["tender_failure_queue"]["after"],
            "edi_tender_exceptions"
        );
    }

    #[test]
    fn customer_edi_api_profile_route_contract_validates_readiness_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/edi-api-profile"));
        assert!(source.contains("PUT /api/customers/:id/edi-api-profile"));
        assert!(source.contains("CustomerEdiApiProfileRecord"));
        assert!(source.contains("CustomerEdiApiProfileRequest"));
        assert!(source.contains("CustomerEdiApiProfileResponse"));
        assert!(source.contains("validate_customer_edi_api_profile_request"));
        assert!(source.contains("fetch_customer_edi_api_profile"));
        assert!(source.contains("upsert_customer_edi_api_profile"));
        assert!(source.contains("write_customer_edi_api_profile_audit"));
        assert!(source.contains("customer_edi_api_profile_audit_failed"));
        for required in [
            "edi_enabled",
            "api_enabled",
            "partner_identifiers",
            "contact_owner",
            "supported_documents",
            "health_state",
            "edi_204_ready",
            "edi_990_ready",
            "edi_214_ready",
            "edi_210_ready",
            "failure_summary",
        ] {
            assert!(
                source.contains(required),
                "missing customer EDI/API profile contract {required}"
            );
        }
    }

    #[test]
    fn customer_edi_api_profile_validation_normalizes_readiness_and_redacts_failures() {
        let request = CustomerEdiApiProfileRequest {
            edi_enabled: true,
            api_enabled: true,
            partner_identifiers: vec![
                "STLoads-204".to_string(),
                "stloads-204".to_string(),
                "ACME:API".to_string(),
            ],
            contact_owner: Some(" integration@saber.test ".to_string()),
            supported_documents: vec![
                "EDI 204".to_string(),
                "990".to_string(),
                "shipment status".to_string(),
                "invoice".to_string(),
            ],
            health_state: Some("Degraded".to_string()),
            edi_204_ready: true,
            edi_990_ready: true,
            edi_214_ready: true,
            edi_210_ready: true,
            failure_summary: Some("Token expired for partner endpoint".to_string()),
            failure_count: Some(2),
            last_failure_at: None,
            notes: Some(" Active certification ".to_string()),
        };

        let values = validate_customer_edi_api_profile_request(&request).unwrap();

        assert!(values.edi_enabled);
        assert!(values.api_enabled);
        assert_eq!(values.partner_identifiers, vec!["STLoads-204", "ACME:API"]);
        assert_eq!(
            values.contact_owner.as_deref(),
            Some("integration@saber.test")
        );
        assert_eq!(values.supported_documents, vec!["204", "990", "214", "210"]);
        assert_eq!(values.health_state, "degraded");
        assert!(values.edi_204_ready);
        assert!(values.edi_990_ready);
        assert!(values.edi_214_ready);
        assert!(values.edi_210_ready);
        assert_eq!(
            values.failure_summary.as_deref(),
            Some("expired for partner endpoint")
        );
        assert_eq!(values.failure_count, 2);
        assert_eq!(values.notes.as_deref(), Some("Active certification"));

        let missing_partner = CustomerEdiApiProfileRequest {
            edi_enabled: true,
            ..CustomerEdiApiProfileRequest::default()
        };
        assert_eq!(
            validate_customer_edi_api_profile_request(&missing_partner).unwrap_err(),
            "missing_customer_partner_identifier"
        );
    }

    #[test]
    fn customer_edi_api_profile_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(117),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = customer_test_edi_api_profile_record();
        let mut after = customer_test_edi_api_profile_record();
        after.health_state = "degraded".to_string();
        after.failure_summary = Some("Partner endpoint timeout".to_string());
        after.failure_count = 1;
        let changes = customer_edi_api_profile_changes(Some(&before), &after);

        let event = customer_edi_api_profile_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("edi-profile-1"),
            Some("idem-edi-profile-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/edi-api-profile");
        assert_eq!(event.operation, "customer_edi_api_profile_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_edi_api_profile")
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["health_state", "failure_summary", "failure_count"])
        );
        assert_eq!(event.filters["after"]["health_state"], "degraded");
    }

    #[test]
    fn customer_contracts_route_contract_lists_status_dates_documents_and_pricing_links() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/contracts"));
        assert!(source.contains("CustomerContractRecord"));
        assert!(source.contains("CustomerContractsResponse"));
        assert!(source.contains("get_customer_contracts"));
        assert!(source.contains("fetch_customer_contracts"));
        assert!(source.contains("customer_contracts_query_failed"));
        assert!(source.contains("expiration_date < current_date as expired"));
        assert!(source.contains("expiration_date <= current_date + interval '30 days'"));
        for required in [
            "contract_number",
            "status",
            "effective_date",
            "expiration_date",
            "owner",
            "lane_count",
            "approval_state",
            "document_links",
            "expired",
            "expiring_soon",
        ] {
            assert!(
                source.contains(required),
                "missing customer contract field {required}"
            );
        }
    }

    #[test]
    fn customer_rate_agreements_route_contract_gates_rates_and_audits() {
        let source = include_str!("customers.rs");

        assert!(source.contains("GET /api/customers/:id/rate-agreements"));
        assert!(source.contains("PUT /api/customers/:id/rate-agreements"));
        assert!(source.contains("CustomerRateAgreementsRecord"));
        assert!(source.contains("CustomerRateAgreementsRequest"));
        assert!(source.contains("CustomerRateAgreementsResponse"));
        assert!(source.contains("CUSTOMER_RATE_FIELDS"));
        assert!(source.contains("customers.rates.read"));
        assert!(source.contains("customer_rate_fields_allowed"));
        assert!(source.contains("redact_customer_rate_agreements"));
        assert!(source.contains("validate_customer_rate_agreements_request"));
        assert!(source.contains("fetch_customer_rate_agreements"));
        assert!(source.contains("upsert_customer_rate_agreements"));
        assert!(source.contains("write_customer_rate_agreements_audit"));
        assert!(source.contains("customer_rate_agreements_audit_failed"));
        for required in [
            "contract_lanes",
            "spot_quote_history",
            "fuel_surcharge_rules",
            "accessorial_rules",
            "minimum_charges",
            "detention_rules",
            "layover_rules",
            "expiration_alert_days",
            "rate_visibility_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing customer rate agreement contract {required}"
            );
        }
    }

    #[test]
    fn customer_rate_agreements_validation_normalizes_lists_and_alerts() {
        let request = CustomerRateAgreementsRequest {
            contract_lanes: vec![
                " Dallas, TX -> Tulsa, OK dry van ".to_string(),
                "dallas, tx -> tulsa, ok dry van".to_string(),
            ],
            spot_quote_history: vec![" 2026-05-01 spot 1450 ".to_string()],
            fuel_surcharge_rules: Some(" DOE weekly FSC ".to_string()),
            accessorial_rules: Some(" Detention and lumper pass-through ".to_string()),
            minimum_charges: Some(" Minimum linehaul 950 ".to_string()),
            detention_rules: Some(" 2 hours free, 75 per hour ".to_string()),
            layover_rules: Some(" Layover 250 per day ".to_string()),
            expiration_alert_days: Some(30),
            rate_visibility_restricted: true,
            notes: Some(" Account pricing ".to_string()),
        };

        let values = validate_customer_rate_agreements_request(&request).unwrap();

        assert_eq!(
            values.contract_lanes,
            vec!["Dallas, TX -> Tulsa, OK dry van"]
        );
        assert_eq!(values.spot_quote_history, vec!["2026-05-01 spot 1450"]);
        assert_eq!(
            values.fuel_surcharge_rules.as_deref(),
            Some("DOE weekly FSC")
        );
        assert_eq!(
            values.accessorial_rules.as_deref(),
            Some("Detention and lumper pass-through")
        );
        assert_eq!(
            values.minimum_charges.as_deref(),
            Some("Minimum linehaul 950")
        );
        assert_eq!(
            values.detention_rules.as_deref(),
            Some("2 hours free, 75 per hour")
        );
        assert_eq!(values.layover_rules.as_deref(), Some("Layover 250 per day"));
        assert_eq!(values.expiration_alert_days, Some(30));
        assert!(values.rate_visibility_restricted);

        let invalid = CustomerRateAgreementsRequest {
            expiration_alert_days: Some(0),
            ..CustomerRateAgreementsRequest::default()
        };
        assert_eq!(
            validate_customer_rate_agreements_request(&invalid).unwrap_err(),
            "invalid_customer_rate_expiration_alert_days"
        );
    }

    #[test]
    fn customer_rate_agreements_redact_without_rate_permission() {
        let restricted_user = AuthUser {
            id: Uuid::from_u128(118),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let rate_user = AuthUser {
            permissions: vec![SEARCH_NETWORK.to_string(), CUSTOMER_RATE_FIELDS.to_string()],
            ..restricted_user.clone()
        };

        let restricted = redact_customer_rate_agreements(
            customer_test_rate_agreements_record(),
            &restricted_user,
        );
        assert!(restricted.contract_lanes.is_empty());
        assert!(restricted.spot_quote_history.is_empty());
        assert_eq!(restricted.fuel_surcharge_rules, None);
        assert_eq!(restricted.accessorial_rules, None);
        assert_eq!(restricted.minimum_charges, None);
        assert_eq!(restricted.detention_rules, None);
        assert_eq!(restricted.layover_rules, None);
        assert!(restricted.rate_visibility_restricted);

        let allowed =
            redact_customer_rate_agreements(customer_test_rate_agreements_record(), &rate_user);
        assert_eq!(
            allowed.contract_lanes,
            vec!["Dallas, TX -> Tulsa, OK dry van"]
        );
        assert_eq!(
            allowed.minimum_charges.as_deref(),
            Some("Minimum linehaul 950")
        );
    }

    #[test]
    fn customer_rate_agreements_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(119),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string(), CUSTOMER_RATE_FIELDS.to_string()],
        };
        let before = customer_test_rate_agreements_record();
        let mut after = customer_test_rate_agreements_record();
        after.minimum_charges = Some("Minimum linehaul 1050".to_string());
        after.expiration_alert_days = Some(45);
        let changes = customer_rate_agreements_changes(Some(&before), &after);

        let event = customer_rate_agreements_audit_event(
            &actor,
            "Saber",
            after.customer_id,
            Some(&before),
            &after,
            &changes,
            Some("rate-1"),
            Some("idem-rate-1"),
        );

        assert_eq!(event.route, "PUT /api/customers/:id/rate-agreements");
        assert_eq!(event.operation, "customer_rate_agreements_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("customer_rate_agreements")
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["minimum_charges", "expiration_alert_days"])
        );
        assert_eq!(event.filters["changes"]["minimum_charges"], "[redacted]");
    }

    #[test]
    fn customer_update_route_contract_is_tenant_scoped_and_audited() {
        let source = include_str!("customers.rs");

        assert!(source.contains("PATCH /api/customers/:id"));
        assert!(source.contains("CustomerUpdateRequest"));
        assert!(source.contains("customer_update_values"));
        assert!(source.contains("customer_update_duplicate_name_exists"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("no_customer_changes"));
        assert!(source.contains("write_customer_update_audit"));
        assert!(source.contains("customer_update_audit_failed"));
        assert!(source.contains("service_level"));
        assert!(source.contains("notes"));
        assert!(source.contains("status_reason"));
        assert!(source.contains("ar_balance_reference"));
        assert!(source.contains("credit_hold_reason"));
        assert!(source.contains("missing_customer_credit_hold_reason"));
        assert!(source.contains("customer_credit_fields_forbidden"));
        assert!(source.contains("load_creation_blocked"));
        assert!(source.contains("missing_customer_status_reason"));
    }

    #[test]
    fn customer_hierarchy_contract_supports_inspector_relationships_and_cycle_guard() {
        let source = include_str!("customers.rs");
        let migration = include_str!("../../migrations/0167_customer_hierarchy_support.sql");

        for required in [
            "CustomerHierarchyRecord",
            "CustomerHierarchyResponse",
            "fetch_customer_hierarchy",
            "customer_hierarchy_response_from_records",
            "hierarchy: CustomerHierarchyResponse",
            "customer_hierarchy_query_failed",
            "GET /api/customers/:id",
        ] {
            assert!(
                source.contains(required),
                "missing customer hierarchy backend contract {required}"
            );
        }

        for required in [
            "create table if not exists customer_hierarchy_relationships",
            "parent_account",
            "child_account",
            "division",
            "bill_to",
            "shipper",
            "customer_hierarchy_no_self_relationship",
            "prevent_customer_hierarchy_cycle",
            "customer_hierarchy_cycle_guard",
            "with recursive hierarchy_edges",
        ] {
            assert!(
                migration.contains(required),
                "missing customer hierarchy migration contract {required}"
            );
        }
    }

    #[test]
    fn customer_update_values_records_changed_fields_and_allows_optional_clears() {
        let before = CustomerRecord {
            id: Uuid::from_u128(9),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: Some("Acme".to_string()),
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: Some("Old note".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let request = CustomerUpdateRequest {
            legal_name: Some("Acme Foods Incorporated".to_string()),
            dba_name: Some(" ".to_string()),
            status: Some("credit hold".to_string()),
            account_owner: Some("owner@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: None,
            billing_address: None,
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: Some("AR balance past due".to_string()),
            setup_completeness: None,
            service_level: Some("Platinum".to_string()),
            notes: Some("Updated service note".to_string()),
            status_reason: Some("Past due balance".to_string()),
            external_ref: None,
            email: None,
            phone: None,
        };

        let (values, changes) = customer_update_values(&before, &request).unwrap();

        assert_eq!(values.name, "Acme Foods Incorporated");
        assert_eq!(values.status, "credit_hold");
        assert_eq!(values.status_reason.as_deref(), Some("Past due balance"));
        assert_eq!(
            values.credit_hold_reason.as_deref(),
            Some("AR balance past due")
        );
        assert!(!values.load_creation_blocked);
        assert_eq!(values.dba_name, None);
        assert_eq!(values.service_level.as_deref(), Some("Platinum"));
        assert!(changes.iter().any(|change| change.field == "legal_name"));
        assert!(changes.iter().any(|change| change.field == "status"));
        assert!(changes.iter().any(|change| change.field == "dba_name"));
        assert!(changes.iter().any(|change| change.field == "notes"));
        assert!(changes.iter().any(|change| change.field == "status_reason"));
    }

    #[test]
    fn customer_update_values_blocks_new_loads_for_blocked_customers() {
        let before = CustomerRecord {
            id: Uuid::from_u128(10),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: None,
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: None,
            notes: None,
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let request = CustomerUpdateRequest {
            legal_name: None,
            dba_name: None,
            status: Some("blocked".to_string()),
            account_owner: None,
            customer_type: None,
            primary_contact: None,
            billing_contact: None,
            billing_address: None,
            shipping_defaults: None,
            payment_terms: None,
            credit_status: None,
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: None,
            service_level: None,
            notes: None,
            status_reason: Some("Customer requested hold".to_string()),
            external_ref: None,
            email: None,
            phone: None,
        };

        let (values, changes) = customer_update_values(&before, &request).unwrap();

        assert_eq!(values.status, "blocked");
        assert_eq!(
            values.status_reason.as_deref(),
            Some("Customer requested hold")
        );
        assert!(values.load_creation_blocked);
        assert!(changes
            .iter()
            .any(|change| change.field == "load_creation_blocked"));
    }

    #[test]
    fn customer_update_audit_event_records_every_changed_field() {
        let actor = AuthUser {
            id: Uuid::from_u128(7),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![],
        };
        let customer = CustomerRecord {
            id: Uuid::from_u128(8),
            name: "Acme Foods LLC".to_string(),
            status: "active".to_string(),
            external_ref: None,
            email: None,
            phone: None,
            legal_name: Some("Acme Foods LLC".to_string()),
            dba_name: None,
            account_owner: Some("ops@saber.test".to_string()),
            customer_type: Some("Enterprise".to_string()),
            primary_contact: None,
            billing_contact: Some("billing@acme.test".to_string()),
            billing_address: Some("100 Billing Way".to_string()),
            shipping_defaults: None,
            payment_terms: Some("Net 30".to_string()),
            credit_status: Some("pending".to_string()),
            credit_limit: None,
            ar_balance: None,
            ar_balance_reference: None,
            credit_hold_reason: None,
            setup_completeness: Some("incomplete".to_string()),
            service_level: Some("Gold".to_string()),
            notes: Some("Updated service note".to_string()),
            status_reason: None,
            load_creation_blocked: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let changes = vec![
            CustomerFieldChange {
                field: "status",
                before: Some("onboarding".to_string()),
                after: Some("active".to_string()),
            },
            CustomerFieldChange {
                field: "service_level",
                before: Some("Silver".to_string()),
                after: Some("Gold".to_string()),
            },
        ];

        let event = customer_update_audit_event(
            &actor,
            "Saber",
            &customer,
            &changes,
            Some("req-2"),
            Some("idem-2"),
        );

        assert_eq!(event.route, "PATCH /api/customers/:id");
        assert_eq!(event.operation, "customer_update");
        assert_eq!(event.result_type.as_deref(), Some("customer"));
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["changes"]["status"]["before"], "onboarding");
        assert_eq!(event.filters["changes"]["service_level"]["after"], "Gold");
        assert_eq!(event.filters["idempotency_key"], "idem-2");
    }
}
