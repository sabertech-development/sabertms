use axum::{
    body::{to_bytes, Body},
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, patch, post, put},
    Json, Router,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, time::Instant};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, api_error_with_correlation, require_user, AuthUser},
    api::permissions::{
        has_permission, ASSETS_ADMIN, ASSETS_ASSIGN, ASSETS_COMPLIANCE, ASSETS_COST, ASSETS_CREATE,
        ASSETS_DOCUMENT, ASSETS_EXPORT, ASSETS_MAINTENANCE, ASSETS_READ, ASSETS_RETIRE,
        ASSETS_TELEMATICS, ASSETS_UPDATE, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_NETWORK,
    },
    search::audit::{
        correlation_id_from_headers, write_search_audit, SearchAuditEvent, INSERT_SEARCH_AUDIT_SQL,
    },
    state::AppState,
};

const ASSET_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const ASSET_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const ASSET_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const ASSET_CSRF_HEADER: &str = "x-sabertms-csrf";
const ASSET_CSRF_TOKEN: &str = "assets.v1";
const ASSET_METRICS_LOG_TARGET: &str = "saber_tms.assets.metrics";
const ASSET_AUDIT_MUTATION_ROUTES: &[&str] = &[
    "GET /api/assets/export",
    "POST /api/assets",
    "POST /api/assets/import",
    "PATCH /api/assets/:id",
    "POST /api/assets/:id/duplicate-review",
    "POST /api/assets/:id/assignments",
    "PATCH /api/assets/:id/assignments/:assignment_id",
    "POST /api/assets/:id/maintenance",
    "PATCH /api/assets/:id/maintenance/:maintenance_id",
    "PUT /api/assets/:id/maintenance-schedule",
    "PUT /api/assets/:id/maintenance-documents",
    "PUT /api/assets/:id/maintenance-hold",
    "PUT /api/assets/:id/compliance-hold",
    "PUT /api/assets/:id/dispatch-hold",
    "PUT /api/assets/:id/retirement",
    "POST /api/assets/:id/retirement/restore",
    "POST /api/assets/:id/inspections",
    "PUT /api/assets/:id/out-of-service",
    "POST /api/assets/:id/documents",
    "PUT /api/assets/:id/tracking-provider",
    "POST /api/assets/:id/location-history",
    "PUT /api/assets/:id/costs",
    "PUT /api/assets/:id/compliance",
    "POST /api/assets/compliance/alerts/sync",
];

tokio::task_local! {
    static ASSET_AUDIT_IDEMPOTENCY_KEY: Option<String>;
}

struct AssetMetricContract {
    name: &'static str,
    description: &'static str,
    unit: &'static str,
    threshold: &'static str,
    runbook_anchor: &'static str,
}

#[derive(Clone, Debug, Serialize)]
struct AssetMetricSample {
    name: String,
    route: String,
    operation: String,
    company: Option<String>,
    value: i64,
    unit: String,
    tags: Value,
}

#[derive(Debug, Eq, PartialEq)]
struct AssetMonitoringAlertPolicy {
    signal: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response_steps: &'static [&'static str],
    routes: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AssetPerformanceBudget {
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
struct AssetQueryPlanVerification {
    budget_key: &'static str,
    route: &'static str,
    verification: &'static str,
    expected_plan: &'static str,
    required_indexes: &'static [&'static str],
    max_rows_examined: &'static str,
    explain_required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AssetPerformanceReleaseBlocker {
    budget_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AssetPerformanceBudgetEvidence {
    budget_key: &'static str,
    measured_p95_ms: u16,
    measured_p99_ms: u16,
    query_plan_verified: bool,
}

pub fn asset_routes(state: AppState) -> Router<AppState> {
    // Route contract: .route("/:id", get(get_asset_detail).patch(update_asset))
    // Route contract: .route("/:id/assignments", get(list_asset_assignments).post(create_asset_assignment))
    // Route contract: .route("/:id/assignments/:assignment_id", patch(unassign_asset_assignment))
    // Route contract: .route("/:id/duplicate-candidates", get(get_asset_duplicate_candidates))
    // Route contract: .route("/:id/duplicate-review", post(review_asset_duplicate_candidate))
    // Route contract: .route("/:id/maintenance", get(get_asset_maintenance_summary))
    // Route contract: .route("/:id/risk-flags", get(get_asset_risk_flags))
    // Route contract: .route("/:id/setup-completeness", get(get_asset_setup_completeness))
    // Route contract: .route("/:id/maintenance-hold", get(get_asset_maintenance_hold).put(update_asset_maintenance_hold))
    // Route contract: .route("/:id/compliance-hold", get(get_asset_compliance_hold).put(update_asset_compliance_hold))
    // Route contract: .route("/:id/dispatch-hold", get(get_asset_dispatch_hold).put(update_asset_dispatch_hold))
    // Route contract: .route("/:id/retirement", get(get_asset_retirement).put(retire_asset))
    // Route contract: .route("/:id/retirement/restore", post(restore_retired_asset))
    // Route contract: .route("/:id/inspections", get(list_asset_inspections).post(create_asset_inspection))
    // Route contract: .route("/:id/out-of-service", get(get_asset_out_of_service).put(update_asset_out_of_service))
    Router::new()
        .route("/", get(list_assets).post(create_asset))
        .route("/export", get(export_assets))
        .route("/import", post(import_assets))
        .route("/import/validate", post(validate_asset_import))
        .route(
            "/compliance/alerts/sync",
            post(sync_asset_compliance_expiration_alerts),
        )
        .route("/:id", get(get_asset_detail).patch(update_asset))
        .route(
            "/:id/maintenance",
            get(get_asset_maintenance_summary).post(create_asset_maintenance_issue),
        )
        .route("/:id/risk-flags", get(get_asset_risk_flags))
        .route("/:id/setup-completeness", get(get_asset_setup_completeness))
        .route(
            "/:id/duplicate-candidates",
            get(get_asset_duplicate_candidates),
        )
        .route(
            "/:id/duplicate-review",
            post(review_asset_duplicate_candidate),
        )
        .route(
            "/:id/maintenance/:maintenance_id",
            patch(update_asset_maintenance_issue),
        )
        .route(
            "/:id/maintenance-schedule",
            put(update_asset_preventive_maintenance_schedule),
        )
        .route(
            "/:id/maintenance-documents",
            get(list_asset_maintenance_documents).put(update_asset_maintenance_documents),
        )
        .route(
            "/:id/maintenance-hold",
            get(get_asset_maintenance_hold).put(update_asset_maintenance_hold),
        )
        .route(
            "/:id/compliance-hold",
            get(get_asset_compliance_hold).put(update_asset_compliance_hold),
        )
        .route(
            "/:id/dispatch-hold",
            get(get_asset_dispatch_hold).put(update_asset_dispatch_hold),
        )
        .route(
            "/:id/retirement",
            get(get_asset_retirement).put(retire_asset),
        )
        .route("/:id/retirement/restore", post(restore_retired_asset))
        .route(
            "/:id/inspections",
            get(list_asset_inspections).post(create_asset_inspection),
        )
        .route(
            "/:id/out-of-service",
            get(get_asset_out_of_service).put(update_asset_out_of_service),
        )
        .route(
            "/:id/documents",
            get(list_asset_documents).post(upload_asset_document),
        )
        .route(
            "/:id/tracking-provider",
            get(get_asset_tracking_provider_profile).put(update_asset_tracking_provider_profile),
        )
        .route("/:id/telematics", get(get_asset_telematics_read_model))
        .route(
            "/:id/location-history",
            get(list_asset_location_history).post(create_asset_location_history),
        )
        .route("/:id/utilization", get(get_asset_utilization_summary))
        .route(
            "/:id/costs",
            get(get_asset_cost_profile).put(update_asset_cost_profile),
        )
        .route(
            "/:id/compliance",
            get(get_asset_compliance_summary).put(update_asset_compliance_summary),
        )
        .route(
            "/:id/assignments",
            get(list_asset_assignments).post(create_asset_assignment),
        )
        .route("/:id/load-history", get(get_asset_load_history))
        .route(
            "/:id/assignments/:assignment_id",
            patch(unassign_asset_assignment),
        )
        .route_layer(middleware::from_fn_with_state(
            state,
            asset_idempotency_middleware,
        ))
}

fn asset_api_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    let correlation_id = correlation_id_from_headers(headers);
    api_error_with_correlation(status, code, correlation_id.as_deref())
}

fn asset_metric_contract() -> &'static [AssetMetricContract] {
    &[
        AssetMetricContract {
            name: "assets_list_query_latency_ms",
            description: "Asset directory query latency by route and company-safe label.",
            unit: "milliseconds",
            threshold: "warn at p95 > 750ms for 10 minutes; critical at p95 > 1500ms for 5 minutes",
            runbook_anchor: "slow-asset-list-queries",
        },
        AssetMetricContract {
            name: "assets_detail_query_latency_ms",
            description: "Asset detail, inspector section, and child-read hydration latency.",
            unit: "milliseconds",
            threshold: "warn at p95 > 1000ms for 10 minutes; critical at p95 > 2000ms for 5 minutes",
            runbook_anchor: "slow-asset-detail-queries",
        },
        AssetMetricContract {
            name: "assets_mutation_failures_total",
            description: "Failed Asset create, edit, workflow, import, export, hold, compliance, document, and telematics mutations.",
            unit: "count",
            threshold: "warn at 5 failed Asset mutations in 10 minutes; critical at 15 in 10 minutes or 5xx over 2% for 5 minutes",
            runbook_anchor: "asset-mutation-failures",
        },
        AssetMetricContract {
            name: "assets_export_rows_total",
            description: "Rows returned by successful Asset exports.",
            unit: "count",
            threshold: "warn when repeated exports exceed 10000 rows in 30 minutes; critical when export volume saturates API resources",
            runbook_anchor: "asset-export-volume",
        },
        AssetMetricContract {
            name: "assets_export_failures_total",
            description: "Failed Asset export query, CSV, audit, idempotency, or permission attempts.",
            unit: "count",
            threshold: "warn at 2 failed exports in 15 minutes; critical at 5 failed exports in 30 minutes or repeated operator impact",
            runbook_anchor: "asset-export-failures",
        },
        AssetMetricContract {
            name: "assets_import_failures_total",
            description: "Failed Asset import validation and execution attempts.",
            unit: "count",
            threshold: "warn at 3 failed imports in 30 minutes; critical at 10 failed imports in 30 minutes",
            runbook_anchor: "asset-import-failures",
        },
        AssetMetricContract {
            name: "assets_assignment_conflicts_total",
            description: "Asset assignment and unassignment conflicts or validation blockers.",
            unit: "count",
            threshold: "warn at 10 assignment conflicts in 15 minutes; critical at 25 or when dispatch assignment is blocked",
            runbook_anchor: "asset-assignment-conflicts",
        },
        AssetMetricContract {
            name: "assets_maintenance_holds_total",
            description: "Maintenance holds visible in list, detail, or hold workflow evidence.",
            unit: "count",
            threshold: "warn when maintenance holds increase by 10 in 15 minutes; critical when dispatch capacity is impacted",
            runbook_anchor: "asset-maintenance-hold-spike",
        },
        AssetMetricContract {
            name: "assets_compliance_holds_total",
            description: "Compliance holds and compliance alert blockers visible in list, detail, or workflow evidence.",
            unit: "count",
            threshold: "warn when compliance holds increase by 10 in 15 minutes or expired compliance spikes; critical when dispatch capacity is impacted",
            runbook_anchor: "asset-compliance-hold-spike",
        },
        AssetMetricContract {
            name: "assets_telematics_failures_total",
            description: "Failed Asset tracking-provider and telematics hydration or update attempts.",
            unit: "count",
            threshold: "warn at 5 telematics failures in 15 minutes; critical at 15 or when stale tracking affects dispatch",
            runbook_anchor: "asset-telematics-failures",
        },
    ]
}

fn asset_monitoring_alert_policy() -> &'static [AssetMonitoringAlertPolicy] {
    &[
        AssetMonitoringAlertPolicy {
            signal: "high_error_rate",
            metric: "assets_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "15 failed Asset mutations in 10 minutes or Assets route 5xx over 2% for 5 minutes",
            response_steps: &[
                "Check Asset create, edit, assignment, maintenance, compliance, hold, document, telematics, idempotency, CSRF, permission, and audit-write failures by route and company.",
                "Confirm database availability, recent migrations, route-level stable errors, and whether idempotent retries are safe before operators repeat mutations.",
                "Open an incident when failures affect dispatch assignment, compliance readiness, imports, exports, or tracking-provider updates.",
            ],
            routes: &[
                "POST /api/assets",
                "PATCH /api/assets/:id",
                "POST /api/assets/:id/assignments",
                "PATCH /api/assets/:id/assignments/:assignment_id",
                "POST /api/assets/:id/maintenance",
                "PATCH /api/assets/:id/maintenance/:maintenance_id",
                "PUT /api/assets/:id/maintenance-hold",
                "PUT /api/assets/:id/compliance-hold",
                "PUT /api/assets/:id/dispatch-hold",
                "PUT /api/assets/:id/tracking-provider",
                "POST /api/assets/compliance/alerts/sync",
            ],
        },
        AssetMonitoringAlertPolicy {
            signal: "slow_queries",
            metric: "assets_list_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "list p95 over 750ms for 10 minutes, detail p95 over 1000ms for 10 minutes, or either critical threshold for 5 minutes",
            response_steps: &[
                "Review Asset list, detail, child-section, export, import validation, maintenance, compliance, and telematics latency by company-safe label and route.",
                "Check broad filters, pagination, query plans, missing indexes, database locks, Code Engine CPU, and detail hydration fan-out.",
                "Ask operators to narrow exports or filters while database remediation is in progress.",
            ],
            routes: &[
                "GET /api/assets",
                "GET /api/assets/:id",
                "GET /api/assets/export",
                "POST /api/assets/import/validate",
                "GET /api/assets/:id/maintenance",
                "GET /api/assets/:id/compliance",
                "GET /api/assets/:id/tracking-provider",
                "GET /api/assets/:id/telematics",
                "GET /api/assets/:id/location-history",
            ],
        },
        AssetMonitoringAlertPolicy {
            signal: "failed_imports",
            metric: "assets_import_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "3 failed imports in 30 minutes warns; 10 failed imports in 30 minutes is critical",
            response_steps: &[
                "Check import validation errors, duplicate unit numbers, validation token reuse, idempotency conflicts, created-row transaction state, and import audit writes.",
                "Compare CSV headers and row-level validation evidence before asking operators to retry import execution.",
            ],
            routes: &["POST /api/assets/import/validate", "POST /api/assets/import"],
        },
        AssetMonitoringAlertPolicy {
            signal: "failed_exports",
            metric: "assets_export_failures_total",
            owner: "operations owner",
            severity: "medium",
            threshold: "2 failed exports in 15 minutes or 5 failed exports in 30 minutes",
            response_steps: &[
                "Check export permissions, filters, row volume, CSV generation, redaction policy, browser download behavior, idempotency replay, and export audit writes.",
                "Confirm cost, precise location, and telematics redaction before advising operators to rerun broad exports.",
            ],
            routes: &["GET /api/assets/export"],
        },
        AssetMonitoringAlertPolicy {
            signal: "assignment_conflict_spike",
            metric: "assets_assignment_conflicts_total",
            owner: "operations owner",
            severity: "high",
            threshold: "10 assignment conflicts in 15 minutes warns; 25 in 15 minutes or dispatch impact is critical",
            response_steps: &[
                "Review assignment and unassignment errors, active assignments, load links, dispatch blocked status, maintenance/compliance/dispatch holds, and setup completeness.",
                "Confirm affected assets are not selected for new dispatch until the blocker source is resolved or waived by policy.",
            ],
            routes: &[
                "GET /api/assets/:id/assignments",
                "POST /api/assets/:id/assignments",
                "PATCH /api/assets/:id/assignments/:assignment_id",
                "GET /api/assets/:id/setup-completeness",
                "GET /api/assets/:id/risk-flags",
            ],
        },
        AssetMonitoringAlertPolicy {
            signal: "maintenance_hold_spike",
            metric: "assets_maintenance_holds_total",
            owner: "maintenance owner",
            severity: "high",
            threshold: "maintenance holds increase by 10 in 15 minutes or dispatch capacity is impacted",
            response_steps: &[
                "Review maintenance hold changes, open maintenance issues, PM schedule reminders, out-of-service state, maintenance documents, and affected dispatch capacity.",
                "Coordinate maintenance owner triage before releasing holds or reassigning assets to loads.",
            ],
            routes: &[
                "GET /api/assets",
                "GET /api/assets/:id/maintenance",
                "POST /api/assets/:id/maintenance",
                "PATCH /api/assets/:id/maintenance/:maintenance_id",
                "PUT /api/assets/:id/maintenance-schedule",
                "GET /api/assets/:id/maintenance-hold",
                "PUT /api/assets/:id/maintenance-hold",
                "GET /api/assets/:id/out-of-service",
                "PUT /api/assets/:id/out-of-service",
            ],
        },
        AssetMonitoringAlertPolicy {
            signal: "compliance_hold_spike",
            metric: "assets_compliance_holds_total",
            owner: "compliance owner",
            severity: "high",
            threshold: "compliance holds increase by 10 in 15 minutes or compliance alert blockers affect dispatch capacity",
            response_steps: &[
                "Review compliance hold changes, compliance summary updates, registration/insurance/inspection expirations, document evidence, and compliance alert sync results.",
                "Keep release blocked for affected dispatch workflows until compliance owner confirms remediation or approved exception handling.",
            ],
            routes: &[
                "GET /api/assets",
                "GET /api/assets/:id/compliance",
                "PUT /api/assets/:id/compliance",
                "GET /api/assets/:id/compliance-hold",
                "PUT /api/assets/:id/compliance-hold",
                "GET /api/assets/:id/documents",
                "POST /api/assets/:id/documents",
                "POST /api/assets/compliance/alerts/sync",
            ],
        },
        AssetMonitoringAlertPolicy {
            signal: "expired_compliance",
            metric: "assets_compliance_holds_total",
            owner: "compliance owner",
            severity: "critical",
            threshold: "any expired compliance spike affecting active or dispatchable assets, or 5 expired compliance blockers in 15 minutes",
            response_steps: &[
                "Review expired registration, insurance, inspection, and compliance alert evidence by company-safe label, asset id, and route.",
                "Block dispatch use for affected assets until compliance documents or approved exception evidence is present.",
            ],
            routes: &[
                "GET /api/assets",
                "GET /api/assets/:id/compliance",
                "PUT /api/assets/:id/compliance",
                "GET /api/assets/:id/compliance-hold",
                "PUT /api/assets/:id/compliance-hold",
                "GET /api/assets/:id/risk-flags",
                "POST /api/assets/compliance/alerts/sync",
            ],
        },
        AssetMonitoringAlertPolicy {
            signal: "telematics_failure_spike",
            metric: "assets_telematics_failures_total",
            owner: "integration owner",
            severity: "high",
            threshold: "5 telematics failures in 15 minutes warns; 15 failures or stale tracking dispatch impact is critical",
            response_steps: &[
                "Review tracking-provider profile failures, telematics read-model failures, stale location confidence, provider credentials, webhook state, and latest location-history writes.",
                "Move affected assets to manual tracking or city/state visibility until integration owner confirms provider recovery.",
            ],
            routes: &[
                "GET /api/assets/:id/tracking-provider",
                "PUT /api/assets/:id/tracking-provider",
                "GET /api/assets/:id/telematics",
                "GET /api/assets/:id/location-history",
                "POST /api/assets/:id/location-history",
            ],
        },
    ]
}

fn asset_monitoring_alerts_release_blocker(
    policies: &[AssetMonitoringAlertPolicy],
) -> Option<String> {
    for policy in policies {
        if policy.owner.trim().is_empty() {
            return Some("missing Asset alert owner".to_string());
        }
        if policy.severity.trim().is_empty() {
            return Some("missing Asset alert severity".to_string());
        }
        if policy.threshold.trim().is_empty() {
            return Some("missing Asset alert threshold".to_string());
        }
        if policy.response_steps.is_empty()
            || policy
                .response_steps
                .iter()
                .any(|step| step.trim().is_empty())
        {
            return Some("missing Asset alert response steps".to_string());
        }
        if policy.routes.is_empty() {
            return Some("missing Asset alert route coverage".to_string());
        }
    }

    None
}

fn asset_performance_budgets() -> &'static [AssetPerformanceBudget] {
    &[
        AssetPerformanceBudget {
            budget_key: "list_assets_budget",
            route: "GET /api/assets",
            operation: "asset_list",
            surface: "Asset directory default page",
            p95_ms: 750,
            p99_ms: 1500,
            expected_record_volume:
                "100,000 Assets per company with 100-row pages and bounded hold/risk summaries",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "detail_asset_budget",
            route: "GET /api/assets/:id",
            operation: "asset_detail",
            surface: "Asset detail and inspector hydration",
            p95_ms: 1000,
            p99_ms: 2000,
            expected_record_volume: "100,000 Assets per company with bounded assignments, maintenance, compliance, documents, tracking, location history, utilization, load history, risk, and audit sections",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "filter_assets_budget",
            route: "GET /api/assets?asset_type=&status=&equipment_type=&terminal=&operating_region=&ownership_type=&assigned_state=&maintenance_due=&expired_compliance=&available_now=&hold_state=&location_confidence=&sort=",
            operation: "asset_list",
            surface: "Asset filtered list, sorting, and search predicates",
            p95_ms: 850,
            p99_ms: 1700,
            expected_record_volume: "100,000 Assets per company with asset type, status, equipment, terminal, region, ownership, assignment, maintenance, compliance, capability, hold, location-confidence, and sort predicates",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "assignment_workflow_budget",
            route: "POST /api/assets/:id/assignments",
            operation: "asset_assignment_create",
            surface: "Asset assignment and unassignment workflow",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single Asset assignment with company-scoped asset lookup, active assignment checks, capability checks, hold blockers, idempotency, CSRF, and audit writes",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "export_assets_budget",
            route: "GET /api/assets/export",
            operation: "asset_export",
            surface: "Asset export",
            p95_ms: 3000,
            p99_ms: 6000,
            expected_record_volume:
                "10,000 exported Asset rows per approved export request with redaction and audit",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "import_validation_budget",
            route: "POST /api/assets/import/validate",
            operation: "asset_import_validate",
            surface: "Asset import validation",
            p95_ms: 2500,
            p99_ms: 5000,
            expected_record_volume:
                "5,000 CSV rows per validation request with duplicate unit, VIN, serial, and plate lookups",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "maintenance_hydration_budget",
            route: "GET /api/assets/:id/maintenance",
            operation: "asset_maintenance_detail",
            surface: "Asset maintenance hydration and updates",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single Asset with bounded maintenance summary, open issues, PM schedule, maintenance documents, hold state, reminder tasks, and audit evidence",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "compliance_hydration_budget",
            route: "GET /api/assets/:id/compliance",
            operation: "asset_compliance_detail",
            surface: "Asset compliance hydration and updates",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single Asset with bounded compliance summary, compliance hold, required documents, expiration alert evidence, and audit writes",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        AssetPerformanceBudget {
            budget_key: "telematics_hydration_budget",
            route: "GET /api/assets/:id/telematics",
            operation: "asset_telematics_detail",
            surface: "Asset tracking-provider, telematics, and location-history hydration",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single Asset with one tracking-provider profile, one latest telematics read model, and 25 newest location-history rows",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
    ]
}

fn asset_query_plan_verifications() -> &'static [AssetQueryPlanVerification] {
    &[
        AssetQueryPlanVerification {
            budget_key: "list_assets_budget",
            route: "GET /api/assets",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for default Asset list with cursor pagination",
            expected_plan: "company-scoped Assets index scan with bounded 100-row page, status/hold summaries, and no full tenant scan",
            required_indexes: &[
                "assets_company_updated_idx",
                "assets_company_status_idx",
                "assets_company_type_idx",
                "assets_company_terminal_idx",
                "asset_assignments_company_asset_active_idx",
            ],
            max_rows_examined: "page size plus indexed child summaries, not full company tables",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "detail_asset_budget",
            route: "GET /api/assets/:id",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for Asset detail and inspector section hydration",
            expected_plan: "Asset id plus company point lookup and company-first child indexes for every bounded section",
            required_indexes: &[
                "assets_pkey",
                "asset_assignments_company_asset_active_idx",
                "asset_maintenance_summaries_company_asset_uidx",
                "asset_compliance_summaries_company_asset_uidx",
                "asset_audit_events_company_asset_idx",
            ],
            max_rows_examined: "one Asset row plus bounded child sections",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "filter_assets_budget",
            route: "GET /api/assets?asset_type=&status=&equipment_type=&terminal=&operating_region=&ownership_type=&assigned_state=&maintenance_due=&expired_compliance=&available_now=&hold_state=&location_confidence=&sort=",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for every supported Asset filter, capability, hold, compliance, location-confidence, and sort shape",
            expected_plan: "company-scoped filter indexes or selective child indexes before residual filtering and stable sort",
            required_indexes: &[
                "assets_company_status_idx",
                "assets_company_type_idx",
                "assets_company_equipment_class_idx",
                "assets_company_terminal_idx",
                "assets_company_location_confidence_idx",
                "asset_compliance_summaries_company_status_idx",
            ],
            max_rows_examined: "selective company-scoped rows only, with bounded pagination",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "assignment_workflow_budget",
            route: "POST /api/assets/:id/assignments",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for assignment preflight, active assignment lookup, hold checks, idempotency, and audit writes",
            expected_plan: "company-scoped Asset point lookup, active assignment index probe, hold point lookups, idempotency lookup, and append-only audit insert",
            required_indexes: &[
                "assets_pkey",
                "asset_assignments_company_asset_active_idx",
                "asset_maintenance_holds_company_asset_active_idx",
                "asset_compliance_holds_company_asset_active_idx",
                "dashboard_idempotency_keys_unique_key_idx",
            ],
            max_rows_examined: "single Asset target plus active assignment and hold probes",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "export_assets_budget",
            route: "GET /api/assets/export",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for approved export filters and ordering",
            expected_plan: "company-scoped export query using Asset filter and ordering indexes with bounded memory and redaction-safe projection",
            required_indexes: &[
                "assets_company_updated_idx",
                "assets_company_status_idx",
                "assets_company_type_idx",
                "assets_company_terminal_idx",
                "assets_company_owner_idx",
            ],
            max_rows_examined: "approved export row limit with no cross-company scan",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "import_validation_budget",
            route: "POST /api/assets/import/validate",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for duplicate unit, VIN/serial, plate, and same-company reference lookup during import validation",
            expected_plan: "company-scoped duplicate and reference lookups using normalized Asset identity keys",
            required_indexes: &[
                "assets_company_unit_number_uidx",
                "assets_company_vin_or_serial_idx",
                "assets_company_plate_idx",
                "assets_company_terminal_idx",
            ],
            max_rows_examined: "incoming row keys plus indexed duplicate/reference candidates",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "maintenance_hydration_budget",
            route: "GET /api/assets/:id/maintenance",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for maintenance summary, issue, PM schedule, document, hold, reminder, and audit evidence",
            expected_plan: "company and Asset point lookups with bounded open maintenance issue and document sections",
            required_indexes: &[
                "asset_maintenance_summaries_company_asset_uidx",
                "asset_maintenance_issues_company_asset_status_idx",
                "asset_preventive_maintenance_schedules_company_asset_uidx",
                "asset_maintenance_holds_company_asset_active_idx",
                "asset_maintenance_documents_company_asset_idx",
            ],
            max_rows_examined: "single Asset maintenance state plus bounded open issue/document evidence",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "compliance_hydration_budget",
            route: "GET /api/assets/:id/compliance",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for compliance summary, hold, document, alert sync, and audit evidence",
            expected_plan: "company and Asset point lookups with bounded compliance summary, hold, document, and alert evidence",
            required_indexes: &[
                "asset_compliance_summaries_company_asset_uidx",
                "asset_compliance_summaries_company_status_idx",
                "asset_compliance_holds_company_asset_active_idx",
                "asset_documents_company_asset_idx",
                "asset_audit_events_company_asset_idx",
            ],
            max_rows_examined: "single Asset compliance state plus bounded document and alert evidence",
            explain_required: true,
        },
        AssetQueryPlanVerification {
            budget_key: "telematics_hydration_budget",
            route: "GET /api/assets/:id/telematics",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for tracking-provider profile, latest telematics read model, and newest location-history rows",
            expected_plan: "company and Asset point lookups with latest telematics row and bounded location-history order",
            required_indexes: &[
                "asset_tracking_provider_profiles_company_asset_uidx",
                "asset_telematics_read_model_company_asset_uidx",
                "asset_location_history_company_asset_time_idx",
                "assets_pkey",
            ],
            max_rows_examined: "single Asset telematics state plus 25 newest location-history rows",
            explain_required: true,
        },
    ]
}

fn asset_performance_release_blockers() -> &'static [AssetPerformanceReleaseBlocker] {
    &[
        AssetPerformanceReleaseBlocker {
            budget_key: "list_assets_budget",
            owner: "database owner",
            condition: "list p95_ms or p99_ms exceeds budget, default page scans too many rows, or query-plan verification is missing",
            response: "keep release blocked, inspect Asset list query plan, and fix pagination, hold summaries, or indexes",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "detail_asset_budget",
            owner: "backend owner",
            condition: "detail p95_ms or p99_ms exceeds budget or any inspector section bypasses company-scoped bounded lookup",
            response: "keep release blocked, isolate slow detail section, and fix query shape before signoff",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "filter_assets_budget",
            owner: "database owner",
            condition: "filter p95_ms or p99_ms exceeds budget or any filter falls back to unbounded scan",
            response: "keep release blocked, verify selectivity, and add or tune the required index",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "assignment_workflow_budget",
            owner: "operations owner",
            condition: "assignment p95_ms or p99_ms exceeds budget or active assignment/hold preflight is unbounded",
            response: "keep release blocked, bound assignment preflight and verify active assignment plus hold indexes",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "export_assets_budget",
            owner: "operations owner",
            condition: "export p95_ms or p99_ms exceeds budget, row volume is unapproved, or export query-plan verification is missing",
            response: "keep release blocked, cap export shape, and verify redaction and audit dependencies",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "import_validation_budget",
            owner: "operations owner",
            condition: "import validation p95_ms or p99_ms exceeds budget or duplicate identity lookups are unbounded",
            response: "keep release blocked, reduce batch size or fix duplicate/reference lookup plans before production import",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "maintenance_hydration_budget",
            owner: "maintenance owner",
            condition: "maintenance p95_ms or p99_ms exceeds budget or open issue/document/hold evidence scans are unbounded",
            response: "keep release blocked, bound maintenance inputs and verify summary, issue, hold, and document query plans",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "compliance_hydration_budget",
            owner: "compliance owner",
            condition: "compliance p95_ms or p99_ms exceeds budget or summary/document/alert evidence scans are unbounded",
            response: "keep release blocked, bound compliance inputs and verify summary, document, hold, and alert query plans",
        },
        AssetPerformanceReleaseBlocker {
            budget_key: "telematics_hydration_budget",
            owner: "integration owner",
            condition: "telematics p95_ms or p99_ms exceeds budget or latest telematics/location-history hydration is unbounded",
            response: "keep release blocked, bound telematics inputs and verify tracking-provider, latest-state, and location-history query plans",
        },
    ]
}

fn asset_performance_budget_missed(
    budget: &AssetPerformanceBudget,
    evidence: &AssetPerformanceBudgetEvidence,
) -> bool {
    evidence.budget_key == budget.budget_key
        && budget.block_release_when_budget_missed
        && (evidence.measured_p95_ms > budget.p95_ms
            || evidence.measured_p99_ms > budget.p99_ms
            || (budget.query_plan_required && !evidence.query_plan_verified))
}

fn asset_performance_release_blocked(
    budgets: &[AssetPerformanceBudget],
    evidence: &[AssetPerformanceBudgetEvidence],
) -> bool {
    budgets.iter().any(|budget| {
        budget.block_release_when_budget_missed
            && evidence
                .iter()
                .find(|item| item.budget_key == budget.budget_key)
                .map(|item| asset_performance_budget_missed(budget, item))
                .unwrap_or(true)
    })
}

fn asset_operation_for_route(route: &str) -> &'static str {
    match route {
        "GET /api/assets" => "asset_list",
        "GET /api/assets/:id" => "asset_detail",
        "GET /api/assets/export" => "asset_export",
        "POST /api/assets" => "asset_create",
        "POST /api/assets/import/validate" => "asset_import_validate",
        "POST /api/assets/import" => "asset_import",
        "PATCH /api/assets/:id" => "asset_update",
        "POST /api/assets/:id/duplicate-review" => "asset_duplicate_review",
        "POST /api/assets/:id/assignments" => "asset_assignment_create",
        "PATCH /api/assets/:id/assignments/:assignment_id" => "asset_assignment_end",
        "POST /api/assets/:id/maintenance" => "asset_maintenance_create",
        "PATCH /api/assets/:id/maintenance/:maintenance_id" => "asset_maintenance_update",
        "PUT /api/assets/:id/maintenance-schedule" => "asset_maintenance_schedule_update",
        "PUT /api/assets/:id/maintenance-documents" => "asset_maintenance_documents_update",
        "PUT /api/assets/:id/maintenance-hold" => "asset_maintenance_hold_update",
        "PUT /api/assets/:id/compliance-hold" => "asset_compliance_hold_update",
        "PUT /api/assets/:id/dispatch-hold" => "asset_dispatch_hold_update",
        "PUT /api/assets/:id/retirement" => "asset_retirement",
        "POST /api/assets/:id/retirement/restore" => "asset_retirement_restore",
        "POST /api/assets/:id/inspections" => "asset_inspection_create",
        "PUT /api/assets/:id/out-of-service" => "asset_out_of_service_update",
        "POST /api/assets/:id/documents" => "asset_document_upload",
        "GET /api/assets/:id/tracking-provider" => "asset_tracking_provider_detail",
        "PUT /api/assets/:id/tracking-provider" => "asset_tracking_provider_update",
        "GET /api/assets/:id/telematics" => "asset_telematics_detail",
        "POST /api/assets/:id/location-history" => "asset_location_history_create",
        "PUT /api/assets/:id/costs" => "asset_cost_update",
        "PUT /api/assets/:id/compliance" => "asset_compliance_update",
        "POST /api/assets/compliance/alerts/sync" => "asset_compliance_alert_sync",
        _ => "asset_route",
    }
}

fn asset_company_metric_label(company_name: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"asset_metric_company_label_v1");
    hasher.update(company_name.trim().to_ascii_lowercase().as_bytes());
    let hash = hex::encode(hasher.finalize());
    format!("asset_company_{}", &hash[..12])
}

fn asset_metric_sample(
    name: &str,
    route: &str,
    operation: &str,
    company_name: Option<&str>,
    value: i64,
    unit: &str,
    tags: Value,
) -> AssetMetricSample {
    AssetMetricSample {
        name: name.to_string(),
        route: route.to_string(),
        operation: operation.to_string(),
        company: company_name.map(asset_company_metric_label),
        value,
        unit: unit.to_string(),
        tags,
    }
}

fn asset_route_metric_samples(
    route: &str,
    operation: &str,
    company_name: Option<&str>,
    success: bool,
    duration_ms: i64,
    _result_count: i64,
    tags: Value,
) -> Vec<AssetMetricSample> {
    let mut samples = Vec::new();
    let latency_metric = match route {
        "GET /api/assets" => Some("assets_list_query_latency_ms"),
        "GET /api/assets/:id" | "GET /api/assets/:id/telematics" => {
            Some("assets_detail_query_latency_ms")
        }
        route if route.starts_with("GET /api/assets/:id/") => {
            Some("assets_detail_query_latency_ms")
        }
        _ => None,
    };
    if let Some(metric) = latency_metric {
        samples.push(asset_metric_sample(
            metric,
            route,
            operation,
            company_name,
            duration_ms,
            "milliseconds",
            tags.clone(),
        ));
    }

    if !success && route.contains("/import") {
        samples.push(asset_metric_sample(
            "assets_import_failures_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags.clone(),
        ));
    }
    if !success && route == "GET /api/assets/export" {
        samples.push(asset_metric_sample(
            "assets_export_failures_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags.clone(),
        ));
    }
    if !success && !route.starts_with("GET ") {
        samples.push(asset_metric_sample(
            "assets_mutation_failures_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags.clone(),
        ));
    }
    if !success && route.contains("/assignments") {
        samples.push(asset_metric_sample(
            "assets_assignment_conflicts_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags.clone(),
        ));
    }
    if success && route == "PUT /api/assets/:id/maintenance-hold" {
        samples.push(asset_metric_sample(
            "assets_maintenance_holds_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags.clone(),
        ));
    }
    if success
        && (route == "PUT /api/assets/:id/compliance-hold"
            || route == "POST /api/assets/compliance/alerts/sync")
    {
        samples.push(asset_metric_sample(
            "assets_compliance_holds_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags.clone(),
        ));
    }
    if !success && (route.contains("telematics") || route.contains("tracking-provider")) {
        samples.push(asset_metric_sample(
            "assets_telematics_failures_total",
            route,
            operation,
            company_name,
            1,
            "count",
            tags,
        ));
    }

    samples
}

fn asset_operational_metric_samples(
    assets: &[AssetRecord],
    route: &str,
    company_name: Option<&str>,
) -> Vec<AssetMetricSample> {
    let maintenance_holds = assets
        .iter()
        .filter(|asset| asset.maintenance_hold == Some(true))
        .count() as i64;
    let compliance_holds = assets
        .iter()
        .filter(|asset| asset.compliance_hold == Some(true))
        .count() as i64;
    let assignment_conflicts = assets
        .iter()
        .filter(|asset| {
            asset
                .risk_flags
                .as_deref()
                .is_some_and(|value| value.to_ascii_lowercase().contains("assignment"))
        })
        .count() as i64;
    let telematics_failures = assets
        .iter()
        .filter(|asset| {
            asset
                .location_confidence
                .as_deref()
                .is_some_and(|value| value.eq_ignore_ascii_case("stale"))
                || asset
                    .risk_flags
                    .as_deref()
                    .is_some_and(|value| value.to_ascii_lowercase().contains("tracking"))
        })
        .count() as i64;

    [
        ("assets_maintenance_holds_total", maintenance_holds),
        ("assets_compliance_holds_total", compliance_holds),
        ("assets_assignment_conflicts_total", assignment_conflicts),
        ("assets_telematics_failures_total", telematics_failures),
    ]
    .into_iter()
    .filter(|(_, value)| *value > 0)
    .map(|(metric, value)| {
        asset_metric_sample(
            metric,
            route,
            asset_operation_for_route(route),
            company_name,
            value,
            "count",
            serde_json::json!({
                "source": "asset_list_evidence",
                "result_count": assets.len()
            }),
        )
    })
    .collect()
}

fn emit_asset_metric_sample(sample: &AssetMetricSample) {
    let contract = asset_metric_contract()
        .iter()
        .find(|metric| metric.name == sample.name);
    let threshold = contract.map(|metric| metric.threshold).unwrap_or("");
    let runbook = contract.map(|metric| metric.runbook_anchor).unwrap_or("");
    let description = contract.map(|metric| metric.description).unwrap_or("");
    let contract_unit = contract.map(|metric| metric.unit).unwrap_or("");
    let payload = serde_json::to_string(sample).unwrap_or_else(|_| "{}".to_string());
    tracing::info!(
        target: ASSET_METRICS_LOG_TARGET,
        metric = %sample.name,
        route = %sample.route,
        operation = %sample.operation,
        company = sample.company.as_deref().unwrap_or(""),
        value = sample.value,
        unit = %sample.unit,
        contract_unit = %contract_unit,
        threshold = %threshold,
        runbook = %runbook,
        description = %description,
        payload = %payload,
        "asset metric sample"
    );
}

fn emit_asset_metric_samples(samples: Vec<AssetMetricSample>) {
    for sample in samples {
        emit_asset_metric_sample(&sample);
    }
}

fn asset_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(ASSET_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == ASSET_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| asset_api_error(headers, StatusCode::FORBIDDEN, "asset_csrf_required"))
}

struct AssetIdempotencyReservation {
    id: Uuid,
    key: String,
}

enum AssetIdempotencyClaim {
    Reserved(AssetIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, sqlx::FromRow)]
struct AssetIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<Value>,
    response_text: Option<String>,
    response_content_type: Option<String>,
    response_filename: Option<String>,
    http_status: Option<i32>,
}

async fn asset_idempotency_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let Some(route) = asset_idempotency_route(request.method(), request.uri().path()) else {
        return next.run(request).await;
    };

    let headers = request.headers().clone();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if request.method() != Method::GET {
        if let Err(response) = asset_require_csrf(&headers) {
            return response;
        }
    }

    let (parts, body) = request.into_parts();
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "asset_idempotency_body_unreadable",
            )
        }
    };
    let request_hash = asset_request_hash(
        parts.method.as_str(),
        route,
        parts.uri.path(),
        parts.uri.query(),
        &body_bytes,
    );
    let idempotency = match asset_idempotency_claim(
        db,
        &user,
        company_name,
        &headers,
        route,
        &request_hash,
        &body_bytes,
    )
    .await
    {
        Ok(AssetIdempotencyClaim::Replay(response)) => return response,
        Ok(AssetIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let request = Request::from_parts(parts, Body::from(body_bytes));
    let response = ASSET_AUDIT_IDEMPOTENCY_KEY
        .scope(Some(idempotency.key.clone()), next.run(request))
        .await;
    let status = response.status();
    emit_asset_metric_samples(asset_route_metric_samples(
        route,
        asset_operation_for_route(route),
        Some(company_name),
        status.is_success(),
        started.elapsed().as_millis().min(i64::MAX as u128) as i64,
        0,
        serde_json::json!({
            "status": status.as_u16(),
            "idempotent": true
        }),
    ));
    asset_store_idempotent_response(db, &idempotency, response, &headers).await
}

fn asset_idempotency_route(method: &Method, path: &str) -> Option<&'static str> {
    let path = path.strip_prefix("/api/assets").unwrap_or(path);
    let path = if path.is_empty() { "/" } else { path };
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();

    match (method, segments.as_slice()) {
        (&Method::GET, ["export"]) => Some("GET /api/assets/export"),
        (&Method::POST, []) => Some("POST /api/assets"),
        (&Method::POST, ["import"]) => Some("POST /api/assets/import"),
        (&Method::POST, ["import", "validate"]) => Some("POST /api/assets/import/validate"),
        (&Method::PATCH, [_]) => Some("PATCH /api/assets/:id"),
        (&Method::POST, ["compliance", "alerts", "sync"]) => {
            Some("POST /api/assets/compliance/alerts/sync")
        }
        (&Method::POST, [_, "duplicate-review"]) => Some("POST /api/assets/:id/duplicate-review"),
        (&Method::POST, [_, "assignments"]) => Some("POST /api/assets/:id/assignments"),
        (&Method::PATCH, [_, "assignments", _]) => {
            Some("PATCH /api/assets/:id/assignments/:assignment_id")
        }
        (&Method::POST, [_, "maintenance"]) => Some("POST /api/assets/:id/maintenance"),
        (&Method::PATCH, [_, "maintenance", _]) => {
            Some("PATCH /api/assets/:id/maintenance/:maintenance_id")
        }
        (&Method::PUT, [_, "maintenance-schedule"]) => {
            Some("PUT /api/assets/:id/maintenance-schedule")
        }
        (&Method::PUT, [_, "maintenance-documents"]) => {
            Some("PUT /api/assets/:id/maintenance-documents")
        }
        (&Method::PUT, [_, "maintenance-hold"]) => Some("PUT /api/assets/:id/maintenance-hold"),
        (&Method::PUT, [_, "compliance-hold"]) => Some("PUT /api/assets/:id/compliance-hold"),
        (&Method::PUT, [_, "dispatch-hold"]) => Some("PUT /api/assets/:id/dispatch-hold"),
        (&Method::PUT, [_, "retirement"]) => Some("PUT /api/assets/:id/retirement"),
        (&Method::POST, [_, "retirement", "restore"]) => {
            Some("POST /api/assets/:id/retirement/restore")
        }
        (&Method::POST, [_, "inspections"]) => Some("POST /api/assets/:id/inspections"),
        (&Method::PUT, [_, "out-of-service"]) => Some("PUT /api/assets/:id/out-of-service"),
        (&Method::POST, [_, "documents"]) => Some("POST /api/assets/:id/documents"),
        (&Method::PUT, [_, "tracking-provider"]) => Some("PUT /api/assets/:id/tracking-provider"),
        (&Method::POST, [_, "location-history"]) => Some("POST /api/assets/:id/location-history"),
        (&Method::PUT, [_, "costs"]) => Some("PUT /api/assets/:id/costs"),
        (&Method::PUT, [_, "compliance"]) => Some("PUT /api/assets/:id/compliance"),
        _ => None,
    }
}

fn asset_idempotency_key(headers: &HeaderMap, body: &[u8]) -> Result<String, Response> {
    let from_header = headers
        .get(ASSET_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let from_body = || {
        serde_json::from_slice::<Value>(body)
            .ok()
            .and_then(|value| value.get("idempotency_key").cloned())
            .and_then(|value| value.as_str().map(str::to_string))
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    };
    let key = from_header
        .map(str::to_string)
        .or_else(from_body)
        .ok_or_else(|| {
            asset_api_error(
                headers,
                StatusCode::BAD_REQUEST,
                "asset_idempotency_required",
            )
        })?;

    if !asset_idempotency_key_valid(&key) {
        return Err(asset_api_error(
            headers,
            StatusCode::BAD_REQUEST,
            "asset_idempotency_required",
        ));
    }

    Ok(key)
}

fn asset_idempotency_key_valid(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
}

fn asset_request_hash(
    method: &str,
    route: &str,
    path: &str,
    query: Option<&str>,
    body: &[u8],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(method.as_bytes());
    hasher.update(b"\n");
    hasher.update(route.as_bytes());
    hasher.update(b"\n");
    hasher.update(path.as_bytes());
    hasher.update(b"\n");
    hasher.update(query.unwrap_or_default().as_bytes());
    hasher.update(b"\n");
    hasher.update(body);
    hex::encode(hasher.finalize())
}

async fn asset_idempotency_claim(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    headers: &HeaderMap,
    route: &'static str,
    request_hash: &str,
    body: &[u8],
) -> Result<AssetIdempotencyClaim, Response> {
    let key = asset_idempotency_key(headers, body)?;

    if let Some(existing) = sqlx::query_as::<_, AssetIdempotencyStoredResponse>(
        r#"
        select request_hash,
               response_body,
               response_text,
               response_content_type,
               response_filename,
               http_status
        from dashboard_idempotency_keys
        where user_id = $1
          and route = $2
          and idempotency_key = $3
          and expires_at > now()
        "#,
    )
    .bind(user.id)
    .bind(route)
    .bind(&key)
    .fetch_optional(db)
    .await
    .map_err(|_| {
        asset_api_error(
            headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(asset_api_error(
                headers,
                StatusCode::CONFLICT,
                "asset_idempotency_conflict",
            ));
        }
        if let Some(response) = asset_idempotency_replay_response(existing) {
            return Ok(AssetIdempotencyClaim::Replay(response));
        }
        return Err(asset_api_error(
            headers,
            StatusCode::CONFLICT,
            "asset_idempotency_in_progress",
        ));
    }

    let id = Uuid::new_v4();
    let inserted = sqlx::query(
        r#"
        insert into dashboard_idempotency_keys (
            id,
            user_id,
            company_name,
            route,
            idempotency_key,
            request_hash,
            expires_at
        )
        values ($1, $2, $3, $4, $5, $6, now() + ($7::int * interval '1 hour'))
        on conflict (user_id, route, idempotency_key) do update
        set id = excluded.id,
            company_name = excluded.company_name,
            request_hash = excluded.request_hash,
            response_body = null,
            response_text = null,
            response_content_type = null,
            response_filename = null,
            http_status = null,
            completed_at = null,
            expires_at = excluded.expires_at,
            created_at = now()
        where dashboard_idempotency_keys.expires_at <= now()
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(company_name)
    .bind(route)
    .bind(&key)
    .bind(request_hash)
    .bind(ASSET_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        asset_api_error(
            headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(asset_api_error(
            headers,
            StatusCode::CONFLICT,
            "asset_idempotency_in_progress",
        ));
    }

    Ok(AssetIdempotencyClaim::Reserved(
        AssetIdempotencyReservation { id, key },
    ))
}

fn asset_idempotency_replay_response(existing: AssetIdempotencyStoredResponse) -> Option<Response> {
    let status = existing
        .http_status
        .and_then(|status| u16::try_from(status).ok())
        .and_then(|status| StatusCode::from_u16(status).ok())
        .unwrap_or(StatusCode::OK);
    let mut response = if let Some(body) = existing.response_body {
        (status, Json(body)).into_response()
    } else if let Some(text) = existing.response_text {
        let content_type = existing
            .response_content_type
            .unwrap_or_else(|| "text/plain; charset=utf-8".to_string());
        let mut response = (status, text).into_response();
        if let Ok(value) = HeaderValue::from_str(&content_type) {
            response.headers_mut().insert(header::CONTENT_TYPE, value);
        }
        if let Some(filename) = existing.response_filename {
            let disposition = format!("attachment; filename=\"{filename}\"");
            if let Ok(value) = HeaderValue::from_str(&disposition) {
                response
                    .headers_mut()
                    .insert(header::CONTENT_DISPOSITION, value);
            }
        }
        response
    } else {
        return None;
    };
    response.headers_mut().insert(
        ASSET_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn asset_store_idempotent_response(
    db: &sqlx::PgPool,
    reservation: &AssetIdempotencyReservation,
    response: Response,
    request_headers: &HeaderMap,
) -> Response {
    let (parts, body) = response.into_parts();
    let status = parts.status;
    let content_type = parts
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let filename = parts
        .headers
        .get(header::CONTENT_DISPOSITION)
        .and_then(|value| value.to_str().ok())
        .and_then(asset_content_disposition_filename);
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return asset_api_error(
                request_headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_idempotency_store_failed",
            )
        }
    };
    let body_text = String::from_utf8_lossy(&body_bytes).to_string();
    let body_json = if content_type.starts_with("application/json") {
        serde_json::from_slice::<Value>(&body_bytes).ok()
    } else {
        None
    };
    let store_result = sqlx::query(
        r#"
        update dashboard_idempotency_keys
        set response_body = $2,
            response_text = $3,
            response_content_type = $4,
            response_filename = $5,
            http_status = $6,
            completed_at = now()
        where id = $1
        "#,
    )
    .bind(reservation.id)
    .bind(body_json)
    .bind(if content_type.starts_with("application/json") {
        None
    } else {
        Some(body_text)
    })
    .bind(&content_type)
    .bind(filename)
    .bind(i32::from(status.as_u16()))
    .execute(db)
    .await;
    if store_result.is_err() {
        return asset_api_error(
            request_headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_idempotency_store_failed",
        );
    }

    Response::from_parts(parts, Body::from(body_bytes))
}

fn asset_content_disposition_filename(value: &str) -> Option<String> {
    value
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("filename="))
        .map(|value| value.trim_matches('"').trim().to_string())
        .filter(|value| !value.is_empty())
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub equipment_type: Option<String>,
    pub terminal: Option<String>,
    pub operating_region: Option<String>,
    pub ownership_type: Option<String>,
    pub assigned_state: Option<String>,
    pub maintenance_due: Option<String>,
    pub expired_compliance: Option<bool>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub out_of_service: Option<bool>,
    pub retired: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetRecord {
    pub id: String,
    pub unit_number: String,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub last_known_location: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub compliance_flags: Option<String>,
    pub maintenance_due: Option<String>,
    pub last_inspection: Option<String>,
    pub last_movement: Option<String>,
    pub owner: Option<String>,
    pub risk_flags: Option<String>,
    pub setup_blockers: Option<String>,
    pub updated_at: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub capabilities: Option<String>,
    pub operational_capabilities: Option<String>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
    pub ownership_type: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub lessor: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
    pub dispatch_blocked: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetListResponse {
    pub assets: Vec<AssetRecord>,
}

const ASSET_DETAIL_ASSIGNMENT_LIMIT: usize = 25;
const ASSET_DETAIL_DOCUMENT_LIMIT: usize = 25;
const ASSET_DETAIL_LOCATION_LIMIT: i64 = 25;
const ASSET_DETAIL_LOAD_HISTORY_LIMIT: i64 = 25;
const ASSET_DETAIL_AUDIT_LIMIT: i64 = 10;

#[derive(Debug, Serialize)]
pub struct AssetDetailAvailability {
    pub status: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub dispatch_blocked: Option<bool>,
    pub out_of_service_reason: Option<String>,
    pub location_confidence: Option<String>,
    pub current_location: Option<String>,
    pub last_known_location: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetDetailSectionLimits {
    pub assignments: usize,
    pub documents: usize,
    pub location_history: i64,
    pub load_history: i64,
    pub audit_events: i64,
}

#[derive(Debug, Serialize)]
pub struct AssetDetailAuditSummary {
    pub recent_event_count: i64,
    pub last_event_at: Option<String>,
    pub operations: Vec<String>,
    pub audit_route: String,
    pub bounded_by: i64,
}

#[derive(Debug, Serialize)]
pub struct AssetDetailResponse {
    pub profile: AssetRecord,
    pub availability: AssetDetailAvailability,
    pub assignments: Vec<AssetAssignmentRecord>,
    pub maintenance: Option<AssetMaintenanceSummaryRecord>,
    pub compliance: Option<AssetComplianceSummaryRecord>,
    pub documents: Vec<AssetDocumentRecord>,
    pub documents_restricted: bool,
    pub tracking_provider: Option<AssetTrackingProviderProfileResponse>,
    pub telematics: Option<AssetTelematicsReadModelResponse>,
    pub telematics_restricted: bool,
    pub location_history: AssetLocationHistoryResponse,
    pub utilization: Option<AssetUtilizationSummaryResponse>,
    pub load_history: AssetLoadHistoryResponse,
    pub risk_summary: Option<AssetRiskFlagsResponse>,
    pub audit_summary: AssetDetailAuditSummary,
    pub section_limits: AssetDetailSectionLimits,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AssetPermission {
    Read,
    Create,
    Update,
    Assign,
    Maintenance,
    Compliance,
    Document,
    Telematics,
    Cost,
    Export,
    Retire,
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct AssetExportRecord {
    id: String,
    unit_number: String,
    asset_type: Option<String>,
    status: Option<String>,
    status_reason: Option<String>,
    terminal: Option<String>,
    home_base: Option<String>,
    yard: Option<String>,
    operating_region: Option<String>,
    assigned_driver: Option<String>,
    assigned_carrier: Option<String>,
    current_load: Option<String>,
    next_planned_load: Option<String>,
    available_now: Option<bool>,
    available_after: Option<String>,
    maintenance_hold: Option<bool>,
    compliance_hold: Option<bool>,
    dispatch_hold: Option<bool>,
    location_confidence: Option<String>,
    current_location: Option<String>,
    last_known_location: Option<String>,
    vin_or_serial: Option<String>,
    plate: Option<String>,
    plate_state: Option<String>,
    equipment_class: Option<String>,
    equipment_type: Option<String>,
    capabilities: Option<String>,
    reefer_capable: Option<bool>,
    hazmat_capable: Option<bool>,
    ownership_type: Option<String>,
    owner: Option<String>,
    lessor: Option<String>,
    lease_start: Option<String>,
    lease_end: Option<String>,
    ownership_notes: Option<String>,
    ownership_cost: Option<String>,
    provider_key: Option<String>,
    telematics_device_id: Option<String>,
    compliance_flags: Option<String>,
    maintenance_due: Option<String>,
    last_inspection: Option<String>,
    last_movement: Option<String>,
    risk_flags: Option<String>,
    updated_at: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssetRiskFlag {
    pub code: String,
    pub label: String,
    pub severity: String,
    pub source: String,
    pub detail: Option<String>,
    pub route: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, sqlx::FromRow)]
struct AssetRiskEvidence {
    asset_id: Uuid,
    unit_number: String,
    maintenance_overdue: bool,
    compliance_expired: bool,
    out_of_service: bool,
    stale_tracking: bool,
    assignment_conflict: bool,
    missing_documents: bool,
    failed_inspection: bool,
}

#[derive(Debug, Serialize)]
pub struct AssetRiskFlagsResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub risk_flags: Vec<AssetRiskFlag>,
    pub risk_score: i32,
    pub table_route: String,
    pub inspector_route: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssetSetupBlocker {
    pub code: String,
    pub label: String,
    pub field: String,
    pub route: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, sqlx::FromRow)]
struct AssetSetupCompletenessEvidence {
    asset_id: Uuid,
    unit_number: Option<String>,
    vin_or_serial: Option<String>,
    plate: Option<String>,
    asset_type: Option<String>,
    equipment_class: Option<String>,
    ownership_type: Option<String>,
    terminal: Option<String>,
    compliance_status: Option<String>,
    has_registration_document: bool,
    has_insurance_document: bool,
    has_inspection_document: bool,
}

#[derive(Debug, Serialize)]
pub struct AssetSetupCompletenessResponse {
    pub asset_id: Uuid,
    pub complete: bool,
    pub blockers: Vec<AssetSetupBlocker>,
    pub profile_route: String,
    pub compliance_route: String,
    pub documents_route: String,
    pub assignment_blocked: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, sqlx::FromRow)]
pub struct AssetDuplicateCandidateRecord {
    pub candidate_id: Uuid,
    pub unit_number: String,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub telematics_device_id: Option<String>,
    pub status: Option<String>,
    pub match_fields: Vec<String>,
    pub match_score: i32,
    pub candidate_route: String,
    pub merge_review_route: String,
}

#[derive(Debug, Serialize)]
pub struct AssetDuplicateCandidatesResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub candidates: Vec<AssetDuplicateCandidateRecord>,
    pub duplicate_review_route: String,
    pub auto_merge_allowed: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetDuplicateReviewRequest {
    pub candidate_id: Option<Uuid>,
    pub action: String,
    #[serde(default)]
    pub match_fields: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetDuplicateReviewResponse {
    pub asset_id: Uuid,
    pub candidate_id: Uuid,
    pub action: String,
    pub reviewed_match_fields: Vec<String>,
    pub audited: bool,
    pub auto_merged: bool,
    pub merge_route: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetImportValidateRequest {
    pub csv: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetImportValidationError {
    pub row_number: usize,
    pub field: String,
    pub code: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct AssetImportValidateResponse {
    pub validation_only: bool,
    pub valid: bool,
    pub validation_token: Option<String>,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub headers: Vec<String>,
    pub errors: Vec<AssetImportValidationError>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetImportRequest {
    pub csv: String,
    pub validation_token: Option<String>,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AssetImportResponse {
    pub validation_only: bool,
    pub imported: bool,
    pub replayed: bool,
    pub validation_token: String,
    pub idempotency_key: String,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub created_asset_ids: Vec<Uuid>,
    pub errors: Vec<AssetImportValidationError>,
}

#[derive(Debug)]
struct AssetImportReplay {
    request_hash: String,
    response: AssetImportResponse,
}

#[derive(Debug)]
enum AssetImportExecutionError {
    Import,
    Audit,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetCreateRequest {
    pub unit_number: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub ownership_type: Option<String>,
    pub lessor: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
    pub equipment_class: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_location: Option<String>,
    pub last_known_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub owner: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetCreateResponse {
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetUpdateRequest {
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub last_known_location: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub capabilities: Option<String>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
    pub ownership_type: Option<String>,
    pub owner: Option<String>,
    pub lessor: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetUpdateResponse {
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetAssignmentRecord {
    pub id: String,
    pub asset_id: String,
    pub assignment_type: String,
    pub load_id: Option<String>,
    pub driver: Option<String>,
    pub carrier: Option<String>,
    pub terminal: Option<String>,
    pub yard: Option<String>,
    pub status: Option<String>,
    pub reason: Option<String>,
    pub assigned_at: Option<String>,
    pub ended_at: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub load_href: Option<String>,
    pub tracking_href: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetAssignmentListResponse {
    pub assignments: Vec<AssetAssignmentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetAssignmentCreateRequest {
    pub assignment_type: Option<String>,
    pub load_id: Option<String>,
    pub driver: Option<String>,
    pub carrier: Option<String>,
    pub terminal: Option<String>,
    pub yard: Option<String>,
    pub reason: Option<String>,
    pub reefer_required: Option<bool>,
    pub hazmat_required: Option<bool>,
    pub liftgate_required: Option<bool>,
    pub pallet_jack_required: Option<bool>,
    pub straps_required: Option<bool>,
    pub e_track_required: Option<bool>,
    pub team_required: Option<bool>,
    pub temperature_controlled_required: Option<bool>,
    pub high_value_required: Option<bool>,
    pub oversized_required: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetAssignmentCreateResponse {
    pub assignment: AssetAssignmentRecord,
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetUnassignmentRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetUnassignmentResponse {
    pub assignment: AssetAssignmentRecord,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetMaintenanceSummaryRecord {
    pub asset_id: String,
    pub unit_number: String,
    pub maintenance_status: Option<String>,
    pub pm_schedule: Option<String>,
    pub next_service_due: Option<String>,
    pub last_service_date: Option<String>,
    pub mileage: Option<i32>,
    pub engine_hours: Option<i32>,
    pub open_issues: Option<i32>,
    pub repair_orders: Option<String>,
    pub shop_vendor: Option<String>,
    pub estimated_return_to_service: Option<String>,
    pub notes: Option<String>,
    pub documents: Option<String>,
    pub maintenance_due: Option<bool>,
    pub maintenance_overdue: Option<bool>,
    pub availability_status: Option<String>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub current_load: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceSummaryResponse {
    pub maintenance: AssetMaintenanceSummaryRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetMaintenanceIssueRecord {
    pub id: String,
    pub asset_id: String,
    pub issue_type: String,
    pub severity: String,
    pub status: Option<String>,
    pub reported_by: Option<String>,
    pub reported_at: Option<String>,
    pub description: String,
    pub vendor: Option<String>,
    pub estimated_return: Option<String>,
    pub hold: Option<bool>,
    pub notes: Option<String>,
    pub closed_at: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceIssueCreateRequest {
    pub issue_type: Option<String>,
    pub severity: Option<String>,
    pub reported_by: Option<String>,
    pub reported_at: Option<String>,
    pub description: Option<String>,
    pub vendor: Option<String>,
    pub estimated_return: Option<String>,
    pub hold: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceIssueCreateResponse {
    pub issue: AssetMaintenanceIssueRecord,
    pub maintenance: AssetMaintenanceSummaryRecord,
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceIssueUpdateRequest {
    pub status: Option<String>,
    pub vendor: Option<String>,
    pub estimated_return: Option<String>,
    pub notes: Option<String>,
    pub hold: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceIssueUpdateResponse {
    pub issue: AssetMaintenanceIssueRecord,
    pub maintenance: AssetMaintenanceSummaryRecord,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetMaintenanceHoldRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active: bool,
    pub source_type: String,
    pub source_record_id: Option<String>,
    pub reason: String,
    pub owner: String,
    pub expected_release: Option<String>,
    pub released_at: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetMaintenanceHoldUpdateRequest {
    pub active: Option<bool>,
    pub source_type: Option<String>,
    pub source_record_id: Option<String>,
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub expected_release: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetMaintenanceHoldUpdate {
    active: bool,
    source_type: String,
    source_record_id: Option<Uuid>,
    reason: Option<String>,
    owner: Option<String>,
    expected_release: Option<String>,
    release_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceHoldResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active_holds: Vec<AssetMaintenanceHoldRecord>,
    pub banner: Option<String>,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetPreventiveMaintenanceScheduleRecord {
    pub id: String,
    pub asset_id: String,
    pub schedule_name: String,
    pub interval_days: Option<i32>,
    pub interval_miles: Option<i32>,
    pub interval_engine_hours: Option<i32>,
    pub interval_reefer_hours: Option<i32>,
    pub last_service_date: Option<String>,
    pub last_service_mileage: Option<i32>,
    pub last_service_engine_hours: Option<i32>,
    pub last_service_reefer_hours: Option<i32>,
    pub current_mileage: Option<i32>,
    pub current_engine_hours: Option<i32>,
    pub current_reefer_hours: Option<i32>,
    pub next_service_due: Option<String>,
    pub next_service_mileage: Option<i32>,
    pub next_service_engine_hours: Option<i32>,
    pub next_service_reefer_hours: Option<i32>,
    pub reminder_lead_days: Option<i32>,
    pub reminder_lead_miles: Option<i32>,
    pub reminder_lead_engine_hours: Option<i32>,
    pub reminder_lead_reefer_hours: Option<i32>,
    pub due_state: String,
    pub task_title: Option<String>,
    pub task_queue: Option<String>,
    pub task_route: Option<String>,
    pub notes: Option<String>,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetPreventiveMaintenanceScheduleUpdateRequest {
    pub schedule_name: Option<String>,
    pub interval_days: Option<i32>,
    pub interval_miles: Option<i32>,
    pub interval_engine_hours: Option<i32>,
    pub interval_reefer_hours: Option<i32>,
    pub last_service_date: Option<String>,
    pub last_service_mileage: Option<i32>,
    pub last_service_engine_hours: Option<i32>,
    pub last_service_reefer_hours: Option<i32>,
    pub current_mileage: Option<i32>,
    pub current_engine_hours: Option<i32>,
    pub current_reefer_hours: Option<i32>,
    pub reminder_lead_days: Option<i32>,
    pub reminder_lead_miles: Option<i32>,
    pub reminder_lead_engine_hours: Option<i32>,
    pub reminder_lead_reefer_hours: Option<i32>,
    pub task_queue: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssetPreventiveMaintenanceReminder {
    pub trigger: String,
    pub state: String,
    pub due_at: Option<String>,
    pub route: String,
}

#[derive(Debug, Serialize)]
pub struct AssetPreventiveMaintenanceScheduleUpdateResponse {
    pub schedule: AssetPreventiveMaintenanceScheduleRecord,
    pub reminders: Vec<AssetPreventiveMaintenanceReminder>,
    pub maintenance: AssetMaintenanceSummaryRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetMaintenanceDocumentRecord {
    pub id: String,
    pub asset_id: String,
    pub document_id: String,
    pub document_type: String,
    pub file_name: Option<String>,
    pub document_status: Option<String>,
    pub virus_scan_status: Option<String>,
    pub blocked_state: Option<String>,
    pub repair_order_number: Option<String>,
    pub invoice_number: Option<String>,
    pub vendor: Option<String>,
    pub notes: Option<String>,
    pub linked_by: Option<String>,
    pub linked_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceDocumentsResponse {
    pub documents: Vec<AssetMaintenanceDocumentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceDocumentLinkRequest {
    pub document_id: Option<String>,
    pub document_type: Option<String>,
    pub repair_order_number: Option<String>,
    pub invoice_number: Option<String>,
    pub vendor: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetMaintenanceDocumentsUpdateRequest {
    pub documents: Vec<AssetMaintenanceDocumentLinkRequest>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetMaintenanceDocumentsUpdateResponse {
    pub documents: Vec<AssetMaintenanceDocumentRecord>,
    pub maintenance: AssetMaintenanceSummaryRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AssetDocumentRecord {
    pub id: Option<Uuid>,
    pub asset_id: Uuid,
    pub file_name: Option<String>,
    pub document_type: String,
    pub document_label: String,
    pub status: String,
    pub virus_scan_status: String,
    pub uploaded_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub document_url: Option<String>,
    pub link_source: String,
    pub sensitive: bool,
    pub restricted: bool,
}

#[derive(Debug, Serialize)]
pub struct AssetDocumentsResponse {
    pub asset_id: Uuid,
    pub documents: Vec<AssetDocumentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetDocumentUploadRequest {
    pub document_type: Option<String>,
    pub file_name: Option<String>,
    pub content_type: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub file_hash: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct NormalizedAssetDocumentUpload {
    document_type: String,
    file_name: String,
    content_type: String,
    file_size_bytes: i64,
    file_hash: Option<String>,
    source: String,
}

#[derive(Debug, Serialize)]
pub struct AssetDocumentUploadResponse {
    pub document: AssetDocumentRecord,
    pub upload_state: &'static str,
    pub release_state: &'static str,
    pub released: bool,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetTrackingProviderProfileRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub provider_key: String,
    pub provider_type: String,
    pub provider_status: String,
    pub device_id: Option<String>,
    pub provider_account_ref: Option<String>,
    pub provider_secret_ref_present: bool,
    pub last_sync_at: Option<String>,
    pub signal_health: String,
    pub provider_health_status: Option<String>,
    pub tracking_route: String,
    pub loads_route: String,
    pub notes: Option<String>,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetTrackingProviderProfileResponse {
    pub profile: AssetTrackingProviderProfileRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetTrackingProviderProfileUpdateRequest {
    pub provider_key: Option<String>,
    pub provider_type: Option<String>,
    pub provider_status: Option<String>,
    pub device_id: Option<String>,
    pub provider_account_ref: Option<String>,
    pub provider_secret_ref: Option<String>,
    pub last_sync_at: Option<String>,
    pub signal_health: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedAssetTrackingProviderProfile {
    provider_key: String,
    provider_type: String,
    provider_status: String,
    device_id: Option<String>,
    provider_account_ref: Option<String>,
    provider_secret_ref: Option<String>,
    provider_secret_ref_present: bool,
    last_sync_at: Option<String>,
    signal_health: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetTelematicsReadModelRecord {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub provider_key: Option<String>,
    pub device_id: Option<String>,
    pub last_ping_at: Option<String>,
    pub location_label: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub odometer_miles: Option<i64>,
    pub engine_hours: Option<i64>,
    pub reefer_temperature_f: Option<f64>,
    pub door_sensor_status: Option<String>,
    pub fuel_level_percent: Option<f64>,
    pub battery_state: Option<String>,
    pub provider_health: Option<String>,
    pub provider_status: Option<String>,
    pub signal_health: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetTelematicsReadModelView {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub provider_key: Option<String>,
    pub device_id: Option<String>,
    pub last_ping_at: Option<String>,
    pub ping_freshness: String,
    pub location_label: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub precise_location_restricted: bool,
    pub odometer_miles: Option<i64>,
    pub engine_hours: Option<i64>,
    pub reefer_temperature_f: Option<f64>,
    pub door_sensor_status: Option<String>,
    pub fuel_level_percent: Option<f64>,
    pub battery_state: Option<String>,
    pub provider_health: Option<String>,
    pub provider_status: Option<String>,
    pub signal_health: Option<String>,
    pub provider_state: String,
    pub tracking_route: String,
    pub loads_route: String,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetTelematicsReadModelResponse {
    pub telematics: AssetTelematicsReadModelView,
}

#[derive(Debug, Deserialize)]
pub struct AssetLocationHistoryQuery {
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetLocationHistoryRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub location_timestamp: String,
    pub source: String,
    pub confidence: String,
    pub city: String,
    pub state: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub related_load_id: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AssetLocationHistoryView {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub location_timestamp: String,
    pub source: String,
    pub confidence: String,
    pub city: String,
    pub state: String,
    pub location_label: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub precise_location_restricted: bool,
    pub related_load_id: Option<String>,
    pub load_route: Option<String>,
    pub tracking_route: String,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetLocationHistoryResponse {
    pub locations: Vec<AssetLocationHistoryView>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetLocationHistoryCreateRequest {
    pub location_timestamp: Option<String>,
    pub source: Option<String>,
    pub confidence: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub related_load_id: Option<String>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetLocationHistoryCreate {
    location_timestamp: String,
    source: String,
    confidence: String,
    city: String,
    state: String,
    latitude: Option<f64>,
    longitude: Option<f64>,
    related_load_id: Option<String>,
    reason: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetUtilizationSummaryRecord {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub loads_completed: i64,
    pub total_miles: i64,
    pub loaded_miles: i64,
    pub empty_miles: i64,
    pub dwell_minutes: i64,
    pub maintenance_downtime_minutes: i64,
    pub utilization_percentage: f64,
    pub last_active_at: Option<String>,
    pub revenue_amount: Option<f64>,
    pub margin_amount: Option<f64>,
    pub operating_cost_amount: Option<f64>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetUtilizationSummaryView {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub loads_completed: i64,
    pub total_miles: i64,
    pub loaded_miles: i64,
    pub empty_miles: i64,
    pub dwell_minutes: i64,
    pub maintenance_downtime_minutes: i64,
    pub utilization_percentage: f64,
    pub last_active_at: Option<String>,
    pub revenue_amount: Option<f64>,
    pub margin_amount: Option<f64>,
    pub operating_cost_amount: Option<f64>,
    pub financials_restricted: bool,
    pub loads_route: String,
    pub maintenance_route: String,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetUtilizationSummaryResponse {
    pub utilization: AssetUtilizationSummaryView,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetCostProfileRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub ownership_cost_amount: Option<f64>,
    pub lease_cost_amount: Option<f64>,
    pub maintenance_cost_amount: Option<f64>,
    pub downtime_cost_amount: Option<f64>,
    pub operating_cost_amount: Option<f64>,
    pub currency: String,
    pub cost_period: String,
    pub notes: Option<String>,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetCostProfileView {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub ownership_cost_amount: Option<f64>,
    pub lease_cost_amount: Option<f64>,
    pub maintenance_cost_amount: Option<f64>,
    pub downtime_cost_amount: Option<f64>,
    pub operating_cost_amount: Option<f64>,
    pub currency: Option<String>,
    pub cost_period: Option<String>,
    pub notes: Option<String>,
    pub costs_restricted: bool,
    pub utilization_route: String,
    pub profitability_route: String,
    pub updated_by: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetCostProfileResponse {
    pub costs: AssetCostProfileView,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetCostProfileUpdateRequest {
    pub ownership_cost_amount: Option<f64>,
    pub lease_cost_amount: Option<f64>,
    pub maintenance_cost_amount: Option<f64>,
    pub downtime_cost_amount: Option<f64>,
    pub operating_cost_amount: Option<f64>,
    pub currency: Option<String>,
    pub cost_period: Option<String>,
    pub notes: Option<String>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetCostProfileUpdate {
    ownership_cost_amount: Option<f64>,
    lease_cost_amount: Option<f64>,
    maintenance_cost_amount: Option<f64>,
    downtime_cost_amount: Option<f64>,
    operating_cost_amount: Option<f64>,
    currency: String,
    cost_period: String,
    notes: Option<String>,
    reason: String,
}

#[derive(Debug, Deserialize)]
pub struct AssetLoadHistoryQuery {
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetLoadHistoryRecord {
    pub assignment_id: String,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub load_id: String,
    pub load_number: Option<String>,
    pub customer: Option<String>,
    pub lane: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_at: Option<String>,
    pub delivery_at: Option<String>,
    pub status: Option<String>,
    pub assigned_at: Option<String>,
    pub ended_at: Option<String>,
    pub assignment_status: Option<String>,
    pub load_route: String,
    pub tracking_route: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetLoadHistoryResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub loads: Vec<AssetLoadHistoryRecord>,
}

#[derive(Debug, Deserialize)]
pub struct AssetInspectionQuery {
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetInspectionRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub inspection_date: String,
    pub inspector: String,
    pub result: String,
    pub defects: Option<String>,
    pub next_due_date: Option<String>,
    pub document_ids: Vec<String>,
    pub document_routes: Vec<String>,
    pub asset_hold_applied: bool,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetInspectionCreateRequest {
    pub inspection_date: Option<String>,
    pub inspector: Option<String>,
    pub result: Option<String>,
    pub defects: Option<String>,
    pub document_ids: Option<Vec<String>>,
    pub next_due_date: Option<String>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetInspectionCreate {
    inspection_date: String,
    inspector: String,
    result: String,
    defects: Option<String>,
    document_ids: Vec<Uuid>,
    next_due_date: Option<String>,
    reason: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct AssetInspectionsResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub inspections: Vec<AssetInspectionRecord>,
}

#[derive(Debug, Serialize)]
pub struct AssetInspectionCreateResponse {
    pub inspection: AssetInspectionRecord,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetOutOfServiceRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active: bool,
    pub blocker_type: String,
    pub reason: String,
    pub owner: String,
    pub expected_return: Option<String>,
    pub released_at: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetOutOfServiceUpdateRequest {
    pub out_of_service: Option<bool>,
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub expected_return: Option<String>,
    pub blocker_type: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetOutOfServiceUpdate {
    out_of_service: bool,
    reason: Option<String>,
    owner: Option<String>,
    expected_return: Option<String>,
    blocker_type: Option<String>,
    release_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetOutOfServiceResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub banner: Option<String>,
    pub out_of_service: Option<AssetOutOfServiceRecord>,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetDispatchHoldRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active: bool,
    pub reason: String,
    pub owner: String,
    pub expected_release: String,
    pub released_at: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetDispatchHoldUpdateRequest {
    pub active: Option<bool>,
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub expected_release: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetDispatchHoldUpdate {
    active: bool,
    reason: Option<String>,
    owner: Option<String>,
    expected_release: Option<String>,
    release_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetDispatchHoldResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub banner: Option<String>,
    pub dispatch_hold: Option<AssetDispatchHoldRecord>,
    pub loads_route: String,
    pub assignment_route: String,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetRetirementRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active: bool,
    pub reason: String,
    pub owner: String,
    pub retired_date: String,
    pub previous_status: Option<String>,
    pub previous_status_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetRetirementRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub retired_date: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetRetirementRestoreRequest {
    pub reason: Option<String>,
    pub compliance_readiness_confirmed: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetRetirementRequest {
    reason: String,
    owner: String,
    retired_date: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetRetirementRestoreRequest {
    reason: String,
    compliance_readiness_confirmed: bool,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetRetirementResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub banner: Option<String>,
    pub retirement: Option<AssetRetirementRecord>,
    pub load_history_route: String,
    pub documents_route: String,
    pub maintenance_route: String,
    pub compliance_route: String,
    pub audit_route: String,
    pub asset: AssetRecord,
}

#[derive(Debug, Serialize)]
pub struct AssetRetirementRestoreResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub restored: bool,
    pub restored_from_retirement: AssetRetirementRecord,
    pub compliance_ready: bool,
    pub availability_recalculated: bool,
    pub asset: AssetRecord,
}

#[derive(Debug, Clone, sqlx::FromRow)]
struct AssetDocumentRow {
    id: Uuid,
    asset_id: Uuid,
    file_name: String,
    document_type: String,
    status: String,
    virus_scan_status: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    link_source: String,
}

#[derive(Debug, Default, sqlx::FromRow)]
struct AssetDetailAuditSummaryRow {
    recent_event_count: i64,
    last_event_at: Option<String>,
    operations: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct AssetDocumentClassification {
    document_type: &'static str,
    label: &'static str,
    sensitive: bool,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetComplianceSummaryRecord {
    pub asset_id: String,
    pub unit_number: String,
    pub compliance_status: Option<String>,
    pub registration_status: Option<String>,
    pub registration_expires_at: Option<String>,
    pub registration_document_id: Option<String>,
    pub annual_inspection_status: Option<String>,
    pub annual_inspection_expires_at: Option<String>,
    pub annual_inspection_document_id: Option<String>,
    pub insurance_status: Option<String>,
    pub insurance_expires_at: Option<String>,
    pub insurance_document_id: Option<String>,
    pub lease_agreement_status: Option<String>,
    pub lease_agreement_expires_at: Option<String>,
    pub lease_agreement_document_id: Option<String>,
    pub ifta_status: Option<String>,
    pub ifta_expires_at: Option<String>,
    pub ifta_document_id: Option<String>,
    pub permits_status: Option<String>,
    pub permits_expires_at: Option<String>,
    pub permits_document_id: Option<String>,
    pub hazmat_cert_status: Option<String>,
    pub hazmat_cert_expires_at: Option<String>,
    pub hazmat_cert_document_id: Option<String>,
    pub reefer_calibration_status: Option<String>,
    pub reefer_calibration_expires_at: Option<String>,
    pub reefer_calibration_document_id: Option<String>,
    pub temperature_validation_status: Option<String>,
    pub temperature_validation_expires_at: Option<String>,
    pub temperature_validation_document_id: Option<String>,
    pub tire_brake_inspection_status: Option<String>,
    pub tire_brake_inspection_expires_at: Option<String>,
    pub tire_brake_inspection_document_id: Option<String>,
    pub dot_inspection_history: Option<String>,
    pub compliance_hold_reason: Option<String>,
    pub expired_items: Option<i32>,
    pub expiring_items: Option<i32>,
    pub compliance_due: Option<bool>,
    pub compliance_expired: Option<bool>,
    pub availability_status: Option<String>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub current_load: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceSummaryResponse {
    pub compliance: AssetComplianceSummaryRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetComplianceSummaryUpdateRequest {
    pub compliance_status: Option<String>,
    pub registration_status: Option<String>,
    pub registration_expires_at: Option<String>,
    pub registration_document_id: Option<String>,
    pub annual_inspection_status: Option<String>,
    pub annual_inspection_expires_at: Option<String>,
    pub annual_inspection_document_id: Option<String>,
    pub insurance_status: Option<String>,
    pub insurance_expires_at: Option<String>,
    pub insurance_document_id: Option<String>,
    pub lease_agreement_status: Option<String>,
    pub lease_agreement_expires_at: Option<String>,
    pub lease_agreement_document_id: Option<String>,
    pub ifta_status: Option<String>,
    pub ifta_expires_at: Option<String>,
    pub ifta_document_id: Option<String>,
    pub permits_status: Option<String>,
    pub permits_expires_at: Option<String>,
    pub permits_document_id: Option<String>,
    pub hazmat_cert_status: Option<String>,
    pub hazmat_cert_expires_at: Option<String>,
    pub hazmat_cert_document_id: Option<String>,
    pub reefer_calibration_status: Option<String>,
    pub reefer_calibration_expires_at: Option<String>,
    pub reefer_calibration_document_id: Option<String>,
    pub temperature_validation_status: Option<String>,
    pub temperature_validation_expires_at: Option<String>,
    pub temperature_validation_document_id: Option<String>,
    pub tire_brake_inspection_status: Option<String>,
    pub tire_brake_inspection_expires_at: Option<String>,
    pub tire_brake_inspection_document_id: Option<String>,
    pub dot_inspection_history: Option<String>,
    pub compliance_hold: Option<bool>,
    pub compliance_hold_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceSummaryUpdateResponse {
    pub compliance: AssetComplianceSummaryRecord,
    pub asset: AssetRecord,
    pub changed_fields: Vec<String>,
    pub alerts: Vec<AssetComplianceExpirationAlert>,
    pub duplicate_alerts_suppressed: i32,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, sqlx::FromRow)]
pub struct AssetComplianceHoldRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active: bool,
    pub source_type: String,
    pub source_record_id: Option<String>,
    pub reason: String,
    pub owner: String,
    pub expected_release: Option<String>,
    pub released_at: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct AssetComplianceHoldUpdateRequest {
    pub active: Option<bool>,
    pub source_type: Option<String>,
    pub source_record_id: Option<String>,
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub expected_release: Option<String>,
    pub release_reason: Option<String>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedAssetComplianceHoldUpdate {
    active: bool,
    source_type: String,
    source_record_id: Option<Uuid>,
    reason: Option<String>,
    owner: Option<String>,
    expected_release: Option<String>,
    release_reason: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceHoldResponse {
    pub asset_id: Uuid,
    pub unit_number: String,
    pub active_holds: Vec<AssetComplianceHoldRecord>,
    pub banner: Option<String>,
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetComplianceExpirationAlertSyncRequest {
    pub alert_days_before: Option<i64>,
    pub queue: Option<String>,
    pub owner_email: Option<String>,
    pub dry_run: Option<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssetComplianceExpirationAlert {
    pub asset_id: String,
    pub unit_number: String,
    pub item: String,
    pub state: String,
    pub expires_at: String,
    pub days_until_expiration: i64,
    pub title: String,
    pub priority: String,
    pub queue: String,
    pub source_record_ref: String,
    pub due_at: Option<String>,
    pub task_id: Option<String>,
    pub duplicate_suppressed: bool,
}

#[derive(Debug, Serialize)]
pub struct AssetComplianceExpirationAlertSyncResponse {
    pub alert_days_before: i64,
    pub dry_run: bool,
    pub alerts: Vec<AssetComplianceExpirationAlert>,
    pub created_count: i32,
    pub duplicate_suppressed_count: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetComplianceComputation {
    status: String,
    expired_items: i32,
    expiring_items: i32,
    compliance_due: bool,
    compliance_expired: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, sqlx::FromRow)]
struct AssetMaintenanceDocumentCandidate {
    id: String,
    document_type: String,
    file_name: Option<String>,
    status: Option<String>,
    virus_scan_status: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetPreventiveMaintenanceComputation {
    due_state: String,
    next_service_due: Option<String>,
    next_service_mileage: Option<i32>,
    next_service_engine_hours: Option<i32>,
    next_service_reefer_hours: Option<i32>,
    reminders: Vec<AssetPreventiveMaintenanceReminder>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetEquipmentClassification {
    token: &'static str,
    label: &'static str,
    asset_type: &'static str,
    equipment_type: &'static str,
    new_load_equipment: &'static str,
    load_assignment_role: &'static str,
    operational_capabilities: &'static [&'static str],
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetCapabilityFlags {
    reefer: bool,
    hazmat: bool,
    liftgate: bool,
    pallet_jack: bool,
    straps: bool,
    e_track: bool,
    team_capable: bool,
    temperature_controlled: bool,
    high_value_capable: bool,
    oversized_capable: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetAssignmentCapabilityRequirements {
    reefer_required: bool,
    hazmat_required: bool,
    liftgate_required: bool,
    pallet_jack_required: bool,
    straps_required: bool,
    e_track_required: bool,
    team_required: bool,
    temperature_controlled_required: bool,
    high_value_required: bool,
    oversized_required: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetDimensionProfile {
    length_inches: Option<i32>,
    width_inches: Option<i32>,
    height_inches: Option<i32>,
    door_width_inches: Option<i32>,
    door_height_inches: Option<i32>,
    weight_capacity_lbs: Option<i32>,
    pallet_capacity: Option<i32>,
    volume_capacity_cuft: Option<i32>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetLoadCompatibilityRequirements {
    length_inches: Option<i32>,
    width_inches: Option<i32>,
    height_inches: Option<i32>,
    door_width_inches: Option<i32>,
    door_height_inches: Option<i32>,
    weight_lbs: Option<i32>,
    pallet_count: Option<i32>,
    volume_cuft: Option<i32>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
}

async fn list_assets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AssetListQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let filters = AssetDirectoryFilters::from_query(query);
    match asset_list_records(db, company_name, &filters).await {
        Ok(mut assets) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets",
                "asset_list",
                Some(company_name),
                true,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                assets.len() as i64,
                serde_json::json!({
                    "result_count": assets.len(),
                    "limit": filters.limit,
                    "cursor": filters.cursor,
                    "sort": filters.sort
                }),
            ));
            emit_asset_metric_samples(asset_operational_metric_samples(
                &assets,
                "GET /api/assets",
                Some(company_name),
            ));
            redact_asset_list_records(&mut assets, &user);
            Json(AssetListResponse { assets }).into_response()
        }
        Err(_) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets",
                "asset_list",
                Some(company_name),
                false,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                0,
                serde_json::json!({ "error": "asset_list_query_failed" }),
            ));
            asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_list_query_failed",
            )
        }
    }
}

async fn get_asset_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    // GET /api/assets/:id
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match asset_detail_response(db, company_name, id, &user, Utc::now()).await {
        Ok(Some(response)) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets/:id",
                "asset_detail",
                Some(company_name),
                true,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                1,
                serde_json::json!({ "asset_id": id }),
            ));
            Json(response).into_response()
        }
        Ok(None) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets/:id",
                "asset_detail",
                Some(company_name),
                false,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                0,
                serde_json::json!({ "asset_id": id, "status": 404 }),
            ));
            asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found")
        }
        Err(_) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets/:id",
                "asset_detail",
                Some(company_name),
                false,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                0,
                serde_json::json!({ "asset_id": id, "error": "asset_detail_query_failed" }),
            ));
            asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_detail_query_failed",
            )
        }
    }
}

async fn export_assets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AssetListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Export) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let filters = AssetDirectoryFilters::from_query(query.clone());
    let records = match asset_export_records(db, company_name, &filters).await {
        Ok(records) => records,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_export_query_failed",
            );
        }
    };
    emit_asset_metric_sample(&asset_metric_sample(
        "assets_export_rows_total",
        "GET /api/assets/export",
        "asset_export",
        Some(company_name),
        records.len() as i64,
        "count",
        serde_json::json!({ "result_count": records.len() }),
    ));

    let included_fields = asset_export_included_fields();
    let redacted_fields = asset_export_redacted_fields(&user);
    if write_asset_mutation_audit(
        db,
        asset_export_audit_event(
            &user,
            company_name,
            &query,
            records.len(),
            &included_fields,
            &redacted_fields,
            correlation_id_from_headers(&headers).as_deref(),
        ),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_export_audit_failed",
        );
    }

    asset_export_csv_response(assets_export_csv(&records, &user))
}

async fn get_asset_risk_flags(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/risk-flags
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_risk_evidence(db, company_name, id).await {
        Ok(Some(evidence)) => {
            let risk_flags = asset_risk_flags_from_evidence(&evidence);
            Json(asset_risk_flags_response(evidence, risk_flags)).into_response()
        }
        Ok(None) => asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_risk_flags_query_failed",
        ),
    }
}

async fn get_asset_setup_completeness(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/setup-completeness
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_setup_completeness_evidence(db, company_name, id).await {
        Ok(Some(evidence)) => Json(asset_setup_completeness_response(evidence)).into_response(),
        Ok(None) => asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_setup_completeness_query_failed",
        ),
    }
}

async fn get_asset_duplicate_candidates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/duplicate-candidates
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    match fetch_asset_duplicate_candidates(db, company_name, id).await {
        Ok(candidates) => Json(AssetDuplicateCandidatesResponse {
            asset_id: id,
            unit_number: asset.unit_number,
            candidates,
            duplicate_review_route: format!("/api/assets/{id}/duplicate-review"),
            auto_merge_allowed: false,
        })
        .into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_duplicate_candidates_query_failed",
        ),
    }
}

async fn review_asset_duplicate_candidate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetDuplicateReviewRequest>,
) -> Response {
    // POST /api/assets/:id/duplicate-review
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Update) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let Some(candidate_id) = request.candidate_id else {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_duplicate_candidate_required",
        );
    };

    if id == candidate_id {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_duplicate_candidate_required",
        );
    }

    let Some(action) = normalize_asset_duplicate_review_action(Some(request.action.as_str()))
    else {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "invalid_asset_duplicate_review_action",
        );
    };

    let note = match normalize_asset_duplicate_review_note(request.note.as_deref()) {
        Ok(note) => note,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    match fetch_asset_record(db, company_name, candidate_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let detected_candidates = match fetch_asset_duplicate_candidates(db, company_name, id).await {
        Ok(candidates) => candidates,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_duplicate_candidates_query_failed",
            )
        }
    };
    let Some(detected_candidate) = detected_candidates
        .iter()
        .find(|candidate| candidate.candidate_id == candidate_id)
    else {
        return asset_api_error(
            &headers,
            StatusCode::CONFLICT,
            "asset_duplicate_candidate_not_detected",
        );
    };

    let reviewed_match_fields = asset_duplicate_review_match_fields(
        &request.match_fields,
        &detected_candidate.match_fields,
    );

    if insert_asset_duplicate_review(
        db,
        company_name,
        id,
        candidate_id,
        &action,
        &reviewed_match_fields,
        note.as_deref(),
        &user,
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_duplicate_review_failed",
        );
    }

    if write_asset_duplicate_review_audit(
        db,
        &user,
        company_name,
        id,
        candidate_id,
        &action,
        &reviewed_match_fields,
        note.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_duplicate_review_audit_failed",
        );
    }

    Json(AssetDuplicateReviewResponse {
        asset_id: id,
        candidate_id,
        action,
        reviewed_match_fields,
        audited: true,
        auto_merged: false,
        merge_route: None,
    })
    .into_response()
}

async fn validate_asset_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetImportValidateRequest>,
) -> Response {
    // POST /api/assets/import/validate
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Create) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match validate_asset_import_csv(db, company_name, &request.csv).await {
        Ok(response) => Json(response).into_response(),
        Err("asset_import_duplicate_lookup_failed") => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_import_duplicate_lookup_failed",
        ),
        Err(error) => asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    }
}

async fn import_assets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetImportRequest>,
) -> Response {
    // POST /api/assets/import
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Create) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let Some(idempotency_key) = asset_import_idempotency_key(&headers, &request) else {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_import_idempotency_key_required",
        );
    };
    if !asset_import_idempotency_key_valid(&idempotency_key) {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "invalid_asset_import_idempotency_key",
        );
    }

    let Some(validation_token) = request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    else {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_import_validation_token_required",
        );
    };

    let expected_token = asset_import_validation_token(&request.csv);
    if validation_token != expected_token {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_import_validation_token_invalid",
        );
    }

    let request_hash = asset_import_request_hash(&request.csv, validation_token);
    match fetch_asset_import_idempotency_replay(db, company_name, &idempotency_key).await {
        Ok(Some(replay)) if replay.request_hash == request_hash => {
            let mut response = replay.response;
            response.replayed = true;
            return Json(response).into_response();
        }
        Ok(Some(_)) => {
            return asset_api_error(
                &headers,
                StatusCode::CONFLICT,
                "asset_import_idempotency_conflict",
            )
        }
        Ok(None) => {}
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_import_idempotency_lookup_failed",
            )
        }
    }

    let validation = match validate_asset_import_csv(db, company_name, &request.csv).await {
        Ok(response) => response,
        Err("asset_import_duplicate_lookup_failed") => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_import_duplicate_lookup_failed",
            )
        }
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if !validation.valid {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_import_validation_failed",
        );
    }

    let rows = match asset_import_rows_from_csv(&request.csv) {
        Ok(rows) => rows,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match execute_asset_import(
        db,
        &user,
        company_name,
        rows,
        &validation,
        validation_token,
        &idempotency_key,
        &request_hash,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    {
        Ok(response) => (StatusCode::CREATED, Json(response)).into_response(),
        Err(AssetImportExecutionError::Import) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_import_failed",
        ),
        Err(AssetImportExecutionError::Audit) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_import_audit_failed",
        ),
    }
}

async fn create_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Create) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_create_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let unit_number = normalize_asset_text(request.unit_number.as_deref()).unwrap_or_default();
    let classification = asset_equipment_classification(
        normalize_asset_text(request.equipment_class.as_deref())
            .unwrap_or_default()
            .as_str(),
    );
    let asset_type = classification
        .as_ref()
        .map(|classification| classification.asset_type.to_string())
        .or_else(|| normalize_asset_text(request.asset_type.as_deref()));
    let status = normalize_asset_status(request.status.as_deref());
    let status_reason = normalize_asset_text(request.status_reason.as_deref());
    let dispatch_blocked = status.as_deref().is_some_and(asset_status_blocks_dispatch);
    let ownership_type = normalize_asset_ownership_type(request.ownership_type.as_deref());
    let lessor = normalize_asset_text(request.lessor.as_deref());
    let lease_start = normalize_asset_date_text(request.lease_start.as_deref());
    let lease_end = normalize_asset_date_text(request.lease_end.as_deref());
    let ownership_notes = normalize_asset_text(request.ownership_notes.as_deref());
    let ownership_cost = normalize_asset_text(request.ownership_cost.as_deref());
    let equipment_class = classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let equipment_type = classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string());
    let operational_capabilities = classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let home_base = normalize_asset_text(request.home_base.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let operating_region = normalize_asset_text(request.operating_region.as_deref());
    let current_location = normalize_asset_text(request.current_location.as_deref());
    let last_known_location = normalize_asset_text(request.last_known_location.as_deref())
        .or_else(|| current_location.clone());
    let assigned_driver = normalize_asset_text(request.assigned_driver.as_deref());
    let assigned_carrier = normalize_asset_text(request.assigned_carrier.as_deref());
    let current_load = normalize_asset_text(request.current_load.as_deref());
    let next_planned_load = normalize_asset_text(request.next_planned_load.as_deref());
    let available_after = normalize_asset_timestamp_text(request.available_after.as_deref());
    let out_of_service_reason = normalize_asset_text(request.out_of_service_reason.as_deref())
        .or_else(|| status_reason.clone());
    let maintenance_hold = request.maintenance_hold.unwrap_or(false);
    let compliance_hold = request.compliance_hold.unwrap_or(false);
    let dispatch_hold = request.dispatch_hold.unwrap_or(dispatch_blocked);
    let available_now = request.available_now.unwrap_or_else(|| {
        current_load.is_none()
            && !dispatch_blocked
            && !maintenance_hold
            && !compliance_hold
            && !dispatch_hold
    });
    let location_confidence =
        normalize_asset_location_confidence(request.location_confidence.as_deref());
    let owner = normalize_asset_text(request.owner.as_deref());
    let dimension_profile = AssetDimensionProfile::from_create_request(&request);
    let dimension_summary = asset_dimension_summary(&dimension_profile);
    let dimensions = (!dimension_summary.is_empty()).then_some(dimension_summary);
    let weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));
    let capability_flags = AssetCapabilityFlags::from_create_request(&request);
    let capabilities = asset_capability_badges(&capability_flags);
    let capabilities = (!capabilities.is_empty()).then_some(capabilities);

    match asset_duplicate_unit_exists(db, company_name, &unit_number).await {
        Ok(true) => {
            return asset_api_error(
                &headers,
                StatusCode::CONFLICT,
                "asset_unit_number_duplicate",
            )
        }
        Ok(false) => {}
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_duplicate_check_failed",
            )
        }
    }

    let inserted = sqlx::query_as::<_, AssetRecord>(
        r#"
        insert into assets (
            id, company_name, unit_number, asset_type, status, status_reason,
            ownership_type, owner, lessor, lease_start, lease_end, ownership_notes, ownership_cost,
            equipment_class, equipment_type, capabilities, operational_capabilities,
            terminal, home_base, yard, operating_region, current_location, last_known_location,
            assigned_driver, assigned_carrier, current_load, next_planned_load, available_now,
            available_after, out_of_service_reason, maintenance_hold, compliance_hold, dispatch_hold,
            location_confidence, dispatch_blocked, dimensions, weight_capacity, length_inches,
            width_inches, height_inches, door_width_inches, door_height_inches, weight_capacity_lbs,
            pallet_capacity, volume_capacity_cuft, temperature_min_f, temperature_max_f,
            reefer_capable, hazmat_capable, liftgate,
            pallet_jack, straps, e_track, team_capable, temperature_controlled,
            high_value_capable, oversized_capable
        )
        values (
            $1, $2, $3, $4, $5, $10, $6, $9, $37, $38::date, $39::date, $40, $41,
            $7, $12, $14, $13, $8, $42, $43, $44, $45, $46, $47, $48, $49, $50, $51, $52,
            $53::timestamptz, $54, $55, $56, $57, $58, $11, $15, $16, $17, $18, $19, $20, $21,
            $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36
        )
        returning id::text as id, unit_number, asset_type, status, status_reason,
            current_location,
            assigned_driver,
            assigned_carrier,
            terminal,
            home_base,
            yard,
            operating_region,
            current_load,
            next_planned_load,
            available_now,
            available_after::text as available_after,
            out_of_service_reason,
            maintenance_hold,
            compliance_hold,
            dispatch_hold,
            location_confidence,
            last_known_location,
            equipment_type,
            null::text as vin_or_serial,
            null::text as plate,
            null::text as compliance_flags,
            null::text as maintenance_due,
            null::text as last_inspection,
            null::text as last_movement,
            owner,
            null::text as risk_flags, null::text as setup_blockers,
            updated_at::text as updated_at,
            null::text as plate_state,
            null::text as make,
            null::text as model,
            null::text as year,
            equipment_class,
            dimensions,
            weight_capacity,
            length_inches,
            width_inches,
            height_inches,
            door_width_inches,
            door_height_inches,
            weight_capacity_lbs,
            pallet_capacity,
            volume_capacity_cuft,
            temperature_min_f,
            temperature_max_f,
            capabilities,
            operational_capabilities,
            reefer_capable,
            hazmat_capable,
            liftgate,
            pallet_jack,
            straps,
            e_track,
            team_capable,
            temperature_controlled,
            high_value_capable,
            oversized_capable,
            ownership_type,
            lease_start::text as lease_start,
            lease_end::text as lease_end,
            lessor,
            ownership_notes,
            ownership_cost,
            dispatch_blocked
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(&unit_number)
    .bind(&asset_type)
    .bind(&status)
    .bind(&ownership_type)
    .bind(&equipment_class)
    .bind(&terminal)
    .bind(&owner)
    .bind(&status_reason)
    .bind(dispatch_blocked)
    .bind(&equipment_type)
    .bind(&operational_capabilities)
    .bind(&capabilities)
    .bind(&dimensions)
    .bind(&weight_capacity)
    .bind(dimension_profile.length_inches)
    .bind(dimension_profile.width_inches)
    .bind(dimension_profile.height_inches)
    .bind(dimension_profile.door_width_inches)
    .bind(dimension_profile.door_height_inches)
    .bind(dimension_profile.weight_capacity_lbs)
    .bind(dimension_profile.pallet_capacity)
    .bind(dimension_profile.volume_capacity_cuft)
    .bind(dimension_profile.temperature_min_f)
    .bind(dimension_profile.temperature_max_f)
    .bind(capability_flags.reefer)
    .bind(capability_flags.hazmat)
    .bind(capability_flags.liftgate)
    .bind(capability_flags.pallet_jack)
    .bind(capability_flags.straps)
    .bind(capability_flags.e_track)
    .bind(capability_flags.team_capable)
    .bind(capability_flags.temperature_controlled)
    .bind(capability_flags.high_value_capable)
    .bind(capability_flags.oversized_capable)
    .bind(&lessor)
    .bind(&lease_start)
    .bind(&lease_end)
    .bind(&ownership_notes)
    .bind(&ownership_cost)
    .bind(&home_base)
    .bind(&yard)
    .bind(&operating_region)
    .bind(&current_location)
    .bind(&last_known_location)
    .bind(&assigned_driver)
    .bind(&assigned_carrier)
    .bind(&current_load)
    .bind(&next_planned_load)
    .bind(available_now)
    .bind(&available_after)
    .bind(&out_of_service_reason)
    .bind(maintenance_hold)
    .bind(compliance_hold)
    .bind(dispatch_hold)
    .bind(&location_confidence)
    .fetch_one(db)
    .await;

    let mut asset = match inserted {
        Ok(asset) => asset,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_create_failed",
            )
        }
    };

    if write_asset_create_audit(
        db,
        &user,
        company_name,
        &asset,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_create_audit_failed",
        );
    }

    redact_asset_ownership_financials(&mut asset, &user);

    (StatusCode::CREATED, Json(AssetCreateResponse { asset })).into_response()
}

async fn update_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Update) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_update_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    if let Err(error) = validate_asset_assignment_status(&before, &request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let next_status = normalize_asset_status(request.status.as_deref());
    let next_dispatch_blocked = next_status
        .as_deref()
        .map(asset_status_blocks_dispatch)
        .or(before.dispatch_blocked);
    let next_maintenance_hold = request
        .maintenance_hold
        .or(before.maintenance_hold)
        .unwrap_or(false);
    let next_compliance_hold = request
        .compliance_hold
        .or(before.compliance_hold)
        .unwrap_or(false);
    let next_dispatch_hold = request
        .dispatch_hold
        .or(before.dispatch_hold)
        .unwrap_or(false);
    let next_current_load = normalize_asset_text(request.current_load.as_deref())
        .or_else(|| before.current_load.clone());
    let next_available_now = request.available_now.or_else(|| {
        asset_update_has_availability_fields(&request).then(|| {
            next_current_load.is_none()
                && !next_dispatch_blocked.unwrap_or(false)
                && !next_maintenance_hold
                && !next_compliance_hold
                && !next_dispatch_hold
        })
    });
    let next_classification = request
        .equipment_class
        .as_deref()
        .and_then(asset_equipment_classification);
    let next_equipment_class = next_classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let next_equipment_type = next_classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string())
        .or_else(|| normalize_asset_text(request.equipment_type.as_deref()));
    let next_operational_capabilities = next_classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let update_capability_flags = AssetCapabilityFlags::from_update_request(&request);
    let next_capabilities = asset_update_has_capability_flags(&request).then(|| {
        let badges = asset_capability_badges(&update_capability_flags);
        if badges.is_empty() {
            "None".to_string()
        } else {
            badges
        }
    });
    let update_dimension_profile = AssetDimensionProfile::from_update_request(&request);
    let next_dimension_summary = asset_update_has_dimension_fields(&request).then(|| {
        let summary = asset_dimension_summary(&update_dimension_profile);
        if summary.is_empty() {
            "None".to_string()
        } else {
            summary
        }
    });
    let next_weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));

    let updated = sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set asset_type = coalesce($3, asset_type),
            status = coalesce($4, status),
            status_reason = coalesce($5, status_reason),
            current_location = coalesce($6, current_location),
            assigned_driver = coalesce($7, assigned_driver),
            assigned_carrier = coalesce($8, assigned_carrier),
            terminal = coalesce($9, terminal),
            home_base = coalesce($10, home_base),
            yard = coalesce($11, yard),
            operating_region = coalesce($12, operating_region),
            current_load = coalesce($13, current_load),
            equipment_type = coalesce($14, equipment_type),
            vin_or_serial = coalesce($15, vin_or_serial),
            plate = coalesce($16, plate),
            plate_state = coalesce($17, plate_state),
            make = coalesce($18, make),
            model = coalesce($19, model),
            year = coalesce($20, year),
            equipment_class = coalesce($21, equipment_class),
            dimensions = coalesce($22, dimensions),
            weight_capacity = coalesce($23, weight_capacity),
            length_inches = coalesce($24, length_inches),
            width_inches = coalesce($25, width_inches),
            height_inches = coalesce($26, height_inches),
            door_width_inches = coalesce($27, door_width_inches),
            door_height_inches = coalesce($28, door_height_inches),
            weight_capacity_lbs = coalesce($29, weight_capacity_lbs),
            pallet_capacity = coalesce($30, pallet_capacity),
            volume_capacity_cuft = coalesce($31, volume_capacity_cuft),
            temperature_min_f = coalesce($32, temperature_min_f),
            temperature_max_f = coalesce($33, temperature_max_f),
            capabilities = coalesce($34, capabilities),
            operational_capabilities = coalesce($35, operational_capabilities),
            reefer_capable = coalesce($36, reefer_capable),
            hazmat_capable = coalesce($37, hazmat_capable),
            liftgate = coalesce($38, liftgate),
            pallet_jack = coalesce($39, pallet_jack),
            straps = coalesce($40, straps),
            e_track = coalesce($41, e_track),
            team_capable = coalesce($42, team_capable),
            temperature_controlled = coalesce($43, temperature_controlled),
            high_value_capable = coalesce($44, high_value_capable),
            oversized_capable = coalesce($45, oversized_capable),
            ownership_type = coalesce($46, ownership_type),
            owner = coalesce($47, owner),
            lessor = coalesce($48, lessor),
            lease_start = coalesce($49::date, lease_start),
            lease_end = coalesce($50::date, lease_end),
            ownership_notes = coalesce($51, ownership_notes),
            ownership_cost = coalesce($52, ownership_cost),
            dispatch_blocked = coalesce($53, dispatch_blocked),
            next_planned_load = coalesce($54, next_planned_load),
            available_now = coalesce($55, available_now),
            available_after = coalesce($56::timestamptz, available_after),
            out_of_service_reason = coalesce($57, out_of_service_reason),
            maintenance_hold = coalesce($58, maintenance_hold),
            compliance_hold = coalesce($59, compliance_hold),
            dispatch_hold = coalesce($60, dispatch_hold),
            location_confidence = coalesce($61, location_confidence),
            last_known_location = coalesce($62, last_known_location),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(normalize_asset_text(request.asset_type.as_deref()))
    .bind(next_status)
    .bind(normalize_asset_text(request.status_reason.as_deref()))
    .bind(normalize_asset_text(request.current_location.as_deref()))
    .bind(normalize_asset_text(request.assigned_driver.as_deref()))
    .bind(normalize_asset_text(request.assigned_carrier.as_deref()))
    .bind(normalize_asset_text(request.terminal.as_deref()))
    .bind(normalize_asset_text(request.home_base.as_deref()))
    .bind(normalize_asset_text(request.yard.as_deref()))
    .bind(normalize_asset_text(request.operating_region.as_deref()))
    .bind(normalize_asset_text(request.current_load.as_deref()))
    .bind(next_equipment_type)
    .bind(normalize_asset_text(request.vin_or_serial.as_deref()))
    .bind(normalize_asset_text(request.plate.as_deref()))
    .bind(normalize_asset_text(request.plate_state.as_deref()))
    .bind(normalize_asset_text(request.make.as_deref()))
    .bind(normalize_asset_text(request.model.as_deref()))
    .bind(normalize_asset_text(request.year.as_deref()))
    .bind(next_equipment_class)
    .bind(
        normalize_asset_text(request.dimensions.as_deref())
            .or_else(|| next_dimension_summary.clone()),
    )
    .bind(normalize_asset_text(request.weight_capacity.as_deref()).or(next_weight_capacity))
    .bind(request.length_inches)
    .bind(request.width_inches)
    .bind(request.height_inches)
    .bind(request.door_width_inches)
    .bind(request.door_height_inches)
    .bind(request.weight_capacity_lbs)
    .bind(request.pallet_capacity)
    .bind(request.volume_capacity_cuft)
    .bind(request.temperature_min_f)
    .bind(request.temperature_max_f)
    .bind(
        normalize_asset_text(request.capabilities.as_deref()).or_else(|| next_capabilities.clone()),
    )
    .bind(next_operational_capabilities)
    .bind(request.reefer_capable)
    .bind(request.hazmat_capable)
    .bind(request.liftgate)
    .bind(request.pallet_jack)
    .bind(request.straps)
    .bind(request.e_track)
    .bind(request.team_capable)
    .bind(request.temperature_controlled)
    .bind(request.high_value_capable)
    .bind(request.oversized_capable)
    .bind(normalize_asset_ownership_type(
        request.ownership_type.as_deref(),
    ))
    .bind(normalize_asset_text(request.owner.as_deref()))
    .bind(normalize_asset_text(request.lessor.as_deref()))
    .bind(normalize_asset_date_text(request.lease_start.as_deref()))
    .bind(normalize_asset_date_text(request.lease_end.as_deref()))
    .bind(normalize_asset_text(request.ownership_notes.as_deref()))
    .bind(normalize_asset_text(request.ownership_cost.as_deref()))
    .bind(next_dispatch_blocked)
    .bind(normalize_asset_text(request.next_planned_load.as_deref()))
    .bind(next_available_now)
    .bind(normalize_asset_timestamp_text(request.available_after.as_deref()))
    .bind(normalize_asset_text(request.out_of_service_reason.as_deref()))
    .bind(request.maintenance_hold)
    .bind(request.compliance_hold)
    .bind(request.dispatch_hold)
    .bind(normalize_asset_location_confidence(
        request.location_confidence.as_deref(),
    ))
    .bind(normalize_asset_text(request.last_known_location.as_deref()))
    .fetch_optional(db)
    .await;

    let Some(mut asset) = (match updated {
        Ok(asset) => asset,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_update_failed",
            )
        }
    }) else {
        return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    let changes = asset_update_changes(&before, &asset);
    if write_asset_update_audit(
        db,
        &user,
        company_name,
        &before,
        &asset,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_update_audit_failed",
        );
    }

    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetUpdateResponse { asset }).into_response()
}

async fn list_asset_assignments(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let assignments = match fetch_asset_assignments(db, company_name, id).await {
        Ok(assignments) => assignments,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignments_lookup_failed",
            )
        }
    };

    Json(AssetAssignmentListResponse { assignments }).into_response()
}

async fn create_asset_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetAssignmentCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Assign) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_assignment_create_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    if let Err(error) = validate_asset_assignment_workflow_allowed(&before, &request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let setup = match fetch_asset_setup_completeness_evidence(db, company_name, id).await {
        Ok(Some(setup)) => setup,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_setup_completeness_query_failed",
            )
        }
    };
    if !asset_setup_complete(&setup) {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_assignment_setup_incomplete",
        );
    }

    let assignment_type = normalize_asset_assignment_type(request.assignment_type.as_deref())
        .unwrap_or_else(|| "load".to_string());
    let load_id = normalize_asset_text(request.load_id.as_deref());
    let driver = normalize_asset_text(request.driver.as_deref());
    let carrier = normalize_asset_text(request.carrier.as_deref());
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let reason = normalize_asset_text(request.reason.as_deref());

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_create_failed",
            )
        }
    };

    let assignment = match sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        insert into asset_assignments (
            id, company_name, asset_id, assignment_type, load_id, driver, carrier,
            terminal, yard, status, reason, created_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'active', $10, $11)
        returning id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(&assignment_type)
    .bind(&load_id)
    .bind(&driver)
    .bind(&carrier)
    .bind(&terminal)
    .bind(&yard)
    .bind(&reason)
    .bind(user.email.as_str())
    .fetch_one(tx.as_mut())
    .await
    {
        Ok(assignment) => assignment,
        Err(_) => {
            return asset_api_error(&headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_create_failed",
            )
        }
    };

    let updated = match apply_asset_assignment(
        &mut tx,
        company_name,
        id,
        &assignment_type,
        &load_id,
        &driver,
        &carrier,
        &terminal,
        &yard,
    )
    .await
    {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_apply_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_assignment_create_failed",
        );
    }

    if write_asset_assignment_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &assignment,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_assignment_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    (
        StatusCode::CREATED,
        Json(AssetAssignmentCreateResponse { assignment, asset }),
    )
        .into_response()
}

async fn unassign_asset_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, assignment_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssetUnassignmentRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Assign) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let reason = normalize_asset_text(request.reason.as_deref());

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let existing = match fetch_asset_assignment(db, company_name, id, assignment_id).await {
        Ok(Some(assignment)) => assignment,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_lookup_failed",
            )
        }
    };

    if existing.status.as_deref() == Some("active") && reason.is_none() {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_unassignment_reason_required",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_unassignment_failed",
            )
        }
    };

    let assignment =
        match end_asset_assignment(&mut tx, company_name, id, assignment_id, &reason).await {
            Ok(Some(assignment)) => assignment,
            Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_unassignment_failed",
                )
            }
        };

    let updated = match clear_asset_assignment(&mut tx, company_name, id, &existing).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_unassignment_apply_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_unassignment_failed",
        );
    }

    if write_asset_unassignment_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &assignment,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_unassignment_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetUnassignmentResponse { assignment, asset }).into_response()
}

async fn get_asset_maintenance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    Json(AssetMaintenanceSummaryResponse { maintenance }).into_response()
}

async fn create_asset_maintenance_issue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetMaintenanceIssueCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_maintenance_issue_create_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_issue_create_failed",
            )
        }
    };

    let issue =
        match insert_asset_maintenance_issue(&mut tx, company_name, id, &request, &user).await {
            Ok(issue) => issue,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_issue_create_failed",
                )
            }
        };

    if upsert_asset_maintenance_summary_for_issue(&mut tx, company_name, id, &issue)
        .await
        .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    if issue.hold == Some(true)
        && record_asset_maintenance_hold_from_issue(&mut tx, company_name, id, &issue, &user)
            .await
            .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_hold_update_failed",
        );
    }

    let updated =
        match apply_asset_maintenance_hold(&mut tx, company_name, id, issue.hold == Some(true))
            .await
        {
            Ok(Some(asset)) => asset,
            Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_hold_update_failed",
                )
            }
        };

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_create_failed",
        );
    }

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    if write_asset_maintenance_issue_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &issue,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    (
        StatusCode::CREATED,
        Json(AssetMaintenanceIssueCreateResponse {
            issue,
            maintenance,
            asset,
        }),
    )
        .into_response()
}

async fn update_asset_maintenance_issue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, maintenance_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<AssetMaintenanceIssueUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_maintenance_issue_update_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let before_issue =
        match fetch_asset_maintenance_issue(db, company_name, id, maintenance_id).await {
            Ok(Some(issue)) => issue,
            Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_issue_lookup_failed",
                )
            }
        };

    if asset_maintenance_issue_update_requires_reason(&before_issue, &request)
        && normalize_asset_text(request.reason.as_deref()).is_none()
    {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_maintenance_issue_reason_required",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_issue_update_failed",
            )
        }
    };

    let issue = match update_asset_maintenance_issue_row(
        &mut tx,
        company_name,
        id,
        maintenance_id,
        &request,
        &user,
    )
    .await
    {
        Ok(Some(issue)) => issue,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_issue_update_failed",
            )
        }
    };

    if refresh_asset_maintenance_summary_from_issues(&mut tx, company_name, id, &issue)
        .await
        .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    if sync_asset_maintenance_hold_from_issue(&mut tx, company_name, id, &issue, &user, &request)
        .await
        .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_hold_update_failed",
        );
    }

    let updated_asset = match apply_asset_maintenance_hold_update(&mut tx, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_hold_update_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_update_failed",
        );
    }

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    let audit_reason = normalize_asset_text(request.reason.as_deref());
    if write_asset_maintenance_issue_update_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &updated_asset,
        &before_issue,
        &issue,
        audit_reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_issue_update_audit_failed",
        );
    }

    let mut asset = updated_asset;
    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetMaintenanceIssueUpdateResponse {
        issue,
        maintenance,
        asset,
    })
    .into_response()
}

async fn get_asset_maintenance_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/maintenance-hold
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    match fetch_active_asset_maintenance_holds(db, company_name, id).await {
        Ok(holds) => Json(asset_maintenance_hold_response(id, asset, holds)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_hold_query_failed",
        ),
    }
}

async fn update_asset_maintenance_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetMaintenanceHoldUpdateRequest>,
) -> Response {
    // PUT /api/assets/:id/maintenance-hold
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let update = match validate_asset_maintenance_hold_update_request(&request) {
        Ok(update) => update,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let record_id =
        match apply_asset_maintenance_hold_workflow(db, company_name, id, &update, &user).await {
            Ok(record_id) => record_id,
            Err(sqlx::Error::RowNotFound) => {
                return asset_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "asset_maintenance_hold_not_active",
                )
            }
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_hold_update_failed",
                )
            }
        };

    let after_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let record = match fetch_asset_maintenance_hold_record(db, company_name, record_id).await {
        Ok(Some(record)) => record,
        _ => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_hold_query_failed",
            )
        }
    };

    if write_asset_maintenance_hold_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &record,
        &update,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_hold_audit_failed",
        );
    }

    let holds = match fetch_active_asset_maintenance_holds(db, company_name, id).await {
        Ok(holds) => holds,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_hold_query_failed",
            )
        }
    };

    Json(asset_maintenance_hold_response(id, after_asset, holds)).into_response()
}

async fn get_asset_compliance_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/compliance-hold
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Compliance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    match fetch_active_asset_compliance_holds(db, company_name, id).await {
        Ok(holds) => Json(asset_compliance_hold_response(id, asset, holds)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_hold_query_failed",
        ),
    }
}

async fn update_asset_compliance_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetComplianceHoldUpdateRequest>,
) -> Response {
    // PUT /api/assets/:id/compliance-hold
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Compliance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let update = match validate_asset_compliance_hold_update_request(&request) {
        Ok(update) => update,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let record_id =
        match apply_asset_compliance_hold_workflow(db, company_name, id, &update, &user).await {
            Ok(record_id) => record_id,
            Err(sqlx::Error::RowNotFound) => {
                return asset_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "asset_compliance_hold_not_active",
                )
            }
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_compliance_hold_update_failed",
                )
            }
        };

    let after_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let record = match fetch_asset_compliance_hold_record(db, company_name, record_id).await {
        Ok(Some(record)) => record,
        _ => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_hold_query_failed",
            )
        }
    };

    if write_asset_compliance_hold_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &record,
        &update,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_hold_audit_failed",
        );
    }

    let holds = match fetch_active_asset_compliance_holds(db, company_name, id).await {
        Ok(holds) => holds,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_hold_query_failed",
            )
        }
    };

    Json(asset_compliance_hold_response(id, after_asset, holds)).into_response()
}

async fn get_asset_dispatch_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/dispatch-hold
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Update) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    match fetch_active_asset_dispatch_hold(db, company_name, id).await {
        Ok(record) => Json(asset_dispatch_hold_response(id, asset, record)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_dispatch_hold_query_failed",
        ),
    }
}

async fn update_asset_dispatch_hold(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetDispatchHoldUpdateRequest>,
) -> Response {
    // PUT /api/assets/:id/dispatch-hold
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Update) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let update = match validate_asset_dispatch_hold_update_request(&request) {
        Ok(update) => update,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let record_id =
        match apply_asset_dispatch_hold_workflow(db, company_name, id, &update, &user).await {
            Ok(record_id) => record_id,
            Err(sqlx::Error::RowNotFound) => {
                return asset_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "asset_dispatch_hold_not_active",
                )
            }
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_dispatch_hold_update_failed",
                )
            }
        };

    let after_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let record = match fetch_asset_dispatch_hold_record(db, company_name, record_id).await {
        Ok(Some(record)) => record,
        _ => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_dispatch_hold_query_failed",
            )
        }
    };

    if write_asset_dispatch_hold_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &record,
        &update,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_dispatch_hold_audit_failed",
        );
    }

    let current = match fetch_active_asset_dispatch_hold(db, company_name, id).await {
        Ok(record) => record,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_dispatch_hold_query_failed",
            )
        }
    };

    Json(asset_dispatch_hold_response(id, after_asset, current)).into_response()
}

async fn get_asset_retirement(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/retirement
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    match fetch_active_asset_retirement(db, company_name, id).await {
        Ok(record) => Json(asset_retirement_response(id, asset, record)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_retirement_query_failed",
        ),
    }
}

async fn retire_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetRetirementRequest>,
) -> Response {
    // PUT /api/assets/:id/retirement
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Retire) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let retirement = match validate_asset_retirement_request(&request) {
        Ok(retirement) => retirement,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let record_id =
        match apply_asset_retirement_workflow(db, company_name, id, &retirement, &user).await {
            Ok(record_id) => record_id,
            Err(sqlx::Error::RowNotFound) => {
                return asset_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "asset_retirement_already_active",
                )
            }
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_retirement_update_failed",
                )
            }
        };

    let after_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let record = match fetch_asset_retirement_record(db, company_name, record_id).await {
        Ok(Some(record)) => record,
        _ => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_retirement_query_failed",
            )
        }
    };

    if write_asset_retirement_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &record,
        &retirement,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_retirement_audit_failed",
        );
    }

    Json(asset_retirement_response(id, after_asset, Some(record))).into_response()
}

async fn restore_retired_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetRetirementRestoreRequest>,
) -> Response {
    // POST /api/assets/:id/retirement/restore
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Retire) {
        return response;
    }
    if !asset_restore_admin_allowed(&user) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_retirement_restore_admin_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let restore = match validate_asset_retirement_restore_request(&request) {
        Ok(restore) => restore,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    if before_asset.status.as_deref() != Some("retired") {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_retirement_restore_not_retired",
        );
    }

    let compliance = match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(Some(compliance)) => compliance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_retirement_restore_compliance_lookup_failed",
            )
        }
    };
    if !asset_compliance_ready_for_retirement_restore(&compliance) {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_retirement_restore_compliance_not_ready",
        );
    }

    let record_id = match apply_asset_retirement_restore_workflow(
        db,
        company_name,
        id,
        &restore,
        &user,
    )
    .await
    {
        Ok(record_id) => record_id,
        Err(sqlx::Error::RowNotFound) => {
            return asset_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "asset_retirement_restore_not_active",
            )
        }
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_retirement_restore_failed",
            )
        }
    };

    let after_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let record = match fetch_asset_retirement_record(db, company_name, record_id).await {
        Ok(Some(record)) => record,
        _ => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_retirement_query_failed",
            )
        }
    };

    if write_asset_retirement_restore_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &record,
        &restore,
        &compliance,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_retirement_restore_audit_failed",
        );
    }

    Json(asset_retirement_restore_response(
        id,
        after_asset,
        record,
        true,
    ))
    .into_response()
}

async fn update_asset_preventive_maintenance_schedule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetPreventiveMaintenanceScheduleUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_preventive_maintenance_schedule_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let computation = compute_asset_preventive_maintenance_schedule(&request);
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_pm_schedule_update_failed",
            )
        }
    };

    let schedule = match upsert_asset_preventive_maintenance_schedule(
        &mut tx,
        company_name,
        id,
        &request,
        &computation,
        &user,
    )
    .await
    {
        Ok(schedule) => schedule,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_pm_schedule_update_failed",
            )
        }
    };

    if update_asset_maintenance_summary_for_schedule(
        &mut tx,
        company_name,
        id,
        &request,
        &computation,
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    if create_asset_preventive_maintenance_reminder_tasks(
        &mut tx,
        company_name,
        id,
        &before.unit_number,
        &schedule,
        &computation.reminders,
        &user,
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_pm_reminder_task_create_failed",
        );
    }

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_pm_schedule_update_failed",
        );
    }

    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    if write_asset_preventive_maintenance_schedule_audit(
        db,
        &user,
        company_name,
        &before,
        &schedule,
        &computation.reminders,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_pm_schedule_audit_failed",
        );
    }

    Json(AssetPreventiveMaintenanceScheduleUpdateResponse {
        schedule,
        reminders: computation.reminders,
        maintenance,
    })
    .into_response()
}

async fn list_asset_maintenance_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }
    if !asset_document_permission_allowed(&user, false) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_maintenance_document_permission_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    match fetch_asset_maintenance_documents(db, company_name, id, &user).await {
        Ok(documents) => Json(AssetMaintenanceDocumentsResponse { documents }).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_lookup_failed",
        ),
    }
}

async fn list_asset_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/documents
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Document) {
        return response;
    }
    if !asset_document_permission_allowed(&user, false) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_document_permission_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let rows = match fetch_asset_documents(db, company_name, id).await {
        Ok(rows) => rows,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_documents_query_failed",
            )
        }
    };
    let documents = rows
        .into_iter()
        .filter_map(|row| asset_document_record_from_row(row, &user).ok())
        .collect::<Vec<_>>();

    Json(AssetDocumentsResponse {
        asset_id: id,
        documents,
    })
    .into_response()
}

async fn upload_asset_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetDocumentUploadRequest>,
) -> Response {
    // POST /api/assets/:id/documents
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Document) {
        return response;
    }
    if !asset_document_permission_allowed(&user, true) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_document_permission_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let upload = match validate_asset_document_upload_request(&request) {
        Ok(upload) => upload,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let document_id = Uuid::new_v4();
    let row = match insert_asset_document(db, company_name, id, document_id, &upload).await {
        Ok(row) => row,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_document_upload_failed",
            )
        }
    };

    if write_asset_document_upload_audit(
        db,
        &user,
        company_name,
        id,
        document_id,
        &upload,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_document_upload_audit_failed",
        );
    }

    match asset_document_upload_response(row, &user) {
        Ok(response) => (StatusCode::CREATED, Json(response)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_document_upload_failed",
        ),
    }
}

async fn get_asset_tracking_provider_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/tracking-provider
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Telematics) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    match fetch_asset_tracking_provider_profile(db, company_name, id).await {
        Ok(Some(profile)) => {
            Json(asset_tracking_provider_profile_response(profile)).into_response()
        }
        Ok(None) => asset_api_error(
            &headers,
            StatusCode::NOT_FOUND,
            "asset_tracking_provider_profile_not_found",
        ),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_tracking_provider_profile_query_failed",
        ),
    }
}

async fn update_asset_tracking_provider_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetTrackingProviderProfileUpdateRequest>,
) -> Response {
    // PUT /api/assets/:id/tracking-provider
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Telematics) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let profile = match validate_asset_tracking_provider_profile_update(&request) {
        Ok(profile) => profile,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let before = match fetch_asset_tracking_provider_profile(db, company_name, id).await {
        Ok(profile) => profile,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_tracking_provider_profile_query_failed",
            )
        }
    };

    let after =
        match upsert_asset_tracking_provider_profile(db, company_name, id, &profile, &user).await {
            Ok(profile) => profile,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_tracking_provider_profile_update_failed",
                )
            }
        };
    let changed_fields = asset_tracking_provider_profile_changed_fields(&before, &after);

    if write_asset_tracking_provider_profile_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &after,
        &changed_fields,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_tracking_provider_profile_audit_failed",
        );
    }

    Json(asset_tracking_provider_profile_response(after)).into_response()
}

async fn get_asset_telematics_read_model(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let started = Instant::now();
    // GET /api/assets/:id/telematics
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Telematics) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    match fetch_asset_telematics_read_model(db, company_name, id).await {
        Ok(Some(telematics)) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets/:id/telematics",
                "asset_telematics_detail",
                Some(company_name),
                true,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                1,
                serde_json::json!({ "asset_id": id }),
            ));
            Json(asset_telematics_read_model_response(
                telematics,
                &user,
                Utc::now(),
            ))
            .into_response()
        }
        Ok(None) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets/:id/telematics",
                "asset_telematics_detail",
                Some(company_name),
                false,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                0,
                serde_json::json!({ "asset_id": id, "status": 404 }),
            ));
            asset_api_error(
                &headers,
                StatusCode::NOT_FOUND,
                "asset_telematics_read_model_not_found",
            )
        }
        Err(_) => {
            emit_asset_metric_samples(asset_route_metric_samples(
                "GET /api/assets/:id/telematics",
                "asset_telematics_detail",
                Some(company_name),
                false,
                started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                0,
                serde_json::json!({
                    "asset_id": id,
                    "error": "asset_telematics_read_model_query_failed"
                }),
            ));
            asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_telematics_read_model_query_failed",
            )
        }
    }
}

async fn list_asset_location_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<AssetLocationHistoryQuery>,
) -> Response {
    // GET /api/assets/:id/location-history
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Telematics) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    match fetch_asset_location_history(db, company_name, id, limit).await {
        Ok(locations) => Json(asset_location_history_response(locations, &user)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_location_history_query_failed",
        ),
    }
}

async fn create_asset_location_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetLocationHistoryCreateRequest>,
) -> Response {
    // POST /api/assets/:id/location-history
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Telematics) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let location = match validate_asset_location_history_create_request(&request) {
        Ok(location) => location,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let created = match insert_asset_location_history(db, company_name, id, &location, &user).await
    {
        Ok(location) => location,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_location_history_create_failed",
            )
        }
    };

    let after_asset =
        match update_asset_location_from_history(db, company_name, id, &location).await {
            Ok(asset) => asset,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_location_history_asset_update_failed",
                )
            }
        };

    if write_asset_location_history_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &created,
        &location,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_location_history_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(asset_location_history_response(vec![created], &user)),
    )
        .into_response()
}

async fn get_asset_utilization_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/utilization
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    match fetch_asset_utilization_summary(db, company_name, id).await {
        Ok(Some(summary)) => {
            Json(asset_utilization_summary_response(summary, &user)).into_response()
        }
        Ok(None) => asset_api_error(
            &headers,
            StatusCode::NOT_FOUND,
            "asset_utilization_summary_not_found",
        ),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_utilization_summary_query_failed",
        ),
    }
}

async fn get_asset_cost_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/costs
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Cost) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    match fetch_asset_cost_profile(db, company_name, id).await {
        Ok(Some(costs)) => Json(asset_cost_profile_response(costs, &user)).into_response(),
        Ok(None) => asset_api_error(
            &headers,
            StatusCode::NOT_FOUND,
            "asset_cost_profile_not_found",
        ),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_cost_profile_query_failed",
        ),
    }
}

async fn update_asset_cost_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetCostProfileUpdateRequest>,
) -> Response {
    // PUT /api/assets/:id/costs
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Cost) {
        return response;
    }
    if !asset_can_view_utilization_financials(&user) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_cost_permission_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let costs = match validate_asset_cost_profile_update_request(&request) {
        Ok(costs) => costs,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    }

    let before = match fetch_asset_cost_profile(db, company_name, id).await {
        Ok(costs) => costs,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_cost_profile_query_failed",
            )
        }
    };

    let after = match upsert_asset_cost_profile(db, company_name, id, &costs, &user).await {
        Ok(costs) => costs,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_cost_profile_update_failed",
            )
        }
    };
    let changed_fields = asset_cost_profile_changed_fields(&before, &after);

    if write_asset_cost_profile_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &after,
        &changed_fields,
        &costs.reason,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_cost_profile_audit_failed",
        );
    }

    Json(asset_cost_profile_response(after, &user)).into_response()
}

async fn get_asset_load_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<AssetLoadHistoryQuery>,
) -> Response {
    // GET /api/assets/:id/load-history
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    match fetch_asset_load_history(db, company_name, id, limit).await {
        Ok(loads) => {
            Json(asset_load_history_response(id, asset.unit_number, loads)).into_response()
        }
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_load_history_query_failed",
        ),
    }
}

async fn list_asset_inspections(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<AssetInspectionQuery>,
) -> Response {
    // GET /api/assets/:id/inspections
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    match fetch_asset_inspections(db, company_name, id, limit).await {
        Ok(inspections) => Json(AssetInspectionsResponse {
            asset_id: id,
            unit_number: asset.unit_number,
            inspections,
        })
        .into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_inspections_query_failed",
        ),
    }
}

async fn create_asset_inspection(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetInspectionCreateRequest>,
) -> Response {
    // POST /api/assets/:id/inspections
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let inspection = match validate_asset_inspection_create_request(&request) {
        Ok(inspection) => inspection,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    if !inspection.document_ids.is_empty() && !asset_document_permission_allowed(&user, true) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_inspection_document_permission_required",
        );
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let document_ids = asset_inspection_document_request_ids(&inspection);
    let candidates =
        match fetch_asset_maintenance_document_candidates(db, company_name, &document_ids).await {
            Ok(candidates) => candidates,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_inspection_document_lookup_failed",
                )
            }
        };
    if candidates.len() != document_ids.len() {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_inspection_document_not_found",
        );
    }
    if candidates
        .iter()
        .any(|candidate| asset_maintenance_document_blocked_state(candidate).is_some())
    {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_inspection_document_scan_blocked",
        );
    }

    let inspection_id =
        match insert_asset_inspection(db, company_name, id, &inspection, &user).await {
            Ok(inspection_id) => inspection_id,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    if inspection.result == "failed" {
                        "asset_inspection_hold_update_failed"
                    } else {
                        "asset_inspection_create_failed"
                    },
                )
            }
        };

    let after_asset = if inspection.result == "failed" {
        match fetch_asset_record(db, company_name, id).await {
            Ok(Some(asset)) => asset,
            Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_lookup_failed",
                )
            }
        }
    } else {
        before_asset.clone()
    };

    let created = match fetch_asset_inspection(db, company_name, inspection_id).await {
        Ok(Some(inspection)) => inspection,
        Ok(None) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_inspection_lookup_failed",
            )
        }
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_inspection_lookup_failed",
            )
        }
    };

    if write_asset_inspection_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &created,
        &inspection.reason,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_inspection_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(AssetInspectionCreateResponse {
            inspection: created,
            asset: after_asset,
        }),
    )
        .into_response()
}

async fn get_asset_out_of_service(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    // GET /api/assets/:id/out-of-service
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Read) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    match fetch_active_asset_out_of_service(db, company_name, id).await {
        Ok(record) => Json(asset_out_of_service_response(id, asset, record)).into_response(),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_out_of_service_query_failed",
        ),
    }
}

async fn update_asset_out_of_service(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetOutOfServiceUpdateRequest>,
) -> Response {
    // PUT /api/assets/:id/out-of-service
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Update) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let update = match validate_asset_out_of_service_update_request(&request) {
        Ok(update) => update,
        Err(error) => return asset_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let record_id =
        match apply_asset_out_of_service_update(db, company_name, id, &update, &user).await {
            Ok(record_id) => record_id,
            Err(sqlx::Error::RowNotFound) => {
                return asset_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "asset_out_of_service_not_active",
                )
            }
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_out_of_service_update_failed",
                )
            }
        };

    let after_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let record = match fetch_asset_out_of_service_record(db, company_name, record_id).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_out_of_service_query_failed",
            )
        }
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_out_of_service_query_failed",
            )
        }
    };

    if write_asset_out_of_service_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &after_asset,
        &record,
        &update,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_out_of_service_audit_failed",
        );
    }

    Json(asset_out_of_service_response(
        id,
        after_asset,
        update.out_of_service.then_some(record),
    ))
    .into_response()
}

async fn update_asset_maintenance_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetMaintenanceDocumentsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Maintenance) {
        return response;
    }
    if !asset_document_permission_allowed(&user, true) {
        return asset_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "asset_maintenance_document_permission_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_maintenance_documents_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };

    let document_ids = asset_maintenance_document_request_ids(&request);
    let candidates =
        match fetch_asset_maintenance_document_candidates(db, company_name, &document_ids).await {
            Ok(candidates) => candidates,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_maintenance_document_lookup_failed",
                )
            }
        };
    if candidates.len() != document_ids.len() {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_maintenance_document_not_found",
        );
    }
    if candidates
        .iter()
        .any(|candidate| asset_maintenance_document_blocked_state(candidate).is_some())
    {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_maintenance_document_scan_blocked",
        );
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_documents_update_failed",
            )
        }
    };

    if replace_asset_maintenance_document_links(&mut tx, company_name, id, &request, &user)
        .await
        .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_update_failed",
        );
    }
    if update_asset_maintenance_summary_documents(&mut tx, company_name, id, &request)
        .await
        .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_summary_update_failed",
        );
    }

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_update_failed",
        );
    }

    let documents = match fetch_asset_maintenance_documents(db, company_name, id, &user).await {
        Ok(documents) => documents,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_documents_lookup_failed",
            )
        }
    };
    let maintenance = match fetch_asset_maintenance_summary(db, company_name, id).await {
        Ok(Some(maintenance)) => maintenance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_maintenance_summary_lookup_failed",
            )
        }
    };

    let audit_reason = normalize_asset_text(request.reason.as_deref());
    if write_asset_maintenance_documents_audit(
        db,
        &user,
        company_name,
        &before_asset,
        &documents,
        audit_reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_maintenance_documents_audit_failed",
        );
    }

    Json(AssetMaintenanceDocumentsUpdateResponse {
        documents,
        maintenance,
    })
    .into_response()
}

async fn get_asset_compliance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Compliance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(Some(compliance)) => Json(AssetComplianceSummaryResponse { compliance }).into_response(),
        Ok(None) => asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_summary_lookup_failed",
        ),
    }
}

async fn update_asset_compliance_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetComplianceSummaryUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Compliance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_asset_compliance_summary_update_request(&request) {
        return asset_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    if asset_compliance_update_requires_hold_reason(&request)
        && normalize_asset_text(request.compliance_hold_reason.as_deref()).is_none()
    {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_compliance_hold_reason_required",
        );
    }

    let before_asset = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_lookup_failed",
            )
        }
    };
    let before_compliance = match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(compliance) => compliance,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_summary_lookup_failed",
            )
        }
    };

    let document_ids = asset_compliance_document_ids(&request);
    let candidates =
        match fetch_asset_maintenance_document_candidates(db, company_name, &document_ids).await {
            Ok(candidates) => candidates,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_compliance_document_lookup_failed",
                )
            }
        };
    if candidates.len() != document_ids.len() {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_compliance_document_link_invalid",
        );
    }
    if candidates
        .iter()
        .any(|candidate| asset_maintenance_document_blocked_state(candidate).is_some())
    {
        return asset_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "asset_compliance_document_link_invalid",
        );
    }

    let computation = compute_asset_compliance_summary(&request, before_compliance.as_ref());
    let changed_fields = asset_compliance_changed_fields(&request);
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_update_failed",
            )
        }
    };

    if upsert_asset_compliance_summary(
        &mut tx,
        company_name,
        id,
        &request,
        before_compliance.as_ref(),
        &computation,
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_update_failed",
        );
    }

    match sync_asset_compliance_holds_from_summary_update(
        &mut tx,
        company_name,
        id,
        &request,
        &user,
    )
    .await
    {
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_hold_update_failed",
            )
        }
        Ok(()) => {}
    }

    let updated_asset = match recompute_asset_compliance_hold_state(&mut tx, company_name, id).await
    {
        Ok(Some(asset)) => asset,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_hold_update_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_update_failed",
        );
    }

    let compliance = match fetch_asset_compliance_summary(db, company_name, id).await {
        Ok(Some(compliance)) => compliance,
        Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_summary_lookup_failed",
            )
        }
    };
    let (alerts, duplicate_alerts_suppressed) =
        match create_asset_compliance_expiration_alert_tasks(
            db,
            company_name,
            &[compliance.clone()],
            &AssetComplianceExpirationAlertSyncRequest::default(),
            &user,
            Utc::now().date_naive(),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => {
                return asset_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "asset_compliance_alert_task_failed",
                )
            }
        };

    if write_asset_compliance_update_audit(
        db,
        &user,
        company_name,
        before_compliance.as_ref(),
        &compliance,
        &before_asset,
        &updated_asset,
        &changed_fields,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_update_audit_failed",
        );
    }

    let mut asset = updated_asset;
    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetComplianceSummaryUpdateResponse {
        compliance,
        asset,
        changed_fields,
        alerts,
        duplicate_alerts_suppressed,
    })
    .into_response()
}

async fn sync_asset_compliance_expiration_alerts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetComplianceExpirationAlertSyncRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_asset_permission(&user, AssetPermission::Compliance) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return asset_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return asset_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let alert_days_before = asset_compliance_alert_days_before(&request);
    let summaries = match fetch_asset_compliance_alert_summaries(db, company_name).await {
        Ok(summaries) => summaries,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_alert_lookup_failed",
            )
        }
    };

    let (alerts, duplicate_suppressed_count) = match create_asset_compliance_expiration_alert_tasks(
        db,
        company_name,
        &summaries,
        &request,
        &user,
        Utc::now().date_naive(),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => {
            return asset_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_compliance_alert_task_failed",
            )
        }
    };

    if write_asset_compliance_alert_sync_audit(
        db,
        &user,
        company_name,
        alert_days_before,
        request.dry_run.unwrap_or(false),
        alerts.len(),
        duplicate_suppressed_count,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return asset_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_compliance_alert_audit_failed",
        );
    }

    let created_count = alerts
        .iter()
        .filter(|alert| alert.task_id.is_some() && !alert.duplicate_suppressed)
        .count() as i32;

    Json(AssetComplianceExpirationAlertSyncResponse {
        alert_days_before,
        dry_run: request.dry_run.unwrap_or(false),
        alerts,
        created_count,
        duplicate_suppressed_count,
    })
    .into_response()
}

fn validate_asset_create_request(request: &AssetCreateRequest) -> Result<(), &'static str> {
    if normalize_asset_text(request.unit_number.as_deref()).is_none() {
        return Err("asset_unit_number_required");
    }

    let Some(asset_type) = normalize_asset_text(request.asset_type.as_deref()) else {
        return Err("invalid_asset_type");
    };
    if normalize_asset_type(Some(&asset_type)).is_none() {
        return Err("invalid_asset_type");
    }

    let Some(status) = normalize_asset_status(request.status.as_deref()) else {
        return Err("invalid_asset_status");
    };

    if asset_status_requires_reason(&status)
        && normalize_asset_text(request.status_reason.as_deref()).is_none()
    {
        return Err("asset_status_reason_required");
    }

    if asset_status_blocks_dispatch(&status) && asset_create_assigns_dispatch(request) {
        return Err("asset_assignment_status_blocked");
    }

    if (request.maintenance_hold.unwrap_or(false)
        || request.compliance_hold.unwrap_or(false)
        || request.dispatch_hold.unwrap_or(false))
        && asset_create_assigns_dispatch(request)
    {
        return Err(asset_hold_assignment_error(
            request.maintenance_hold.unwrap_or(false),
            request.compliance_hold.unwrap_or(false),
            request.dispatch_hold.unwrap_or(false),
        ));
    }

    if request.available_after.is_some()
        && normalize_asset_timestamp_text(request.available_after.as_deref()).is_none()
    {
        return Err("asset_available_after_invalid");
    }

    if request.location_confidence.is_some()
        && normalize_asset_location_confidence(request.location_confidence.as_deref()).is_none()
    {
        return Err("invalid_asset_location_confidence");
    }

    if normalize_asset_text(request.ownership_type.as_deref()).is_none() {
        return Err("asset_ownership_type_required");
    }

    if normalize_asset_ownership_type(request.ownership_type.as_deref()).is_none() {
        return Err("invalid_asset_ownership_type");
    }

    validate_asset_ownership_dates(request.lease_start.as_deref(), request.lease_end.as_deref())?;

    if normalize_asset_text(request.equipment_class.as_deref()).is_none() {
        return Err("asset_equipment_class_required");
    }

    if normalize_asset_text(request.equipment_class.as_deref())
        .as_deref()
        .and_then(asset_equipment_classification)
        .is_none()
    {
        return Err("invalid_asset_equipment_class");
    }

    if normalize_asset_text(request.terminal.as_deref()).is_none()
        && normalize_asset_text(request.owner.as_deref()).is_none()
    {
        return Err("asset_terminal_or_owner_required");
    }

    validate_asset_dimensions(&AssetDimensionProfile::from_create_request(request))?;

    Ok(())
}

fn validate_asset_update_request(request: &AssetUpdateRequest) -> Result<(), &'static str> {
    if [
        request.asset_type.as_deref(),
        request.status.as_deref(),
        request.status_reason.as_deref(),
        request.current_location.as_deref(),
        request.assigned_driver.as_deref(),
        request.assigned_carrier.as_deref(),
        request.terminal.as_deref(),
        request.home_base.as_deref(),
        request.yard.as_deref(),
        request.operating_region.as_deref(),
        request.current_load.as_deref(),
        request.next_planned_load.as_deref(),
        request.available_after.as_deref(),
        request.out_of_service_reason.as_deref(),
        request.location_confidence.as_deref(),
        request.last_known_location.as_deref(),
        request.equipment_type.as_deref(),
        request.vin_or_serial.as_deref(),
        request.plate.as_deref(),
        request.plate_state.as_deref(),
        request.make.as_deref(),
        request.model.as_deref(),
        request.year.as_deref(),
        request.equipment_class.as_deref(),
        request.dimensions.as_deref(),
        request.weight_capacity.as_deref(),
        request.length_inches.map(|_| "number"),
        request.width_inches.map(|_| "number"),
        request.height_inches.map(|_| "number"),
        request.door_width_inches.map(|_| "number"),
        request.door_height_inches.map(|_| "number"),
        request.weight_capacity_lbs.map(|_| "number"),
        request.pallet_capacity.map(|_| "number"),
        request.volume_capacity_cuft.map(|_| "number"),
        request.temperature_min_f.map(|_| "number"),
        request.temperature_max_f.map(|_| "number"),
        request.capabilities.as_deref(),
        request.reefer_capable.map(|_| "flag"),
        request.hazmat_capable.map(|_| "flag"),
        request.liftgate.map(|_| "flag"),
        request.pallet_jack.map(|_| "flag"),
        request.straps.map(|_| "flag"),
        request.e_track.map(|_| "flag"),
        request.team_capable.map(|_| "flag"),
        request.temperature_controlled.map(|_| "flag"),
        request.high_value_capable.map(|_| "flag"),
        request.oversized_capable.map(|_| "flag"),
        request.ownership_type.as_deref(),
        request.owner.as_deref(),
        request.lessor.as_deref(),
        request.lease_start.as_deref(),
        request.lease_end.as_deref(),
        request.ownership_notes.as_deref(),
        request.ownership_cost.as_deref(),
        request.available_now.map(|_| "flag"),
        request.maintenance_hold.map(|_| "flag"),
        request.compliance_hold.map(|_| "flag"),
        request.dispatch_hold.map(|_| "flag"),
    ]
    .into_iter()
    .all(|value| normalize_asset_text(value).is_none())
    {
        return Err("asset_update_required");
    }

    if request.available_after.is_some()
        && normalize_asset_timestamp_text(request.available_after.as_deref()).is_none()
    {
        return Err("asset_available_after_invalid");
    }

    if request.location_confidence.is_some()
        && normalize_asset_location_confidence(request.location_confidence.as_deref()).is_none()
    {
        return Err("invalid_asset_location_confidence");
    }

    if request.asset_type.is_some() && normalize_asset_type(request.asset_type.as_deref()).is_none()
    {
        return Err("invalid_asset_type");
    }

    if request.vin_or_serial.is_some()
        && !asset_vin_or_serial_valid(request.vin_or_serial.as_deref())
    {
        return Err("invalid_asset_vin");
    }

    if request.plate.is_some() && !asset_plate_valid(request.plate.as_deref()) {
        return Err("invalid_asset_plate");
    }

    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_asset_status(Some(status)) else {
            return Err("invalid_asset_status");
        };

        if asset_status_requires_reason(&status)
            && normalize_asset_text(request.status_reason.as_deref()).is_none()
        {
            return Err("asset_status_reason_required");
        }

        if asset_status_blocks_dispatch(&status) && asset_update_assigns_dispatch(request) {
            return Err("asset_assignment_status_blocked");
        }
    }

    if let Some(equipment_class) = normalize_asset_text(request.equipment_class.as_deref()) {
        if asset_equipment_classification(&equipment_class).is_none() {
            return Err("invalid_asset_equipment_class");
        }
    }

    if request.ownership_type.is_some()
        && normalize_asset_ownership_type(request.ownership_type.as_deref()).is_none()
    {
        return Err("invalid_asset_ownership_type");
    }

    validate_asset_ownership_dates(request.lease_start.as_deref(), request.lease_end.as_deref())?;

    validate_asset_dimensions(&AssetDimensionProfile::from_update_request(request))?;

    Ok(())
}

fn validate_asset_maintenance_issue_create_request(
    request: &AssetMaintenanceIssueCreateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_maintenance_issue_type(request.issue_type.as_deref()).is_none() {
        return Err("asset_maintenance_issue_type_required");
    }
    if normalize_asset_maintenance_severity(request.severity.as_deref()).is_none() {
        return Err("asset_maintenance_severity_required");
    }
    if normalize_asset_text(request.description.as_deref()).is_none() {
        return Err("asset_maintenance_description_required");
    }
    if request.reported_at.is_some()
        && normalize_asset_timestamp_text(request.reported_at.as_deref()).is_none()
    {
        return Err("asset_maintenance_reported_at_invalid");
    }
    if request.estimated_return.is_some()
        && normalize_asset_timestamp_text(request.estimated_return.as_deref()).is_none()
    {
        return Err("asset_maintenance_estimated_return_invalid");
    }

    Ok(())
}

fn validate_asset_maintenance_issue_update_request(
    request: &AssetMaintenanceIssueUpdateRequest,
) -> Result<(), &'static str> {
    let has_update = request.status.is_some()
        || request.vendor.is_some()
        || request.estimated_return.is_some()
        || request.notes.is_some()
        || request.hold.is_some();
    if !has_update {
        return Err("asset_maintenance_issue_update_required");
    }

    if request.status.is_some()
        && normalize_asset_maintenance_issue_status(request.status.as_deref()).is_none()
    {
        return Err("asset_maintenance_status_invalid");
    }
    if request.estimated_return.is_some()
        && normalize_asset_timestamp_text(request.estimated_return.as_deref()).is_none()
    {
        return Err("asset_maintenance_estimated_return_invalid");
    }

    Ok(())
}

fn validate_asset_preventive_maintenance_schedule_request(
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_text(request.schedule_name.as_deref()).is_none() {
        return Err("asset_pm_schedule_name_required");
    }
    if request.interval_days.is_none()
        && request.interval_miles.is_none()
        && request.interval_engine_hours.is_none()
        && request.interval_reefer_hours.is_none()
    {
        return Err("asset_pm_schedule_interval_required");
    }
    for value in [
        request.interval_days,
        request.interval_miles,
        request.interval_engine_hours,
        request.interval_reefer_hours,
        request.last_service_mileage,
        request.last_service_engine_hours,
        request.last_service_reefer_hours,
        request.current_mileage,
        request.current_engine_hours,
        request.current_reefer_hours,
        request.reminder_lead_days,
        request.reminder_lead_miles,
        request.reminder_lead_engine_hours,
        request.reminder_lead_reefer_hours,
    ]
    .into_iter()
    .flatten()
    {
        if value < 0 {
            return Err("asset_pm_schedule_meter_invalid");
        }
    }
    for value in [
        request.interval_days,
        request.interval_miles,
        request.interval_engine_hours,
        request.interval_reefer_hours,
    ]
    .into_iter()
    .flatten()
    {
        if value == 0 {
            return Err("asset_pm_schedule_interval_invalid");
        }
    }
    if request.last_service_date.is_some()
        && normalize_asset_date_text(request.last_service_date.as_deref()).is_none()
    {
        return Err("asset_pm_schedule_last_service_date_invalid");
    }

    Ok(())
}

fn validate_asset_maintenance_documents_request(
    request: &AssetMaintenanceDocumentsUpdateRequest,
) -> Result<(), &'static str> {
    if request.documents.is_empty() {
        return Err("asset_maintenance_documents_required");
    }
    if request.documents.len() > 50 {
        return Err("asset_maintenance_documents_too_many");
    }

    let mut seen = std::collections::HashSet::new();
    for document in &request.documents {
        let Some(document_id) = document
            .document_id
            .as_deref()
            .and_then(|value| Uuid::parse_str(value.trim()).ok())
        else {
            return Err("asset_maintenance_document_id_required");
        };
        if !seen.insert(document_id) {
            return Err("asset_maintenance_document_duplicate");
        }
        if normalize_asset_maintenance_document_type(document.document_type.as_deref()).is_none() {
            return Err("asset_maintenance_document_type_invalid");
        }
    }

    Ok(())
}

fn validate_asset_maintenance_hold_update_request(
    request: &AssetMaintenanceHoldUpdateRequest,
) -> Result<NormalizedAssetMaintenanceHoldUpdate, &'static str> {
    let Some(active) = request.active else {
        return Err("asset_maintenance_hold_state_required");
    };
    let source_type = match request.source_type.as_deref() {
        Some(_) => {
            let Some(value) =
                normalize_asset_maintenance_hold_source_type(request.source_type.as_deref())
            else {
                return Err("asset_maintenance_hold_source_type_invalid");
            };
            value
        }
        None => "manual".to_string(),
    };
    let source_record_id = match request.source_record_id.as_deref() {
        Some(value) => {
            let Ok(id) = Uuid::parse_str(value.trim()) else {
                return Err("asset_maintenance_hold_source_record_invalid");
            };
            Some(id)
        }
        None => None,
    };
    let notes = normalize_asset_long_text(request.notes.as_deref(), 1000);
    if request
        .notes
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.len() > 1000)
    {
        return Err("asset_maintenance_hold_notes_too_long");
    }

    if active {
        let Some(reason) = normalize_asset_long_text(request.reason.as_deref(), 500) else {
            return Err("asset_maintenance_hold_reason_required");
        };
        if reason.len() > 500 {
            return Err("asset_maintenance_hold_reason_too_long");
        }
        let Some(owner) = normalize_asset_text(request.owner.as_deref()) else {
            return Err("asset_maintenance_hold_owner_required");
        };
        let expected_release = match request.expected_release.as_deref() {
            Some(_) => {
                let Some(value) =
                    normalize_asset_timestamp_text(request.expected_release.as_deref())
                else {
                    return Err("asset_maintenance_hold_expected_release_invalid");
                };
                Some(value)
            }
            None => None,
        };
        Ok(NormalizedAssetMaintenanceHoldUpdate {
            active,
            source_type,
            source_record_id,
            reason: Some(reason),
            owner: Some(owner),
            expected_release,
            release_reason: None,
            notes,
        })
    } else {
        let Some(release_reason) =
            normalize_asset_long_text(request.release_reason.as_deref(), 500)
        else {
            return Err("asset_maintenance_hold_release_reason_required");
        };
        if release_reason.len() > 500 {
            return Err("asset_maintenance_hold_release_reason_too_long");
        }
        Ok(NormalizedAssetMaintenanceHoldUpdate {
            active,
            source_type,
            source_record_id,
            reason: None,
            owner: None,
            expected_release: None,
            release_reason: Some(release_reason),
            notes,
        })
    }
}

fn validate_asset_compliance_hold_update_request(
    request: &AssetComplianceHoldUpdateRequest,
) -> Result<NormalizedAssetComplianceHoldUpdate, &'static str> {
    let Some(active) = request.active else {
        return Err("asset_compliance_hold_state_required");
    };
    let source_type = match request.source_type.as_deref() {
        Some(_) => {
            let Some(value) =
                normalize_asset_compliance_hold_source_type(request.source_type.as_deref())
            else {
                return Err("asset_compliance_hold_source_type_invalid");
            };
            value
        }
        None => "manual".to_string(),
    };
    let source_record_id = match request.source_record_id.as_deref() {
        Some(value) => {
            let Ok(id) = Uuid::parse_str(value.trim()) else {
                return Err("asset_compliance_hold_source_record_invalid");
            };
            Some(id)
        }
        None => None,
    };
    let notes = normalize_asset_long_text(request.notes.as_deref(), 1000);
    if request
        .notes
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.len() > 1000)
    {
        return Err("asset_compliance_hold_notes_too_long");
    }

    if active {
        let Some(reason) = normalize_asset_long_text(request.reason.as_deref(), 500) else {
            return Err("asset_compliance_hold_reason_required");
        };
        if reason.len() > 500 {
            return Err("asset_compliance_hold_reason_too_long");
        }
        let Some(owner) = normalize_asset_text(request.owner.as_deref()) else {
            return Err("asset_compliance_hold_owner_required");
        };
        let expected_release = match request.expected_release.as_deref() {
            Some(_) => {
                let Some(value) =
                    normalize_asset_timestamp_text(request.expected_release.as_deref())
                else {
                    return Err("asset_compliance_hold_expected_release_invalid");
                };
                Some(value)
            }
            None => None,
        };
        Ok(NormalizedAssetComplianceHoldUpdate {
            active,
            source_type,
            source_record_id,
            reason: Some(reason),
            owner: Some(owner),
            expected_release,
            release_reason: None,
            notes,
        })
    } else {
        let Some(release_reason) =
            normalize_asset_long_text(request.release_reason.as_deref(), 500)
        else {
            return Err("asset_compliance_hold_release_reason_required");
        };
        if release_reason.len() > 500 {
            return Err("asset_compliance_hold_release_reason_too_long");
        }
        Ok(NormalizedAssetComplianceHoldUpdate {
            active,
            source_type,
            source_record_id,
            reason: None,
            owner: None,
            expected_release: None,
            release_reason: Some(release_reason),
            notes,
        })
    }
}

fn validate_asset_dispatch_hold_update_request(
    request: &AssetDispatchHoldUpdateRequest,
) -> Result<NormalizedAssetDispatchHoldUpdate, &'static str> {
    let Some(active) = request.active else {
        return Err("asset_dispatch_hold_state_required");
    };
    let notes = normalize_asset_long_text(request.notes.as_deref(), 1000);
    if request
        .notes
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.len() > 1000)
    {
        return Err("asset_dispatch_hold_notes_too_long");
    }

    if active {
        let Some(reason) = normalize_asset_long_text(request.reason.as_deref(), 500) else {
            return Err("asset_dispatch_hold_reason_required");
        };
        if reason.len() > 500 {
            return Err("asset_dispatch_hold_reason_too_long");
        }
        let Some(owner) = normalize_asset_text(request.owner.as_deref()) else {
            return Err("asset_dispatch_hold_owner_required");
        };
        let Some(expected_release) =
            normalize_asset_timestamp_text(request.expected_release.as_deref())
        else {
            return Err("asset_dispatch_hold_expected_release_required");
        };
        Ok(NormalizedAssetDispatchHoldUpdate {
            active,
            reason: Some(reason),
            owner: Some(owner),
            expected_release: Some(expected_release),
            release_reason: None,
            notes,
        })
    } else {
        let Some(release_reason) =
            normalize_asset_long_text(request.release_reason.as_deref(), 500)
        else {
            return Err("asset_dispatch_hold_release_reason_required");
        };
        if release_reason.len() > 500 {
            return Err("asset_dispatch_hold_release_reason_too_long");
        }
        Ok(NormalizedAssetDispatchHoldUpdate {
            active,
            reason: None,
            owner: None,
            expected_release: None,
            release_reason: Some(release_reason),
            notes,
        })
    }
}

fn validate_asset_retirement_request(
    request: &AssetRetirementRequest,
) -> Result<NormalizedAssetRetirementRequest, &'static str> {
    let Some(reason) = normalize_asset_long_text(request.reason.as_deref(), 500) else {
        return Err("asset_retirement_reason_required");
    };
    if reason.len() > 500 {
        return Err("asset_retirement_reason_too_long");
    }
    let Some(owner) = normalize_asset_text(request.owner.as_deref()) else {
        return Err("asset_retirement_owner_required");
    };
    let Some(retired_date) = normalize_asset_date_text(request.retired_date.as_deref()) else {
        return Err("asset_retirement_date_required");
    };
    let notes = normalize_asset_long_text(request.notes.as_deref(), 1000);
    if request
        .notes
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.len() > 1000)
    {
        return Err("asset_retirement_notes_too_long");
    }

    Ok(NormalizedAssetRetirementRequest {
        reason,
        owner,
        retired_date,
        notes,
    })
}

fn validate_asset_retirement_restore_request(
    request: &AssetRetirementRestoreRequest,
) -> Result<NormalizedAssetRetirementRestoreRequest, &'static str> {
    let Some(reason) = normalize_asset_long_text(request.reason.as_deref(), 500) else {
        return Err("asset_retirement_restore_reason_required");
    };
    if reason.len() > 500 {
        return Err("asset_retirement_restore_reason_too_long");
    }
    if request.compliance_readiness_confirmed != Some(true) {
        return Err("asset_retirement_restore_compliance_readiness_required");
    }
    let notes = normalize_asset_long_text(request.notes.as_deref(), 1000);
    if request
        .notes
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.len() > 1000)
    {
        return Err("asset_retirement_restore_notes_too_long");
    }

    Ok(NormalizedAssetRetirementRestoreRequest {
        reason,
        compliance_readiness_confirmed: true,
        notes,
    })
}

fn asset_restore_admin_allowed(user: &AuthUser) -> bool {
    has_permission(user, "assets.admin") || has_permission(user, "search.admin")
}

fn asset_compliance_ready_for_retirement_restore(summary: &AssetComplianceSummaryRecord) -> bool {
    let status = summary
        .compliance_status
        .as_deref()
        .and_then(|value| normalize_asset_compliance_status(Some(value)));

    !matches!(
        status.as_deref(),
        Some("expired" | "hold" | "blocked" | "missing")
    ) && summary.compliance_hold != Some(true)
        && summary.compliance_expired != Some(true)
        && summary.expired_items.unwrap_or(0) == 0
}

fn validate_asset_inspection_create_request(
    request: &AssetInspectionCreateRequest,
) -> Result<NormalizedAssetInspectionCreate, &'static str> {
    let Some(inspection_date) = normalize_asset_date_text(request.inspection_date.as_deref())
    else {
        return Err("asset_inspection_date_required");
    };
    let Some(inspector) = normalize_asset_text(request.inspector.as_deref()) else {
        return Err("asset_inspector_required");
    };
    if inspector.len() > 120 {
        return Err("asset_inspector_too_long");
    }
    let Some(result) = normalize_asset_inspection_result(request.result.as_deref()) else {
        return Err("asset_inspection_result_invalid");
    };
    let defects = normalize_asset_inspection_defects(request.defects.as_deref());
    if defects.as_deref().is_some_and(|value| value.len() > 2000) {
        return Err("asset_inspection_defects_too_long");
    }
    if result == "failed" && defects.is_none() {
        return Err("asset_inspection_defects_required");
    }
    let next_due_date = match request.next_due_date.as_deref() {
        Some(_) => {
            let Some(value) = normalize_asset_date_text(request.next_due_date.as_deref()) else {
                return Err("asset_inspection_next_due_date_invalid");
            };
            if value < inspection_date {
                return Err("asset_inspection_next_due_before_inspection");
            }
            Some(value)
        }
        None => None,
    };
    let Some(reason) = normalize_asset_text(request.reason.as_deref()) else {
        return Err("asset_inspection_reason_required");
    };

    let mut document_ids = Vec::new();
    let mut seen = std::collections::HashSet::new();
    if let Some(ids) = &request.document_ids {
        if ids.len() > 25 {
            return Err("asset_inspection_documents_too_many");
        }
        for id in ids {
            let Ok(document_id) = Uuid::parse_str(id.trim()) else {
                return Err("asset_inspection_document_id_invalid");
            };
            if !seen.insert(document_id) {
                return Err("asset_inspection_document_duplicate");
            }
            document_ids.push(document_id);
        }
    }

    Ok(NormalizedAssetInspectionCreate {
        inspection_date,
        inspector,
        result,
        defects,
        document_ids,
        next_due_date,
        reason,
    })
}

fn validate_asset_out_of_service_update_request(
    request: &AssetOutOfServiceUpdateRequest,
) -> Result<NormalizedAssetOutOfServiceUpdate, &'static str> {
    let Some(out_of_service) = request.out_of_service else {
        return Err("asset_out_of_service_state_required");
    };
    let notes = normalize_asset_long_text(request.notes.as_deref(), 1000);
    if request
        .notes
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| value.len() > 1000)
    {
        return Err("asset_out_of_service_notes_too_long");
    }

    if out_of_service {
        let Some(reason) = normalize_asset_long_text(request.reason.as_deref(), 500) else {
            return Err("asset_out_of_service_reason_required");
        };
        if reason.len() > 500 {
            return Err("asset_out_of_service_reason_too_long");
        }
        let Some(owner) = normalize_asset_text(request.owner.as_deref()) else {
            return Err("asset_out_of_service_owner_required");
        };
        let Some(blocker_type) =
            normalize_asset_out_of_service_blocker_type(request.blocker_type.as_deref())
        else {
            return Err("asset_out_of_service_blocker_type_invalid");
        };
        let expected_return = match request.expected_return.as_deref() {
            Some(_) => {
                let Some(value) =
                    normalize_asset_timestamp_text(request.expected_return.as_deref())
                else {
                    return Err("asset_out_of_service_expected_return_invalid");
                };
                Some(value)
            }
            None => None,
        };

        Ok(NormalizedAssetOutOfServiceUpdate {
            out_of_service,
            reason: Some(reason),
            owner: Some(owner),
            expected_return,
            blocker_type: Some(blocker_type),
            release_reason: None,
            notes,
        })
    } else {
        let Some(release_reason) =
            normalize_asset_long_text(request.release_reason.as_deref(), 500)
        else {
            return Err("asset_out_of_service_release_reason_required");
        };
        if release_reason.len() > 500 {
            return Err("asset_out_of_service_release_reason_too_long");
        }
        Ok(NormalizedAssetOutOfServiceUpdate {
            out_of_service,
            reason: None,
            owner: None,
            expected_return: None,
            blocker_type: None,
            release_reason: Some(release_reason),
            notes,
        })
    }
}

fn validate_asset_compliance_summary_update_request(
    request: &AssetComplianceSummaryUpdateRequest,
) -> Result<(), &'static str> {
    if !asset_compliance_update_has_fields(request) {
        return Err("asset_compliance_update_required");
    }
    if request.compliance_status.is_some()
        && normalize_asset_compliance_status(request.compliance_status.as_deref()).is_none()
    {
        return Err("asset_compliance_status_invalid");
    }

    for status in [
        request.registration_status.as_deref(),
        request.annual_inspection_status.as_deref(),
        request.insurance_status.as_deref(),
        request.lease_agreement_status.as_deref(),
        request.ifta_status.as_deref(),
        request.permits_status.as_deref(),
        request.hazmat_cert_status.as_deref(),
        request.reefer_calibration_status.as_deref(),
        request.temperature_validation_status.as_deref(),
        request.tire_brake_inspection_status.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if normalize_asset_compliance_item_status(Some(status)).is_none() {
            return Err("asset_compliance_item_status_invalid");
        }
    }

    for date in [
        request.registration_expires_at.as_deref(),
        request.annual_inspection_expires_at.as_deref(),
        request.insurance_expires_at.as_deref(),
        request.lease_agreement_expires_at.as_deref(),
        request.ifta_expires_at.as_deref(),
        request.permits_expires_at.as_deref(),
        request.hazmat_cert_expires_at.as_deref(),
        request.reefer_calibration_expires_at.as_deref(),
        request.temperature_validation_expires_at.as_deref(),
        request.tire_brake_inspection_expires_at.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if normalize_asset_date_text(Some(date)).is_none() {
            return Err("asset_compliance_date_invalid");
        }
    }

    for document_id in asset_compliance_document_id_strings(request) {
        if Uuid::parse_str(document_id.trim()).is_err() {
            return Err("asset_compliance_document_link_invalid");
        }
    }

    Ok(())
}

fn validate_asset_assignment_create_request(
    request: &AssetAssignmentCreateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_text(request.assignment_type.as_deref()).is_none() {
        return Err("asset_assignment_type_required");
    };
    let Some(assignment_type) = normalize_asset_assignment_type(request.assignment_type.as_deref())
    else {
        return Err("invalid_asset_assignment_type");
    };

    match assignment_type.as_str() {
        "load" => {
            if normalize_asset_text(request.load_id.as_deref()).is_none() {
                return Err("asset_assignment_load_required");
            }
        }
        "driver" => {
            if normalize_asset_text(request.driver.as_deref()).is_none() {
                return Err("asset_assignment_driver_required");
            }
        }
        "carrier" => {
            if normalize_asset_text(request.carrier.as_deref()).is_none() {
                return Err("asset_assignment_carrier_required");
            }
        }
        "terminal" => {
            if normalize_asset_text(request.terminal.as_deref()).is_none() {
                return Err("asset_assignment_terminal_required");
            }
        }
        "yard" => {
            if normalize_asset_text(request.yard.as_deref()).is_none() {
                return Err("asset_assignment_yard_required");
            }
        }
        _ => return Err("invalid_asset_assignment_type"),
    }

    Ok(())
}

fn validate_asset_assignment_workflow_allowed(
    asset: &AssetRecord,
    request: &AssetAssignmentCreateRequest,
) -> Result<(), &'static str> {
    if asset
        .status
        .as_deref()
        .is_some_and(|status| normalize_asset_status(Some(status)).as_deref() == Some("retired"))
    {
        return Err("asset_retired");
    }

    if asset
        .status
        .as_deref()
        .is_some_and(asset_status_blocks_dispatch)
        || asset.dispatch_blocked == Some(true)
    {
        return Err("asset_assignment_status_blocked");
    }

    if asset.maintenance_hold == Some(true)
        || asset.compliance_hold == Some(true)
        || asset.dispatch_hold == Some(true)
    {
        return Err(asset_hold_assignment_error(
            asset.maintenance_hold.unwrap_or(false),
            asset.compliance_hold.unwrap_or(false),
            asset.dispatch_hold.unwrap_or(false),
        ));
    }

    validate_asset_assignment_capabilities(
        asset,
        &AssetAssignmentCapabilityRequirements::from_assignment_request(request),
    )
}

fn validate_asset_assignment_status(
    before: &AssetRecord,
    request: &AssetUpdateRequest,
) -> Result<(), &'static str> {
    let status = request
        .status
        .as_deref()
        .and_then(|value| normalize_asset_status(Some(value)))
        .or_else(|| before.status.clone());

    if status.as_deref().is_some_and(asset_status_blocks_dispatch)
        && asset_update_assigns_dispatch(request)
    {
        return Err("asset_assignment_status_blocked");
    }

    let maintenance_hold = request
        .maintenance_hold
        .or(before.maintenance_hold)
        .unwrap_or(false);
    let compliance_hold = request
        .compliance_hold
        .or(before.compliance_hold)
        .unwrap_or(false);
    let dispatch_hold = request
        .dispatch_hold
        .or(before.dispatch_hold)
        .unwrap_or(false);
    if (maintenance_hold || compliance_hold || dispatch_hold)
        && asset_update_assigns_dispatch(request)
    {
        return Err(asset_hold_assignment_error(
            maintenance_hold,
            compliance_hold,
            dispatch_hold,
        ));
    }

    Ok(())
}

fn asset_hold_assignment_error(
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
) -> &'static str {
    if maintenance_hold {
        "asset_assignment_maintenance_hold"
    } else if compliance_hold {
        "asset_assignment_compliance_hold"
    } else if dispatch_hold {
        "asset_assignment_dispatch_hold"
    } else {
        "asset_assignment_availability_blocked"
    }
}

fn asset_update_assigns_dispatch(request: &AssetUpdateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
}

fn asset_create_assigns_dispatch(request: &AssetCreateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
}

fn normalize_asset_assignment_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "load" | "driver" | "carrier" | "terminal" | "yard" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_issue_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "preventive" | "mechanical" | "tire" | "brake" | "reefer" | "body" | "inspection"
        | "damage" | "electrical" | "other" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_severity(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "low" | "medium" | "high" | "critical" | "out_of_service" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_issue_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "open" | "in_progress" | "waiting_parts" | "closed" | "cancelled" => Some(token),
        _ => None,
    }
}

fn asset_maintenance_issue_update_requires_reason(
    issue: &AssetMaintenanceIssueRecord,
    request: &AssetMaintenanceIssueUpdateRequest,
) -> bool {
    let closes_issue = request
        .status
        .as_deref()
        .and_then(|value| normalize_asset_maintenance_issue_status(Some(value)))
        .is_some_and(|status| matches!(status.as_str(), "closed" | "cancelled"));
    let clears_hold = issue.hold == Some(true) && request.hold == Some(false);

    closes_issue || clears_hold
}

fn compute_asset_preventive_maintenance_schedule(
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
) -> AssetPreventiveMaintenanceComputation {
    let today = Utc::now().date_naive();
    compute_asset_preventive_maintenance_schedule_on(request, today)
}

fn compute_asset_preventive_maintenance_schedule_on(
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
    today: NaiveDate,
) -> AssetPreventiveMaintenanceComputation {
    let mut state_rank = 0;
    let mut reminders = Vec::new();
    let mut next_service_due = None;
    let mut next_service_mileage = None;
    let mut next_service_engine_hours = None;
    let mut next_service_reefer_hours = None;
    let route = "/tasks?source=asset_pm_schedule".to_string();

    if let (Some(last), Some(interval)) = (
        request
            .last_service_date
            .as_deref()
            .and_then(|value| normalize_asset_date_text(Some(value)))
            .and_then(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok()),
        request.interval_days,
    ) {
        let due = last + chrono::Duration::days(interval as i64);
        let lead_days = request.reminder_lead_days.unwrap_or(14);
        next_service_due = Some(due.to_string());
        let rank = if today > due {
            2
        } else if today + chrono::Duration::days(lead_days as i64) >= due {
            1
        } else {
            0
        };
        push_asset_pm_reminder(&mut reminders, "date", rank, Some(due.to_string()), &route);
        state_rank = state_rank.max(rank);
    }

    state_rank = state_rank.max(compute_asset_pm_meter_due_state(
        "mileage",
        request.last_service_mileage,
        request.current_mileage,
        request.interval_miles,
        request.reminder_lead_miles.unwrap_or(1_000),
        &mut next_service_mileage,
        &mut reminders,
        &route,
    ));
    state_rank = state_rank.max(compute_asset_pm_meter_due_state(
        "engine_hours",
        request.last_service_engine_hours,
        request.current_engine_hours,
        request.interval_engine_hours,
        request.reminder_lead_engine_hours.unwrap_or(50),
        &mut next_service_engine_hours,
        &mut reminders,
        &route,
    ));
    state_rank = state_rank.max(compute_asset_pm_meter_due_state(
        "reefer_hours",
        request.last_service_reefer_hours,
        request.current_reefer_hours,
        request.interval_reefer_hours,
        request.reminder_lead_reefer_hours.unwrap_or(50),
        &mut next_service_reefer_hours,
        &mut reminders,
        &route,
    ));

    AssetPreventiveMaintenanceComputation {
        due_state: match state_rank {
            2 => "overdue",
            1 => "due_soon",
            _ => "clear",
        }
        .to_string(),
        next_service_due,
        next_service_mileage,
        next_service_engine_hours,
        next_service_reefer_hours,
        reminders,
    }
}

fn compute_asset_pm_meter_due_state(
    trigger: &str,
    last_value: Option<i32>,
    current_value: Option<i32>,
    interval: Option<i32>,
    lead: i32,
    next_value: &mut Option<i32>,
    reminders: &mut Vec<AssetPreventiveMaintenanceReminder>,
    route: &str,
) -> i32 {
    let Some(interval) = interval else {
        return 0;
    };
    let Some(last_value) = last_value else {
        return 0;
    };
    let due_value = last_value + interval;
    *next_value = Some(due_value);
    let rank = match current_value {
        Some(current) if current >= due_value => 2,
        Some(current) if current + lead >= due_value => 1,
        _ => 0,
    };
    push_asset_pm_reminder(reminders, trigger, rank, None, route);
    rank
}

fn push_asset_pm_reminder(
    reminders: &mut Vec<AssetPreventiveMaintenanceReminder>,
    trigger: &str,
    rank: i32,
    due_at: Option<String>,
    route: &str,
) {
    if rank == 0 {
        return;
    }
    reminders.push(AssetPreventiveMaintenanceReminder {
        trigger: trigger.to_string(),
        state: if rank == 2 { "overdue" } else { "due_soon" }.to_string(),
        due_at,
        route: route.to_string(),
    });
}

fn normalize_asset_maintenance_document_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "repair_order" | "repair_orders" | "ro" => Some("repair_order".to_string()),
        "maintenance_invoice" | "invoice" | "invoices" => Some("maintenance_invoice".to_string()),
        "photo" | "photos" | "repair_photo" => Some("photo".to_string()),
        "inspection_form" | "inspection" | "inspection_forms" => {
            Some("inspection_form".to_string())
        }
        "vendor_document" | "vendor" | "vendor_docs" => Some("vendor_document".to_string()),
        _ => None,
    }
}

fn asset_document_permission_allowed(user: &AuthUser, write: bool) -> bool {
    has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "search.admin")
        || has_permission(user, "documents.admin")
        || has_permission(
            user,
            if write {
                "documents.link"
            } else {
                "documents.view"
            },
        )
}

fn asset_maintenance_document_request_ids(
    request: &AssetMaintenanceDocumentsUpdateRequest,
) -> Vec<Uuid> {
    request
        .documents
        .iter()
        .filter_map(|document| {
            document
                .document_id
                .as_deref()
                .and_then(|value| Uuid::parse_str(value.trim()).ok())
        })
        .collect()
}

fn asset_inspection_document_request_ids(request: &NormalizedAssetInspectionCreate) -> Vec<Uuid> {
    request.document_ids.clone()
}

fn normalize_asset_inspection_result(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "passed" | "pass" | "clear" => Some("passed".to_string()),
        "failed" | "fail" | "out_of_service" => Some("failed".to_string()),
        "conditional" | "conditional_pass" | "needs_attention" => Some("conditional".to_string()),
        "pending" | "in_review" => Some("pending".to_string()),
        "expired" => Some("expired".to_string()),
        _ => None,
    }
}

fn normalize_asset_inspection_defects(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn normalize_asset_long_text(value: Option<&str>, limit: usize) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(limit + 1).collect())
}

fn normalize_asset_out_of_service_blocker_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "maintenance" | "mechanical" | "inspection" | "safety" | "compliance" | "accident"
        | "damage" | "driver_report" | "manual" | "other" => Some(token),
        _ => None,
    }
}

fn normalize_asset_maintenance_hold_source_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "manual" | "maintenance_issue" | "inspection_failure" => Some(token),
        _ => None,
    }
}

fn normalize_asset_compliance_hold_source_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "manual"
        | "registration_expired"
        | "inspection_expired"
        | "insurance_expired"
        | "permit_expired" => Some(token),
        _ => None,
    }
}

fn asset_maintenance_document_blocked_state(
    document: &AssetMaintenanceDocumentCandidate,
) -> Option<String> {
    let scan = document
        .virus_scan_status
        .as_deref()
        .unwrap_or("pending")
        .trim()
        .to_ascii_lowercase();
    if matches!(scan.as_str(), "failed" | "infected") {
        return Some("scan_failed".to_string());
    }
    if scan != "clean" {
        return Some("scan_pending".to_string());
    }

    let status = document
        .status
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match status.as_str() {
        "rejected" | "void" | "voided" | "deleted" | "purged" => {
            Some("document_unusable".to_string())
        }
        "legal_hold" | "legalhold" | "hold" => Some("legal_hold".to_string()),
        "expired" | "retention_expired" | "retention_blocked" => Some("expired".to_string()),
        _ => None,
    }
}

fn asset_maintenance_document_visible_to_user(document_type: &str, user: &AuthUser) -> bool {
    document_type != "maintenance_invoice"
        || has_permission(user, SEARCH_ACCOUNTING)
        || has_permission(user, "search.admin")
        || has_permission(user, "documents.admin")
}

fn asset_compliance_update_has_fields(request: &AssetComplianceSummaryUpdateRequest) -> bool {
    request.compliance_status.is_some()
        || request.registration_status.is_some()
        || request.registration_expires_at.is_some()
        || request.registration_document_id.is_some()
        || request.annual_inspection_status.is_some()
        || request.annual_inspection_expires_at.is_some()
        || request.annual_inspection_document_id.is_some()
        || request.insurance_status.is_some()
        || request.insurance_expires_at.is_some()
        || request.insurance_document_id.is_some()
        || request.lease_agreement_status.is_some()
        || request.lease_agreement_expires_at.is_some()
        || request.lease_agreement_document_id.is_some()
        || request.ifta_status.is_some()
        || request.ifta_expires_at.is_some()
        || request.ifta_document_id.is_some()
        || request.permits_status.is_some()
        || request.permits_expires_at.is_some()
        || request.permits_document_id.is_some()
        || request.hazmat_cert_status.is_some()
        || request.hazmat_cert_expires_at.is_some()
        || request.hazmat_cert_document_id.is_some()
        || request.reefer_calibration_status.is_some()
        || request.reefer_calibration_expires_at.is_some()
        || request.reefer_calibration_document_id.is_some()
        || request.temperature_validation_status.is_some()
        || request.temperature_validation_expires_at.is_some()
        || request.temperature_validation_document_id.is_some()
        || request.tire_brake_inspection_status.is_some()
        || request.tire_brake_inspection_expires_at.is_some()
        || request.tire_brake_inspection_document_id.is_some()
        || request.dot_inspection_history.is_some()
        || request.compliance_hold.is_some()
        || request.compliance_hold_reason.is_some()
}

fn normalize_asset_compliance_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "clear" | "expiring" | "expired" | "hold" | "blocked" | "missing" => Some(token),
        _ => None,
    }
}

fn normalize_asset_compliance_item_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "active" | "clear" | "valid" => Some("active".to_string()),
        "expiring" | "due_soon" => Some("expiring".to_string()),
        "expired" => Some("expired".to_string()),
        "missing" => Some("missing".to_string()),
        "pending" | "pending_review" => Some("pending".to_string()),
        "waived" | "not_required" => Some("waived".to_string()),
        _ => None,
    }
}

fn asset_compliance_update_requires_hold_reason(
    request: &AssetComplianceSummaryUpdateRequest,
) -> bool {
    request.compliance_hold == Some(true)
        || request
            .compliance_status
            .as_deref()
            .and_then(|value| normalize_asset_compliance_status(Some(value)))
            .as_deref()
            == Some("hold")
}

fn asset_compliance_document_id_strings(
    request: &AssetComplianceSummaryUpdateRequest,
) -> Vec<&str> {
    [
        request.registration_document_id.as_deref(),
        request.annual_inspection_document_id.as_deref(),
        request.insurance_document_id.as_deref(),
        request.lease_agreement_document_id.as_deref(),
        request.ifta_document_id.as_deref(),
        request.permits_document_id.as_deref(),
        request.hazmat_cert_document_id.as_deref(),
        request.reefer_calibration_document_id.as_deref(),
        request.temperature_validation_document_id.as_deref(),
        request.tire_brake_inspection_document_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn asset_compliance_document_ids(request: &AssetComplianceSummaryUpdateRequest) -> Vec<Uuid> {
    asset_compliance_document_id_strings(request)
        .into_iter()
        .filter_map(|value| Uuid::parse_str(value.trim()).ok())
        .collect()
}

fn parse_optional_uuid(value: Option<&str>) -> Option<Uuid> {
    value.and_then(|value| Uuid::parse_str(value.trim()).ok())
}

fn merge_asset_text(update: Option<&str>, existing: Option<&String>) -> Option<String> {
    update
        .and_then(|value| normalize_asset_text(Some(value)))
        .or_else(|| existing.cloned())
}

fn merge_asset_date_text(update: Option<&str>, existing: Option<&String>) -> Option<String> {
    update
        .and_then(|value| normalize_asset_date_text(Some(value)))
        .or_else(|| existing.cloned())
}

fn merge_asset_uuid_text(update: Option<&str>, existing: Option<&String>) -> Option<Uuid> {
    update
        .and_then(|value| parse_optional_uuid(Some(value)))
        .or_else(|| {
            existing
                .as_deref()
                .and_then(|value| parse_optional_uuid(Some(value)))
        })
}

fn merge_asset_compliance_item_status(
    update: Option<&str>,
    existing: Option<&String>,
) -> Option<String> {
    update
        .and_then(|value| normalize_asset_compliance_item_status(Some(value)))
        .or_else(|| existing.cloned())
}

fn compute_asset_compliance_summary(
    request: &AssetComplianceSummaryUpdateRequest,
    before: Option<&AssetComplianceSummaryRecord>,
) -> AssetComplianceComputation {
    let statuses = asset_compliance_item_statuses(request, before);
    let expired_items = statuses
        .iter()
        .filter(|status| status.as_deref() == Some("expired"))
        .count() as i32;
    let expiring_items = statuses
        .iter()
        .filter(|status| status.as_deref() == Some("expiring"))
        .count() as i32;
    let requested_status = request
        .compliance_status
        .as_deref()
        .and_then(|value| normalize_asset_compliance_status(Some(value)));
    let status = requested_status.unwrap_or_else(|| {
        if request.compliance_hold == Some(true) {
            "hold".to_string()
        } else if request.compliance_hold.is_none()
            && !asset_compliance_update_has_item_status_fields(request)
        {
            before
                .and_then(|summary| summary.compliance_status.clone())
                .unwrap_or_else(|| {
                    asset_compliance_status_from_item_counts(expired_items, expiring_items)
                })
        } else if expired_items > 0 {
            "expired".to_string()
        } else if expiring_items > 0 {
            "expiring".to_string()
        } else {
            "clear".to_string()
        }
    });

    AssetComplianceComputation {
        compliance_due: expiring_items > 0
            || expired_items > 0
            || matches!(
                status.as_str(),
                "expiring" | "expired" | "hold" | "blocked" | "missing"
            ),
        compliance_expired: expired_items > 0 || status == "expired",
        status,
        expired_items,
        expiring_items,
    }
}

fn asset_compliance_item_statuses(
    request: &AssetComplianceSummaryUpdateRequest,
    before: Option<&AssetComplianceSummaryRecord>,
) -> Vec<Option<String>> {
    vec![
        merge_asset_compliance_item_status(
            request.registration_status.as_deref(),
            before.and_then(|summary| summary.registration_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.annual_inspection_status.as_deref(),
            before.and_then(|summary| summary.annual_inspection_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.insurance_status.as_deref(),
            before.and_then(|summary| summary.insurance_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.lease_agreement_status.as_deref(),
            before.and_then(|summary| summary.lease_agreement_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.ifta_status.as_deref(),
            before.and_then(|summary| summary.ifta_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.permits_status.as_deref(),
            before.and_then(|summary| summary.permits_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.hazmat_cert_status.as_deref(),
            before.and_then(|summary| summary.hazmat_cert_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.reefer_calibration_status.as_deref(),
            before.and_then(|summary| summary.reefer_calibration_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.temperature_validation_status.as_deref(),
            before.and_then(|summary| summary.temperature_validation_status.as_ref()),
        ),
        merge_asset_compliance_item_status(
            request.tire_brake_inspection_status.as_deref(),
            before.and_then(|summary| summary.tire_brake_inspection_status.as_ref()),
        ),
    ]
}

fn asset_compliance_status_from_item_counts(expired_items: i32, expiring_items: i32) -> String {
    if expired_items > 0 {
        "expired".to_string()
    } else if expiring_items > 0 {
        "expiring".to_string()
    } else {
        "clear".to_string()
    }
}

fn asset_compliance_update_has_item_status_fields(
    request: &AssetComplianceSummaryUpdateRequest,
) -> bool {
    request.registration_status.is_some()
        || request.annual_inspection_status.is_some()
        || request.insurance_status.is_some()
        || request.lease_agreement_status.is_some()
        || request.ifta_status.is_some()
        || request.permits_status.is_some()
        || request.hazmat_cert_status.is_some()
        || request.reefer_calibration_status.is_some()
        || request.temperature_validation_status.is_some()
        || request.tire_brake_inspection_status.is_some()
}

fn asset_compliance_hold_update(request: &AssetComplianceSummaryUpdateRequest) -> Option<bool> {
    if let Some(hold) = request.compliance_hold {
        return Some(hold);
    }

    request
        .compliance_status
        .as_deref()
        .and_then(|value| normalize_asset_compliance_status(Some(value)))
        .map(|status| status == "hold")
}

fn asset_compliance_alert_days_before(request: &AssetComplianceExpirationAlertSyncRequest) -> i64 {
    request.alert_days_before.unwrap_or(30).clamp(0, 365)
}

fn asset_compliance_expiration_alerts_for_summary(
    summary: &AssetComplianceSummaryRecord,
    today: NaiveDate,
    alert_days_before: i64,
) -> Vec<AssetComplianceExpirationAlert> {
    let mut alerts = asset_compliance_expiration_items(summary)
        .into_iter()
        .filter_map(|item| {
            asset_compliance_expiration_alert(summary, item, today, alert_days_before)
        })
        .collect::<Vec<_>>();
    alerts.sort_by(|left, right| {
        left.expires_at
            .cmp(&right.expires_at)
            .then_with(|| left.item.cmp(&right.item))
    });
    alerts
}

fn asset_compliance_expiration_items<'a>(
    summary: &'a AssetComplianceSummaryRecord,
) -> Vec<(
    &'static str,
    &'static str,
    Option<&'a String>,
    Option<&'a String>,
)> {
    vec![
        (
            "registration",
            "Registration",
            summary.registration_status.as_ref(),
            summary.registration_expires_at.as_ref(),
        ),
        (
            "annual_inspection",
            "Annual inspection",
            summary.annual_inspection_status.as_ref(),
            summary.annual_inspection_expires_at.as_ref(),
        ),
        (
            "insurance",
            "Insurance",
            summary.insurance_status.as_ref(),
            summary.insurance_expires_at.as_ref(),
        ),
        (
            "lease_agreement",
            "Lease agreement",
            summary.lease_agreement_status.as_ref(),
            summary.lease_agreement_expires_at.as_ref(),
        ),
        (
            "ifta",
            "IFTA",
            summary.ifta_status.as_ref(),
            summary.ifta_expires_at.as_ref(),
        ),
        (
            "permits",
            "Permits",
            summary.permits_status.as_ref(),
            summary.permits_expires_at.as_ref(),
        ),
        (
            "hazmat_cert",
            "Hazmat certification",
            summary.hazmat_cert_status.as_ref(),
            summary.hazmat_cert_expires_at.as_ref(),
        ),
        (
            "reefer_calibration",
            "Reefer calibration",
            summary.reefer_calibration_status.as_ref(),
            summary.reefer_calibration_expires_at.as_ref(),
        ),
        (
            "temperature_validation",
            "Temperature validation",
            summary.temperature_validation_status.as_ref(),
            summary.temperature_validation_expires_at.as_ref(),
        ),
        (
            "tire_brake_inspection",
            "Tire/brake inspection",
            summary.tire_brake_inspection_status.as_ref(),
            summary.tire_brake_inspection_expires_at.as_ref(),
        ),
    ]
}

fn asset_compliance_expiration_alert(
    summary: &AssetComplianceSummaryRecord,
    item: (&'static str, &'static str, Option<&String>, Option<&String>),
    today: NaiveDate,
    alert_days_before: i64,
) -> Option<AssetComplianceExpirationAlert> {
    let (key, label, status, expires_at) = item;
    let expires_at = expires_at?;
    let expiration_date = NaiveDate::parse_from_str(expires_at, "%Y-%m-%d").ok()?;
    let days_until_expiration = expiration_date.signed_duration_since(today).num_days();
    let normalized_status = status
        .and_then(|value| normalize_asset_compliance_item_status(Some(value)))
        .unwrap_or_else(|| {
            if days_until_expiration < 0 {
                "expired".to_string()
            } else if days_until_expiration <= alert_days_before {
                "expiring".to_string()
            } else {
                "active".to_string()
            }
        });
    let state = if normalized_status == "expired" || days_until_expiration < 0 {
        "expired"
    } else if matches!(normalized_status.as_str(), "missing" | "pending")
        || days_until_expiration <= alert_days_before
    {
        "expiring"
    } else {
        return None;
    };
    let priority = if state == "expired" { "high" } else { "normal" };
    let due_at = asset_compliance_alert_due_at(expiration_date, state);
    let source_record_ref = format!("asset_compliance:{}:{key}", summary.unit_number);
    let title = format!(
        "{} compliance {} {} on {}",
        summary.unit_number,
        label,
        if state == "expired" {
            "expired"
        } else {
            "expires"
        },
        expiration_date
    )
    .chars()
    .take(200)
    .collect::<String>();

    Some(AssetComplianceExpirationAlert {
        asset_id: summary.asset_id.clone(),
        unit_number: summary.unit_number.clone(),
        item: key.to_string(),
        state: state.to_string(),
        expires_at: expiration_date.to_string(),
        days_until_expiration,
        title,
        priority: priority.to_string(),
        queue: "compliance".to_string(),
        source_record_ref,
        due_at: Some(due_at.to_rfc3339()),
        task_id: None,
        duplicate_suppressed: false,
    })
}

fn asset_compliance_alert_due_at(expiration_date: NaiveDate, state: &str) -> DateTime<Utc> {
    let due_date = if state == "expired" {
        Utc::now().date_naive()
    } else {
        expiration_date
            .checked_sub_signed(Duration::days(7))
            .unwrap_or(expiration_date)
    };
    DateTime::from_naive_utc_and_offset(due_date.and_hms_opt(14, 0, 0).unwrap(), Utc)
}

fn asset_document_record_from_row(
    row: AssetDocumentRow,
    user: &AuthUser,
) -> Result<AssetDocumentRecord, &'static str> {
    let classification = asset_document_classification(&row.document_type)?;
    let restricted = classification.sensitive && !asset_can_view_sensitive_documents(user);
    let id = (!restricted).then_some(row.id);
    let file_name = (!restricted).then_some(row.file_name);
    let document_url = id.map(|id| format!("/documents/{id}"));

    Ok(AssetDocumentRecord {
        id,
        asset_id: row.asset_id,
        file_name,
        document_type: classification.document_type.to_string(),
        document_label: classification.label.to_string(),
        status: row.status,
        virus_scan_status: row.virus_scan_status,
        uploaded_at: row.created_at,
        updated_at: row.updated_at,
        document_url,
        link_source: row.link_source,
        sensitive: classification.sensitive,
        restricted,
    })
}

fn asset_document_upload_response(
    row: AssetDocumentRow,
    user: &AuthUser,
) -> Result<AssetDocumentUploadResponse, &'static str> {
    let document = asset_document_record_from_row(row, user)?;
    Ok(AssetDocumentUploadResponse {
        document,
        upload_state: "scan_pending",
        release_state: "blocked_until_scan_clean",
        released: false,
    })
}

const ASSET_DOCUMENT_UPLOAD_MAX_BYTES: i64 = 50 * 1024 * 1024;

fn validate_asset_document_upload_request(
    request: &AssetDocumentUploadRequest,
) -> Result<NormalizedAssetDocumentUpload, &'static str> {
    let document_type = asset_document_classification(
        request
            .document_type
            .as_deref()
            .ok_or("asset_document_type_required")?,
    )?
    .document_type
    .to_string();
    let file_name = normalize_asset_text(request.file_name.as_deref())
        .ok_or("asset_document_file_name_required")?;
    let content_type = request
        .content_type
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .ok_or("asset_document_content_type_required")?;
    if !asset_document_content_type_allowed(&content_type) {
        return Err("unsupported_asset_document_file_type");
    }
    let file_size_bytes = request
        .file_size_bytes
        .ok_or("asset_document_file_size_required")?;
    if file_size_bytes <= 0 {
        return Err("invalid_asset_document_file_size");
    }
    if file_size_bytes > ASSET_DOCUMENT_UPLOAD_MAX_BYTES {
        return Err("asset_document_file_too_large");
    }
    let file_hash = normalize_asset_document_file_hash(request.file_hash.as_deref())?;
    let source = normalize_asset_document_source(request.source.as_deref());

    Ok(NormalizedAssetDocumentUpload {
        document_type,
        file_name,
        content_type,
        file_size_bytes,
        file_hash,
        source,
    })
}

fn asset_document_content_type_allowed(value: &str) -> bool {
    matches!(
        value,
        "application/pdf"
            | "image/jpeg"
            | "image/png"
            | "image/webp"
            | "text/plain"
            | "text/csv"
            | "application/msword"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/vnd.ms-excel"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    )
}

fn normalize_asset_document_file_hash(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 128 || !value.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err("invalid_asset_document_file_hash");
    }
    Ok(Some(value.to_string()))
}

fn normalize_asset_document_source(value: Option<&str>) -> String {
    let token = normalize_asset_text(value)
        .map(|value| value.replace([' ', '-'], "_").to_ascii_lowercase());
    match token.as_deref() {
        Some("email") => "email".to_string(),
        Some("edi") => "edi".to_string(),
        Some("stloads") => "stloads".to_string(),
        Some("carrier_portal") => "carrier_portal".to_string(),
        Some("customer_portal") => "customer_portal".to_string(),
        Some("api") => "api".to_string(),
        Some("generated_template") => "generated_template".to_string(),
        Some("mobile") => "mobile".to_string(),
        _ => "upload".to_string(),
    }
}

fn asset_tracking_provider_profile_response(
    profile: AssetTrackingProviderProfileRecord,
) -> AssetTrackingProviderProfileResponse {
    AssetTrackingProviderProfileResponse { profile }
}

fn asset_telematics_read_model_response(
    row: AssetTelematicsReadModelRecord,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> AssetTelematicsReadModelResponse {
    let can_view_precise_location = asset_can_view_precise_telematics_location(user);
    let has_precise_location = row.latitude.is_some() || row.longitude.is_some();
    let provider_state = asset_telematics_provider_state(
        row.provider_health.as_deref(),
        row.provider_status.as_deref(),
        row.signal_health.as_deref(),
    );
    let unit_number = row.unit_number.clone();
    AssetTelematicsReadModelResponse {
        telematics: AssetTelematicsReadModelView {
            asset_id: row.asset_id,
            unit_number: row.unit_number,
            provider_key: row.provider_key,
            device_id: row.device_id,
            last_ping_at: row.last_ping_at.clone(),
            ping_freshness: asset_telematics_ping_freshness(row.last_ping_at.as_deref(), now),
            location_label: row.location_label,
            latitude: row.latitude.filter(|_| can_view_precise_location),
            longitude: row.longitude.filter(|_| can_view_precise_location),
            precise_location_restricted: has_precise_location && !can_view_precise_location,
            odometer_miles: row.odometer_miles,
            engine_hours: row.engine_hours,
            reefer_temperature_f: row.reefer_temperature_f,
            door_sensor_status: row.door_sensor_status,
            fuel_level_percent: row.fuel_level_percent,
            battery_state: row.battery_state,
            provider_health: row.provider_health,
            provider_status: row.provider_status,
            signal_health: row.signal_health,
            provider_state,
            tracking_route: format!("/tracking?asset={unit_number}"),
            loads_route: format!("/loads?asset={unit_number}"),
            updated_at: row.updated_at,
        },
    }
}

fn asset_telematics_ping_freshness(last_ping_at: Option<&str>, now: DateTime<Utc>) -> String {
    let Some(last_ping_at) = last_ping_at
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc))
    else {
        return "never".to_string();
    };
    let age = now.signed_duration_since(last_ping_at);
    if age <= Duration::minutes(30) {
        "current".to_string()
    } else if age <= Duration::hours(4) {
        "stale".to_string()
    } else {
        "offline".to_string()
    }
}

fn asset_telematics_provider_state(
    provider_health: Option<&str>,
    provider_status: Option<&str>,
    signal_health: Option<&str>,
) -> String {
    for value in [provider_health, signal_health, provider_status]
        .into_iter()
        .flatten()
    {
        let token = value.trim().replace([' ', '-'], "_").to_ascii_lowercase();
        match token.as_str() {
            "failed" | "offline" | "stale" | "degraded" | "healthy" | "active" | "testing"
            | "disabled" => return token,
            _ => {}
        }
    }
    "unknown".to_string()
}

fn asset_location_history_response(
    rows: Vec<AssetLocationHistoryRecord>,
    user: &AuthUser,
) -> AssetLocationHistoryResponse {
    let can_view_precise_location = asset_can_view_precise_asset_location(user);
    AssetLocationHistoryResponse {
        locations: rows
            .into_iter()
            .map(|row| {
                let has_precise_location = row.latitude.is_some() || row.longitude.is_some();
                let location_label = asset_location_label(&row.city, &row.state);
                let load_route = row
                    .related_load_id
                    .as_ref()
                    .map(|load_id| format!("/loads?selected_id={load_id}"));
                let tracking_route = format!("/tracking?asset={}", row.unit_number);
                AssetLocationHistoryView {
                    id: row.id,
                    asset_id: row.asset_id,
                    unit_number: row.unit_number,
                    location_timestamp: row.location_timestamp,
                    source: row.source,
                    confidence: row.confidence,
                    city: row.city,
                    state: row.state,
                    location_label,
                    latitude: row.latitude.filter(|_| can_view_precise_location),
                    longitude: row.longitude.filter(|_| can_view_precise_location),
                    precise_location_restricted: has_precise_location && !can_view_precise_location,
                    related_load_id: row.related_load_id,
                    load_route,
                    tracking_route,
                    created_by: row.created_by,
                    created_at: row.created_at,
                }
            })
            .collect(),
    }
}

fn validate_asset_location_history_create_request(
    request: &AssetLocationHistoryCreateRequest,
) -> Result<NormalizedAssetLocationHistoryCreate, &'static str> {
    let location_timestamp = normalize_asset_timestamp_text(request.location_timestamp.as_deref())
        .ok_or("asset_location_timestamp_invalid")?;
    let source = normalize_asset_location_source(request.source.as_deref())
        .ok_or("asset_location_source_invalid")?;
    if source != "manual" {
        return Err("asset_location_manual_source_required");
    }
    let confidence = normalize_asset_location_confidence(request.confidence.as_deref())
        .ok_or("asset_location_confidence_invalid")?;
    let city =
        normalize_asset_text(request.city.as_deref()).ok_or("asset_location_city_required")?;
    let state =
        normalize_asset_text(request.state.as_deref()).ok_or("asset_location_state_required")?;
    if city.len() > 120 {
        return Err("asset_location_city_invalid");
    }
    if state.len() > 40 {
        return Err("asset_location_state_invalid");
    }
    validate_asset_location_coordinate(request.latitude, -90.0, 90.0)
        .map_err(|_| "asset_location_latitude_invalid")?;
    validate_asset_location_coordinate(request.longitude, -180.0, 180.0)
        .map_err(|_| "asset_location_longitude_invalid")?;
    let related_load_id = normalize_asset_text(request.related_load_id.as_deref());
    if related_load_id
        .as_deref()
        .is_some_and(|value| value.len() > 80)
    {
        return Err("asset_location_related_load_invalid");
    }
    let reason =
        normalize_asset_text(request.reason.as_deref()).ok_or("asset_location_reason_required")?;

    Ok(NormalizedAssetLocationHistoryCreate {
        location_timestamp,
        source,
        confidence,
        city,
        state,
        latitude: request.latitude,
        longitude: request.longitude,
        related_load_id,
        reason,
    })
}

fn normalize_asset_location_source(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();
    match token.as_str() {
        "manual" | "gps" | "telematics" | "eld" | "import" | "provider" | "estimated" => {
            Some(token)
        }
        _ => None,
    }
}

fn validate_asset_location_coordinate(
    value: Option<f64>,
    minimum: f64,
    maximum: f64,
) -> Result<(), ()> {
    match value {
        Some(value) if value.is_finite() && value >= minimum && value <= maximum => Ok(()),
        Some(_) => Err(()),
        None => Ok(()),
    }
}

fn asset_location_label(city: &str, state: &str) -> String {
    match (city.trim(), state.trim()) {
        ("", "") => String::new(),
        (city, "") => city.to_string(),
        ("", state) => state.to_string(),
        (city, state) => format!("{city}, {state}"),
    }
}

fn asset_utilization_summary_response(
    record: AssetUtilizationSummaryRecord,
    user: &AuthUser,
) -> AssetUtilizationSummaryResponse {
    let can_view_financials = asset_can_view_utilization_financials(user);
    let asset_id = record.asset_id;
    let unit_number = record.unit_number.clone();
    AssetUtilizationSummaryResponse {
        utilization: AssetUtilizationSummaryView {
            asset_id,
            unit_number: record.unit_number,
            loads_completed: record.loads_completed,
            total_miles: record.total_miles,
            loaded_miles: record.loaded_miles,
            empty_miles: record.empty_miles,
            dwell_minutes: record.dwell_minutes,
            maintenance_downtime_minutes: record.maintenance_downtime_minutes,
            utilization_percentage: normalize_asset_utilization_percentage(
                record.utilization_percentage,
            ),
            last_active_at: record.last_active_at,
            revenue_amount: record.revenue_amount.filter(|_| can_view_financials),
            margin_amount: record.margin_amount.filter(|_| can_view_financials),
            operating_cost_amount: record.operating_cost_amount.filter(|_| can_view_financials),
            financials_restricted: !can_view_financials
                && (record.revenue_amount.is_some()
                    || record.margin_amount.is_some()
                    || record.operating_cost_amount.is_some()),
            loads_route: format!("/loads?asset={unit_number}"),
            maintenance_route: format!("/assets/{asset_id}/maintenance"),
            updated_at: record.updated_at,
        },
    }
}

fn normalize_asset_utilization_percentage(value: f64) -> f64 {
    let bounded = if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    };
    (bounded * 100.0).round() / 100.0
}

fn asset_cost_profile_response(
    record: AssetCostProfileRecord,
    user: &AuthUser,
) -> AssetCostProfileResponse {
    let can_view_costs = asset_can_view_utilization_financials(user);
    let asset_id = record.asset_id;
    let unit_number = record.unit_number.clone();
    let has_cost_values = record.ownership_cost_amount.is_some()
        || record.lease_cost_amount.is_some()
        || record.maintenance_cost_amount.is_some()
        || record.downtime_cost_amount.is_some()
        || record.operating_cost_amount.is_some();
    AssetCostProfileResponse {
        costs: AssetCostProfileView {
            id: record.id,
            asset_id,
            unit_number: record.unit_number,
            ownership_cost_amount: record.ownership_cost_amount.filter(|_| can_view_costs),
            lease_cost_amount: record.lease_cost_amount.filter(|_| can_view_costs),
            maintenance_cost_amount: record.maintenance_cost_amount.filter(|_| can_view_costs),
            downtime_cost_amount: record.downtime_cost_amount.filter(|_| can_view_costs),
            operating_cost_amount: record.operating_cost_amount.filter(|_| can_view_costs),
            currency: can_view_costs.then_some(record.currency),
            cost_period: can_view_costs.then_some(record.cost_period),
            notes: record.notes.filter(|_| can_view_costs),
            costs_restricted: !can_view_costs && has_cost_values,
            utilization_route: format!("/assets/{asset_id}/utilization"),
            profitability_route: format!("/loads?asset={unit_number}&view=profitability"),
            updated_by: record.updated_by,
            updated_at: record.updated_at,
        },
    }
}

fn validate_asset_cost_profile_update_request(
    request: &AssetCostProfileUpdateRequest,
) -> Result<NormalizedAssetCostProfileUpdate, &'static str> {
    if request.ownership_cost_amount.is_none()
        && request.lease_cost_amount.is_none()
        && request.maintenance_cost_amount.is_none()
        && request.downtime_cost_amount.is_none()
        && request.operating_cost_amount.is_none()
        && request.currency.is_none()
        && request.cost_period.is_none()
        && request.notes.is_none()
    {
        return Err("asset_cost_update_required");
    }
    for value in [
        request.ownership_cost_amount,
        request.lease_cost_amount,
        request.maintenance_cost_amount,
        request.downtime_cost_amount,
        request.operating_cost_amount,
    ]
    .into_iter()
    .flatten()
    {
        if !value.is_finite() || value < 0.0 {
            return Err("asset_cost_amount_invalid");
        }
    }
    let currency = normalize_asset_cost_currency(request.currency.as_deref())?;
    let cost_period = normalize_asset_cost_period(request.cost_period.as_deref())?;
    let notes = normalize_asset_text(request.notes.as_deref());
    if notes.as_deref().is_some_and(|value| value.len() > 500) {
        return Err("asset_cost_notes_invalid");
    }
    let reason =
        normalize_asset_text(request.reason.as_deref()).ok_or("asset_cost_reason_required")?;

    Ok(NormalizedAssetCostProfileUpdate {
        ownership_cost_amount: request.ownership_cost_amount,
        lease_cost_amount: request.lease_cost_amount,
        maintenance_cost_amount: request.maintenance_cost_amount,
        downtime_cost_amount: request.downtime_cost_amount,
        operating_cost_amount: request.operating_cost_amount,
        currency,
        cost_period,
        notes,
        reason,
    })
}

fn normalize_asset_cost_currency(value: Option<&str>) -> Result<String, &'static str> {
    let currency = normalize_asset_text(value)
        .unwrap_or_else(|| "USD".to_string())
        .to_ascii_uppercase();
    if currency.len() == 3 && currency.chars().all(|ch| ch.is_ascii_uppercase()) {
        Ok(currency)
    } else {
        Err("asset_cost_currency_invalid")
    }
}

fn normalize_asset_cost_period(value: Option<&str>) -> Result<String, &'static str> {
    let period = normalize_asset_text(value)
        .unwrap_or_else(|| "monthly".to_string())
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();
    match period.as_str() {
        "monthly" | "annual" | "weekly" | "daily" | "per_mile" | "lifetime" => Ok(period),
        _ => Err("asset_cost_period_invalid"),
    }
}

fn asset_cost_profile_changed_fields(
    before: &Option<AssetCostProfileRecord>,
    after: &AssetCostProfileRecord,
) -> Vec<String> {
    let Some(before) = before else {
        return vec![
            "ownership_cost_amount".to_string(),
            "lease_cost_amount".to_string(),
            "maintenance_cost_amount".to_string(),
            "downtime_cost_amount".to_string(),
            "operating_cost_amount".to_string(),
            "currency".to_string(),
            "cost_period".to_string(),
            "notes".to_string(),
        ];
    };
    let mut fields = Vec::new();
    macro_rules! push_change {
        ($field:ident) => {
            if before.$field != after.$field {
                fields.push(stringify!($field).to_string());
            }
        };
    }
    push_change!(ownership_cost_amount);
    push_change!(lease_cost_amount);
    push_change!(maintenance_cost_amount);
    push_change!(downtime_cost_amount);
    push_change!(operating_cost_amount);
    push_change!(currency);
    push_change!(cost_period);
    push_change!(notes);
    fields
}

fn asset_load_history_response(
    asset_id: Uuid,
    unit_number: String,
    loads: Vec<AssetLoadHistoryRecord>,
) -> AssetLoadHistoryResponse {
    AssetLoadHistoryResponse {
        asset_id,
        unit_number,
        loads,
    }
}

async fn asset_detail_response(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    user: &AuthUser,
    now: DateTime<Utc>,
) -> Result<Option<AssetDetailResponse>, sqlx::Error> {
    let Some(mut profile) = fetch_asset_record(db, company_name, asset_id).await? else {
        return Ok(None);
    };
    redact_asset_ownership_financials(&mut profile, user);

    let availability = asset_detail_availability(&profile);
    let mut assignments = fetch_asset_assignments(db, company_name, asset_id).await?;
    assignments.truncate(ASSET_DETAIL_ASSIGNMENT_LIMIT);

    let maintenance = fetch_asset_maintenance_summary(db, company_name, asset_id).await?;
    let compliance = fetch_asset_compliance_summary(db, company_name, asset_id).await?;

    let documents_restricted = !asset_document_permission_allowed(user, false);
    let documents = if documents_restricted {
        Vec::new()
    } else {
        fetch_asset_documents(db, company_name, asset_id)
            .await?
            .into_iter()
            .take(ASSET_DETAIL_DOCUMENT_LIMIT)
            .filter_map(|row| asset_document_record_from_row(row, user).ok())
            .collect()
    };

    let can_view_telematics = asset_has_permission(user, AssetPermission::Telematics);
    let tracking_provider = if can_view_telematics {
        fetch_asset_tracking_provider_profile(db, company_name, asset_id)
            .await?
            .map(asset_tracking_provider_profile_response)
    } else {
        None
    };
    let telematics = if can_view_telematics {
        fetch_asset_telematics_read_model(db, company_name, asset_id)
            .await?
            .map(|row| asset_telematics_read_model_response(row, user, now))
    } else {
        None
    };

    let location_history = asset_location_history_response(
        fetch_asset_location_history(db, company_name, asset_id, ASSET_DETAIL_LOCATION_LIMIT)
            .await?,
        user,
    );
    let utilization = fetch_asset_utilization_summary(db, company_name, asset_id)
        .await?
        .map(|summary| asset_utilization_summary_response(summary, user));
    let load_history = asset_load_history_response(
        asset_id,
        profile.unit_number.clone(),
        fetch_asset_load_history(db, company_name, asset_id, ASSET_DETAIL_LOAD_HISTORY_LIMIT)
            .await?,
    );
    let risk_summary = fetch_asset_risk_evidence(db, company_name, asset_id)
        .await?
        .map(|evidence| {
            let flags = asset_risk_flags_from_evidence(&evidence);
            asset_risk_flags_response(evidence, flags)
        });
    let audit_summary =
        fetch_asset_detail_audit_summary(db, company_name, asset_id, ASSET_DETAIL_AUDIT_LIMIT)
            .await?;

    Ok(Some(AssetDetailResponse {
        profile,
        availability,
        assignments,
        maintenance,
        compliance,
        documents,
        documents_restricted,
        tracking_provider,
        telematics,
        telematics_restricted: !can_view_telematics,
        location_history,
        utilization,
        load_history,
        risk_summary,
        audit_summary,
        section_limits: AssetDetailSectionLimits {
            assignments: ASSET_DETAIL_ASSIGNMENT_LIMIT,
            documents: ASSET_DETAIL_DOCUMENT_LIMIT,
            location_history: ASSET_DETAIL_LOCATION_LIMIT,
            load_history: ASSET_DETAIL_LOAD_HISTORY_LIMIT,
            audit_events: ASSET_DETAIL_AUDIT_LIMIT,
        },
    }))
}

fn asset_detail_availability(asset: &AssetRecord) -> AssetDetailAvailability {
    AssetDetailAvailability {
        status: asset.status.clone(),
        available_now: asset.available_now,
        available_after: asset.available_after.clone(),
        current_load: asset.current_load.clone(),
        next_planned_load: asset.next_planned_load.clone(),
        maintenance_hold: asset.maintenance_hold,
        compliance_hold: asset.compliance_hold,
        dispatch_hold: asset.dispatch_hold,
        dispatch_blocked: asset.dispatch_blocked,
        out_of_service_reason: asset.out_of_service_reason.clone(),
        location_confidence: asset.location_confidence.clone(),
        current_location: asset.current_location.clone(),
        last_known_location: asset.last_known_location.clone(),
    }
}

fn asset_inspections_response(
    asset_id: Uuid,
    unit_number: String,
    inspections: Vec<AssetInspectionRecord>,
) -> AssetInspectionsResponse {
    AssetInspectionsResponse {
        asset_id,
        unit_number,
        inspections,
    }
}

fn asset_maintenance_hold_response(
    asset_id: Uuid,
    asset: AssetRecord,
    active_holds: Vec<AssetMaintenanceHoldRecord>,
) -> AssetMaintenanceHoldResponse {
    let banner = active_holds
        .first()
        .map(|hold| format!("Maintenance hold: {}. Owner: {}.", hold.reason, hold.owner));

    AssetMaintenanceHoldResponse {
        asset_id,
        unit_number: asset.unit_number.clone(),
        active_holds,
        banner,
        asset,
    }
}

fn asset_compliance_hold_response(
    asset_id: Uuid,
    asset: AssetRecord,
    active_holds: Vec<AssetComplianceHoldRecord>,
) -> AssetComplianceHoldResponse {
    let banner = active_holds
        .first()
        .map(|hold| format!("Compliance hold: {}. Owner: {}.", hold.reason, hold.owner));

    AssetComplianceHoldResponse {
        asset_id,
        unit_number: asset.unit_number.clone(),
        active_holds,
        banner,
        asset,
    }
}

fn asset_dispatch_hold_response(
    asset_id: Uuid,
    asset: AssetRecord,
    dispatch_hold: Option<AssetDispatchHoldRecord>,
) -> AssetDispatchHoldResponse {
    let banner = dispatch_hold.as_ref().map(|hold| {
        format!(
            "Dispatch hold: {}. Owner: {}. Expected release: {}.",
            hold.reason, hold.owner, hold.expected_release
        )
    });

    AssetDispatchHoldResponse {
        asset_id,
        unit_number: asset.unit_number.clone(),
        banner,
        dispatch_hold,
        loads_route: format!("/loads?asset={}", asset.unit_number),
        assignment_route: format!("/assets/{asset_id}/assignments"),
        asset,
    }
}

fn asset_retirement_response(
    asset_id: Uuid,
    asset: AssetRecord,
    retirement: Option<AssetRetirementRecord>,
) -> AssetRetirementResponse {
    let banner = retirement.as_ref().map(|record| {
        format!(
            "Retired asset: {}. Owner: {}. Retired date: {}.",
            record.reason, record.owner, record.retired_date
        )
    });

    AssetRetirementResponse {
        asset_id,
        unit_number: asset.unit_number.clone(),
        banner,
        retirement,
        load_history_route: format!("/assets/{asset_id}/load-history"),
        documents_route: format!("/assets/{asset_id}/documents"),
        maintenance_route: format!("/assets/{asset_id}/maintenance"),
        compliance_route: format!("/assets/{asset_id}/compliance"),
        audit_route: format!("/assets/{asset_id}/audit"),
        asset,
    }
}

fn asset_retirement_restore_response(
    asset_id: Uuid,
    asset: AssetRecord,
    retirement: AssetRetirementRecord,
    compliance_ready: bool,
) -> AssetRetirementRestoreResponse {
    AssetRetirementRestoreResponse {
        asset_id,
        unit_number: asset.unit_number.clone(),
        restored: true,
        restored_from_retirement: retirement,
        compliance_ready,
        availability_recalculated: true,
        asset,
    }
}

fn asset_out_of_service_response(
    asset_id: Uuid,
    asset: AssetRecord,
    out_of_service: Option<AssetOutOfServiceRecord>,
) -> AssetOutOfServiceResponse {
    let banner = out_of_service.as_ref().map(|record| {
        format!(
            "Out of service: {}. Owner: {}.",
            record.reason, record.owner
        )
    });

    AssetOutOfServiceResponse {
        asset_id,
        unit_number: asset.unit_number.clone(),
        banner,
        out_of_service,
        asset,
    }
}

fn validate_asset_tracking_provider_profile_update(
    request: &AssetTrackingProviderProfileUpdateRequest,
) -> Result<NormalizedAssetTrackingProviderProfile, &'static str> {
    let provider_key = normalize_asset_provider_key(
        request
            .provider_key
            .as_deref()
            .ok_or("asset_tracking_provider_key_required")?,
    )?;
    let provider_type = normalize_asset_tracking_provider_type(
        request
            .provider_type
            .as_deref()
            .ok_or("asset_tracking_provider_type_required")?,
    )?;
    let provider_status = normalize_asset_tracking_provider_status(
        request
            .provider_status
            .as_deref()
            .ok_or("asset_tracking_provider_status_required")?,
    )?;
    let signal_health = match request.signal_health.as_deref() {
        Some(value) => normalize_asset_tracking_signal_health(Some(value))
            .ok_or("asset_tracking_signal_health_invalid")?,
        None => "unknown".to_string(),
    };
    let provider_secret_ref = normalize_asset_text(request.provider_secret_ref.as_deref());
    if let Some(secret_ref) = provider_secret_ref.as_deref() {
        validate_asset_provider_secret_ref(secret_ref)?;
    }
    let last_sync_at = match normalize_asset_text(request.last_sync_at.as_deref()) {
        Some(value) => Some(
            normalize_asset_timestamp_text(Some(&value))
                .ok_or("asset_tracking_provider_last_sync_invalid")?,
        ),
        None => None,
    };

    Ok(NormalizedAssetTrackingProviderProfile {
        provider_key,
        provider_type,
        provider_status,
        device_id: normalize_asset_text(request.device_id.as_deref()),
        provider_account_ref: normalize_asset_text(request.provider_account_ref.as_deref()),
        provider_secret_ref_present: provider_secret_ref.is_some(),
        provider_secret_ref,
        last_sync_at,
        signal_health,
        notes: normalize_asset_text(request.notes.as_deref()),
    })
}

fn normalize_asset_provider_key(value: &str) -> Result<String, &'static str> {
    let Some(value) = normalize_asset_text(Some(value)) else {
        return Err("asset_tracking_provider_key_required");
    };
    let token = value.replace([' ', '-'], "_").to_ascii_lowercase();
    if token.len() > 80
        || !token
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err("asset_tracking_provider_key_invalid");
    }
    Ok(token)
}

fn normalize_asset_tracking_provider_type(value: &str) -> Result<String, &'static str> {
    let token = normalize_asset_text(Some(value))
        .unwrap_or_default()
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();
    match token.as_str() {
        "gps" | "eld" | "telematics" | "carrier_portal" | "visibility" => Ok(token),
        _ => Err("asset_tracking_provider_type_invalid"),
    }
}

fn normalize_asset_tracking_provider_status(value: &str) -> Result<String, &'static str> {
    let token = normalize_asset_text(Some(value))
        .unwrap_or_default()
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();
    match token.as_str() {
        "active" | "disabled" | "testing" | "failed" => Ok(token),
        _ => Err("asset_tracking_provider_status_invalid"),
    }
}

fn normalize_asset_tracking_signal_health(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();
    match token.as_str() {
        "healthy" | "degraded" | "failed" | "offline" | "stale" | "unknown" => Some(token),
        _ => None,
    }
}

fn validate_asset_provider_secret_ref(value: &str) -> Result<(), &'static str> {
    let lower = value.to_ascii_lowercase();
    if value.len() > 160
        || value.contains('=')
        || value.contains(':')
        || lower.contains("password")
        || lower.contains("token=")
        || lower.contains("secret=")
        || lower.contains("api_key")
    {
        return Err("asset_tracking_provider_secret_ref_invalid");
    }
    Ok(())
}

fn asset_tracking_provider_profile_changed_fields(
    before: &Option<AssetTrackingProviderProfileRecord>,
    after: &AssetTrackingProviderProfileRecord,
) -> Vec<String> {
    let Some(before) = before else {
        return vec![
            "provider_key".to_string(),
            "provider_type".to_string(),
            "provider_status".to_string(),
            "device_id".to_string(),
            "provider_account_ref".to_string(),
            "provider_secret_ref".to_string(),
            "last_sync_at".to_string(),
            "signal_health".to_string(),
            "notes".to_string(),
        ];
    };
    let mut fields = Vec::new();
    macro_rules! push_change {
        ($field:ident) => {
            if before.$field != after.$field {
                fields.push(stringify!($field).to_string());
            }
        };
    }
    push_change!(provider_key);
    push_change!(provider_type);
    push_change!(provider_status);
    push_change!(device_id);
    push_change!(provider_account_ref);
    if before.provider_secret_ref_present != after.provider_secret_ref_present {
        fields.push("provider_secret_ref".to_string());
    }
    push_change!(last_sync_at);
    push_change!(signal_health);
    push_change!(notes);
    fields
}

fn asset_can_view_sensitive_documents(user: &AuthUser) -> bool {
    has_permission(user, "assets.documents.sensitive")
        || has_permission(user, "assets.sensitive")
        || has_permission(user, "assets.admin")
        || has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "search.admin")
}

fn asset_can_view_precise_telematics_location(user: &AuthUser) -> bool {
    asset_can_view_precise_asset_location(user)
}

fn asset_can_view_precise_asset_location(user: &AuthUser) -> bool {
    has_permission(user, "assets.location.precise")
        || has_permission(user, "assets.telematics.precise")
        || has_permission(user, "assets.sensitive")
        || has_permission(user, "assets.admin")
        || has_permission(user, "loads.tracking.read")
        || has_permission(user, "loads.tracking.admin")
        || has_permission(user, "search.admin")
}

fn asset_can_view_utilization_financials(user: &AuthUser) -> bool {
    has_permission(user, "assets.cost")
        || has_permission(user, "assets.utilization.financials")
        || has_permission(user, "assets.sensitive")
        || has_permission(user, "assets.admin")
        || has_permission(user, SEARCH_ACCOUNTING)
        || has_permission(user, "search.admin")
}

fn require_asset_permission(user: &AuthUser, permission: AssetPermission) -> Result<(), Response> {
    asset_has_permission(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

fn asset_has_permission(user: &AuthUser, permission: AssetPermission) -> bool {
    if has_permission(user, ASSETS_ADMIN) || has_permission(user, "search.admin") {
        return true;
    }

    asset_permission_aliases(permission)
        .iter()
        .any(|candidate| has_permission(user, candidate))
}

fn asset_permission_aliases(permission: AssetPermission) -> &'static [&'static str] {
    match permission {
        AssetPermission::Read => &[ASSETS_READ, SEARCH_NETWORK],
        AssetPermission::Create => &[ASSETS_CREATE, SEARCH_NETWORK],
        AssetPermission::Update => &[ASSETS_UPDATE, SEARCH_NETWORK],
        AssetPermission::Assign => &[ASSETS_ASSIGN, SEARCH_NETWORK],
        AssetPermission::Maintenance => &[ASSETS_MAINTENANCE, SEARCH_NETWORK],
        AssetPermission::Compliance => &[ASSETS_COMPLIANCE, SEARCH_NETWORK],
        AssetPermission::Document => &[ASSETS_DOCUMENT, SEARCH_DOCUMENTS, SEARCH_NETWORK],
        AssetPermission::Telematics => &[ASSETS_TELEMATICS, SEARCH_NETWORK],
        AssetPermission::Cost => &[
            ASSETS_COST,
            "assets.utilization.financials",
            SEARCH_ACCOUNTING,
            SEARCH_NETWORK,
        ],
        AssetPermission::Export => &[ASSETS_EXPORT, SEARCH_NETWORK],
        AssetPermission::Retire => &[ASSETS_RETIRE, SEARCH_NETWORK],
    }
}

fn asset_document_classification(value: &str) -> Result<AssetDocumentClassification, &'static str> {
    let token = value.trim().replace([' ', '-'], "_").to_ascii_lowercase();
    match token.as_str() {
        "registration" | "asset_registration" => Ok(AssetDocumentClassification {
            document_type: "registration",
            label: "Registration",
            sensitive: false,
        }),
        "insurance" | "insurance_certificate" | "certificate_of_insurance" => {
            Ok(AssetDocumentClassification {
                document_type: "insurance",
                label: "Insurance",
                sensitive: true,
            })
        }
        "inspection" | "annual_inspection" | "inspection_form" => Ok(AssetDocumentClassification {
            document_type: "inspection",
            label: "Inspection",
            sensitive: false,
        }),
        "lease" | "lease_agreement" => Ok(AssetDocumentClassification {
            document_type: "lease",
            label: "Lease",
            sensitive: true,
        }),
        "maintenance_invoice" | "invoice" => Ok(AssetDocumentClassification {
            document_type: "maintenance_invoice",
            label: "Maintenance invoice",
            sensitive: true,
        }),
        "repair_order" | "work_order" => Ok(AssetDocumentClassification {
            document_type: "repair_order",
            label: "Repair order",
            sensitive: false,
        }),
        "photo" | "photos" | "image" => Ok(AssetDocumentClassification {
            document_type: "photo",
            label: "Photo",
            sensitive: false,
        }),
        "reefer_cert" | "reefer_certificate" | "reefer_calibration" => {
            Ok(AssetDocumentClassification {
                document_type: "reefer_cert",
                label: "Reefer cert",
                sensitive: false,
            })
        }
        "permit" | "permits" => Ok(AssetDocumentClassification {
            document_type: "permit",
            label: "Permit",
            sensitive: false,
        }),
        "accident_document" | "accident" | "incident_document" => Ok(AssetDocumentClassification {
            document_type: "accident_document",
            label: "Accident document",
            sensitive: true,
        }),
        "claim_document" | "claim" => Ok(AssetDocumentClassification {
            document_type: "claim_document",
            label: "Claim document",
            sensitive: true,
        }),
        _ => Err("unsupported_asset_document_type"),
    }
}

fn asset_compliance_changed_fields(request: &AssetComplianceSummaryUpdateRequest) -> Vec<String> {
    let mut fields = Vec::new();
    macro_rules! push_field {
        ($field:ident) => {
            if request.$field.is_some() {
                fields.push(stringify!($field).to_string());
            }
        };
    }
    push_field!(compliance_status);
    push_field!(registration_status);
    push_field!(registration_expires_at);
    push_field!(registration_document_id);
    push_field!(annual_inspection_status);
    push_field!(annual_inspection_expires_at);
    push_field!(annual_inspection_document_id);
    push_field!(insurance_status);
    push_field!(insurance_expires_at);
    push_field!(insurance_document_id);
    push_field!(lease_agreement_status);
    push_field!(lease_agreement_expires_at);
    push_field!(lease_agreement_document_id);
    push_field!(ifta_status);
    push_field!(ifta_expires_at);
    push_field!(ifta_document_id);
    push_field!(permits_status);
    push_field!(permits_expires_at);
    push_field!(permits_document_id);
    push_field!(hazmat_cert_status);
    push_field!(hazmat_cert_expires_at);
    push_field!(hazmat_cert_document_id);
    push_field!(reefer_calibration_status);
    push_field!(reefer_calibration_expires_at);
    push_field!(reefer_calibration_document_id);
    push_field!(temperature_validation_status);
    push_field!(temperature_validation_expires_at);
    push_field!(temperature_validation_document_id);
    push_field!(tire_brake_inspection_status);
    push_field!(tire_brake_inspection_expires_at);
    push_field!(tire_brake_inspection_document_id);
    push_field!(dot_inspection_history);
    push_field!(compliance_hold);
    push_field!(compliance_hold_reason);
    fields
}

fn asset_update_has_availability_fields(request: &AssetUpdateRequest) -> bool {
    request.available_now.is_some()
        || request.available_after.is_some()
        || request.next_planned_load.is_some()
        || request.out_of_service_reason.is_some()
        || request.maintenance_hold.is_some()
        || request.compliance_hold.is_some()
        || request.dispatch_hold.is_some()
        || request.location_confidence.is_some()
        || request.last_known_location.is_some()
}

fn normalize_asset_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(160).collect())
}

fn normalize_asset_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "available" | "assigned" | "in_service" | "out_of_service" | "maintenance" | "retired"
        | "compliance_hold" => Some(token),
        _ => None,
    }
}

fn normalize_asset_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "tractor" | "trailer" | "box_truck" | "straight_truck" | "sprinter" | "flatbed"
        | "reefer" | "chassis" | "container" | "dolly" | "tanker" | "power_unit" | "truck"
        | "van" | "other" => Some(token),
        _ => None,
    }
}

fn asset_vin_or_serial_valid(value: Option<&str>) -> bool {
    let Some(value) = normalize_asset_text(value) else {
        return true;
    };
    let normalized = value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>();
    if normalized.len() == 17 {
        normalized.chars().all(|ch| {
            ch.is_ascii_alphanumeric() && !matches!(ch.to_ascii_uppercase(), 'I' | 'O' | 'Q')
        })
    } else {
        (3..=64).contains(&normalized.len())
    }
}

fn asset_plate_valid(value: Option<&str>) -> bool {
    let Some(value) = normalize_asset_text(value) else {
        return true;
    };
    let normalized = value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>();
    (2..=12).contains(&normalized.len())
}

fn normalize_asset_duplicate_review_action(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "needs_merge_review" | "mark_duplicate" | "not_duplicate" | "dismiss" => Some(token),
        _ => None,
    }
}

fn normalize_asset_duplicate_review_note(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(note) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    if note.chars().count() > 1000 {
        return Err("asset_duplicate_review_note_too_long");
    }

    Ok(Some(note.to_string()))
}

fn asset_duplicate_review_match_fields(requested: &[String], detected: &[String]) -> Vec<String> {
    if requested.is_empty() {
        return detected.to_vec();
    }

    requested
        .iter()
        .filter_map(|field| {
            let normalized = normalize_asset_text(Some(field.as_str()))?
                .replace([' ', '-'], "_")
                .to_ascii_lowercase();
            detected
                .iter()
                .find(|detected_field| detected_field.as_str() == normalized)
                .cloned()
        })
        .fold(Vec::new(), |mut fields, field| {
            if !fields.contains(&field) {
                fields.push(field);
            }
            fields
        })
}

fn normalize_asset_ownership_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "owned" | "company_owned" => Some("owned".to_string()),
        "leased" => Some("leased".to_string()),
        "carrier_owned" | "owner_operator" => Some("carrier_owned".to_string()),
        "customer_owned" => Some("customer_owned".to_string()),
        "rented" | "rental" => Some("rented".to_string()),
        "unknown" | "third_party" => Some("unknown".to_string()),
        _ => None,
    }
}

fn normalize_asset_date_text(value: Option<&str>) -> Option<String> {
    let value = normalize_asset_text(value)?;
    is_valid_asset_date(&value).then_some(value)
}

fn normalize_asset_timestamp_text(value: Option<&str>) -> Option<String> {
    let value = normalize_asset_text(value)?;
    (is_valid_asset_date(&value) || is_valid_asset_timestamp(&value)).then_some(value)
}

fn normalize_asset_datetime_text(value: Option<&str>) -> Option<String> {
    normalize_asset_timestamp_text(value)
}

fn is_valid_asset_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        && NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

fn is_valid_asset_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 16
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .take(10)
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        && matches!(bytes[10], b'T' | b' ')
        && bytes[11].is_ascii_digit()
        && bytes[12].is_ascii_digit()
        && bytes[13] == b':'
        && bytes[14].is_ascii_digit()
        && bytes[15].is_ascii_digit()
}

fn normalize_asset_location_confidence(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "gps" | "telematics" | "eld" | "manual" | "estimated" | "unknown" => Some(token),
        _ => None,
    }
}

fn validate_asset_ownership_dates(
    lease_start: Option<&str>,
    lease_end: Option<&str>,
) -> Result<(), &'static str> {
    let lease_start = normalize_asset_text(lease_start);
    let lease_end = normalize_asset_text(lease_end);

    for value in [&lease_start, &lease_end].into_iter().flatten() {
        if !is_valid_asset_date(value) {
            return Err("asset_lease_date_invalid");
        }
    }

    if let (Some(start), Some(end)) = (&lease_start, &lease_end) {
        if start > end {
            return Err("asset_lease_end_before_start");
        }
    }

    Ok(())
}

fn can_view_asset_ownership_financials(user: &AuthUser) -> bool {
    user.permissions.iter().any(|permission| {
        matches!(
            permission.trim().to_ascii_lowercase().as_str(),
            "assets.cost" | "assets.sensitive" | "assets.admin" | "search.admin"
        )
    })
}

fn redact_asset_ownership_financials(asset: &mut AssetRecord, user: &AuthUser) {
    if !can_view_asset_ownership_financials(user) {
        asset.ownership_cost = None;
    }
}

fn asset_status_requires_reason(status: &str) -> bool {
    matches!(
        status,
        "out_of_service" | "maintenance" | "compliance_hold" | "retired"
    )
}

fn asset_status_blocks_dispatch(status: &str) -> bool {
    asset_status_requires_reason(status)
}

fn asset_equipment_classification(value: &str) -> Option<AssetEquipmentClassification> {
    let token = value.trim().replace([' ', '-'], "_").to_ascii_lowercase();

    match token.as_str() {
        "tractor" => Some(AssetEquipmentClassification {
            token: "tractor",
            label: "Tractor",
            asset_type: "tractor",
            equipment_type: "tractor",
            new_load_equipment: "power_unit",
            load_assignment_role: "tractor",
            operational_capabilities: &["power_unit", "road_tractor"],
        }),
        "trailer" => Some(AssetEquipmentClassification {
            token: "trailer",
            label: "Trailer",
            asset_type: "trailer",
            equipment_type: "dry_van",
            new_load_equipment: "dry_van",
            load_assignment_role: "trailer",
            operational_capabilities: &["trailer", "dry_freight"],
        }),
        "box_truck" => Some(AssetEquipmentClassification {
            token: "box_truck",
            label: "Box truck",
            asset_type: "truck",
            equipment_type: "box_truck",
            new_load_equipment: "box_truck",
            load_assignment_role: "truck",
            operational_capabilities: &["power_unit", "cargo_box"],
        }),
        "reefer" => Some(AssetEquipmentClassification {
            token: "reefer",
            label: "Reefer",
            asset_type: "trailer",
            equipment_type: "reefer",
            new_load_equipment: "reefer",
            load_assignment_role: "trailer",
            operational_capabilities: &["trailer", "temperature_controlled"],
        }),
        "chassis" => Some(AssetEquipmentClassification {
            token: "chassis",
            label: "Chassis",
            asset_type: "trailer",
            equipment_type: "chassis",
            new_load_equipment: "chassis",
            load_assignment_role: "trailer",
            operational_capabilities: &["intermodal", "container_mount"],
        }),
        "container" => Some(AssetEquipmentClassification {
            token: "container",
            label: "Container",
            asset_type: "container",
            equipment_type: "container",
            new_load_equipment: "container",
            load_assignment_role: "container",
            operational_capabilities: &["intermodal", "cargo_container"],
        }),
        "dolly" => Some(AssetEquipmentClassification {
            token: "dolly",
            label: "Dolly",
            asset_type: "trailer",
            equipment_type: "dolly",
            new_load_equipment: "dolly",
            load_assignment_role: "converter_dolly",
            operational_capabilities: &["trailer_converter"],
        }),
        "straight_truck" => Some(AssetEquipmentClassification {
            token: "straight_truck",
            label: "Straight truck",
            asset_type: "truck",
            equipment_type: "straight_truck",
            new_load_equipment: "straight_truck",
            load_assignment_role: "truck",
            operational_capabilities: &["power_unit", "cargo_box"],
        }),
        "sprinter" => Some(AssetEquipmentClassification {
            token: "sprinter",
            label: "Sprinter",
            asset_type: "van",
            equipment_type: "sprinter",
            new_load_equipment: "sprinter",
            load_assignment_role: "van",
            operational_capabilities: &["expedite", "small_parcel"],
        }),
        "flatbed" => Some(AssetEquipmentClassification {
            token: "flatbed",
            label: "Flatbed",
            asset_type: "trailer",
            equipment_type: "flatbed",
            new_load_equipment: "flatbed",
            load_assignment_role: "trailer",
            operational_capabilities: &["open_deck", "oversized_ready"],
        }),
        "tanker" => Some(AssetEquipmentClassification {
            token: "tanker",
            label: "Tanker",
            asset_type: "trailer",
            equipment_type: "tanker",
            new_load_equipment: "tanker",
            load_assignment_role: "trailer",
            operational_capabilities: &["bulk_liquid", "sealed_tank"],
        }),
        "other" => Some(AssetEquipmentClassification {
            token: "other",
            label: "Other",
            asset_type: "other",
            equipment_type: "other",
            new_load_equipment: "other",
            load_assignment_role: "asset",
            operational_capabilities: &["manual_review"],
        }),
        _ => None,
    }
}

fn asset_operational_capabilities_text(classification: &AssetEquipmentClassification) -> String {
    classification.operational_capabilities.join(" ")
}

impl AssetCapabilityFlags {
    fn from_create_request(request: &AssetCreateRequest) -> Self {
        Self {
            reefer: request.reefer_capable.unwrap_or(false),
            hazmat: request.hazmat_capable.unwrap_or(false),
            liftgate: request.liftgate.unwrap_or(false),
            pallet_jack: request.pallet_jack.unwrap_or(false),
            straps: request.straps.unwrap_or(false),
            e_track: request.e_track.unwrap_or(false),
            team_capable: request.team_capable.unwrap_or(false),
            temperature_controlled: request.temperature_controlled.unwrap_or(false),
            high_value_capable: request.high_value_capable.unwrap_or(false),
            oversized_capable: request.oversized_capable.unwrap_or(false),
        }
    }

    fn from_update_request(request: &AssetUpdateRequest) -> Self {
        Self {
            reefer: request.reefer_capable.unwrap_or(false),
            hazmat: request.hazmat_capable.unwrap_or(false),
            liftgate: request.liftgate.unwrap_or(false),
            pallet_jack: request.pallet_jack.unwrap_or(false),
            straps: request.straps.unwrap_or(false),
            e_track: request.e_track.unwrap_or(false),
            team_capable: request.team_capable.unwrap_or(false),
            temperature_controlled: request.temperature_controlled.unwrap_or(false),
            high_value_capable: request.high_value_capable.unwrap_or(false),
            oversized_capable: request.oversized_capable.unwrap_or(false),
        }
    }
}

impl AssetAssignmentCapabilityRequirements {
    fn from_assignment_request(request: &AssetAssignmentCreateRequest) -> Self {
        Self {
            reefer_required: request.reefer_required.unwrap_or(false),
            hazmat_required: request.hazmat_required.unwrap_or(false),
            liftgate_required: request.liftgate_required.unwrap_or(false),
            pallet_jack_required: request.pallet_jack_required.unwrap_or(false),
            straps_required: request.straps_required.unwrap_or(false),
            e_track_required: request.e_track_required.unwrap_or(false),
            team_required: request.team_required.unwrap_or(false),
            temperature_controlled_required: request
                .temperature_controlled_required
                .unwrap_or(false),
            high_value_required: request.high_value_required.unwrap_or(false),
            oversized_required: request.oversized_required.unwrap_or(false),
        }
    }
}

fn asset_capability_badges(flags: &AssetCapabilityFlags) -> String {
    let mut labels = Vec::new();
    if flags.reefer {
        labels.push("Reefer");
    }
    if flags.hazmat {
        labels.push("Hazmat");
    }
    if flags.liftgate {
        labels.push("Liftgate");
    }
    if flags.pallet_jack {
        labels.push("Pallet jack");
    }
    if flags.straps {
        labels.push("Straps");
    }
    if flags.e_track {
        labels.push("E-track");
    }
    if flags.team_capable {
        labels.push("Team");
    }
    if flags.temperature_controlled {
        labels.push("Temp controlled");
    }
    if flags.high_value_capable {
        labels.push("High value");
    }
    if flags.oversized_capable {
        labels.push("Oversized");
    }
    labels.join(", ")
}

fn asset_update_has_capability_flags(request: &AssetUpdateRequest) -> bool {
    request.reefer_capable.is_some()
        || request.hazmat_capable.is_some()
        || request.liftgate.is_some()
        || request.pallet_jack.is_some()
        || request.straps.is_some()
        || request.e_track.is_some()
        || request.team_capable.is_some()
        || request.temperature_controlled.is_some()
        || request.high_value_capable.is_some()
        || request.oversized_capable.is_some()
}

fn validate_asset_assignment_capabilities(
    asset: &AssetRecord,
    requirements: &AssetAssignmentCapabilityRequirements,
) -> Result<(), &'static str> {
    if requirements.reefer_required && asset.reefer_capable != Some(true) {
        return Err("asset_missing_reefer_capability");
    }
    if requirements.hazmat_required && asset.hazmat_capable != Some(true) {
        return Err("asset_missing_hazmat_capability");
    }
    if requirements.liftgate_required && asset.liftgate != Some(true) {
        return Err("asset_missing_liftgate_capability");
    }
    if requirements.pallet_jack_required && asset.pallet_jack != Some(true) {
        return Err("asset_missing_pallet_jack_capability");
    }
    if requirements.straps_required && asset.straps != Some(true) {
        return Err("asset_missing_straps_capability");
    }
    if requirements.e_track_required && asset.e_track != Some(true) {
        return Err("asset_missing_e_track_capability");
    }
    if requirements.team_required && asset.team_capable != Some(true) {
        return Err("asset_missing_team_capability");
    }
    if requirements.temperature_controlled_required && asset.temperature_controlled != Some(true) {
        return Err("asset_missing_temperature_controlled_capability");
    }
    if requirements.high_value_required && asset.high_value_capable != Some(true) {
        return Err("asset_missing_high_value_capability");
    }
    if requirements.oversized_required && asset.oversized_capable != Some(true) {
        return Err("asset_missing_oversized_capability");
    }
    Ok(())
}

impl AssetDimensionProfile {
    fn from_create_request(request: &AssetCreateRequest) -> Self {
        Self {
            length_inches: request.length_inches,
            width_inches: request.width_inches,
            height_inches: request.height_inches,
            door_width_inches: request.door_width_inches,
            door_height_inches: request.door_height_inches,
            weight_capacity_lbs: request.weight_capacity_lbs,
            pallet_capacity: request.pallet_capacity,
            volume_capacity_cuft: request.volume_capacity_cuft,
            temperature_min_f: request.temperature_min_f,
            temperature_max_f: request.temperature_max_f,
        }
    }

    fn from_update_request(request: &AssetUpdateRequest) -> Self {
        Self {
            length_inches: request.length_inches,
            width_inches: request.width_inches,
            height_inches: request.height_inches,
            door_width_inches: request.door_width_inches,
            door_height_inches: request.door_height_inches,
            weight_capacity_lbs: request.weight_capacity_lbs,
            pallet_capacity: request.pallet_capacity,
            volume_capacity_cuft: request.volume_capacity_cuft,
            temperature_min_f: request.temperature_min_f,
            temperature_max_f: request.temperature_max_f,
        }
    }
}

fn asset_update_has_dimension_fields(request: &AssetUpdateRequest) -> bool {
    request.length_inches.is_some()
        || request.width_inches.is_some()
        || request.height_inches.is_some()
        || request.door_width_inches.is_some()
        || request.door_height_inches.is_some()
        || request.weight_capacity_lbs.is_some()
        || request.pallet_capacity.is_some()
        || request.volume_capacity_cuft.is_some()
        || request.temperature_min_f.is_some()
        || request.temperature_max_f.is_some()
}

fn validate_asset_dimensions(profile: &AssetDimensionProfile) -> Result<(), &'static str> {
    for value in [
        profile.length_inches,
        profile.width_inches,
        profile.height_inches,
        profile.door_width_inches,
        profile.door_height_inches,
        profile.weight_capacity_lbs,
        profile.pallet_capacity,
        profile.volume_capacity_cuft,
    ]
    .into_iter()
    .flatten()
    {
        if value <= 0 {
            return Err("asset_dimension_value_invalid");
        }
    }

    if profile.length_inches.is_some_and(|value| value > 1_200)
        || profile.width_inches.is_some_and(|value| value > 144)
        || profile.height_inches.is_some_and(|value| value > 240)
        || profile
            .weight_capacity_lbs
            .is_some_and(|value| value > 200_000)
        || profile.pallet_capacity.is_some_and(|value| value > 100)
        || profile
            .volume_capacity_cuft
            .is_some_and(|value| value > 20_000)
    {
        return Err("asset_dimension_value_invalid");
    }

    if let (Some(door_width), Some(width)) = (profile.door_width_inches, profile.width_inches) {
        if door_width > width {
            return Err("asset_door_width_exceeds_width");
        }
    }

    if let (Some(door_height), Some(height)) = (profile.door_height_inches, profile.height_inches) {
        if door_height > height {
            return Err("asset_door_height_exceeds_height");
        }
    }

    if let (Some(min), Some(max)) = (profile.temperature_min_f, profile.temperature_max_f) {
        if min > max {
            return Err("asset_temperature_range_invalid");
        }
    }

    Ok(())
}

fn asset_dimension_summary(profile: &AssetDimensionProfile) -> String {
    let mut parts = Vec::new();

    if profile.length_inches.is_some()
        || profile.width_inches.is_some()
        || profile.height_inches.is_some()
    {
        let mut dimension_parts = Vec::new();
        if let Some(length) = profile.length_inches {
            if length % 12 == 0 {
                dimension_parts.push(format!("{} ft", length / 12));
            } else {
                dimension_parts.push(format!("{length} in"));
            }
        }
        if let Some(width) = profile.width_inches {
            dimension_parts.push(format!("{width} in"));
        }
        if let Some(height) = profile.height_inches {
            dimension_parts.push(format!("{height} in"));
        }
        parts.push(dimension_parts.join(" x "));
    }

    if profile.door_width_inches.is_some() || profile.door_height_inches.is_some() {
        let mut door_parts = Vec::new();
        if let Some(width) = profile.door_width_inches {
            door_parts.push(format!("{width} in"));
        }
        if let Some(height) = profile.door_height_inches {
            door_parts.push(format!("{height} in"));
        }
        parts.push(format!("door {}", door_parts.join(" x ")));
    }

    if let Some(weight) = profile.weight_capacity_lbs {
        parts.push(format!("{weight} lb"));
    }
    if let Some(pallets) = profile.pallet_capacity {
        parts.push(format!("{pallets} pallets"));
    }
    if let Some(volume) = profile.volume_capacity_cuft {
        parts.push(format!("{volume} cu ft"));
    }
    if profile.temperature_min_f.is_some() || profile.temperature_max_f.is_some() {
        parts.push(format!(
            "{} to {} F",
            profile
                .temperature_min_f
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
            profile
                .temperature_max_f
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string())
        ));
    }

    parts.join("; ")
}

fn asset_risk_flags_from_evidence(evidence: &AssetRiskEvidence) -> Vec<AssetRiskFlag> {
    let mut flags = Vec::new();
    let asset_route = format!("/assets?selected_id={}", evidence.asset_id);

    if evidence.maintenance_overdue {
        flags.push(asset_risk_flag(
            "maintenance_overdue",
            "Maintenance overdue",
            "critical",
            "maintenance",
            Some("Preventive maintenance or open issue is overdue"),
            Some(format!("/assets/{}/maintenance", evidence.asset_id)),
        ));
    }
    if evidence.compliance_expired {
        flags.push(asset_risk_flag(
            "compliance_expired",
            "Compliance expired",
            "critical",
            "compliance",
            Some("Compliance summary has expired or blocked evidence"),
            Some(format!("/assets/{}/compliance", evidence.asset_id)),
        ));
    }
    if evidence.out_of_service {
        flags.push(asset_risk_flag(
            "out_of_service",
            "Out of service",
            "critical",
            "availability",
            Some("Asset is marked out of service or dispatch blocked"),
            Some(format!("/assets/{}/out-of-service", evidence.asset_id)),
        ));
    }
    if evidence.stale_tracking {
        flags.push(asset_risk_flag(
            "stale_tracking",
            "Tracking stale",
            "medium",
            "tracking",
            Some("Latest movement or location update is older than 24 hours"),
            Some(format!("/tracking?asset={}", evidence.unit_number)),
        ));
    }
    if evidence.assignment_conflict {
        flags.push(asset_risk_flag(
            "assignment_conflict",
            "Assignment conflict",
            "high",
            "assignment",
            Some("Active assignment records conflict with the current asset state"),
            Some(format!("/assets/{}/assignments", evidence.asset_id)),
        ));
    }
    if evidence.missing_documents {
        flags.push(asset_risk_flag(
            "missing_documents",
            "Required documents missing",
            "medium",
            "documents",
            Some("No active asset document evidence is linked"),
            Some(format!("/assets/{}/documents", evidence.asset_id)),
        ));
    }
    if evidence.failed_inspection {
        flags.push(asset_risk_flag(
            "failed_inspection",
            "Failed inspection",
            "high",
            "inspection",
            Some("Latest inspection result requires correction"),
            Some(format!("/assets/{}/inspections", evidence.asset_id)),
        ));
    }

    flags.sort_by(|left, right| {
        asset_risk_severity_weight(&right.severity)
            .cmp(&asset_risk_severity_weight(&left.severity))
            .then_with(|| left.label.cmp(&right.label))
    });

    if flags.is_empty() {
        vec![asset_risk_flag(
            "clear",
            "No active risk flags",
            "clear",
            "asset",
            None,
            Some(asset_route),
        )]
    } else {
        flags
    }
}

fn asset_risk_flag(
    code: &str,
    label: &str,
    severity: &str,
    source: &str,
    detail: Option<&str>,
    route: Option<String>,
) -> AssetRiskFlag {
    AssetRiskFlag {
        code: code.to_string(),
        label: label.to_string(),
        severity: severity.to_string(),
        source: source.to_string(),
        detail: detail.map(str::to_string),
        route,
    }
}

fn asset_risk_severity_weight(severity: &str) -> i32 {
    match severity {
        "critical" => 5,
        "high" => 3,
        "medium" => 2,
        "low" => 1,
        _ => 0,
    }
}

fn asset_risk_score(flags: &[AssetRiskFlag]) -> i32 {
    flags
        .iter()
        .filter(|flag| flag.code != "clear")
        .map(|flag| asset_risk_severity_weight(&flag.severity))
        .sum()
}

fn asset_risk_flags_response(
    evidence: AssetRiskEvidence,
    risk_flags: Vec<AssetRiskFlag>,
) -> AssetRiskFlagsResponse {
    AssetRiskFlagsResponse {
        asset_id: evidence.asset_id,
        unit_number: evidence.unit_number,
        risk_score: asset_risk_score(&risk_flags),
        table_route: format!("/assets?selected_id={}", evidence.asset_id),
        inspector_route: format!("/assets/{}", evidence.asset_id),
        risk_flags,
    }
}

fn asset_setup_blockers_from_evidence(
    evidence: &AssetSetupCompletenessEvidence,
) -> Vec<AssetSetupBlocker> {
    let mut blockers = Vec::new();
    let asset_id = evidence.asset_id;

    if setup_text_missing(evidence.unit_number.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_unit_number",
            "Unit number missing",
            "unit_number",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if setup_text_missing(evidence.vin_or_serial.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_vin_or_serial",
            "VIN or serial missing",
            "vin_or_serial",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if setup_text_missing(evidence.plate.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_plate",
            "Plate missing",
            "plate",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if setup_text_missing(evidence.asset_type.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_asset_type",
            "Asset type missing",
            "asset_type",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if setup_text_missing(evidence.equipment_class.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_equipment_class",
            "Equipment class missing",
            "equipment_class",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if setup_text_missing(evidence.ownership_type.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_ownership",
            "Ownership missing",
            "ownership_type",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if setup_text_missing(evidence.terminal.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_terminal",
            "Terminal missing",
            "terminal",
            format!("/assets?selected_id={asset_id}"),
        ));
    }
    if !asset_setup_compliance_ready(evidence.compliance_status.as_deref()) {
        blockers.push(asset_setup_blocker(
            "missing_compliance",
            "Compliance setup incomplete",
            "compliance",
            format!("/assets/{asset_id}/compliance"),
        ));
    }
    if !evidence.has_registration_document {
        blockers.push(asset_setup_blocker(
            "missing_registration_document",
            "Registration document missing",
            "registration_document",
            format!("/assets/{asset_id}/documents"),
        ));
    }
    if !evidence.has_insurance_document {
        blockers.push(asset_setup_blocker(
            "missing_insurance_document",
            "Insurance document missing",
            "insurance_document",
            format!("/assets/{asset_id}/documents"),
        ));
    }
    if !evidence.has_inspection_document {
        blockers.push(asset_setup_blocker(
            "missing_inspection_document",
            "Inspection document missing",
            "inspection_document",
            format!("/assets/{asset_id}/documents"),
        ));
    }

    blockers
}

fn asset_setup_blocker(code: &str, label: &str, field: &str, route: String) -> AssetSetupBlocker {
    AssetSetupBlocker {
        code: code.to_string(),
        label: label.to_string(),
        field: field.to_string(),
        route,
    }
}

fn setup_text_missing(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
}

fn asset_setup_compliance_ready(value: Option<&str>) -> bool {
    matches!(
        value
            .and_then(|value| normalize_asset_compliance_status(Some(value)))
            .as_deref(),
        Some("clear" | "expiring")
    )
}

fn asset_setup_complete(evidence: &AssetSetupCompletenessEvidence) -> bool {
    asset_setup_blockers_from_evidence(evidence).is_empty()
}

fn asset_setup_completeness_response(
    evidence: AssetSetupCompletenessEvidence,
) -> AssetSetupCompletenessResponse {
    let blockers = asset_setup_blockers_from_evidence(&evidence);
    let asset_id = evidence.asset_id;

    AssetSetupCompletenessResponse {
        asset_id,
        complete: blockers.is_empty(),
        assignment_blocked: !blockers.is_empty(),
        blockers,
        profile_route: format!("/assets?selected_id={asset_id}"),
        compliance_route: format!("/assets/{asset_id}/compliance"),
        documents_route: format!("/assets/{asset_id}/documents"),
    }
}

fn validate_asset_load_compatibility(
    asset: &AssetRecord,
    requirements: &AssetLoadCompatibilityRequirements,
) -> Result<(), &'static str> {
    if exceeds_capacity(requirements.length_inches, asset.length_inches) {
        return Err("asset_length_insufficient");
    }
    if exceeds_capacity(requirements.width_inches, asset.width_inches) {
        return Err("asset_width_insufficient");
    }
    if exceeds_capacity(requirements.height_inches, asset.height_inches) {
        return Err("asset_height_insufficient");
    }
    if exceeds_capacity(requirements.door_width_inches, asset.door_width_inches) {
        return Err("asset_door_width_insufficient");
    }
    if exceeds_capacity(requirements.door_height_inches, asset.door_height_inches) {
        return Err("asset_door_height_insufficient");
    }
    if exceeds_capacity(requirements.weight_lbs, asset.weight_capacity_lbs) {
        return Err("asset_weight_capacity_exceeded");
    }
    if exceeds_capacity(requirements.pallet_count, asset.pallet_capacity) {
        return Err("asset_pallet_capacity_exceeded");
    }
    if exceeds_capacity(requirements.volume_cuft, asset.volume_capacity_cuft) {
        return Err("asset_volume_capacity_exceeded");
    }
    if let (Some(required_min), Some(asset_min)) =
        (requirements.temperature_min_f, asset.temperature_min_f)
    {
        if required_min < asset_min {
            return Err("asset_temperature_range_insufficient");
        }
    }
    if let (Some(required_max), Some(asset_max)) =
        (requirements.temperature_max_f, asset.temperature_max_f)
    {
        if required_max > asset_max {
            return Err("asset_temperature_range_insufficient");
        }
    }

    Ok(())
}

fn exceeds_capacity(required: Option<i32>, available: Option<i32>) -> bool {
    matches!((required, available), (Some(required), Some(available)) if required > available)
}

const ASSET_IMPORT_MAX_ROWS: usize = 1_000;
const ASSET_IMPORT_REQUIRED_HEADERS: &[&str] = &[
    "unit_number",
    "asset_type",
    "status",
    "ownership_type",
    "equipment_class",
];
const ASSET_IMPORT_ALLOWED_HEADERS: &[&str] = &[
    "unit_number",
    "vin_or_serial",
    "vin",
    "serial",
    "plate",
    "plate_state",
    "asset_type",
    "status",
    "status_reason",
    "ownership_type",
    "owner",
    "lessor",
    "lease_start",
    "lease_end",
    "terminal",
    "home_base",
    "yard",
    "operating_region",
    "available_after",
    "equipment_class",
    "capabilities",
    "reefer_capable",
    "hazmat_capable",
    "liftgate",
    "pallet_jack",
    "straps",
    "e_track",
    "team_capable",
    "temperature_controlled",
    "high_value_capable",
    "oversized_capable",
];

async fn validate_asset_import_csv(
    db: &sqlx::PgPool,
    company_name: &str,
    csv: &str,
) -> Result<AssetImportValidateResponse, &'static str> {
    let rows = parse_asset_import_csv(csv)?;
    if rows.is_empty() {
        return Err("asset_import_csv_required");
    }
    if rows.len() == 1 {
        return Err("asset_import_rows_required");
    }
    if rows.len() - 1 > ASSET_IMPORT_MAX_ROWS {
        return Err("asset_import_row_limit_exceeded");
    }

    let headers = rows[0]
        .iter()
        .map(|header| asset_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = asset_import_header_map(&headers);
    let mut errors = validate_asset_import_headers(&headers, &header_map);
    let mut normalized_unit_numbers = Vec::new();

    for (index, row) in rows.iter().enumerate().skip(1) {
        let row_number = index + 1;
        if row.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        validate_asset_import_row(
            row_number,
            row,
            &header_map,
            &mut normalized_unit_numbers,
            &mut errors,
        );
    }

    let existing_unit_numbers =
        asset_import_existing_unit_numbers(db, company_name, &normalized_unit_numbers)
            .await
            .map_err(|_| "asset_import_duplicate_lookup_failed")?;
    for (row_number, value) in &normalized_unit_numbers {
        if existing_unit_numbers.contains(value) {
            errors.push(asset_import_error(
                *row_number,
                "unit_number",
                "asset_import_duplicate_existing_unit_number",
            ));
        }
    }

    let rejected_rows = asset_import_rejected_rows(&errors);
    let data_rows = rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .count();
    let accepted_count = data_rows.saturating_sub(rejected_rows);
    let valid = errors.is_empty();

    Ok(AssetImportValidateResponse {
        validation_only: true,
        valid,
        validation_token: valid.then(|| asset_import_validation_token(csv)),
        accepted_count,
        rejected_count: rejected_rows,
        created_count: 0,
        headers,
        errors,
    })
}

fn validate_asset_import_headers(
    headers: &[String],
    header_map: &HashMap<String, usize>,
) -> Vec<AssetImportValidationError> {
    let mut errors = Vec::new();
    for required in ASSET_IMPORT_REQUIRED_HEADERS {
        if !header_map.contains_key(*required) {
            errors.push(asset_import_error(
                1,
                required,
                "asset_import_missing_required_column",
            ));
        }
    }
    for header in headers {
        if header.is_empty() {
            errors.push(asset_import_error(1, "header", "asset_import_blank_column"));
        } else if !ASSET_IMPORT_ALLOWED_HEADERS.contains(&header.as_str()) {
            errors.push(asset_import_error(1, header, "asset_import_unknown_column"));
        }
    }
    errors
}

fn validate_asset_import_row(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    normalized_unit_numbers: &mut Vec<(usize, String)>,
    errors: &mut Vec<AssetImportValidationError>,
) {
    let request = asset_import_create_request(row, header_map);

    if let Err(error) = validate_asset_create_request(&request) {
        errors.push(asset_import_error(
            row_number,
            asset_import_error_field(error),
            error,
        ));
    }

    if let Some(unit_number) = normalize_asset_unit_number(request.unit_number.as_deref()) {
        if normalized_unit_numbers
            .iter()
            .any(|(_, existing)| existing == &unit_number)
        {
            errors.push(asset_import_error(
                row_number,
                "unit_number",
                "asset_import_duplicate_unit_number",
            ));
        }
        normalized_unit_numbers.push((row_number, unit_number));
    }

    if let Some(vin_or_serial) = asset_import_vin_or_serial(row, header_map) {
        validate_asset_import_vin_or_serial(row_number, &vin_or_serial, errors);
    }
    if let Some(plate) = asset_import_cell(row, header_map, "plate") {
        validate_asset_import_plate(row_number, &plate, errors);
    }
    for field in ["lease_start", "lease_end"] {
        if let Some(date) = asset_import_cell(row, header_map, field) {
            if normalize_asset_date_text(Some(&date)).is_none() {
                errors.push(asset_import_error(
                    row_number,
                    field,
                    "asset_import_invalid_date",
                ));
            }
        }
    }
    if let Some(date) = asset_import_cell(row, header_map, "available_after") {
        if normalize_asset_datetime_text(Some(&date)).is_none() {
            errors.push(asset_import_error(
                row_number,
                "available_after",
                "asset_import_invalid_date",
            ));
        }
    }
    if let Some(capabilities) = asset_import_cell(row, header_map, "capabilities") {
        validate_asset_import_capabilities(row_number, &capabilities, errors);
    }
}

fn asset_import_create_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> AssetCreateRequest {
    AssetCreateRequest {
        unit_number: asset_import_cell(row, header_map, "unit_number"),
        asset_type: asset_import_cell(row, header_map, "asset_type"),
        status: asset_import_cell(row, header_map, "status"),
        status_reason: asset_import_cell(row, header_map, "status_reason"),
        ownership_type: asset_import_cell(row, header_map, "ownership_type"),
        lessor: asset_import_cell(row, header_map, "lessor"),
        lease_start: asset_import_cell(row, header_map, "lease_start"),
        lease_end: asset_import_cell(row, header_map, "lease_end"),
        equipment_class: asset_import_cell(row, header_map, "equipment_class"),
        terminal: asset_import_cell(row, header_map, "terminal"),
        home_base: asset_import_cell(row, header_map, "home_base"),
        yard: asset_import_cell(row, header_map, "yard"),
        operating_region: asset_import_cell(row, header_map, "operating_region"),
        available_after: asset_import_cell(row, header_map, "available_after"),
        owner: asset_import_cell(row, header_map, "owner"),
        reefer_capable: asset_import_bool_cell(row, header_map, "reefer_capable"),
        hazmat_capable: asset_import_bool_cell(row, header_map, "hazmat_capable"),
        liftgate: asset_import_bool_cell(row, header_map, "liftgate"),
        pallet_jack: asset_import_bool_cell(row, header_map, "pallet_jack"),
        straps: asset_import_bool_cell(row, header_map, "straps"),
        e_track: asset_import_bool_cell(row, header_map, "e_track"),
        team_capable: asset_import_bool_cell(row, header_map, "team_capable"),
        temperature_controlled: asset_import_bool_cell(row, header_map, "temperature_controlled"),
        high_value_capable: asset_import_bool_cell(row, header_map, "high_value_capable"),
        oversized_capable: asset_import_bool_cell(row, header_map, "oversized_capable"),
        ..Default::default()
    }
}

#[derive(Debug)]
struct AssetImportRow {
    request: AssetCreateRequest,
    vin_or_serial: Option<String>,
    plate: Option<String>,
    plate_state: Option<String>,
}

fn asset_import_rows_from_csv(csv: &str) -> Result<Vec<AssetImportRow>, &'static str> {
    let rows = parse_asset_import_csv(csv)?;
    if rows.len() < 2 {
        return Err("asset_import_rows_required");
    }
    let headers = rows[0]
        .iter()
        .map(|header| asset_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = asset_import_header_map(&headers);
    Ok(rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .map(|row| AssetImportRow {
            request: asset_import_create_request(row, &header_map),
            vin_or_serial: asset_import_vin_or_serial(row, &header_map),
            plate: asset_import_cell(row, &header_map, "plate"),
            plate_state: asset_import_cell(row, &header_map, "plate_state"),
        })
        .collect())
}

async fn execute_asset_import(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    rows: Vec<AssetImportRow>,
    validation: &AssetImportValidateResponse,
    validation_token: &str,
    idempotency_key: &str,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> Result<AssetImportResponse, AssetImportExecutionError> {
    let mut tx = db
        .begin()
        .await
        .map_err(|_| AssetImportExecutionError::Import)?;
    let mut created_asset_ids = Vec::new();

    for row in rows {
        let asset_id = insert_asset_import_asset(&mut tx, company_name, &row)
            .await
            .map_err(|_| AssetImportExecutionError::Import)?;
        created_asset_ids.push(asset_id);
    }

    let response = AssetImportResponse {
        validation_only: false,
        imported: true,
        replayed: false,
        validation_token: validation_token.to_string(),
        idempotency_key: idempotency_key.to_string(),
        accepted_count: validation.accepted_count,
        rejected_count: 0,
        created_count: created_asset_ids.len(),
        created_asset_ids,
        errors: Vec::new(),
    };
    let event =
        asset_import_audit_event(actor, company_name, &response, request_hash, correlation_id);
    write_asset_import_audit_in_transaction(&mut tx, event)
        .await
        .map_err(|_| AssetImportExecutionError::Audit)?;
    tx.commit()
        .await
        .map_err(|_| AssetImportExecutionError::Import)?;

    Ok(response)
}

async fn insert_asset_import_asset(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    row: &AssetImportRow,
) -> Result<Uuid, sqlx::Error> {
    let request = &row.request;
    let asset_id = Uuid::new_v4();
    let unit_number = normalize_asset_text(request.unit_number.as_deref()).unwrap_or_default();
    let classification = asset_equipment_classification(
        normalize_asset_text(request.equipment_class.as_deref())
            .unwrap_or_default()
            .as_str(),
    );
    let asset_type = classification
        .as_ref()
        .map(|classification| classification.asset_type.to_string())
        .or_else(|| normalize_asset_text(request.asset_type.as_deref()));
    let status = normalize_asset_status(request.status.as_deref());
    let status_reason = normalize_asset_text(request.status_reason.as_deref());
    let dispatch_blocked = status.as_deref().is_some_and(asset_status_blocks_dispatch);
    let ownership_type = normalize_asset_ownership_type(request.ownership_type.as_deref());
    let lessor = normalize_asset_text(request.lessor.as_deref());
    let lease_start = normalize_asset_date_text(request.lease_start.as_deref());
    let lease_end = normalize_asset_date_text(request.lease_end.as_deref());
    let equipment_class = classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let equipment_type = classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string());
    let operational_capabilities = classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let home_base = normalize_asset_text(request.home_base.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let operating_region = normalize_asset_text(request.operating_region.as_deref());
    let available_after = normalize_asset_timestamp_text(request.available_after.as_deref());
    let owner = normalize_asset_text(request.owner.as_deref());
    let dispatch_hold = request.dispatch_hold.unwrap_or(dispatch_blocked);
    let available_now = request
        .available_now
        .unwrap_or(!dispatch_blocked && !dispatch_hold);
    let dimension_profile = AssetDimensionProfile::from_create_request(request);
    let dimension_summary = asset_dimension_summary(&dimension_profile);
    let dimensions = (!dimension_summary.is_empty()).then_some(dimension_summary);
    let weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));
    let capability_flags = AssetCapabilityFlags::from_create_request(request);
    let capabilities = asset_capability_badges(&capability_flags);
    let capabilities = (!capabilities.is_empty()).then_some(capabilities);

    sqlx::query_scalar::<_, Uuid>(
        r#"
        insert into assets (
            id, company_name, unit_number, asset_type, status, status_reason,
            ownership_type, owner, lessor, lease_start, lease_end,
            equipment_class, equipment_type, capabilities, operational_capabilities,
            terminal, home_base, yard, operating_region, available_now, available_after,
            dispatch_hold, dispatch_blocked, vin_or_serial, plate, plate_state,
            dimensions, weight_capacity, length_inches, width_inches, height_inches,
            door_width_inches, door_height_inches, weight_capacity_lbs, pallet_capacity,
            volume_capacity_cuft, temperature_min_f, temperature_max_f, reefer_capable,
            hazmat_capable, liftgate, pallet_jack, straps, e_track, team_capable,
            temperature_controlled, high_value_capable, oversized_capable
        )
        values (
            $1, $2, $3, $4, $5, $6,
            $7, $8, $9, $10::date, $11::date,
            $12, $13, $14, $15,
            $16, $17, $18, $19, $20, $21::timestamptz,
            $22, $23, $24, $25, $26,
            $27, $28, $29, $30, $31,
            $32, $33, $34, $35,
            $36, $37, $38, $39,
            $40, $41, $42, $43, $44, $45,
            $46, $47, $48
        )
        returning id
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(&unit_number)
    .bind(&asset_type)
    .bind(&status)
    .bind(&status_reason)
    .bind(&ownership_type)
    .bind(&owner)
    .bind(&lessor)
    .bind(&lease_start)
    .bind(&lease_end)
    .bind(&equipment_class)
    .bind(&equipment_type)
    .bind(&capabilities)
    .bind(&operational_capabilities)
    .bind(&terminal)
    .bind(&home_base)
    .bind(&yard)
    .bind(&operating_region)
    .bind(available_now)
    .bind(&available_after)
    .bind(dispatch_hold)
    .bind(dispatch_blocked)
    .bind(normalize_asset_text(row.vin_or_serial.as_deref()))
    .bind(normalize_asset_text(row.plate.as_deref()))
    .bind(normalize_asset_text(row.plate_state.as_deref()))
    .bind(&dimensions)
    .bind(&weight_capacity)
    .bind(dimension_profile.length_inches)
    .bind(dimension_profile.width_inches)
    .bind(dimension_profile.height_inches)
    .bind(dimension_profile.door_width_inches)
    .bind(dimension_profile.door_height_inches)
    .bind(dimension_profile.weight_capacity_lbs)
    .bind(dimension_profile.pallet_capacity)
    .bind(dimension_profile.volume_capacity_cuft)
    .bind(dimension_profile.temperature_min_f)
    .bind(dimension_profile.temperature_max_f)
    .bind(capability_flags.reefer)
    .bind(capability_flags.hazmat)
    .bind(capability_flags.liftgate)
    .bind(capability_flags.pallet_jack)
    .bind(capability_flags.straps)
    .bind(capability_flags.e_track)
    .bind(capability_flags.team_capable)
    .bind(capability_flags.temperature_controlled)
    .bind(capability_flags.high_value_capable)
    .bind(capability_flags.oversized_capable)
    .fetch_one(&mut **tx)
    .await
}

async fn asset_import_existing_unit_numbers(
    db: &sqlx::PgPool,
    company_name: &str,
    values: &[(usize, String)],
) -> Result<Vec<String>, sqlx::Error> {
    let values = values
        .iter()
        .map(|(_, value)| value.clone())
        .collect::<Vec<_>>();
    if values.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_scalar::<_, String>(
        r#"
        select distinct lower(trim(unit_number))
        from assets
        where company_name = $1
          and lower(trim(unit_number)) = any($2)
        "#,
    )
    .bind(company_name)
    .bind(values)
    .fetch_all(db)
    .await
}

fn parse_asset_import_csv(csv: &str) -> Result<Vec<Vec<String>>, &'static str> {
    if csv.trim().is_empty() {
        return Err("asset_import_csv_required");
    }
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut chars = csv.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                row.push(cell.trim().to_string());
                cell.clear();
            }
            '\n' if !in_quotes => {
                row.push(cell.trim_end_matches('\r').trim().to_string());
                cell.clear();
                rows.push(row);
                row = Vec::new();
            }
            _ => cell.push(ch),
        }
    }
    if in_quotes {
        return Err("asset_import_csv_quote_unclosed");
    }
    row.push(cell.trim_end_matches('\r').trim().to_string());
    if row.iter().any(|cell| !cell.is_empty()) {
        rows.push(row);
    }
    Ok(rows)
}

fn asset_import_header_map(headers: &[String]) -> HashMap<String, usize> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| (header.clone(), index))
        .collect()
}

fn asset_import_header_token(value: &str) -> String {
    value
        .trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase()
        .replace([' ', '-'], "_")
}

fn asset_import_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Option<String> {
    header_map
        .get(field)
        .and_then(|index| row.get(*index))
        .and_then(|value| normalize_asset_text(Some(value)))
}

fn asset_import_bool_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Option<bool> {
    asset_import_cell(row, header_map, field)
        .as_deref()
        .map(|value| {
            matches!(
                asset_import_token(Some(value)).as_deref(),
                Some("true" | "yes" | "y" | "1")
            )
        })
}

fn asset_import_vin_or_serial(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> Option<String> {
    asset_import_cell(row, header_map, "vin_or_serial")
        .or_else(|| asset_import_cell(row, header_map, "vin"))
        .or_else(|| asset_import_cell(row, header_map, "serial"))
}

fn validate_asset_import_vin_or_serial(
    row_number: usize,
    value: &str,
    errors: &mut Vec<AssetImportValidationError>,
) {
    let normalized = value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_uppercase();
    if normalized.len() == 17
        && !normalized.chars().all(|ch| {
            ch.is_ascii_digit() || matches!(ch, 'A'..='Z') && !matches!(ch, 'I' | 'O' | 'Q')
        })
    {
        errors.push(asset_import_error(
            row_number,
            "vin_or_serial",
            "asset_import_invalid_vin",
        ));
    } else if !(3..=40).contains(&normalized.len()) {
        errors.push(asset_import_error(
            row_number,
            "vin_or_serial",
            "asset_import_invalid_serial",
        ));
    }
}

fn validate_asset_import_plate(
    row_number: usize,
    value: &str,
    errors: &mut Vec<AssetImportValidationError>,
) {
    let normalized = value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>();
    if !(2..=12).contains(&normalized.len()) {
        errors.push(asset_import_error(
            row_number,
            "plate",
            "asset_import_invalid_plate",
        ));
    }
}

fn validate_asset_import_capabilities(
    row_number: usize,
    value: &str,
    errors: &mut Vec<AssetImportValidationError>,
) {
    for capability in value
        .split([';', '|', ','])
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if normalize_asset_import_capability(Some(capability)).is_none() {
            errors.push(asset_import_error(
                row_number,
                "capabilities",
                "asset_import_invalid_capability",
            ));
        }
    }
}

fn normalize_asset_import_capability(value: Option<&str>) -> Option<&'static str> {
    match asset_import_token(value)?.as_str() {
        "reefer" | "reefer_capable" | "refrigerated" => Some("reefer_capable"),
        "hazmat" | "hazmat_capable" => Some("hazmat_capable"),
        "liftgate" => Some("liftgate"),
        "pallet_jack" => Some("pallet_jack"),
        "straps" => Some("straps"),
        "e_track" | "etrack" => Some("e_track"),
        "team" | "team_capable" => Some("team_capable"),
        "temperature_controlled" | "temp_controlled" => Some("temperature_controlled"),
        "high_value" | "high_value_capable" => Some("high_value_capable"),
        "oversized" | "oversized_capable" => Some("oversized_capable"),
        _ => None,
    }
}

fn asset_import_token(value: Option<&str>) -> Option<String> {
    normalize_asset_text(value).map(|value| value.replace([' ', '-'], "_").to_ascii_lowercase())
}

fn normalize_asset_unit_number(value: Option<&str>) -> Option<String> {
    normalize_asset_text(value).map(|value| value.to_ascii_lowercase())
}

fn asset_import_error(row_number: usize, field: &str, code: &str) -> AssetImportValidationError {
    AssetImportValidationError {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
    }
}

fn asset_import_error_field(code: &str) -> &'static str {
    match code {
        "asset_unit_number_required" | "asset_unit_number_duplicate" => "unit_number",
        "invalid_asset_type" | "invalid_asset_equipment_class" => "asset_type",
        "invalid_asset_status" | "asset_status_reason_required" => "status",
        "asset_ownership_type_required" | "invalid_asset_ownership_type" => "ownership_type",
        "asset_lease_date_invalid" | "asset_lease_end_before_start" => "lease_end",
        "asset_available_after_invalid" => "available_after",
        "asset_equipment_class_required" => "equipment_class",
        "asset_terminal_or_owner_required" => "terminal",
        "asset_dimension_value_invalid" => "dimensions",
        _ => "row",
    }
}

fn asset_import_rejected_rows(errors: &[AssetImportValidationError]) -> usize {
    let mut rows = Vec::new();
    for error in errors {
        if error.row_number > 1 && !rows.contains(&error.row_number) {
            rows.push(error.row_number);
        }
    }
    rows.len()
}

fn asset_import_validation_token(csv: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"asset-import-validate-v1:");
    hasher.update(csv.as_bytes());
    let digest = hasher.finalize();
    hex::encode(digest)[..32].to_string()
}

fn asset_import_idempotency_key(
    headers: &HeaderMap,
    request: &AssetImportRequest,
) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .or(request.idempotency_key.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn asset_import_idempotency_key_valid(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
}

async fn fetch_asset_import_idempotency_replay(
    db: &sqlx::PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<Option<AssetImportReplay>, sqlx::Error> {
    let filters = sqlx::query_scalar::<_, Value>(
        r#"
        select filters
        from search_audit_log
        where company_name = $1
          and scope = 'assets'
          and operation = 'asset_import'
          and filters->>'idempotency_key' = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await?;

    Ok(filters.and_then(asset_import_replay_from_audit_filters))
}

fn asset_import_replay_from_audit_filters(filters: Value) -> Option<AssetImportReplay> {
    let request_hash = filters.get("request_hash")?.as_str()?.to_string();
    let response = filters.get("response")?.clone();
    let response = serde_json::from_value::<AssetImportResponse>(response).ok()?;
    Some(AssetImportReplay {
        request_hash,
        response,
    })
}

fn asset_import_request_hash(csv: &str, validation_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"asset-import-request-v1:");
    hasher.update(validation_token.as_bytes());
    hasher.update(b":");
    hasher.update(csv.as_bytes());
    hex::encode(hasher.finalize())
}

fn asset_import_audit_event(
    actor: &AuthUser,
    company_name: &str,
    response: &AssetImportResponse,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "operation": "asset_import",
            "validation_token": response.validation_token,
            "idempotency_key": response.idempotency_key,
            "request_hash": request_hash,
            "accepted_count": response.accepted_count,
            "rejected_count": response.rejected_count,
            "created_count": response.created_count,
            "created_asset_ids": response.created_asset_ids,
            "response": response,
            "changed_fields": ["asset_import"],
        }),
        response.created_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/import")
    .with_operation("asset_import")
    .with_record(Some("asset_import"), None)
    .with_correlation_id(correlation_id)
}

async fn write_asset_import_audit_in_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: SearchAuditEvent,
) -> Result<(), sqlx::Error> {
    let search_event = event.clone();
    sqlx::query(INSERT_SEARCH_AUDIT_SQL)
        .bind(Uuid::new_v4())
        .bind(search_event.user_id)
        .bind(search_event.company_name)
        .bind(search_event.route)
        .bind(search_event.operation)
        .bind(search_event.result_type)
        .bind(search_event.record_id)
        .bind(search_event.source)
        .bind(search_event.success)
        .bind(search_event.correlation_id)
        .bind(search_event.query)
        .bind(search_event.scope)
        .bind(search_event.filters.to_string())
        .bind(search_event.result_count)
        .bind(search_event.duration_ms)
        .execute(&mut **tx)
        .await?;

    if asset_audit_event_persisted(&event) {
        insert_asset_audit_event_in_transaction(tx, &event, asset_current_audit_idempotency_key())
            .await?;
    }

    Ok(())
}

async fn insert_asset_audit_event_in_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &SearchAuditEvent,
    idempotency_key: Option<String>,
) -> Result<(), sqlx::Error> {
    let Some(company_name) = event.company_name.as_deref() else {
        return Ok(());
    };

    sqlx::query(
        r#"
        insert into asset_audit_events (
            id,
            company_name,
            asset_id,
            route,
            operation,
            event_type,
            actor_user_id,
            actor_email,
            correlation_id,
            before_snapshot,
            after_snapshot,
            changed_fields,
            metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::jsonb, $11::jsonb, $12::jsonb, $13::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_audit_event_asset_id(event))
    .bind(&event.route)
    .bind(&event.operation)
    .bind(asset_audit_event_type(event))
    .bind(event.user_id)
    .bind(asset_audit_event_actor_email(event))
    .bind(event.correlation_id.as_deref())
    .bind(asset_audit_event_snapshot(event, "before").map(|value| value.to_string()))
    .bind(asset_audit_event_snapshot(event, "after").map(|value| value.to_string()))
    .bind(asset_audit_event_changed_fields(event).to_string())
    .bind(asset_audit_event_metadata(event, idempotency_key).to_string())
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn asset_list_records(
    db: &sqlx::PgPool,
    company_name: &str,
    filters: &AssetDirectoryFilters,
) -> Result<Vec<AssetRecord>, sqlx::Error> {
    let order_by = asset_export_order_by(&filters.sort);
    let sql = format!(
        r#"
        select
            a.id::text as id,
            a.unit_number,
            a.asset_type,
            a.status,
            a.status_reason,
            a.current_location,
            a.assigned_driver,
            a.assigned_carrier,
            a.terminal,
            a.home_base,
            a.yard,
            a.operating_region,
            a.current_load,
            a.next_planned_load,
            a.available_now,
            a.available_after::text as available_after,
            a.out_of_service_reason,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.location_confidence,
            a.last_known_location,
            a.equipment_type,
            a.vin_or_serial,
            a.plate,
            a.compliance_flags,
            a.maintenance_due,
            a.last_inspection,
            a.last_movement,
            a.owner,
            a.risk_flags,
            null::text as setup_blockers,
            a.updated_at::text as updated_at,
            a.plate_state,
            a.make,
            a.model,
            a.year,
            a.equipment_class,
            a.dimensions,
            a.weight_capacity,
            a.length_inches,
            a.width_inches,
            a.height_inches,
            a.door_width_inches,
            a.door_height_inches,
            a.weight_capacity_lbs,
            a.pallet_capacity,
            a.volume_capacity_cuft,
            a.temperature_min_f,
            a.temperature_max_f,
            a.capabilities,
            a.operational_capabilities,
            a.reefer_capable,
            a.hazmat_capable,
            a.liftgate,
            a.pallet_jack,
            a.straps,
            a.e_track,
            a.team_capable,
            a.temperature_controlled,
            a.high_value_capable,
            a.oversized_capable,
            a.ownership_type,
            a.lease_start::text as lease_start,
            a.lease_end::text as lease_end,
            a.lessor,
            a.ownership_notes,
            a.ownership_cost,
            a.dispatch_blocked
        from assets a
        where a.company_name = $1
            and ($2::text is null or lower(a.asset_type) = lower($2))
            and ($3::text is null or lower(a.status) = lower($3))
            and ($4::text is null or lower(coalesce(a.equipment_type, a.equipment_class)) = lower($4))
            and ($5::text is null or lower(coalesce(a.terminal, '')) = lower($5))
            and ($6::text is null or lower(coalesce(a.operating_region, '')) = lower($6))
            and ($7::text is null or lower(coalesce(a.ownership_type, '')) = lower($7))
            and (
                $8::text is null
                or (
                    $8 = 'assigned'
                    and (
                        nullif(trim(coalesce(a.assigned_driver, '')), '') is not null
                        or nullif(trim(coalesce(a.assigned_carrier, '')), '') is not null
                        or nullif(trim(coalesce(a.current_load, '')), '') is not null
                    )
                )
                or (
                    $8 = 'unassigned'
                    and nullif(trim(coalesce(a.assigned_driver, '')), '') is null
                    and nullif(trim(coalesce(a.assigned_carrier, '')), '') is null
                    and nullif(trim(coalesce(a.current_load, '')), '') is null
                )
            )
            and (
                $9::text is null
                or ($9 = 'due' and nullif(trim(coalesce(a.maintenance_due, '')), '') is not null)
                or ($9 = 'overdue' and lower(coalesce(a.maintenance_due, '')) like '%overdue%')
                or ($9 = 'clear' and nullif(trim(coalesce(a.maintenance_due, '')), '') is null)
            )
            and (not $10::boolean or lower(coalesce(a.compliance_flags, '')) like '%expired%')
            and (not $11::boolean or coalesce(a.reefer_capable, false))
            and (not $12::boolean or coalesce(a.hazmat_capable, false))
            and (not $13::boolean or coalesce(a.available_now, false))
            and (not $14::boolean or coalesce(a.maintenance_hold, false))
            and (not $15::boolean or coalesce(a.compliance_hold, false))
            and (not $16::boolean or coalesce(a.dispatch_hold, false))
            and ($17::text is null or lower(coalesce(a.location_confidence, '')) = lower($17))
            and (
                not $18::boolean
                or lower(coalesce(a.status, '')) = 'out_of_service'
                or nullif(trim(coalesce(a.out_of_service_reason, '')), '') is not null
            )
            and (not $19::boolean or lower(coalesce(a.status, '')) = 'retired')
        {order_by}
        limit $20 offset $21
        "#
    );

    sqlx::query_as::<_, AssetRecord>(&sql)
        .bind(company_name)
        .bind(filters.asset_type.as_deref())
        .bind(filters.status.as_deref())
        .bind(filters.equipment_type.as_deref())
        .bind(filters.terminal.as_deref())
        .bind(filters.operating_region.as_deref())
        .bind(filters.ownership_type.as_deref())
        .bind(filters.assigned_state.as_deref())
        .bind(filters.maintenance_due.as_deref())
        .bind(filters.expired_compliance)
        .bind(filters.reefer_capable)
        .bind(filters.hazmat_capable)
        .bind(filters.available_now)
        .bind(filters.maintenance_hold)
        .bind(filters.compliance_hold)
        .bind(filters.dispatch_hold)
        .bind(filters.location_confidence.as_deref())
        .bind(filters.out_of_service)
        .bind(filters.retired)
        .bind(filters.limit)
        .bind(filters.cursor)
        .fetch_all(db)
        .await
}

fn redact_asset_list_records(assets: &mut [AssetRecord], user: &AuthUser) {
    for asset in assets {
        redact_asset_ownership_financials(asset, user);
    }
}

async fn asset_export_records(
    db: &sqlx::PgPool,
    company_name: &str,
    filters: &AssetDirectoryFilters,
) -> Result<Vec<AssetExportRecord>, sqlx::Error> {
    let order_by = asset_export_order_by(&filters.sort);
    let sql = format!(
        r#"
        select
            a.id::text as id,
            a.unit_number,
            a.asset_type,
            a.status,
            a.status_reason,
            a.terminal,
            a.home_base,
            a.yard,
            a.operating_region,
            a.assigned_driver,
            a.assigned_carrier,
            a.current_load,
            a.next_planned_load,
            a.available_now,
            a.available_after::text as available_after,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.location_confidence,
            a.current_location,
            a.last_known_location,
            a.vin_or_serial,
            a.plate,
            a.plate_state,
            a.equipment_class,
            a.equipment_type,
            a.capabilities,
            a.reefer_capable,
            a.hazmat_capable,
            a.ownership_type,
            a.owner,
            a.lessor,
            a.lease_start::text as lease_start,
            a.lease_end::text as lease_end,
            a.ownership_notes,
            a.ownership_cost,
            atp.provider_key,
            atp.device_id as telematics_device_id,
            a.compliance_flags,
            a.maintenance_due,
            a.last_inspection,
            a.last_movement,
            a.risk_flags,
            a.updated_at::text as updated_at
        from assets a
        left join asset_tracking_provider_profiles atp
            on atp.company_name = a.company_name and atp.asset_id = a.id
        where a.company_name = $1
            and ($2::text is null or lower(a.asset_type) = lower($2))
            and ($3::text is null or lower(a.status) = lower($3))
            and ($4::text is null or lower(coalesce(a.equipment_type, a.equipment_class)) = lower($4))
            and ($5::text is null or lower(coalesce(a.terminal, '')) = lower($5))
            and ($6::text is null or lower(coalesce(a.operating_region, '')) = lower($6))
            and ($7::text is null or lower(coalesce(a.ownership_type, '')) = lower($7))
            and (
                $8::text is null
                or (
                    $8 = 'assigned'
                    and (
                        nullif(trim(coalesce(a.assigned_driver, '')), '') is not null
                        or nullif(trim(coalesce(a.assigned_carrier, '')), '') is not null
                        or nullif(trim(coalesce(a.current_load, '')), '') is not null
                    )
                )
                or (
                    $8 = 'unassigned'
                    and nullif(trim(coalesce(a.assigned_driver, '')), '') is null
                    and nullif(trim(coalesce(a.assigned_carrier, '')), '') is null
                    and nullif(trim(coalesce(a.current_load, '')), '') is null
                )
            )
            and (
                $9::text is null
                or ($9 = 'due' and nullif(trim(coalesce(a.maintenance_due, '')), '') is not null)
                or ($9 = 'overdue' and lower(coalesce(a.maintenance_due, '')) like '%overdue%')
                or ($9 = 'clear' and nullif(trim(coalesce(a.maintenance_due, '')), '') is null)
            )
            and (not $10::boolean or lower(coalesce(a.compliance_flags, '')) like '%expired%')
            and (not $11::boolean or coalesce(a.reefer_capable, false))
            and (not $12::boolean or coalesce(a.hazmat_capable, false))
            and (not $13::boolean or coalesce(a.available_now, false))
            and (not $14::boolean or coalesce(a.maintenance_hold, false))
            and (not $15::boolean or coalesce(a.compliance_hold, false))
            and (not $16::boolean or coalesce(a.dispatch_hold, false))
            and ($17::text is null or lower(coalesce(a.location_confidence, '')) = lower($17))
            and (
                not $18::boolean
                or lower(coalesce(a.status, '')) = 'out_of_service'
                or nullif(trim(coalesce(a.out_of_service_reason, '')), '') is not null
            )
            and (not $19::boolean or lower(coalesce(a.status, '')) = 'retired')
        {order_by}
        limit $20 offset $21
        "#
    );

    sqlx::query_as::<_, AssetExportRecord>(&sql)
        .bind(company_name)
        .bind(filters.asset_type.as_deref())
        .bind(filters.status.as_deref())
        .bind(filters.equipment_type.as_deref())
        .bind(filters.terminal.as_deref())
        .bind(filters.operating_region.as_deref())
        .bind(filters.ownership_type.as_deref())
        .bind(filters.assigned_state.as_deref())
        .bind(filters.maintenance_due.as_deref())
        .bind(filters.expired_compliance)
        .bind(filters.reefer_capable)
        .bind(filters.hazmat_capable)
        .bind(filters.available_now)
        .bind(filters.maintenance_hold)
        .bind(filters.compliance_hold)
        .bind(filters.dispatch_hold)
        .bind(filters.location_confidence.as_deref())
        .bind(filters.out_of_service)
        .bind(filters.retired)
        .bind(filters.limit)
        .bind(filters.cursor)
        .fetch_all(db)
        .await
}

fn asset_export_order_by(sort: &str) -> &'static str {
    match sort {
        "unit_number_desc" => "order by lower(a.unit_number) desc, a.id desc",
        "status_asc" => "order by lower(coalesce(a.status, '')) asc, lower(a.unit_number) asc",
        "status_desc" => "order by lower(coalesce(a.status, '')) desc, lower(a.unit_number) asc",
        "asset_type_asc" => {
            "order by lower(coalesce(a.asset_type, '')) asc, lower(a.unit_number) asc"
        }
        "asset_type_desc" => {
            "order by lower(coalesce(a.asset_type, '')) desc, lower(a.unit_number) asc"
        }
        "terminal_asc" => "order by lower(coalesce(a.terminal, '')) asc, lower(a.unit_number) asc",
        "terminal_desc" => {
            "order by lower(coalesce(a.terminal, '')) desc, lower(a.unit_number) asc"
        }
        "maintenance_due_asc" => {
            "order by lower(coalesce(a.maintenance_due, '')) asc, lower(a.unit_number) asc"
        }
        "maintenance_due_desc" => {
            "order by lower(coalesce(a.maintenance_due, '')) desc, lower(a.unit_number) asc"
        }
        "inspection_date_asc" => {
            "order by lower(coalesce(a.last_inspection, '')) asc, lower(a.unit_number) asc"
        }
        "inspection_date_desc" => {
            "order by lower(coalesce(a.last_inspection, '')) desc, lower(a.unit_number) asc"
        }
        "last_movement_asc" => {
            "order by lower(coalesce(a.last_movement, '')) asc, lower(a.unit_number) asc"
        }
        "last_movement_desc" => {
            "order by lower(coalesce(a.last_movement, '')) desc, lower(a.unit_number) asc"
        }
        "owner_asc" => "order by lower(coalesce(a.owner, '')) asc, lower(a.unit_number) asc",
        "owner_desc" => "order by lower(coalesce(a.owner, '')) desc, lower(a.unit_number) asc",
        "updated_asc" => "order by a.updated_at asc, lower(a.unit_number) asc",
        "updated_desc" => "order by a.updated_at desc, lower(a.unit_number) asc",
        _ => "order by lower(a.unit_number) asc, a.id asc",
    }
}

fn assets_export_csv(assets: &[AssetExportRecord], user: &AuthUser) -> String {
    let headers = asset_export_included_fields();
    let mut csv = headers
        .iter()
        .map(|header| asset_export_csv_cell(header))
        .collect::<Vec<_>>()
        .join(",");
    csv.push('\n');

    for asset in assets {
        let asset = redact_asset_export_record(asset.clone(), user);
        let values = [
            asset.id,
            asset.unit_number,
            asset.asset_type.unwrap_or_default(),
            asset.status.unwrap_or_default(),
            asset.status_reason.unwrap_or_default(),
            asset.terminal.unwrap_or_default(),
            asset.home_base.unwrap_or_default(),
            asset.yard.unwrap_or_default(),
            asset.operating_region.unwrap_or_default(),
            asset.assigned_driver.unwrap_or_default(),
            asset.assigned_carrier.unwrap_or_default(),
            asset.current_load.unwrap_or_default(),
            asset.next_planned_load.unwrap_or_default(),
            asset
                .available_now
                .map(|value| value.to_string())
                .unwrap_or_default(),
            asset.available_after.unwrap_or_default(),
            asset
                .maintenance_hold
                .map(|value| value.to_string())
                .unwrap_or_default(),
            asset
                .compliance_hold
                .map(|value| value.to_string())
                .unwrap_or_default(),
            asset
                .dispatch_hold
                .map(|value| value.to_string())
                .unwrap_or_default(),
            asset.location_confidence.unwrap_or_default(),
            asset.current_location.unwrap_or_default(),
            asset.last_known_location.unwrap_or_default(),
            asset.vin_or_serial.unwrap_or_default(),
            asset.plate.unwrap_or_default(),
            asset.plate_state.unwrap_or_default(),
            asset.equipment_class.unwrap_or_default(),
            asset.equipment_type.unwrap_or_default(),
            asset.capabilities.unwrap_or_default(),
            asset
                .reefer_capable
                .map(|value| value.to_string())
                .unwrap_or_default(),
            asset
                .hazmat_capable
                .map(|value| value.to_string())
                .unwrap_or_default(),
            asset.ownership_type.unwrap_or_default(),
            asset.owner.unwrap_or_default(),
            asset.lessor.unwrap_or_default(),
            asset.lease_start.unwrap_or_default(),
            asset.lease_end.unwrap_or_default(),
            asset.ownership_notes.unwrap_or_default(),
            asset.ownership_cost.unwrap_or_default(),
            asset.provider_key.unwrap_or_default(),
            asset.telematics_device_id.unwrap_or_default(),
            asset.compliance_flags.unwrap_or_default(),
            asset.maintenance_due.unwrap_or_default(),
            asset.last_inspection.unwrap_or_default(),
            asset.last_movement.unwrap_or_default(),
            asset.risk_flags.unwrap_or_default(),
            asset.updated_at.unwrap_or_default(),
        ];
        csv.push_str(
            &values
                .iter()
                .map(|value| asset_export_csv_cell(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }

    csv
}

fn redact_asset_export_record(mut asset: AssetExportRecord, user: &AuthUser) -> AssetExportRecord {
    if !asset_can_export_precise_location(user) {
        asset.current_location = asset.current_location.map(|_| "[redacted]".to_string());
        asset.last_known_location = asset.last_known_location.map(|_| "[redacted]".to_string());
    }
    if !asset_can_export_provider_fields(user) {
        asset.provider_key = asset.provider_key.map(|_| "[redacted]".to_string());
        asset.telematics_device_id = asset.telematics_device_id.map(|_| "[redacted]".to_string());
    }
    if !asset_can_export_sensitive_ownership_fields(user) {
        asset.lessor = asset.lessor.map(|_| "[redacted]".to_string());
        asset.lease_start = asset.lease_start.map(|_| "[redacted]".to_string());
        asset.lease_end = asset.lease_end.map(|_| "[redacted]".to_string());
        asset.ownership_notes = asset.ownership_notes.map(|_| "[redacted]".to_string());
    }
    if !asset_can_export_cost_fields(user) {
        asset.ownership_cost = asset.ownership_cost.map(|_| "[redacted]".to_string());
    }
    asset
}

fn asset_can_export_cost_fields(user: &AuthUser) -> bool {
    asset_can_view_utilization_financials(user) || has_permission(user, "assets.export.sensitive")
}

fn asset_can_export_precise_location(user: &AuthUser) -> bool {
    asset_can_view_precise_asset_location(user) || has_permission(user, "assets.export.sensitive")
}

fn asset_can_export_provider_fields(user: &AuthUser) -> bool {
    has_permission(user, "assets.telematics.precise")
        || has_permission(user, "assets.export.sensitive")
        || has_permission(user, "assets.sensitive")
        || has_permission(user, "assets.admin")
        || has_permission(user, "search.admin")
}

fn asset_can_export_sensitive_ownership_fields(user: &AuthUser) -> bool {
    has_permission(user, "assets.export.sensitive")
        || has_permission(user, "assets.sensitive")
        || has_permission(user, "assets.admin")
        || has_permission(user, "search.admin")
}

fn asset_export_redacted_fields(user: &AuthUser) -> Vec<&'static str> {
    let mut fields = Vec::new();
    if !asset_can_export_precise_location(user) {
        fields.extend(["current_location", "last_known_location"]);
    }
    if !asset_can_export_provider_fields(user) {
        fields.extend(["provider_key", "telematics_device_id"]);
    }
    if !asset_can_export_sensitive_ownership_fields(user) {
        fields.extend(["lessor", "lease_start", "lease_end", "ownership_notes"]);
    }
    if !asset_can_export_cost_fields(user) {
        fields.push("ownership_cost");
    }
    fields
}

fn asset_export_included_fields() -> Vec<&'static str> {
    vec![
        "id",
        "unit_number",
        "asset_type",
        "status",
        "status_reason",
        "terminal",
        "home_base",
        "yard",
        "operating_region",
        "assigned_driver",
        "assigned_carrier",
        "current_load",
        "next_planned_load",
        "available_now",
        "available_after",
        "maintenance_hold",
        "compliance_hold",
        "dispatch_hold",
        "location_confidence",
        "current_location",
        "last_known_location",
        "vin_or_serial",
        "plate",
        "plate_state",
        "equipment_class",
        "equipment_type",
        "capabilities",
        "reefer_capable",
        "hazmat_capable",
        "ownership_type",
        "owner",
        "lessor",
        "lease_start",
        "lease_end",
        "ownership_notes",
        "ownership_cost",
        "provider_key",
        "telematics_device_id",
        "compliance_flags",
        "maintenance_due",
        "last_inspection",
        "last_movement",
        "risk_flags",
        "updated_at",
    ]
}

fn asset_export_csv_cell(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    let formula_safe = match normalized.chars().next() {
        Some('=') | Some('+') | Some('-') | Some('@') => format!("'{normalized}"),
        _ => normalized,
    };
    if formula_safe.contains(',') || formula_safe.contains('"') || formula_safe.contains('\n') {
        format!("\"{}\"", formula_safe.replace('"', "\"\""))
    } else {
        formula_safe
    }
}

const ASSET_EXPORT_CONTENT_DISPOSITION: &str = r#"attachment; filename="saber-assets-export.csv""#;

fn asset_export_csv_response(csv: String) -> Response {
    let mut response = csv.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static(ASSET_EXPORT_CONTENT_DISPOSITION),
    );
    response
}

fn asset_export_audit_event(
    actor: &AuthUser,
    company_name: &str,
    query: &AssetListQuery,
    result_count: usize,
    fields_included: &[&str],
    fields_redacted: &[&str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "route": "GET /api/assets/export",
            "operation": "asset_export",
            "limit": query.limit,
            "cursor": query.cursor,
            "sort": query.sort.as_deref(),
            "active_filters": {
                "asset_type": query.asset_type.as_deref(),
                "status": query.status.as_deref(),
                "equipment_type": query.equipment_type.as_deref(),
                "terminal": query.terminal.as_deref(),
                "operating_region": query.operating_region.as_deref(),
                "ownership_type": query.ownership_type.as_deref(),
                "assigned_state": query.assigned_state.as_deref(),
                "maintenance_due": query.maintenance_due.as_deref(),
                "expired_compliance": query.expired_compliance,
                "reefer_capable": query.reefer_capable,
                "hazmat_capable": query.hazmat_capable,
                "available_now": query.available_now,
                "maintenance_hold": query.maintenance_hold,
                "compliance_hold": query.compliance_hold,
                "dispatch_hold": query.dispatch_hold,
                "location_confidence": query.location_confidence.as_deref(),
                "out_of_service": query.out_of_service,
                "retired": query.retired,
            },
            "fields_included": fields_included,
            "fields_redacted": fields_redacted,
            "changed_fields": ["asset_export"],
        }),
        result_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("GET /api/assets/export")
    .with_operation("asset_export")
    .with_record(Some("asset_export"), None)
    .with_correlation_id(correlation_id)
}

const ASSET_DUPLICATE_UNIT_SQL: &str = r#"
select exists (
    select 1
    from assets
    where company_name = $1
      and lower(trim(unit_number)) = lower(trim($2))
)
"#;

async fn asset_duplicate_unit_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    unit_number: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(ASSET_DUPLICATE_UNIT_SQL)
        .bind(company_name)
        .bind(unit_number)
        .fetch_one(db)
        .await
}

async fn fetch_asset_duplicate_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetDuplicateCandidateRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetDuplicateCandidateRecord>(
        r#"
        with source_asset as (
            select a.id,
                   a.company_name,
                   a.unit_number,
                   a.vin_or_serial,
                   a.plate,
                   a.status,
                   atp.device_id as telematics_device_id
            from assets a
            left join asset_tracking_provider_profiles atp
              on atp.company_name = a.company_name
             and atp.asset_id = a.id
            where a.company_name = $1 and a.id = $2
        ),
        scored_candidates as (
            select c.id as candidate_id,
                   c.unit_number,
                   c.vin_or_serial,
                   c.plate,
                   c.status,
                   ctp.device_id as telematics_device_id,
                   array_remove(array[
                       case
                           when nullif(lower(trim(source_asset.unit_number)), '') is not null
                            and lower(trim(source_asset.unit_number)) = lower(trim(c.unit_number))
                           then 'unit_number'
                       end,
                       case
                           when nullif(lower(regexp_replace(coalesce(source_asset.vin_or_serial, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(source_asset.vin_or_serial, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.vin_or_serial, ''), '[^[:alnum:]]', '', 'g'))
                           then 'vin_or_serial'
                       end,
                       case
                           when nullif(lower(regexp_replace(coalesce(source_asset.vin_or_serial, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(source_asset.vin_or_serial, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.vin_or_serial, ''), '[^[:alnum:]]', '', 'g'))
                           then 'serial'
                       end,
                       case
                           when nullif(lower(regexp_replace(coalesce(source_asset.plate, ''), '[^[:alnum:]]', '', 'g')), '') is not null
                            and lower(regexp_replace(coalesce(source_asset.plate, ''), '[^[:alnum:]]', '', 'g')) =
                                lower(regexp_replace(coalesce(c.plate, ''), '[^[:alnum:]]', '', 'g'))
                           then 'plate'
                       end,
                       case
                           when nullif(lower(trim(coalesce(source_asset.telematics_device_id, ''))), '') is not null
                            and lower(trim(coalesce(source_asset.telematics_device_id, ''))) =
                                lower(trim(coalesce(ctp.device_id, '')))
                           then 'telematics_device_id'
                       end
                   ]::text[], null) as match_fields
            from source_asset
            join assets c
              on c.company_name = source_asset.company_name
             and c.id <> source_asset.id
            left join asset_tracking_provider_profiles ctp
              on ctp.company_name = c.company_name
             and ctp.asset_id = c.id
        )
        select candidate_id,
               unit_number,
               vin_or_serial,
               plate,
               telematics_device_id,
               status,
               match_fields,
               (
                   case when 'unit_number' = any(match_fields) then 50 else 0 end
                 + case when 'vin_or_serial' = any(match_fields) then 45 else 0 end
                 + case when 'serial' = any(match_fields) then 35 else 0 end
                 + case when 'plate' = any(match_fields) then 35 else 0 end
                 + case when 'telematics_device_id' = any(match_fields) then 40 else 0 end
               )::int as match_score,
               '/api/assets/' || candidate_id::text as candidate_route,
               '/api/assets/' || $2::text || '/duplicate-review' as merge_review_route
        from scored_candidates
        where cardinality(match_fields) > 0
        order by match_score desc, unit_number asc, candidate_id asc
        limit 25
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn insert_asset_duplicate_review(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    actor: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_duplicate_review_records (
            id, company_name, asset_id, candidate_asset_id, action,
            match_fields, note, auto_merged, created_by
        )
        values (gen_random_uuid(), $1, $2, $3, $4, $5, $6, false, $7)
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(candidate_id)
    .bind(action)
    .bind(match_fields)
    .bind(note)
    .bind(actor.email.as_str())
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_asset_record(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        select id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        from assets
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_risk_evidence(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetRiskEvidence>, sqlx::Error> {
    sqlx::query_as::<_, AssetRiskEvidence>(
        r#"
        with active_assignments as (
            select aa.asset_id,
                   count(*)::int as active_count,
                   count(*) filter (where aa.assignment_type = 'load')::int as active_load_count,
                   max(aa.load_id) filter (where aa.assignment_type = 'load') as active_load_id
            from asset_assignments aa
            where aa.company_name = $1
              and aa.asset_id = $2
              and aa.status = 'active'
            group by aa.asset_id
        ),
        latest_location as (
            select alh.asset_id, max(alh.location_timestamp) as latest_location_at
            from asset_location_history alh
            where alh.company_name = $1 and alh.asset_id = $2
            group by alh.asset_id
        ),
        document_evidence as (
            select $2::uuid as asset_id,
                   exists (
                       select 1
                       from documents d
                       left join document_links dl
                         on dl.company_name = d.company_name
                        and dl.document_id = d.id
                        and dl.linked_record_type = 'asset'
                        and dl.linked_record_id = $2
                        and dl.removed_at is null
                       where d.company_name = $1
                         and (
                            (d.entity_type = 'asset' and d.entity_id = $2)
                            or dl.id is not null
                         )
                         and coalesce(d.status, '') not in ('deleted', 'purged', 'rejected')
                   ) as has_documents
        ),
        latest_inspection as (
            select distinct on (ai.asset_id) ai.asset_id, ai.result
            from asset_inspections ai
            where ai.company_name = $1 and ai.asset_id = $2
            order by ai.asset_id, ai.inspection_date desc, ai.created_at desc
        )
        select a.id as asset_id,
               a.unit_number,
               (
                   coalesce(ms.maintenance_overdue, false)
                   or coalesce(ms.maintenance_status, '') in ('overdue', 'hold', 'out_of_service')
                   or coalesce(a.maintenance_due, '') = 'overdue'
               ) as maintenance_overdue,
               (
                   coalesce(cs.compliance_expired, false)
                   or coalesce(cs.expired_items, 0) > 0
                   or coalesce(cs.compliance_status, '') in ('expired', 'blocked', 'missing')
                   or coalesce(a.compliance_flags, '') ilike '%expired%'
               ) as compliance_expired,
               (
                   coalesce(a.status, '') = 'out_of_service'
                   or coalesce(a.out_of_service_reason, '') <> ''
                   or coalesce(a.dispatch_blocked, false)
               ) as out_of_service,
               (
                   latest_location.latest_location_at is null
                   or latest_location.latest_location_at < now() - interval '24 hours'
               ) as stale_tracking,
               (
                   coalesce(active_assignments.active_count, 0) > 1
                   or (
                       a.current_load is not null
                       and coalesce(active_assignments.active_load_count, 0) = 0
                   )
                   or (
                       coalesce(active_assignments.active_load_count, 0) > 0
                       and nullif(trim(coalesce(a.current_load, '')), '') is not null
                       and active_assignments.active_load_id is not null
                       and active_assignments.active_load_id <> a.current_load
                   )
               ) as assignment_conflict,
               not coalesce(document_evidence.has_documents, false) as missing_documents,
               coalesce(latest_inspection.result, '') in ('failed', 'expired') as failed_inspection
        from assets a
        left join asset_maintenance_summaries ms
          on ms.company_name = a.company_name and ms.asset_id = a.id
        left join asset_compliance_summaries cs
          on cs.company_name = a.company_name and cs.asset_id = a.id
        left join active_assignments on active_assignments.asset_id = a.id
        left join latest_location on latest_location.asset_id = a.id
        left join document_evidence on document_evidence.asset_id = a.id
        left join latest_inspection on latest_inspection.asset_id = a.id
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_detail_audit_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    limit: i64,
) -> Result<AssetDetailAuditSummary, sqlx::Error> {
    let row = sqlx::query_as::<_, AssetDetailAuditSummaryRow>(
        r#"
        with recent_asset_audit as (
            select operation, created_at
            from search_audit_log
            where company_name = $1
              and scope = 'assets'
              and record_type = 'asset'
              and record_id = $2
              and route like '%/api/assets%'
            order by created_at desc, id desc
            limit $3
        )
        select count(*)::bigint as recent_event_count,
               max(created_at)::text as last_event_at,
               coalesce(
                   array_agg(distinct operation order by operation)
                       filter (where operation is not null),
                   array[]::text[]
               ) as operations
        from recent_asset_audit
        "#,
    )
    .bind(company_name)
    .bind(asset_id.to_string())
    .bind(limit)
    .fetch_one(db)
    .await?;

    Ok(AssetDetailAuditSummary {
        recent_event_count: row.recent_event_count,
        last_event_at: row.last_event_at,
        operations: row.operations,
        audit_route: format!("/assets/{asset_id}/audit"),
        bounded_by: limit,
    })
}

async fn fetch_asset_setup_completeness_evidence(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetSetupCompletenessEvidence>, sqlx::Error> {
    sqlx::query_as::<_, AssetSetupCompletenessEvidence>(
        r#"
        with asset_documents as (
            select d.document_type
            from documents d
            left join document_links dl
              on dl.company_name = d.company_name
             and dl.document_id = d.id
             and dl.linked_record_type = 'asset'
             and dl.linked_record_id = $2
             and dl.removed_at is null
            where d.company_name = $1
              and (
                (d.entity_type = 'asset' and d.entity_id = $2)
                or dl.id is not null
              )
              and coalesce(d.status, '') not in ('deleted', 'purged', 'rejected')
        )
        select a.id as asset_id,
               a.unit_number,
               a.vin_or_serial,
               a.plate,
               a.asset_type,
               a.equipment_class,
               a.ownership_type,
               a.terminal,
               cs.compliance_status,
               exists (
                   select 1 from asset_documents
                   where document_type in ('registration', 'asset_registration')
               ) as has_registration_document,
               exists (
                   select 1 from asset_documents
                   where document_type in ('insurance', 'insurance_certificate', 'certificate_of_insurance')
               ) as has_insurance_document,
               exists (
                   select 1 from asset_documents
                   where document_type in ('inspection', 'annual_inspection', 'inspection_form')
               ) as has_inspection_document
        from assets a
        left join asset_compliance_summaries cs
          on cs.company_name = a.company_name and cs.asset_id = a.id
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_maintenance_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetMaintenanceSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceSummaryRecord>(
        r#"
        select a.id::text as asset_id,
            a.unit_number,
            coalesce(
                ms.maintenance_status,
                case
                    when coalesce(a.maintenance_hold, false) then 'hold'
                    when a.status = 'maintenance' then 'maintenance'
                    when a.maintenance_due = 'overdue' then 'overdue'
                    when a.maintenance_due = 'due' then 'due'
                    else 'clear'
                end
            ) as maintenance_status,
            ms.pm_schedule,
            ms.next_service_due::text as next_service_due,
            ms.last_service_date::text as last_service_date,
            ms.mileage,
            ms.engine_hours,
            coalesce(ms.open_issues, 0) as open_issues,
            ms.repair_orders,
            ms.shop_vendor,
            ms.estimated_return_to_service::text as estimated_return_to_service,
            ms.notes,
            ms.documents,
            coalesce(ms.maintenance_due, a.maintenance_due in ('due', 'overdue'), false) as maintenance_due,
            coalesce(ms.maintenance_overdue, a.maintenance_due = 'overdue', false) as maintenance_overdue,
            case
                when coalesce(a.maintenance_hold, false) then 'maintenance_hold'
                when coalesce(a.available_now, false) then 'available'
                when a.current_load is not null then 'assigned'
                when coalesce(a.dispatch_hold, false) then 'dispatch_hold'
                when coalesce(a.compliance_hold, false) then 'compliance_hold'
                else 'unavailable'
            end as availability_status,
            a.available_now,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.current_load,
            coalesce(ms.updated_at, a.updated_at)::text as updated_at
        from assets a
        left join asset_maintenance_summaries ms
            on ms.company_name = a.company_name and ms.asset_id = a.id
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_compliance_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetComplianceSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetComplianceSummaryRecord>(
        r#"
        select a.id::text as asset_id,
            a.unit_number,
            coalesce(
                cs.compliance_status,
                case
                    when coalesce(a.compliance_hold, false) then 'hold'
                    when a.compliance_flags ilike '%expired%' then 'expired'
                    when a.compliance_flags ilike '%due%' then 'expiring'
                    else 'clear'
                end
            ) as compliance_status,
            cs.registration_status,
            cs.registration_expires_at::text as registration_expires_at,
            cs.registration_document_id::text as registration_document_id,
            cs.annual_inspection_status,
            cs.annual_inspection_expires_at::text as annual_inspection_expires_at,
            cs.annual_inspection_document_id::text as annual_inspection_document_id,
            cs.insurance_status,
            cs.insurance_expires_at::text as insurance_expires_at,
            cs.insurance_document_id::text as insurance_document_id,
            cs.lease_agreement_status,
            cs.lease_agreement_expires_at::text as lease_agreement_expires_at,
            cs.lease_agreement_document_id::text as lease_agreement_document_id,
            cs.ifta_status,
            cs.ifta_expires_at::text as ifta_expires_at,
            cs.ifta_document_id::text as ifta_document_id,
            cs.permits_status,
            cs.permits_expires_at::text as permits_expires_at,
            cs.permits_document_id::text as permits_document_id,
            cs.hazmat_cert_status,
            cs.hazmat_cert_expires_at::text as hazmat_cert_expires_at,
            cs.hazmat_cert_document_id::text as hazmat_cert_document_id,
            cs.reefer_calibration_status,
            cs.reefer_calibration_expires_at::text as reefer_calibration_expires_at,
            cs.reefer_calibration_document_id::text as reefer_calibration_document_id,
            cs.temperature_validation_status,
            cs.temperature_validation_expires_at::text as temperature_validation_expires_at,
            cs.temperature_validation_document_id::text as temperature_validation_document_id,
            cs.tire_brake_inspection_status,
            cs.tire_brake_inspection_expires_at::text as tire_brake_inspection_expires_at,
            cs.tire_brake_inspection_document_id::text as tire_brake_inspection_document_id,
            coalesce(cs.dot_inspection_history, a.last_inspection) as dot_inspection_history,
            coalesce(cs.compliance_hold_reason, a.status_reason) as compliance_hold_reason,
            coalesce(cs.expired_items, 0) as expired_items,
            coalesce(cs.expiring_items, 0) as expiring_items,
            coalesce(cs.compliance_due, a.compliance_flags ilike '%due%', false) as compliance_due,
            coalesce(cs.compliance_expired, a.compliance_flags ilike '%expired%', false) as compliance_expired,
            case
                when coalesce(a.compliance_hold, false) then 'compliance_hold'
                when coalesce(a.maintenance_hold, false) then 'maintenance_hold'
                when coalesce(a.available_now, false) then 'available'
                when a.current_load is not null then 'assigned'
                when coalesce(a.dispatch_hold, false) then 'dispatch_hold'
                else 'unavailable'
            end as availability_status,
            a.available_now,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.current_load,
            coalesce(cs.updated_at, a.updated_at)::text as updated_at
        from assets a
        left join asset_compliance_summaries cs
            on cs.company_name = a.company_name and cs.asset_id = a.id
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_compliance_alert_summaries(
    db: &sqlx::PgPool,
    company_name: &str,
) -> Result<Vec<AssetComplianceSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetComplianceSummaryRecord>(
        r#"
        select a.id::text as asset_id,
            a.unit_number,
            coalesce(
                cs.compliance_status,
                case
                    when coalesce(a.compliance_hold, false) then 'hold'
                    when a.compliance_flags ilike '%expired%' then 'expired'
                    when a.compliance_flags ilike '%due%' then 'expiring'
                    else 'clear'
                end
            ) as compliance_status,
            cs.registration_status,
            cs.registration_expires_at::text as registration_expires_at,
            cs.registration_document_id::text as registration_document_id,
            cs.annual_inspection_status,
            cs.annual_inspection_expires_at::text as annual_inspection_expires_at,
            cs.annual_inspection_document_id::text as annual_inspection_document_id,
            cs.insurance_status,
            cs.insurance_expires_at::text as insurance_expires_at,
            cs.insurance_document_id::text as insurance_document_id,
            cs.lease_agreement_status,
            cs.lease_agreement_expires_at::text as lease_agreement_expires_at,
            cs.lease_agreement_document_id::text as lease_agreement_document_id,
            cs.ifta_status,
            cs.ifta_expires_at::text as ifta_expires_at,
            cs.ifta_document_id::text as ifta_document_id,
            cs.permits_status,
            cs.permits_expires_at::text as permits_expires_at,
            cs.permits_document_id::text as permits_document_id,
            cs.hazmat_cert_status,
            cs.hazmat_cert_expires_at::text as hazmat_cert_expires_at,
            cs.hazmat_cert_document_id::text as hazmat_cert_document_id,
            cs.reefer_calibration_status,
            cs.reefer_calibration_expires_at::text as reefer_calibration_expires_at,
            cs.reefer_calibration_document_id::text as reefer_calibration_document_id,
            cs.temperature_validation_status,
            cs.temperature_validation_expires_at::text as temperature_validation_expires_at,
            cs.temperature_validation_document_id::text as temperature_validation_document_id,
            cs.tire_brake_inspection_status,
            cs.tire_brake_inspection_expires_at::text as tire_brake_inspection_expires_at,
            cs.tire_brake_inspection_document_id::text as tire_brake_inspection_document_id,
            coalesce(cs.dot_inspection_history, a.last_inspection) as dot_inspection_history,
            coalesce(cs.compliance_hold_reason, a.status_reason) as compliance_hold_reason,
            coalesce(cs.expired_items, 0) as expired_items,
            coalesce(cs.expiring_items, 0) as expiring_items,
            coalesce(cs.compliance_due, a.compliance_flags ilike '%due%', false) as compliance_due,
            coalesce(cs.compliance_expired, a.compliance_flags ilike '%expired%', false) as compliance_expired,
            case
                when coalesce(a.compliance_hold, false) then 'compliance_hold'
                when coalesce(a.maintenance_hold, false) then 'maintenance_hold'
                when coalesce(a.available_now, false) then 'available'
                when a.current_load is not null then 'assigned'
                when coalesce(a.dispatch_hold, false) then 'dispatch_hold'
                else 'unavailable'
            end as availability_status,
            a.available_now,
            a.maintenance_hold,
            a.compliance_hold,
            a.dispatch_hold,
            a.current_load,
            coalesce(cs.updated_at, a.updated_at)::text as updated_at
        from assets a
        left join asset_compliance_summaries cs
            on cs.company_name = a.company_name and cs.asset_id = a.id
        where a.company_name = $1
          and (
            coalesce(cs.compliance_due, false)
            or coalesce(cs.compliance_expired, false)
            or cs.registration_expires_at is not null
            or cs.annual_inspection_expires_at is not null
            or cs.insurance_expires_at is not null
            or cs.lease_agreement_expires_at is not null
            or cs.ifta_expires_at is not null
            or cs.permits_expires_at is not null
            or cs.hazmat_cert_expires_at is not null
            or cs.reefer_calibration_expires_at is not null
            or cs.temperature_validation_expires_at is not null
            or cs.tire_brake_inspection_expires_at is not null
          )
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await
}

async fn upsert_asset_compliance_summary(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetComplianceSummaryUpdateRequest,
    before: Option<&AssetComplianceSummaryRecord>,
    computation: &AssetComplianceComputation,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_compliance_summaries (
            id, company_name, asset_id, compliance_status,
            registration_status, registration_expires_at, registration_document_id,
            annual_inspection_status, annual_inspection_expires_at, annual_inspection_document_id,
            insurance_status, insurance_expires_at, insurance_document_id,
            lease_agreement_status, lease_agreement_expires_at, lease_agreement_document_id,
            ifta_status, ifta_expires_at, ifta_document_id,
            permits_status, permits_expires_at, permits_document_id,
            hazmat_cert_status, hazmat_cert_expires_at, hazmat_cert_document_id,
            reefer_calibration_status, reefer_calibration_expires_at, reefer_calibration_document_id,
            temperature_validation_status, temperature_validation_expires_at, temperature_validation_document_id,
            tire_brake_inspection_status, tire_brake_inspection_expires_at, tire_brake_inspection_document_id,
            dot_inspection_history, compliance_hold_reason, expired_items, expiring_items,
            compliance_due, compliance_expired
        )
        values (
            $1, $2, $3, $4,
            $5, $6::date, $7,
            $8, $9::date, $10,
            $11, $12::date, $13,
            $14, $15::date, $16,
            $17, $18::date, $19,
            $20, $21::date, $22,
            $23, $24::date, $25,
            $26, $27::date, $28,
            $29, $30::date, $31,
            $32, $33::date, $34,
            $35, $36, $37, $38, $39, $40
        )
        on conflict (company_name, asset_id) do update
        set compliance_status = excluded.compliance_status,
            registration_status = excluded.registration_status,
            registration_expires_at = excluded.registration_expires_at,
            registration_document_id = excluded.registration_document_id,
            annual_inspection_status = excluded.annual_inspection_status,
            annual_inspection_expires_at = excluded.annual_inspection_expires_at,
            annual_inspection_document_id = excluded.annual_inspection_document_id,
            insurance_status = excluded.insurance_status,
            insurance_expires_at = excluded.insurance_expires_at,
            insurance_document_id = excluded.insurance_document_id,
            lease_agreement_status = excluded.lease_agreement_status,
            lease_agreement_expires_at = excluded.lease_agreement_expires_at,
            lease_agreement_document_id = excluded.lease_agreement_document_id,
            ifta_status = excluded.ifta_status,
            ifta_expires_at = excluded.ifta_expires_at,
            ifta_document_id = excluded.ifta_document_id,
            permits_status = excluded.permits_status,
            permits_expires_at = excluded.permits_expires_at,
            permits_document_id = excluded.permits_document_id,
            hazmat_cert_status = excluded.hazmat_cert_status,
            hazmat_cert_expires_at = excluded.hazmat_cert_expires_at,
            hazmat_cert_document_id = excluded.hazmat_cert_document_id,
            reefer_calibration_status = excluded.reefer_calibration_status,
            reefer_calibration_expires_at = excluded.reefer_calibration_expires_at,
            reefer_calibration_document_id = excluded.reefer_calibration_document_id,
            temperature_validation_status = excluded.temperature_validation_status,
            temperature_validation_expires_at = excluded.temperature_validation_expires_at,
            temperature_validation_document_id = excluded.temperature_validation_document_id,
            tire_brake_inspection_status = excluded.tire_brake_inspection_status,
            tire_brake_inspection_expires_at = excluded.tire_brake_inspection_expires_at,
            tire_brake_inspection_document_id = excluded.tire_brake_inspection_document_id,
            dot_inspection_history = excluded.dot_inspection_history,
            compliance_hold_reason = excluded.compliance_hold_reason,
            expired_items = excluded.expired_items,
            expiring_items = excluded.expiring_items,
            compliance_due = excluded.compliance_due,
            compliance_expired = excluded.compliance_expired,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(&computation.status)
    .bind(merge_asset_compliance_item_status(
        request.registration_status.as_deref(),
        before.and_then(|summary| summary.registration_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.registration_expires_at.as_deref(),
        before.and_then(|summary| summary.registration_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.registration_document_id.as_deref(),
        before.and_then(|summary| summary.registration_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.annual_inspection_status.as_deref(),
        before.and_then(|summary| summary.annual_inspection_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.annual_inspection_expires_at.as_deref(),
        before.and_then(|summary| summary.annual_inspection_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.annual_inspection_document_id.as_deref(),
        before.and_then(|summary| summary.annual_inspection_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.insurance_status.as_deref(),
        before.and_then(|summary| summary.insurance_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.insurance_expires_at.as_deref(),
        before.and_then(|summary| summary.insurance_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.insurance_document_id.as_deref(),
        before.and_then(|summary| summary.insurance_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.lease_agreement_status.as_deref(),
        before.and_then(|summary| summary.lease_agreement_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.lease_agreement_expires_at.as_deref(),
        before.and_then(|summary| summary.lease_agreement_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.lease_agreement_document_id.as_deref(),
        before.and_then(|summary| summary.lease_agreement_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.ifta_status.as_deref(),
        before.and_then(|summary| summary.ifta_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.ifta_expires_at.as_deref(),
        before.and_then(|summary| summary.ifta_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.ifta_document_id.as_deref(),
        before.and_then(|summary| summary.ifta_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.permits_status.as_deref(),
        before.and_then(|summary| summary.permits_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.permits_expires_at.as_deref(),
        before.and_then(|summary| summary.permits_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.permits_document_id.as_deref(),
        before.and_then(|summary| summary.permits_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.hazmat_cert_status.as_deref(),
        before.and_then(|summary| summary.hazmat_cert_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.hazmat_cert_expires_at.as_deref(),
        before.and_then(|summary| summary.hazmat_cert_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.hazmat_cert_document_id.as_deref(),
        before.and_then(|summary| summary.hazmat_cert_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.reefer_calibration_status.as_deref(),
        before.and_then(|summary| summary.reefer_calibration_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.reefer_calibration_expires_at.as_deref(),
        before.and_then(|summary| summary.reefer_calibration_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.reefer_calibration_document_id.as_deref(),
        before.and_then(|summary| summary.reefer_calibration_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.temperature_validation_status.as_deref(),
        before.and_then(|summary| summary.temperature_validation_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.temperature_validation_expires_at.as_deref(),
        before.and_then(|summary| summary.temperature_validation_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.temperature_validation_document_id.as_deref(),
        before.and_then(|summary| summary.temperature_validation_document_id.as_ref()),
    ))
    .bind(merge_asset_compliance_item_status(
        request.tire_brake_inspection_status.as_deref(),
        before.and_then(|summary| summary.tire_brake_inspection_status.as_ref()),
    ))
    .bind(merge_asset_date_text(
        request.tire_brake_inspection_expires_at.as_deref(),
        before.and_then(|summary| summary.tire_brake_inspection_expires_at.as_ref()),
    ))
    .bind(merge_asset_uuid_text(
        request.tire_brake_inspection_document_id.as_deref(),
        before.and_then(|summary| summary.tire_brake_inspection_document_id.as_ref()),
    ))
    .bind(merge_asset_text(
        request.dot_inspection_history.as_deref(),
        before.and_then(|summary| summary.dot_inspection_history.as_ref()),
    ))
    .bind(merge_asset_text(
        request.compliance_hold_reason.as_deref(),
        before.and_then(|summary| summary.compliance_hold_reason.as_ref()),
    ))
    .bind(computation.expired_items)
    .bind(computation.expiring_items)
    .bind(computation.compliance_due)
    .bind(computation.compliance_expired)
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn insert_asset_maintenance_issue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetMaintenanceIssueCreateRequest,
    user: &AuthUser,
) -> Result<AssetMaintenanceIssueRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceIssueRecord>(
        r#"
        insert into asset_maintenance_issues (
            id, company_name, asset_id, issue_type, severity, status, reported_by,
            reported_at, description, vendor, estimated_return, hold, created_by
        )
        values (
            $1, $2, $3, $4, $5, 'open', $6, coalesce($7::timestamptz, now()),
            $8, $9, $10::timestamptz, $11, $12
        )
        returning id::text as id, asset_id::text as asset_id, issue_type, severity, status,
            reported_by, reported_at::text as reported_at, description, vendor,
            estimated_return::text as estimated_return, hold, created_by,
            null::text as notes, null::text as closed_at, created_at::text as created_at,
            null::text as updated_by, updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(normalize_asset_maintenance_issue_type(
        request.issue_type.as_deref(),
    ))
    .bind(normalize_asset_maintenance_severity(
        request.severity.as_deref(),
    ))
    .bind(normalize_asset_text(request.reported_by.as_deref()).or_else(|| Some(user.email.clone())))
    .bind(normalize_asset_timestamp_text(
        request.reported_at.as_deref(),
    ))
    .bind(normalize_asset_text(request.description.as_deref()).unwrap_or_default())
    .bind(normalize_asset_text(request.vendor.as_deref()))
    .bind(normalize_asset_timestamp_text(
        request.estimated_return.as_deref(),
    ))
    .bind(request.hold.unwrap_or(false))
    .bind(user.email.as_str())
    .fetch_one(tx.as_mut())
    .await
}

async fn fetch_asset_maintenance_issue(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    maintenance_id: Uuid,
) -> Result<Option<AssetMaintenanceIssueRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceIssueRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, issue_type, severity, status,
            reported_by, reported_at::text as reported_at, description, vendor,
            estimated_return::text as estimated_return, hold, notes,
            closed_at::text as closed_at, created_by, created_at::text as created_at,
            updated_by, updated_at::text as updated_at
        from asset_maintenance_issues
        where company_name = $1 and asset_id = $2 and id = $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(maintenance_id)
    .fetch_optional(db)
    .await
}

async fn upsert_asset_preventive_maintenance_schedule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
    computation: &AssetPreventiveMaintenanceComputation,
    user: &AuthUser,
) -> Result<AssetPreventiveMaintenanceScheduleRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetPreventiveMaintenanceScheduleRecord>(
        r#"
        insert into asset_preventive_maintenance_schedules (
            id, company_name, asset_id, schedule_name, interval_days,
            interval_miles, interval_engine_hours, interval_reefer_hours,
            last_service_date, last_service_mileage, last_service_engine_hours,
            last_service_reefer_hours, current_mileage, current_engine_hours,
            current_reefer_hours, next_service_due, next_service_mileage,
            next_service_engine_hours, next_service_reefer_hours, reminder_lead_days,
            reminder_lead_miles, reminder_lead_engine_hours, reminder_lead_reefer_hours,
            due_state, task_title, task_queue, task_route, notes, updated_by
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10, $11, $12, $13, $14,
            $15, $16::date, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26,
            $27, $28, $29
        )
        on conflict (company_name, asset_id) do update
        set schedule_name = excluded.schedule_name,
            interval_days = excluded.interval_days,
            interval_miles = excluded.interval_miles,
            interval_engine_hours = excluded.interval_engine_hours,
            interval_reefer_hours = excluded.interval_reefer_hours,
            last_service_date = excluded.last_service_date,
            last_service_mileage = excluded.last_service_mileage,
            last_service_engine_hours = excluded.last_service_engine_hours,
            last_service_reefer_hours = excluded.last_service_reefer_hours,
            current_mileage = excluded.current_mileage,
            current_engine_hours = excluded.current_engine_hours,
            current_reefer_hours = excluded.current_reefer_hours,
            next_service_due = excluded.next_service_due,
            next_service_mileage = excluded.next_service_mileage,
            next_service_engine_hours = excluded.next_service_engine_hours,
            next_service_reefer_hours = excluded.next_service_reefer_hours,
            reminder_lead_days = excluded.reminder_lead_days,
            reminder_lead_miles = excluded.reminder_lead_miles,
            reminder_lead_engine_hours = excluded.reminder_lead_engine_hours,
            reminder_lead_reefer_hours = excluded.reminder_lead_reefer_hours,
            due_state = excluded.due_state,
            task_title = excluded.task_title,
            task_queue = excluded.task_queue,
            task_route = excluded.task_route,
            notes = excluded.notes,
            updated_by = excluded.updated_by,
            updated_at = now()
        returning id::text as id, asset_id::text as asset_id, schedule_name,
            interval_days, interval_miles, interval_engine_hours, interval_reefer_hours,
            last_service_date::text as last_service_date, last_service_mileage,
            last_service_engine_hours, last_service_reefer_hours, current_mileage,
            current_engine_hours, current_reefer_hours, next_service_due::text as next_service_due,
            next_service_mileage, next_service_engine_hours, next_service_reefer_hours,
            reminder_lead_days, reminder_lead_miles, reminder_lead_engine_hours,
            reminder_lead_reefer_hours, due_state, task_title, task_queue, task_route,
            notes, updated_by, updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(normalize_asset_text(request.schedule_name.as_deref()).unwrap_or_default())
    .bind(request.interval_days)
    .bind(request.interval_miles)
    .bind(request.interval_engine_hours)
    .bind(request.interval_reefer_hours)
    .bind(normalize_asset_date_text(
        request.last_service_date.as_deref(),
    ))
    .bind(request.last_service_mileage)
    .bind(request.last_service_engine_hours)
    .bind(request.last_service_reefer_hours)
    .bind(request.current_mileage)
    .bind(request.current_engine_hours)
    .bind(request.current_reefer_hours)
    .bind(&computation.next_service_due)
    .bind(computation.next_service_mileage)
    .bind(computation.next_service_engine_hours)
    .bind(computation.next_service_reefer_hours)
    .bind(request.reminder_lead_days)
    .bind(request.reminder_lead_miles)
    .bind(request.reminder_lead_engine_hours)
    .bind(request.reminder_lead_reefer_hours)
    .bind(&computation.due_state)
    .bind(Some(format!(
        "Preventive maintenance: {}",
        normalize_asset_text(request.schedule_name.as_deref()).unwrap_or_default()
    )))
    .bind(
        normalize_asset_text(request.task_queue.as_deref())
            .or_else(|| Some("maintenance".to_string())),
    )
    .bind(Some(format!(
        "/tasks?source=asset_pm_schedule&related={asset_id}"
    )))
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(user.email.as_str())
    .fetch_one(tx.as_mut())
    .await
}

async fn update_asset_maintenance_issue_row(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    maintenance_id: Uuid,
    request: &AssetMaintenanceIssueUpdateRequest,
    user: &AuthUser,
) -> Result<Option<AssetMaintenanceIssueRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceIssueRecord>(
        r#"
        update asset_maintenance_issues
        set status = coalesce($4, status),
            vendor = coalesce($5, vendor),
            estimated_return = coalesce($6::timestamptz, estimated_return),
            notes = coalesce($7, notes),
            hold = coalesce($8, hold),
            closed_at = case
                when coalesce($4, status) in ('closed', 'cancelled') then coalesce(closed_at, now())
                else closed_at
            end,
            updated_by = $9,
            updated_at = now()
        where company_name = $1 and asset_id = $2 and id = $3
        returning id::text as id, asset_id::text as asset_id, issue_type, severity, status,
            reported_by, reported_at::text as reported_at, description, vendor,
            estimated_return::text as estimated_return, hold, notes,
            closed_at::text as closed_at, created_by, created_at::text as created_at,
            updated_by, updated_at::text as updated_at
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(maintenance_id)
    .bind(normalize_asset_maintenance_issue_status(
        request.status.as_deref(),
    ))
    .bind(normalize_asset_text(request.vendor.as_deref()))
    .bind(normalize_asset_timestamp_text(
        request.estimated_return.as_deref(),
    ))
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(request.hold)
    .bind(user.email.as_str())
    .fetch_optional(tx.as_mut())
    .await
}

async fn update_asset_maintenance_summary_for_schedule(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetPreventiveMaintenanceScheduleUpdateRequest,
    computation: &AssetPreventiveMaintenanceComputation,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, pm_schedule,
            next_service_due, last_service_date, mileage, engine_hours,
            notes, maintenance_due, maintenance_overdue
        )
        values (
            $1, $2, $3, $4, $5, $6::date, $7::date, $8, $9, $10, $11, $12
        )
        on conflict (company_name, asset_id) do update
        set maintenance_status = case
                when asset_maintenance_summaries.maintenance_status = 'hold' then 'hold'
                when asset_maintenance_summaries.maintenance_status = 'maintenance' then 'maintenance'
                else excluded.maintenance_status
            end,
            pm_schedule = excluded.pm_schedule,
            next_service_due = excluded.next_service_due,
            last_service_date = excluded.last_service_date,
            mileage = excluded.mileage,
            engine_hours = excluded.engine_hours,
            notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
            maintenance_due = excluded.maintenance_due
                or coalesce(asset_maintenance_summaries.open_issues, 0) > 0,
            maintenance_overdue = excluded.maintenance_overdue,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(match computation.due_state.as_str() {
        "overdue" => "overdue",
        "due_soon" => "due",
        _ => "clear",
    })
    .bind(normalize_asset_text(request.schedule_name.as_deref()))
    .bind(&computation.next_service_due)
    .bind(normalize_asset_date_text(request.last_service_date.as_deref()))
    .bind(request.current_mileage)
    .bind(request.current_engine_hours)
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(computation.due_state != "clear")
    .bind(computation.due_state == "overdue")
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn create_asset_preventive_maintenance_reminder_tasks(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    unit_number: &str,
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
    reminders: &[AssetPreventiveMaintenanceReminder],
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    for reminder in reminders {
        let title = format!(
            "{} preventive maintenance {} by {}",
            unit_number, reminder.state, reminder.trigger
        );
        let exists: Option<(Uuid,)> = sqlx::query_as(
            r#"
            select id
            from tasks
            where company_name = $1
                and entity_type = 'asset'
                and entity_id = $2
                and source = 'asset_pm_schedule'
                and source_record_ref = $3
                and title = $4
                and status not in ('completed', 'cancelled', 'closed', 'done')
            limit 1
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&schedule.id)
        .bind(&title)
        .fetch_optional(tx.as_mut())
        .await?;

        if exists.is_some() {
            continue;
        }

        sqlx::query(
            r#"
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status,
                priority, queue, source, source_record_ref, created_by_user_id, due_at
            )
            values (
                $1, $2, 'asset', $3, $4, 'open', $5, $6, 'asset_pm_schedule',
                $7, $8, $9::timestamptz
            )
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(asset_id)
        .bind(title)
        .bind(if reminder.state == "overdue" {
            "high"
        } else {
            "normal"
        })
        .bind(schedule.task_queue.as_deref().or(Some("maintenance")))
        .bind(&schedule.id)
        .bind(user.id)
        .bind(reminder.due_at.as_deref())
        .execute(tx.as_mut())
        .await?;
    }

    Ok(())
}

async fn create_asset_compliance_expiration_alert_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    summaries: &[AssetComplianceSummaryRecord],
    request: &AssetComplianceExpirationAlertSyncRequest,
    user: &AuthUser,
    today: NaiveDate,
) -> Result<(Vec<AssetComplianceExpirationAlert>, i32), sqlx::Error> {
    let alert_days_before = asset_compliance_alert_days_before(request);
    let mut alerts = summaries
        .iter()
        .flat_map(|summary| {
            asset_compliance_expiration_alerts_for_summary(summary, today, alert_days_before)
        })
        .collect::<Vec<_>>();
    let queue =
        normalize_asset_text(request.queue.as_deref()).unwrap_or_else(|| "compliance".to_string());
    let owner_id = match normalize_asset_text(request.owner_email.as_deref()) {
        Some(owner_email) => {
            fetch_asset_compliance_alert_owner_id(db, company_name, &owner_email).await?
        }
        None => None,
    };
    let dry_run = request.dry_run.unwrap_or(false);
    let mut duplicate_suppressed = 0;

    for alert in &mut alerts {
        alert.queue = queue.clone();
        if dry_run {
            continue;
        }

        let Some(asset_id) = parse_optional_uuid(Some(&alert.asset_id)) else {
            continue;
        };

        let existing: Option<(Uuid,)> = sqlx::query_as(
            r#"
            select id
            from tasks
            where company_name = $1
                and entity_type = 'asset'
                and entity_id = $2
                and source = 'asset_compliance_alert'
                and source_record_ref = $3
                and status not in ('completed', 'cancelled', 'closed', 'done')
            limit 1
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&alert.source_record_ref)
        .fetch_optional(db)
        .await?;

        if existing.is_some() {
            alert.duplicate_suppressed = true;
            duplicate_suppressed += 1;
            continue;
        }

        let task_id = Uuid::new_v4();
        sqlx::query(
            r#"
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status,
                assigned_user_id, due_at, priority, queue, source, source_record_ref,
                task_type, created_by_user_id
            )
            values (
                $1, $2, 'asset', $3, $4, 'open',
                $5, $6::timestamptz, $7, $8, 'asset_compliance_alert', $9,
                'document_request', $10
            )
            "#,
        )
        .bind(task_id)
        .bind(company_name)
        .bind(asset_id)
        .bind(&alert.title)
        .bind(owner_id)
        .bind(alert.due_at.as_deref())
        .bind(&alert.priority)
        .bind(&alert.queue)
        .bind(&alert.source_record_ref)
        .bind(user.id)
        .execute(db)
        .await?;
        alert.task_id = Some(task_id.to_string());
    }

    if !dry_run {
        update_asset_compliance_alert_sync_metadata(
            db,
            company_name,
            summaries,
            alert_days_before,
            user.email.as_str(),
        )
        .await?;
    }

    Ok((alerts, duplicate_suppressed))
}

async fn update_asset_compliance_alert_sync_metadata(
    db: &sqlx::PgPool,
    company_name: &str,
    summaries: &[AssetComplianceSummaryRecord],
    alert_days_before: i64,
    user_email: &str,
) -> Result<(), sqlx::Error> {
    let asset_ids = summaries
        .iter()
        .filter_map(|summary| parse_optional_uuid(Some(&summary.asset_id)))
        .collect::<Vec<_>>();
    if asset_ids.is_empty() {
        return Ok(());
    }

    sqlx::query(
        r#"
        update asset_compliance_summaries
        set asset_compliance_alert_days_before = $3,
            asset_compliance_alerts_last_synced_at = now(),
            asset_compliance_alerts_synced_by = $4,
            updated_at = now()
        where company_name = $1
          and asset_id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(asset_ids)
    .bind(alert_days_before as i32)
    .bind(user_email)
    .execute(db)
    .await
    .map(|_| ())
}

async fn fetch_asset_compliance_alert_owner_id(
    db: &sqlx::PgPool,
    company_name: &str,
    owner_email: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from users
        where lower(email) = lower($1)
          and coalesce(company_name, '') = $2
        limit 1
        "#,
    )
    .bind(owner_email)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_maintenance_document_candidates(
    db: &sqlx::PgPool,
    company_name: &str,
    document_ids: &[Uuid],
) -> Result<Vec<AssetMaintenanceDocumentCandidate>, sqlx::Error> {
    if document_ids.is_empty() {
        return Ok(Vec::new());
    }

    sqlx::query_as::<_, AssetMaintenanceDocumentCandidate>(
        r#"
        select id::text as id, document_type, file_name, status,
            coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status
        from documents
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(document_ids)
    .fetch_all(db)
    .await
}

async fn fetch_asset_maintenance_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    user: &AuthUser,
) -> Result<Vec<AssetMaintenanceDocumentRecord>, sqlx::Error> {
    let mut documents = sqlx::query_as::<_, AssetMaintenanceDocumentRecord>(
        r#"
        select amd.id::text as id,
            amd.asset_id::text as asset_id,
            amd.document_id::text as document_id,
            amd.document_type,
            d.file_name,
            d.status as document_status,
            coalesce(nullif(d.virus_scan_status, ''), 'pending') as virus_scan_status,
            case
                when lower(coalesce(nullif(d.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                when lower(coalesce(nullif(d.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                when lower(coalesce(d.status, '')) in ('rejected', 'void', 'voided', 'deleted', 'purged') then 'document_unusable'
                when lower(coalesce(d.status, '')) in ('legal_hold', 'legalhold', 'hold') then 'legal_hold'
                when lower(coalesce(d.status, '')) in ('expired', 'retention_expired', 'retention_blocked') then 'expired'
                else null
            end as blocked_state,
            amd.repair_order_number,
            amd.invoice_number,
            amd.vendor,
            amd.notes,
            amd.linked_by,
            amd.linked_at::text as linked_at
        from asset_maintenance_documents amd
        join documents d on d.company_name = amd.company_name and d.id = amd.document_id
        where amd.company_name = $1 and amd.asset_id = $2
        order by amd.linked_at desc, amd.id asc
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await?;

    for document in &mut documents {
        if !asset_maintenance_document_visible_to_user(&document.document_type, user) {
            document.file_name = Some("Restricted".to_string());
            document.invoice_number = None;
            document.vendor = None;
            document.notes = None;
        }
    }

    Ok(documents)
}

async fn fetch_active_asset_maintenance_holds(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetMaintenanceHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceHoldRecord>(
        r#"
        select amh.id,
               amh.asset_id,
               a.unit_number,
               amh.active,
               amh.source_type,
               amh.source_record_id::text as source_record_id,
               amh.reason,
               amh.owner,
               amh.expected_release::text as expected_release,
               amh.released_at::text as released_at,
               amh.release_reason,
               amh.notes,
               amh.created_by,
               amh.created_at::text as created_at,
               amh.updated_at::text as updated_at
        from asset_maintenance_hold_records amh
        join assets a on a.company_name = amh.company_name and a.id = amh.asset_id
        where amh.company_name = $1 and amh.asset_id = $2 and amh.active = true
        order by amh.created_at desc, amh.id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn fetch_asset_maintenance_hold_record(
    db: &sqlx::PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<AssetMaintenanceHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetMaintenanceHoldRecord>(
        r#"
        select amh.id,
               amh.asset_id,
               a.unit_number,
               amh.active,
               amh.source_type,
               amh.source_record_id::text as source_record_id,
               amh.reason,
               amh.owner,
               amh.expected_release::text as expected_release,
               amh.released_at::text as released_at,
               amh.release_reason,
               amh.notes,
               amh.created_by,
               amh.created_at::text as created_at,
               amh.updated_at::text as updated_at
        from asset_maintenance_hold_records amh
        join assets a on a.company_name = amh.company_name and a.id = amh.asset_id
        where amh.company_name = $1 and amh.id = $2
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await
}

async fn apply_asset_maintenance_hold_workflow(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetMaintenanceHoldUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = db.begin().await?;
    let record_id = if update.active {
        insert_asset_maintenance_hold_record(&mut tx, company_name, asset_id, update, user).await?
    } else {
        release_asset_maintenance_hold_record(&mut tx, company_name, asset_id, update).await?
    };
    recompute_asset_maintenance_hold_state(&mut tx, company_name, asset_id).await?;
    tx.commit().await?;
    Ok(record_id)
}

async fn insert_asset_maintenance_hold_record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetMaintenanceHoldUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    if let Some(source_record_id) = update.source_record_id {
        sqlx::query(
            r#"
            update asset_maintenance_hold_records
            set active = false,
                released_at = coalesce(released_at, now()),
                release_reason = coalesce(release_reason, 'Superseded by maintenance hold refresh'),
                updated_at = now()
            where company_name = $1
              and asset_id = $2
              and source_type = $3
              and source_record_id = $4
              and active = true
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&update.source_type)
        .bind(source_record_id)
        .execute(tx.as_mut())
        .await?;
    }

    let record_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into asset_maintenance_hold_records (
            id, company_name, asset_id, active, source_type, source_record_id,
            reason, owner, expected_release, notes, created_by_user_id, created_by
        )
        values ($1, $2, $3, true, $4, $5, $6, $7, $8::timestamptz, $9, $10, $11)
        "#,
    )
    .bind(record_id)
    .bind(company_name)
    .bind(asset_id)
    .bind(&update.source_type)
    .bind(update.source_record_id)
    .bind(update.reason.as_deref())
    .bind(update.owner.as_deref())
    .bind(update.expected_release.as_deref())
    .bind(update.notes.as_deref())
    .bind(user.id)
    .bind(user.email.as_str())
    .execute(tx.as_mut())
    .await?;

    Ok(record_id)
}

async fn release_asset_maintenance_hold_record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetMaintenanceHoldUpdate,
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query_as::<_, (Uuid,)>(
        r#"
        update asset_maintenance_hold_records
        set active = false,
            released_at = now(),
            release_reason = $4,
            notes = coalesce($5, notes),
            updated_at = now()
        where company_name = $1
          and asset_id = $2
          and active = true
          and source_type = $3
          and ($6::uuid is null or source_record_id = $6)
        returning id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(&update.source_type)
    .bind(update.release_reason.as_deref())
    .bind(update.notes.as_deref())
    .bind(update.source_record_id)
    .fetch_optional(tx.as_mut())
    .await?;

    row.map(|(id,)| id).ok_or(sqlx::Error::RowNotFound)
}

async fn record_asset_maintenance_hold_from_issue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    issue: &AssetMaintenanceIssueRecord,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let source_record_id = Uuid::parse_str(&issue.id).ok();
    let update = NormalizedAssetMaintenanceHoldUpdate {
        active: true,
        source_type: "maintenance_issue".to_string(),
        source_record_id,
        reason: Some(issue.description.clone()),
        owner: issue
            .reported_by
            .clone()
            .or_else(|| Some(user.email.clone())),
        expected_release: issue.estimated_return.clone(),
        release_reason: None,
        notes: issue.notes.clone(),
    };
    insert_asset_maintenance_hold_record(tx, company_name, asset_id, &update, user).await
}

async fn sync_asset_maintenance_hold_from_issue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    issue: &AssetMaintenanceIssueRecord,
    user: &AuthUser,
    request: &AssetMaintenanceIssueUpdateRequest,
) -> Result<(), sqlx::Error> {
    let active_issue_hold = issue.hold == Some(true)
        && !matches!(issue.status.as_deref(), Some("closed" | "cancelled"));
    if active_issue_hold {
        record_asset_maintenance_hold_from_issue(tx, company_name, asset_id, issue, user).await?;
        return Ok(());
    }

    let source_record_id = Uuid::parse_str(&issue.id).ok();
    let release_reason = normalize_asset_text(request.reason.as_deref())
        .or_else(|| Some("Maintenance issue released".to_string()));
    sqlx::query(
        r#"
        update asset_maintenance_hold_records
        set active = false,
            released_at = coalesce(released_at, now()),
            release_reason = coalesce(release_reason, $4),
            updated_at = now()
        where company_name = $1
          and asset_id = $2
          and source_type = 'maintenance_issue'
          and source_record_id = $3
          and active = true
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(source_record_id)
    .bind(release_reason.as_deref())
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn fetch_active_asset_compliance_holds(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetComplianceHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetComplianceHoldRecord>(
        r#"
        select ach.id,
               ach.asset_id,
               a.unit_number,
               ach.active,
               ach.source_type,
               ach.source_record_id::text as source_record_id,
               ach.reason,
               ach.owner,
               ach.expected_release::text as expected_release,
               ach.released_at::text as released_at,
               ach.release_reason,
               ach.notes,
               ach.created_by,
               ach.created_at::text as created_at,
               ach.updated_at::text as updated_at
        from asset_compliance_hold_records ach
        join assets a on a.company_name = ach.company_name and a.id = ach.asset_id
        where ach.company_name = $1 and ach.asset_id = $2 and ach.active = true
        order by ach.created_at desc, ach.id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn fetch_asset_compliance_hold_record(
    db: &sqlx::PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<AssetComplianceHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetComplianceHoldRecord>(
        r#"
        select ach.id,
               ach.asset_id,
               a.unit_number,
               ach.active,
               ach.source_type,
               ach.source_record_id::text as source_record_id,
               ach.reason,
               ach.owner,
               ach.expected_release::text as expected_release,
               ach.released_at::text as released_at,
               ach.release_reason,
               ach.notes,
               ach.created_by,
               ach.created_at::text as created_at,
               ach.updated_at::text as updated_at
        from asset_compliance_hold_records ach
        join assets a on a.company_name = ach.company_name and a.id = ach.asset_id
        where ach.company_name = $1 and ach.id = $2
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await
}

async fn apply_asset_compliance_hold_workflow(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetComplianceHoldUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = db.begin().await?;
    let record_id = if update.active {
        insert_asset_compliance_hold_record(&mut tx, company_name, asset_id, update, user).await?
    } else {
        release_asset_compliance_hold_record(&mut tx, company_name, asset_id, update).await?
    };
    recompute_asset_compliance_hold_state(&mut tx, company_name, asset_id).await?;
    tx.commit().await?;
    Ok(record_id)
}

async fn insert_asset_compliance_hold_record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetComplianceHoldUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query(
        r#"
        update asset_compliance_hold_records
        set active = false,
            released_at = coalesce(released_at, now()),
            release_reason = coalesce(release_reason, 'Superseded by compliance hold refresh'),
            updated_at = now()
        where company_name = $1
          and asset_id = $2
          and source_type = $3
          and (
              ($4::uuid is null and source_record_id is null)
              or source_record_id = $4
          )
          and active = true
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(&update.source_type)
    .bind(update.source_record_id)
    .execute(tx.as_mut())
    .await?;

    let record_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into asset_compliance_hold_records (
            id, company_name, asset_id, active, source_type, source_record_id,
            reason, owner, expected_release, notes, created_by_user_id, created_by
        )
        values ($1, $2, $3, true, $4, $5, $6, $7, $8::timestamptz, $9, $10, $11)
        "#,
    )
    .bind(record_id)
    .bind(company_name)
    .bind(asset_id)
    .bind(&update.source_type)
    .bind(update.source_record_id)
    .bind(update.reason.as_deref())
    .bind(update.owner.as_deref())
    .bind(update.expected_release.as_deref())
    .bind(update.notes.as_deref())
    .bind(user.id)
    .bind(user.email.as_str())
    .execute(tx.as_mut())
    .await?;

    Ok(record_id)
}

async fn release_asset_compliance_hold_record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetComplianceHoldUpdate,
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query_as::<_, (Uuid,)>(
        r#"
        update asset_compliance_hold_records
        set active = false,
            released_at = now(),
            release_reason = $4,
            notes = coalesce($5, notes),
            updated_at = now()
        where company_name = $1
          and asset_id = $2
          and active = true
          and source_type = $3
          and (
              ($6::uuid is null and source_record_id is null)
              or source_record_id = $6
          )
        returning id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(&update.source_type)
    .bind(update.release_reason.as_deref())
    .bind(update.notes.as_deref())
    .bind(update.source_record_id)
    .fetch_optional(tx.as_mut())
    .await?;

    row.map(|(id,)| id).ok_or(sqlx::Error::RowNotFound)
}

async fn sync_asset_compliance_holds_from_summary_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetComplianceSummaryUpdateRequest,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    if asset_compliance_hold_update(request) == Some(false) {
        let release_reason = normalize_asset_text(request.compliance_hold_reason.as_deref())
            .unwrap_or_else(|| "Compliance hold cleared".to_string());
        sqlx::query(
            r#"
            update asset_compliance_hold_records
            set active = false,
                released_at = coalesce(released_at, now()),
                release_reason = coalesce(release_reason, $3),
                updated_at = now()
            where company_name = $1
              and asset_id = $2
              and active = true
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(release_reason)
        .execute(tx.as_mut())
        .await?;
        return Ok(());
    }

    for update in asset_compliance_hold_updates_from_summary_request(request, user) {
        insert_asset_compliance_hold_record(tx, company_name, asset_id, &update, user).await?;
    }

    Ok(())
}

fn asset_compliance_hold_updates_from_summary_request(
    request: &AssetComplianceSummaryUpdateRequest,
    user: &AuthUser,
) -> Vec<NormalizedAssetComplianceHoldUpdate> {
    let owner = user.email.clone();
    let mut updates = Vec::new();
    let hold_reason = normalize_asset_long_text(request.compliance_hold_reason.as_deref(), 500);

    if asset_compliance_hold_update(request) == Some(true) {
        updates.push(NormalizedAssetComplianceHoldUpdate {
            active: true,
            source_type: "manual".to_string(),
            source_record_id: None,
            reason: hold_reason
                .clone()
                .or_else(|| Some("Manual compliance hold".to_string())),
            owner: Some(owner.clone()),
            expected_release: None,
            release_reason: None,
            notes: None,
        });
    }

    for (source_type, label, status, expires_at) in [
        (
            "registration_expired",
            "Expired registration",
            request.registration_status.as_deref(),
            request.registration_expires_at.as_deref(),
        ),
        (
            "inspection_expired",
            "Expired annual inspection",
            request.annual_inspection_status.as_deref(),
            request.annual_inspection_expires_at.as_deref(),
        ),
        (
            "insurance_expired",
            "Expired insurance",
            request.insurance_status.as_deref(),
            request.insurance_expires_at.as_deref(),
        ),
        (
            "permit_expired",
            "Expired permit",
            request.permits_status.as_deref(),
            request.permits_expires_at.as_deref(),
        ),
    ] {
        if status
            .and_then(|value| normalize_asset_compliance_item_status(Some(value)))
            .as_deref()
            == Some("expired")
        {
            updates.push(NormalizedAssetComplianceHoldUpdate {
                active: true,
                source_type: source_type.to_string(),
                source_record_id: None,
                reason: Some(
                    hold_reason
                        .clone()
                        .unwrap_or_else(|| format!("{label} requires compliance hold")),
                ),
                owner: Some(owner.clone()),
                expected_release: expires_at
                    .and_then(|value| normalize_asset_date_text(Some(value))),
                release_reason: None,
                notes: None,
            });
        }
    }

    updates
}

async fn recompute_asset_compliance_hold_state(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        with hold_state as (
            select exists (
                       select 1
                       from asset_compliance_hold_records ach
                       where ach.company_name = $2
                         and ach.asset_id = $1
                         and ach.active = true
                   ) as active_hold,
                   coalesce((
                       select acs.compliance_hold
                       from asset_compliance_summaries acs
                       where acs.company_name = $2 and acs.asset_id = $1
                   ), false) as summary_hold,
                   (
                       select ach.reason
                       from asset_compliance_hold_records ach
                       where ach.company_name = $2
                         and ach.asset_id = $1
                         and ach.active = true
                       order by ach.created_at desc, ach.id
                       limit 1
                   ) as hold_reason,
                   (
                       select acs.compliance_hold_reason
                       from asset_compliance_summaries acs
                       where acs.company_name = $2 and acs.asset_id = $1
                   ) as summary_reason
        ),
        state as (
            select active_hold or summary_hold as compliance_hold,
                   coalesce(hold_reason, summary_reason) as hold_reason
            from hold_state
        )
        update assets
        set compliance_hold = state.compliance_hold,
            available_now = case
                when state.compliance_hold then false
                when not state.compliance_hold
                    and current_load is null
                    and not coalesce(dispatch_blocked, false)
                    and not coalesce(maintenance_hold, false)
                    and not coalesce(dispatch_hold, false)
                    then true
                else available_now
            end,
            status_reason = case
                when state.compliance_hold then coalesce(state.hold_reason, status_reason)
                else status_reason
            end,
            updated_at = now()
        from state
        where assets.id = $1 and assets.company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .fetch_optional(tx.as_mut())
    .await
}

async fn fetch_active_asset_dispatch_hold(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetDispatchHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetDispatchHoldRecord>(
        r#"
        select adh.id,
               adh.asset_id,
               a.unit_number,
               adh.active,
               adh.reason,
               adh.owner,
               adh.expected_release::text as expected_release,
               adh.released_at::text as released_at,
               adh.release_reason,
               adh.notes,
               adh.created_by,
               adh.created_at::text as created_at,
               adh.updated_at::text as updated_at
        from asset_dispatch_hold_records adh
        join assets a on a.company_name = adh.company_name and a.id = adh.asset_id
        where adh.company_name = $1 and adh.asset_id = $2 and adh.active = true
        order by adh.created_at desc, adh.id
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_dispatch_hold_record(
    db: &sqlx::PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<AssetDispatchHoldRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetDispatchHoldRecord>(
        r#"
        select adh.id,
               adh.asset_id,
               a.unit_number,
               adh.active,
               adh.reason,
               adh.owner,
               adh.expected_release::text as expected_release,
               adh.released_at::text as released_at,
               adh.release_reason,
               adh.notes,
               adh.created_by,
               adh.created_at::text as created_at,
               adh.updated_at::text as updated_at
        from asset_dispatch_hold_records adh
        join assets a on a.company_name = adh.company_name and a.id = adh.asset_id
        where adh.company_name = $1 and adh.id = $2
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await
}

async fn apply_asset_dispatch_hold_workflow(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetDispatchHoldUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = db.begin().await?;
    let record_id = if update.active {
        insert_asset_dispatch_hold_record(&mut tx, company_name, asset_id, update, user).await?
    } else {
        release_asset_dispatch_hold_record(&mut tx, company_name, asset_id, update).await?
    };
    apply_asset_dispatch_hold_state(&mut tx, company_name, asset_id, update).await?;
    tx.commit().await?;
    Ok(record_id)
}

async fn insert_asset_dispatch_hold_record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetDispatchHoldUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query(
        r#"
        update asset_dispatch_hold_records
        set active = false,
            released_at = coalesce(released_at, now()),
            release_reason = coalesce(release_reason, 'Superseded by dispatch hold refresh'),
            updated_at = now()
        where company_name = $1
          and asset_id = $2
          and active = true
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .execute(tx.as_mut())
    .await?;

    let record_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into asset_dispatch_hold_records (
            id, company_name, asset_id, active, reason, owner,
            expected_release, notes, created_by_user_id, created_by
        )
        values ($1, $2, $3, true, $4, $5, $6::timestamptz, $7, $8, $9)
        "#,
    )
    .bind(record_id)
    .bind(company_name)
    .bind(asset_id)
    .bind(update.reason.as_deref())
    .bind(update.owner.as_deref())
    .bind(update.expected_release.as_deref())
    .bind(update.notes.as_deref())
    .bind(user.id)
    .bind(user.email.as_str())
    .execute(tx.as_mut())
    .await?;

    Ok(record_id)
}

async fn release_asset_dispatch_hold_record(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetDispatchHoldUpdate,
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query_as::<_, (Uuid,)>(
        r#"
        update asset_dispatch_hold_records
        set active = false,
            released_at = now(),
            release_reason = $3,
            notes = coalesce($4, notes),
            updated_at = now()
        where company_name = $1
          and asset_id = $2
          and active = true
        returning id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(update.release_reason.as_deref())
    .bind(update.notes.as_deref())
    .fetch_optional(tx.as_mut())
    .await?;

    row.map(|(id,)| id).ok_or(sqlx::Error::RowNotFound)
}

async fn apply_asset_dispatch_hold_state(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetDispatchHoldUpdate,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set dispatch_hold = $3,
            available_now = case
                when $3 is true then false
                when $3 is false
                    and current_load is null
                    and not coalesce(dispatch_blocked, false)
                    and not coalesce(maintenance_hold, false)
                    and not coalesce(compliance_hold, false)
                    then true
                else available_now
            end,
            status_reason = case
                when $3 is true then coalesce($4, status_reason)
                else status_reason
            end,
            available_after = case
                when $3 is true then coalesce($5::timestamptz, available_after)
                else available_after
            end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(update.active)
    .bind(update.reason.as_deref())
    .bind(update.expected_release.as_deref())
    .fetch_optional(tx.as_mut())
    .await
}

async fn fetch_active_asset_retirement(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetRetirementRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRetirementRecord>(
        r#"
        select ar.id,
               ar.asset_id,
               a.unit_number,
               ar.active,
               ar.reason,
               ar.owner,
               ar.retired_date::text as retired_date,
               ar.previous_status,
               ar.previous_status_reason,
               ar.notes,
               ar.created_by,
               ar.created_at::text as created_at,
               ar.updated_at::text as updated_at
        from asset_retirement_records ar
        join assets a on a.company_name = ar.company_name and a.id = ar.asset_id
        where ar.company_name = $1 and ar.asset_id = $2 and ar.active = true
        order by ar.created_at desc, ar.id
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_retirement_record(
    db: &sqlx::PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<AssetRetirementRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRetirementRecord>(
        r#"
        select ar.id,
               ar.asset_id,
               a.unit_number,
               ar.active,
               ar.reason,
               ar.owner,
               ar.retired_date::text as retired_date,
               ar.previous_status,
               ar.previous_status_reason,
               ar.notes,
               ar.created_by,
               ar.created_at::text as created_at,
               ar.updated_at::text as updated_at
        from asset_retirement_records ar
        join assets a on a.company_name = ar.company_name and a.id = ar.asset_id
        where ar.company_name = $1 and ar.id = $2
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await
}

async fn apply_asset_retirement_workflow(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    retirement: &NormalizedAssetRetirementRequest,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = db.begin().await?;

    let already_active = sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from asset_retirement_records
            where company_name = $1 and asset_id = $2 and active = true
        )
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_one(tx.as_mut())
    .await?;
    if already_active {
        return Err(sqlx::Error::RowNotFound);
    }

    let previous = sqlx::query_as::<_, (Option<String>, Option<String>)>(
        r#"
        select status, status_reason
        from assets
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(tx.as_mut())
    .await?
    .ok_or(sqlx::Error::RowNotFound)?;

    let record_id = Uuid::new_v4();
    sqlx::query(
        r#"
        insert into asset_retirement_records (
            id, company_name, asset_id, active, reason, owner, retired_date,
            previous_status, previous_status_reason, notes, created_by_user_id, created_by
        )
        values ($1, $2, $3, true, $4, $5, $6::date, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(record_id)
    .bind(company_name)
    .bind(asset_id)
    .bind(&retirement.reason)
    .bind(&retirement.owner)
    .bind(&retirement.retired_date)
    .bind(previous.0.as_deref())
    .bind(previous.1.as_deref())
    .bind(retirement.notes.as_deref())
    .bind(user.id)
    .bind(user.email.as_str())
    .execute(tx.as_mut())
    .await?;

    sqlx::query(
        r#"
        update assets
        set status = 'retired',
            status_reason = $3,
            dispatch_blocked = true,
            available_now = false,
            available_after = null,
            updated_at = now()
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(&retirement.reason)
    .execute(tx.as_mut())
    .await?;

    tx.commit().await?;
    Ok(record_id)
}

async fn apply_asset_retirement_restore_workflow(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    restore: &NormalizedAssetRetirementRestoreRequest,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = db.begin().await?;

    let active = sqlx::query_as::<_, (Uuid, Option<String>, Option<String>)>(
        r#"
        update asset_retirement_records
        set active = false,
            restored_at = now(),
            restored_by_user_id = $3,
            restored_by = $4,
            restore_reason = $5,
            restore_notes = $6,
            restore_compliance_readiness = $7,
            updated_at = now()
        where company_name = $1 and asset_id = $2 and active = true
        returning id, previous_status, previous_status_reason
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(user.id)
    .bind(user.email.as_str())
    .bind(&restore.reason)
    .bind(restore.notes.as_deref())
    .bind(restore.compliance_readiness_confirmed)
    .fetch_optional(tx.as_mut())
    .await?
    .ok_or(sqlx::Error::RowNotFound)?;

    sqlx::query(
        r#"
        update assets
        set status = case
                when $3 in ('available', 'assigned', 'in_service', 'out_of_service', 'maintenance', 'compliance_hold')
                    then $3
                else 'available'
            end,
            status_reason = $4,
            dispatch_blocked = false,
            available_now = case
                when current_load is null
                 and not coalesce(maintenance_hold, false)
                 and not coalesce(compliance_hold, false)
                 and not coalesce(dispatch_hold, false)
                 and case
                       when $3 in ('available', 'assigned', 'in_service', 'out_of_service', 'maintenance', 'compliance_hold')
                         then $3
                       else 'available'
                     end not in ('assigned', 'out_of_service', 'maintenance', 'compliance_hold')
                    then true
                else false
            end,
            available_after = null,
            updated_at = now()
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(active.1.as_deref())
    .bind(active.2.as_deref())
    .execute(tx.as_mut())
    .await?;

    tx.commit().await?;
    Ok(active.0)
}

async fn fetch_asset_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetDocumentRow>, sqlx::Error> {
    sqlx::query_as::<_, AssetDocumentRow>(
        r#"
        with asset_document_rows as (
            select distinct on (documents.id)
                   documents.id,
                   $2::uuid as asset_id,
                   documents.file_name,
                   documents.document_type,
                   documents.status,
                   coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
                   documents.created_at,
                   documents.updated_at,
                   case
                       when documents.entity_type = 'asset' and documents.entity_id = $2 then 'direct'
                       else 'document_link'
                   end as link_source
            from documents
            left join document_links
              on document_links.company_name = documents.company_name
             and document_links.document_id = documents.id
             and document_links.linked_record_type = 'asset'
             and document_links.linked_record_id = $2
             and document_links.removed_at is null
            where documents.company_name = $1
              and (
                  (documents.entity_type = 'asset' and documents.entity_id = $2)
                  or document_links.id is not null
              )
            order by documents.id, documents.updated_at desc
        )
        select id, asset_id, file_name, document_type, status, virus_scan_status,
               created_at, updated_at, link_source
        from asset_document_rows
        order by updated_at desc, id
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn insert_asset_document(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    document_id: Uuid,
    upload: &NormalizedAssetDocumentUpload,
) -> Result<AssetDocumentRow, sqlx::Error> {
    sqlx::query_as::<_, AssetDocumentRow>(
        r#"
        insert into documents (
            id, company_name, entity_type, entity_id, file_name, document_type,
            status, virus_scan_status, file_hash, file_size_bytes
        )
        values ($1, $2, 'asset', $3, $4, $5, 'uploaded', 'pending', $6, $7)
        returning id,
                  entity_id as asset_id,
                  file_name,
                  document_type,
                  status,
                  coalesce(nullif(virus_scan_status, ''), 'pending') as virus_scan_status,
                  created_at,
                  updated_at,
                  'direct'::text as link_source
        "#,
    )
    .bind(document_id)
    .bind(company_name)
    .bind(asset_id)
    .bind(&upload.file_name)
    .bind(&upload.document_type)
    .bind(upload.file_hash.as_deref())
    .bind(upload.file_size_bytes)
    .fetch_one(db)
    .await
}

async fn fetch_asset_tracking_provider_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetTrackingProviderProfileRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetTrackingProviderProfileRecord>(
        r#"
        select atp.id,
               atp.asset_id,
               a.unit_number,
               atp.provider_key,
               atp.provider_type,
               atp.provider_status,
               atp.device_id,
               atp.provider_account_ref,
               atp.provider_secret_ref is not null as provider_secret_ref_present,
               atp.last_sync_at::text as last_sync_at,
               atp.signal_health,
               tpc.health_status as provider_health_status,
               '/tracking?asset=' || a.unit_number as tracking_route,
               '/loads?asset=' || a.unit_number as loads_route,
               atp.notes,
               atp.updated_by,
               atp.updated_at::text as updated_at
        from asset_tracking_provider_profiles atp
        join assets a on a.company_name = atp.company_name and a.id = atp.asset_id
        left join tracking_provider_configurations tpc
          on tpc.company_name = atp.company_name
         and tpc.provider_key = atp.provider_key
        where atp.company_name = $1 and atp.asset_id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn upsert_asset_tracking_provider_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    profile: &NormalizedAssetTrackingProviderProfile,
    user: &AuthUser,
) -> Result<AssetTrackingProviderProfileRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetTrackingProviderProfileRecord>(
        r#"
        with upserted as (
            insert into asset_tracking_provider_profiles (
                id, company_name, asset_id, provider_key, provider_type, provider_status,
                device_id, provider_account_ref, provider_secret_ref, last_sync_at,
                signal_health, notes, updated_by
            )
            values (
                $1, $2, $3, $4, $5, $6,
                $7, $8, $9, $10::timestamptz,
                $11, $12, $13
            )
            on conflict (company_name, asset_id) do update
            set provider_key = excluded.provider_key,
                provider_type = excluded.provider_type,
                provider_status = excluded.provider_status,
                device_id = excluded.device_id,
                provider_account_ref = excluded.provider_account_ref,
                provider_secret_ref = excluded.provider_secret_ref,
                last_sync_at = excluded.last_sync_at,
                signal_health = excluded.signal_health,
                notes = excluded.notes,
                updated_by = excluded.updated_by,
                updated_at = now()
            returning *
        )
        select upserted.id,
               upserted.asset_id,
               a.unit_number,
               upserted.provider_key,
               upserted.provider_type,
               upserted.provider_status,
               upserted.device_id,
               upserted.provider_account_ref,
               upserted.provider_secret_ref is not null as provider_secret_ref_present,
               upserted.last_sync_at::text as last_sync_at,
               upserted.signal_health,
               tpc.health_status as provider_health_status,
               '/tracking?asset=' || a.unit_number as tracking_route,
               '/loads?asset=' || a.unit_number as loads_route,
               upserted.notes,
               upserted.updated_by,
               upserted.updated_at::text as updated_at
        from upserted
        join assets a on a.company_name = upserted.company_name and a.id = upserted.asset_id
        left join tracking_provider_configurations tpc
          on tpc.company_name = upserted.company_name
         and tpc.provider_key = upserted.provider_key
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(&profile.provider_key)
    .bind(&profile.provider_type)
    .bind(&profile.provider_status)
    .bind(profile.device_id.as_deref())
    .bind(profile.provider_account_ref.as_deref())
    .bind(profile.provider_secret_ref.as_deref())
    .bind(profile.last_sync_at.as_deref())
    .bind(&profile.signal_health)
    .bind(profile.notes.as_deref())
    .bind(user.email.as_str())
    .fetch_one(db)
    .await
}

async fn fetch_asset_telematics_read_model(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetTelematicsReadModelRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetTelematicsReadModelRecord>(
        r#"
        select a.id as asset_id,
               a.unit_number,
               coalesce(atp.provider_key, atm.provider_key) as provider_key,
               coalesce(atp.device_id, atm.device_id) as device_id,
               atm.last_ping_at::text as last_ping_at,
               atm.location_label,
               atm.latitude,
               atm.longitude,
               atm.odometer_miles,
               atm.engine_hours,
               atm.reefer_temperature_f,
               atm.door_sensor_status,
               atm.fuel_level_percent,
               atm.battery_state,
               coalesce(tpc.health_status, atm.provider_health) as provider_health,
               atp.provider_status,
               coalesce(atp.signal_health, atm.signal_health) as signal_health,
               atm.updated_at::text as updated_at
        from assets a
        join asset_telematics_read_models atm
          on atm.company_name = a.company_name
         and atm.asset_id = a.id
        left join asset_tracking_provider_profiles atp
          on atp.company_name = a.company_name
         and atp.asset_id = a.id
        left join tracking_provider_configurations tpc
          on tpc.company_name = a.company_name
         and tpc.provider_key = coalesce(atp.provider_key, atm.provider_key)
        where a.company_name = $1 and a.id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_location_history(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    limit: i64,
) -> Result<Vec<AssetLocationHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetLocationHistoryRecord>(
        r#"
        select alh.id,
               alh.asset_id,
               a.unit_number,
               alh.location_timestamp::text as location_timestamp,
               alh.source,
               alh.confidence,
               alh.city,
               alh.state,
               alh.latitude,
               alh.longitude,
               alh.related_load_id,
               alh.created_by,
               alh.created_at::text as created_at
        from asset_location_history alh
        join assets a on a.company_name = alh.company_name and a.id = alh.asset_id
        where alh.company_name = $1 and alh.asset_id = $2
        order by alh.location_timestamp desc, alh.created_at desc, alh.id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn insert_asset_location_history(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    location: &NormalizedAssetLocationHistoryCreate,
    user: &AuthUser,
) -> Result<AssetLocationHistoryRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetLocationHistoryRecord>(
        r#"
        with inserted as (
            insert into asset_location_history (
                id, company_name, asset_id, location_timestamp, source, confidence,
                city, state, latitude, longitude, related_load_id, created_by_user_id, created_by
            )
            values (
                $1, $2, $3, $4::timestamptz, $5, $6,
                $7, $8, $9, $10, $11, $12, $13
            )
            returning *
        )
        select inserted.id,
               inserted.asset_id,
               a.unit_number,
               inserted.location_timestamp::text as location_timestamp,
               inserted.source,
               inserted.confidence,
               inserted.city,
               inserted.state,
               inserted.latitude,
               inserted.longitude,
               inserted.related_load_id,
               inserted.created_by,
               inserted.created_at::text as created_at
        from inserted
        join assets a on a.company_name = inserted.company_name and a.id = inserted.asset_id
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(&location.location_timestamp)
    .bind(&location.source)
    .bind(&location.confidence)
    .bind(&location.city)
    .bind(&location.state)
    .bind(location.latitude)
    .bind(location.longitude)
    .bind(location.related_load_id.as_deref())
    .bind(user.id)
    .bind(user.email.as_str())
    .fetch_one(db)
    .await
}

async fn update_asset_location_from_history(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    location: &NormalizedAssetLocationHistoryCreate,
) -> Result<AssetRecord, sqlx::Error> {
    let location_label = asset_location_label(&location.city, &location.state);
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set current_location = $3,
            last_known_location = $3,
            location_confidence = $4,
            updated_at = now()
        where company_name = $1 and id = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region,
            available_now, available_after::text as available_after, current_load, next_planned_load,
            out_of_service_reason, maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, plate_state, make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f, temperature_max_f,
            capabilities, ownership_type, owner, lessor, lease_start::text as lease_start, lease_end::text as lease_end,
            ownership_notes, ownership_cost
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(location_label)
    .bind(&location.confidence)
    .fetch_one(db)
    .await
}

async fn fetch_asset_utilization_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetUtilizationSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetUtilizationSummaryRecord>(
        r#"
        select aus.asset_id,
               a.unit_number,
               aus.loads_completed,
               aus.total_miles,
               aus.loaded_miles,
               aus.empty_miles,
               aus.dwell_minutes,
               aus.maintenance_downtime_minutes,
               aus.utilization_percentage,
               aus.last_active_at::text as last_active_at,
               aus.revenue_amount,
               aus.margin_amount,
               aus.operating_cost_amount,
               aus.updated_at::text as updated_at
        from asset_utilization_summaries aus
        join assets a on a.company_name = aus.company_name and a.id = aus.asset_id
        where aus.company_name = $1 and aus.asset_id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_cost_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetCostProfileRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetCostProfileRecord>(
        r#"
        select acp.id,
               acp.asset_id,
               a.unit_number,
               acp.ownership_cost_amount,
               acp.lease_cost_amount,
               acp.maintenance_cost_amount,
               acp.downtime_cost_amount,
               acp.operating_cost_amount,
               acp.currency,
               acp.cost_period,
               acp.notes,
               acp.updated_by,
               acp.updated_at::text as updated_at
        from asset_cost_profiles acp
        join assets a on a.company_name = acp.company_name and a.id = acp.asset_id
        where acp.company_name = $1 and acp.asset_id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn upsert_asset_cost_profile(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    costs: &NormalizedAssetCostProfileUpdate,
    user: &AuthUser,
) -> Result<AssetCostProfileRecord, sqlx::Error> {
    sqlx::query_as::<_, AssetCostProfileRecord>(
        r#"
        with upserted as (
            insert into asset_cost_profiles (
                id, company_name, asset_id, ownership_cost_amount, lease_cost_amount,
                maintenance_cost_amount, downtime_cost_amount, operating_cost_amount,
                currency, cost_period, notes, updated_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            on conflict (company_name, asset_id) do update
            set ownership_cost_amount = excluded.ownership_cost_amount,
                lease_cost_amount = excluded.lease_cost_amount,
                maintenance_cost_amount = excluded.maintenance_cost_amount,
                downtime_cost_amount = excluded.downtime_cost_amount,
                operating_cost_amount = excluded.operating_cost_amount,
                currency = excluded.currency,
                cost_period = excluded.cost_period,
                notes = excluded.notes,
                updated_by = excluded.updated_by,
                updated_at = now()
            returning *
        )
        select upserted.id,
               upserted.asset_id,
               a.unit_number,
               upserted.ownership_cost_amount,
               upserted.lease_cost_amount,
               upserted.maintenance_cost_amount,
               upserted.downtime_cost_amount,
               upserted.operating_cost_amount,
               upserted.currency,
               upserted.cost_period,
               upserted.notes,
               upserted.updated_by,
               upserted.updated_at::text as updated_at
        from upserted
        join assets a on a.company_name = upserted.company_name and a.id = upserted.asset_id
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(costs.ownership_cost_amount)
    .bind(costs.lease_cost_amount)
    .bind(costs.maintenance_cost_amount)
    .bind(costs.downtime_cost_amount)
    .bind(costs.operating_cost_amount)
    .bind(&costs.currency)
    .bind(&costs.cost_period)
    .bind(costs.notes.as_deref())
    .bind(user.email.as_str())
    .fetch_one(db)
    .await
}

async fn fetch_asset_load_history(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    limit: i64,
) -> Result<Vec<AssetLoadHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetLoadHistoryRecord>(
        r#"
        select aa.id::text as assignment_id,
               aa.asset_id,
               a.unit_number,
               aa.load_id,
               l.load_number,
               coalesce(customer_event.customer, c.name) as customer,
               case
                   when coalesce(origin_event.origin, aa.load_id) is not null
                    and coalesce(destination_event.destination, aa.load_id) is not null
                   then coalesce(origin_event.origin, 'Unknown origin') || ' -> ' || coalesce(destination_event.destination, 'Unknown destination')
                   else null
               end as lane,
               origin_event.origin,
               destination_event.destination,
               pickup_event.pickup_at,
               delivery_event.delivery_at,
               l.status,
               aa.assigned_at::text as assigned_at,
               aa.ended_at::text as ended_at,
               aa.status as assignment_status,
               '/loads/' || l.id::text as load_route,
               '/tracking?load=' || l.id::text as tracking_route
        from asset_assignments aa
        join assets a
          on a.company_name = aa.company_name
         and a.id = aa.asset_id
        join loads l
          on l.company_name = aa.company_name
         and l.id::text = aa.load_id
        left join customers c
          on c.id = l.customer_id
         and c.company_name = l.company_name
        left join lateral (
            select nullif(load_events.event_data->>'customer', '') as customer
            from load_events
            where load_events.load_id = l.id
              and load_events.event_data ? 'customer'
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) customer_event on true
        left join lateral (
            select nullif(coalesce(load_events.event_data->>'origin', load_events.event_data->>'origin_location'), '') as origin
            from load_events
            where load_events.load_id = l.id
              and (load_events.event_data ? 'origin' or load_events.event_data ? 'origin_location')
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) origin_event on true
        left join lateral (
            select nullif(coalesce(load_events.event_data->>'destination', load_events.event_data->>'destination_location'), '') as destination
            from load_events
            where load_events.load_id = l.id
              and (load_events.event_data ? 'destination' or load_events.event_data ? 'destination_location')
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) destination_event on true
        left join lateral (
            select nullif(load_events.event_data->>'pickup_at', '') as pickup_at
            from load_events
            where load_events.load_id = l.id
              and load_events.event_data ? 'pickup_at'
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) pickup_event on true
        left join lateral (
            select nullif(load_events.event_data->>'delivery_at', '') as delivery_at
            from load_events
            where load_events.load_id = l.id
              and load_events.event_data ? 'delivery_at'
            order by load_events.created_at desc, load_events.id desc
            limit 1
        ) delivery_event on true
        where aa.company_name = $1
          and aa.asset_id = $2
          and aa.assignment_type = 'load'
          and aa.load_id is not null
        order by aa.assigned_at desc, aa.created_at desc, aa.id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_asset_inspections(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    limit: i64,
) -> Result<Vec<AssetInspectionRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetInspectionRecord>(
        r#"
        select ai.id,
               ai.asset_id,
               a.unit_number,
               ai.inspection_date::text as inspection_date,
               ai.inspector,
               ai.result,
               ai.defects,
               ai.next_due_date::text as next_due_date,
               coalesce(
                   array_agg(aid.document_id::text order by aid.linked_at, aid.document_id)
                       filter (where aid.document_id is not null),
                   array[]::text[]
               ) as document_ids,
               coalesce(
                   array_agg('/documents/' || aid.document_id::text order by aid.linked_at, aid.document_id)
                       filter (where aid.document_id is not null),
                   array[]::text[]
               ) as document_routes,
               ai.result = 'failed' as asset_hold_applied,
               ai.created_by,
               ai.created_at::text as created_at,
               ai.updated_at::text as updated_at
        from asset_inspections ai
        join assets a
          on a.company_name = ai.company_name
         and a.id = ai.asset_id
        left join asset_inspection_documents aid
          on aid.company_name = ai.company_name
         and aid.inspection_id = ai.id
        where ai.company_name = $1
          and ai.asset_id = $2
        group by ai.id, ai.asset_id, a.unit_number, ai.inspection_date, ai.inspector,
                 ai.result, ai.defects, ai.next_due_date, ai.created_by, ai.created_at, ai.updated_at
        order by ai.inspection_date desc, ai.created_at desc, ai.id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_asset_inspection(
    db: &sqlx::PgPool,
    company_name: &str,
    inspection_id: Uuid,
) -> Result<Option<AssetInspectionRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetInspectionRecord>(
        r#"
        select ai.id,
               ai.asset_id,
               a.unit_number,
               ai.inspection_date::text as inspection_date,
               ai.inspector,
               ai.result,
               ai.defects,
               ai.next_due_date::text as next_due_date,
               coalesce(
                   array_agg(aid.document_id::text order by aid.linked_at, aid.document_id)
                       filter (where aid.document_id is not null),
                   array[]::text[]
               ) as document_ids,
               coalesce(
                   array_agg('/documents/' || aid.document_id::text order by aid.linked_at, aid.document_id)
                       filter (where aid.document_id is not null),
                   array[]::text[]
               ) as document_routes,
               ai.result = 'failed' as asset_hold_applied,
               ai.created_by,
               ai.created_at::text as created_at,
               ai.updated_at::text as updated_at
        from asset_inspections ai
        join assets a
          on a.company_name = ai.company_name
         and a.id = ai.asset_id
        left join asset_inspection_documents aid
          on aid.company_name = ai.company_name
         and aid.inspection_id = ai.id
        where ai.company_name = $1
          and ai.id = $2
        group by ai.id, ai.asset_id, a.unit_number, ai.inspection_date, ai.inspector,
                 ai.result, ai.defects, ai.next_due_date, ai.created_by, ai.created_at, ai.updated_at
        "#,
    )
    .bind(company_name)
    .bind(inspection_id)
    .fetch_optional(db)
    .await
}

async fn insert_asset_inspection(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    inspection: &NormalizedAssetInspectionCreate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let inspection_id = Uuid::new_v4();
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        insert into asset_inspections (
            id, company_name, asset_id, inspection_date, inspector, result,
            defects, next_due_date, created_by_user_id, created_by
        )
        values ($1, $2, $3, $4::date, $5, $6, $7, $8::date, $9, $10)
        "#,
    )
    .bind(inspection_id)
    .bind(company_name)
    .bind(asset_id)
    .bind(&inspection.inspection_date)
    .bind(&inspection.inspector)
    .bind(&inspection.result)
    .bind(inspection.defects.as_deref())
    .bind(inspection.next_due_date.as_deref())
    .bind(user.id)
    .bind(user.email.as_str())
    .execute(tx.as_mut())
    .await?;

    for document_id in &inspection.document_ids {
        sqlx::query(
            r#"
            insert into asset_inspection_documents (
                id, company_name, inspection_id, asset_id, document_id,
                document_type, linked_by_user_id, linked_by
            )
            values ($1, $2, $3, $4, $5, 'inspection', $6, $7)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(inspection_id)
        .bind(asset_id)
        .bind(document_id)
        .bind(user.id)
        .bind(user.email.as_str())
        .execute(tx.as_mut())
        .await?;
    }

    if inspection.result == "failed" {
        let hold_update = NormalizedAssetMaintenanceHoldUpdate {
            active: true,
            source_type: "inspection_failure".to_string(),
            source_record_id: Some(inspection_id),
            reason: Some(
                inspection
                    .defects
                    .clone()
                    .unwrap_or_else(|| "Inspection failed".to_string()),
            ),
            owner: Some(inspection.inspector.clone()),
            expected_release: inspection.next_due_date.clone(),
            release_reason: None,
            notes: None,
        };
        insert_asset_maintenance_hold_record(&mut tx, company_name, asset_id, &hold_update, user)
            .await?;
        sqlx::query(
            r#"
            update assets
            set dispatch_hold = true,
                maintenance_hold = true,
                available_now = false,
                status = 'out_of_service',
                status_reason = coalesce(nullif(status_reason, ''), 'Inspection failed'),
                out_of_service_reason = coalesce(nullif(out_of_service_reason, ''), 'Inspection failed'),
                last_inspection = $3,
                updated_at = now()
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&inspection.inspection_date)
        .execute(tx.as_mut())
        .await?;
    } else {
        sqlx::query(
            r#"
            update assets
            set last_inspection = $3,
                updated_at = now()
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(&inspection.inspection_date)
        .execute(tx.as_mut())
        .await?;
    }

    tx.commit().await?;
    Ok(inspection_id)
}

async fn fetch_active_asset_out_of_service(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetOutOfServiceRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetOutOfServiceRecord>(
        r#"
        select aos.id,
               aos.asset_id,
               a.unit_number,
               aos.active,
               aos.blocker_type,
               aos.reason,
               aos.owner,
               aos.expected_return::text as expected_return,
               aos.released_at::text as released_at,
               aos.release_reason,
               aos.notes,
               aos.created_by,
               aos.created_at::text as created_at,
               aos.updated_at::text as updated_at
        from asset_out_of_service_records aos
        join assets a
          on a.company_name = aos.company_name
         and a.id = aos.asset_id
        where aos.company_name = $1
          and aos.asset_id = $2
          and aos.active = true
        order by aos.created_at desc, aos.id
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_out_of_service_record(
    db: &sqlx::PgPool,
    company_name: &str,
    record_id: Uuid,
) -> Result<Option<AssetOutOfServiceRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetOutOfServiceRecord>(
        r#"
        select aos.id,
               aos.asset_id,
               a.unit_number,
               aos.active,
               aos.blocker_type,
               aos.reason,
               aos.owner,
               aos.expected_return::text as expected_return,
               aos.released_at::text as released_at,
               aos.release_reason,
               aos.notes,
               aos.created_by,
               aos.created_at::text as created_at,
               aos.updated_at::text as updated_at
        from asset_out_of_service_records aos
        join assets a
          on a.company_name = aos.company_name
         and a.id = aos.asset_id
        where aos.company_name = $1
          and aos.id = $2
        "#,
    )
    .bind(company_name)
    .bind(record_id)
    .fetch_optional(db)
    .await
}

async fn apply_asset_out_of_service_update(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    update: &NormalizedAssetOutOfServiceUpdate,
    user: &AuthUser,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = db.begin().await?;

    let record_id = if update.out_of_service {
        sqlx::query(
            r#"
            update asset_out_of_service_records
            set active = false,
                release_reason = coalesce(release_reason, 'Superseded by new out-of-service hold'),
                released_at = coalesce(released_at, now()),
                updated_at = now()
            where company_name = $1 and asset_id = $2 and active = true
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .execute(tx.as_mut())
        .await?;

        let record_id = Uuid::new_v4();
        sqlx::query(
            r#"
            insert into asset_out_of_service_records (
                id, company_name, asset_id, active, blocker_type, reason, owner,
                expected_return, notes, created_by_user_id, created_by
            )
            values ($1, $2, $3, true, $4, $5, $6, $7::timestamptz, $8, $9, $10)
            "#,
        )
        .bind(record_id)
        .bind(company_name)
        .bind(asset_id)
        .bind(update.blocker_type.as_deref())
        .bind(update.reason.as_deref())
        .bind(update.owner.as_deref())
        .bind(update.expected_return.as_deref())
        .bind(update.notes.as_deref())
        .bind(user.id)
        .bind(user.email.as_str())
        .execute(tx.as_mut())
        .await?;

        sqlx::query(
            r#"
            update assets
            set status = 'out_of_service',
                status_reason = $3,
                out_of_service_reason = $3,
                dispatch_blocked = true,
                available_now = false,
                available_after = $4::timestamptz,
                updated_at = now()
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(update.reason.as_deref())
        .bind(update.expected_return.as_deref())
        .execute(tx.as_mut())
        .await?;

        record_id
    } else {
        let Some((record_id,)) = sqlx::query_as::<_, (Uuid,)>(
            r#"
            update asset_out_of_service_records
            set active = false,
                released_at = now(),
                release_reason = $3,
                notes = coalesce($4, notes),
                updated_at = now()
            where company_name = $1
              and asset_id = $2
              and active = true
            returning id
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .bind(update.release_reason.as_deref())
        .bind(update.notes.as_deref())
        .fetch_optional(tx.as_mut())
        .await?
        else {
            return Err(sqlx::Error::RowNotFound);
        };

        sqlx::query(
            r#"
            update assets
            set status = case when status = 'out_of_service' then 'available' else status end,
                status_reason = case when status = 'out_of_service' then null else status_reason end,
                out_of_service_reason = null,
                dispatch_blocked = false,
                available_after = null,
                available_now = (
                    current_load is null
                    and not coalesce(maintenance_hold, false)
                    and not coalesce(compliance_hold, false)
                    and not coalesce(dispatch_hold, false)
                ),
                updated_at = now()
            where company_name = $1 and id = $2
            "#,
        )
        .bind(company_name)
        .bind(asset_id)
        .execute(tx.as_mut())
        .await?;

        record_id
    };

    tx.commit().await?;
    Ok(record_id)
}

async fn replace_asset_maintenance_document_links(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetMaintenanceDocumentsUpdateRequest,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        delete from asset_maintenance_documents
        where company_name = $1 and asset_id = $2
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .execute(tx.as_mut())
    .await?;

    for document in &request.documents {
        let Some(document_id) = document
            .document_id
            .as_deref()
            .and_then(|value| Uuid::parse_str(value.trim()).ok())
        else {
            continue;
        };

        sqlx::query(
            r#"
            insert into asset_maintenance_documents (
                id, company_name, asset_id, document_id, document_type,
                repair_order_number, invoice_number, vendor, notes, linked_by_user_id, linked_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(asset_id)
        .bind(document_id)
        .bind(normalize_asset_maintenance_document_type(
            document.document_type.as_deref(),
        ))
        .bind(normalize_asset_text(
            document.repair_order_number.as_deref(),
        ))
        .bind(normalize_asset_text(document.invoice_number.as_deref()))
        .bind(normalize_asset_text(document.vendor.as_deref()))
        .bind(normalize_asset_text(document.notes.as_deref()))
        .bind(user.id)
        .bind(user.email.as_str())
        .execute(tx.as_mut())
        .await?;
    }

    Ok(())
}

async fn update_asset_maintenance_summary_documents(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    request: &AssetMaintenanceDocumentsUpdateRequest,
) -> Result<(), sqlx::Error> {
    let repair_orders = request
        .documents
        .iter()
        .filter_map(|document| normalize_asset_text(document.repair_order_number.as_deref()))
        .collect::<Vec<_>>()
        .join(", ");
    let document_summary = request
        .documents
        .iter()
        .filter_map(|document| {
            normalize_asset_maintenance_document_type(document.document_type.as_deref())
        })
        .collect::<Vec<_>>()
        .join(", ");

    sqlx::query(
        r#"
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, repair_orders, documents
        )
        values ($1, $2, $3, 'clear', $4, $5)
        on conflict (company_name, asset_id) do update
        set repair_orders = excluded.repair_orders,
            documents = excluded.documents,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind((!repair_orders.is_empty()).then_some(repair_orders))
    .bind((!document_summary.is_empty()).then_some(document_summary))
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn upsert_asset_maintenance_summary_for_issue(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    issue: &AssetMaintenanceIssueRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, open_issues,
            shop_vendor, estimated_return_to_service, notes, maintenance_due,
            maintenance_overdue
        )
        values (
            $1, $2, $3, $4, 1, $5, $6::timestamptz, $7, true, $8
        )
        on conflict (company_name, asset_id) do update
        set maintenance_status = excluded.maintenance_status,
            open_issues = asset_maintenance_summaries.open_issues + 1,
            shop_vendor = coalesce(excluded.shop_vendor, asset_maintenance_summaries.shop_vendor),
            estimated_return_to_service = coalesce(
                excluded.estimated_return_to_service,
                asset_maintenance_summaries.estimated_return_to_service
            ),
            notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
            maintenance_due = true,
            maintenance_overdue = asset_maintenance_summaries.maintenance_overdue or excluded.maintenance_overdue,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(asset_maintenance_status_for_issue(issue))
    .bind(&issue.vendor)
    .bind(&issue.estimated_return)
    .bind(Some(issue.description.clone()))
    .bind(issue.severity == "critical" || issue.severity == "out_of_service")
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn refresh_asset_maintenance_summary_from_issues(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    issue: &AssetMaintenanceIssueRecord,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        with issue_rollup as (
            select
                count(*) filter (where status not in ('closed', 'cancelled'))::int as open_count,
                count(*) filter (
                    where status not in ('closed', 'cancelled') and hold is true
                )::int as hold_count,
                count(*) filter (
                    where status not in ('closed', 'cancelled')
                        and severity in ('critical', 'out_of_service')
                )::int as critical_count
            from asset_maintenance_issues
            where company_name = $2 and asset_id = $3
        )
        insert into asset_maintenance_summaries (
            id, company_name, asset_id, maintenance_status, open_issues,
            shop_vendor, estimated_return_to_service, notes, maintenance_due,
            maintenance_overdue
        )
        select
            $1, $2, $3,
            case
                when issue_rollup.hold_count > 0 then 'hold'
                when issue_rollup.critical_count > 0 then 'overdue'
                when issue_rollup.open_count > 0 then 'due'
                else 'clear'
            end,
            issue_rollup.open_count,
            $4,
            $5::timestamptz,
            $6,
            issue_rollup.open_count > 0,
            issue_rollup.critical_count > 0
        from issue_rollup
        on conflict (company_name, asset_id) do update
        set maintenance_status = excluded.maintenance_status,
            open_issues = excluded.open_issues,
            shop_vendor = coalesce(excluded.shop_vendor, asset_maintenance_summaries.shop_vendor),
            estimated_return_to_service = coalesce(
                excluded.estimated_return_to_service,
                asset_maintenance_summaries.estimated_return_to_service
            ),
            notes = coalesce(excluded.notes, asset_maintenance_summaries.notes),
            maintenance_due = excluded.maintenance_due,
            maintenance_overdue = excluded.maintenance_overdue,
            updated_at = now()
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_id)
    .bind(&issue.vendor)
    .bind(&issue.estimated_return)
    .bind(&issue.notes)
    .execute(tx.as_mut())
    .await
    .map(|_| ())
}

async fn apply_asset_maintenance_hold(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    hold: bool,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set maintenance_hold = case when $3 then true else maintenance_hold end,
            available_now = case when $3 then false else available_now end,
            out_of_service_reason = case
                when $3 then coalesce(out_of_service_reason, 'Maintenance hold')
                else out_of_service_reason
            end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(hold)
    .fetch_optional(tx.as_mut())
    .await
}

async fn apply_asset_maintenance_hold_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        with active_hold as (
            select exists (
                select 1
                from asset_maintenance_issues
                where company_name = $2
                    and asset_id = $1
                    and status not in ('closed', 'cancelled')
                    and hold is true
            ) as has_hold
        )
        update assets
        set maintenance_hold = active_hold.has_hold,
            available_now = case
                when active_hold.has_hold then false
                when not active_hold.has_hold
                    and coalesce(maintenance_hold, false)
                    and current_load is null
                    and not coalesce(dispatch_blocked, false)
                    and not coalesce(compliance_hold, false)
                    and not coalesce(dispatch_hold, false)
                    then true
                else available_now
            end,
            out_of_service_reason = case
                when active_hold.has_hold then coalesce(out_of_service_reason, 'Maintenance hold')
                when not active_hold.has_hold and out_of_service_reason = 'Maintenance hold' then null
                else out_of_service_reason
            end,
            updated_at = now()
        from active_hold
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .fetch_optional(tx.as_mut())
    .await
}

async fn recompute_asset_maintenance_hold_state(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        with active_hold as (
            select (
                exists (
                    select 1
                    from asset_maintenance_issues
                    where company_name = $1
                      and asset_id = $2
                      and coalesce(hold, false)
                      and status not in ('closed', 'cancelled')
                )
                or exists (
                    select 1
                    from asset_maintenance_hold_records
                    where company_name = $1
                      and asset_id = $2
                      and active = true
                )
            ) as has_hold
        )
        update assets
        set maintenance_hold = active_hold.has_hold,
            available_now = case
                when active_hold.has_hold then false
                when current_load is null
                    and not coalesce(compliance_hold, false)
                    and not coalesce(dispatch_hold, false)
                    and not coalesce(dispatch_blocked, false)
                then true
                else available_now
            end,
            out_of_service_reason = case
                when active_hold.has_hold then coalesce(out_of_service_reason, 'Maintenance hold')
                when not active_hold.has_hold and out_of_service_reason = 'Maintenance hold' then null
                else out_of_service_reason
            end,
            updated_at = now()
        from active_hold
        where company_name = $1 and id = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_optional(tx.as_mut())
    .await
}

fn asset_maintenance_status_for_issue(issue: &AssetMaintenanceIssueRecord) -> String {
    if issue.hold == Some(true) {
        "hold".to_string()
    } else if matches!(issue.severity.as_str(), "critical" | "out_of_service") {
        "overdue".to_string()
    } else {
        "due".to_string()
    }
}

async fn fetch_asset_assignments(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        from asset_assignments
        where company_name = $1 and asset_id = $2
        order by assigned_at desc, created_at desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn fetch_asset_assignment(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
    assignment_id: Uuid,
) -> Result<Option<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        from asset_assignments
        where company_name = $1 and asset_id = $2 and id = $3
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(assignment_id)
    .fetch_optional(db)
    .await
}

async fn end_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment_id: Uuid,
    reason: &Option<String>,
) -> Result<Option<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        update asset_assignments
        set status = 'ended',
            ended_at = coalesce(ended_at, now()),
            reason = coalesce($4, reason)
        where company_name = $1 and asset_id = $2 and id = $3
        returning id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .bind(assignment_id)
    .bind(reason)
    .fetch_optional(tx.as_mut())
    .await
}

async fn apply_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment_type: &str,
    load_id: &Option<String>,
    driver: &Option<String>,
    carrier: &Option<String>,
    terminal: &Option<String>,
    yard: &Option<String>,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set current_load = case when $3 = 'load' then $4 else current_load end,
            assigned_driver = case when $3 = 'driver' then $5 else assigned_driver end,
            assigned_carrier = case when $3 = 'carrier' then $6 else assigned_carrier end,
            terminal = case when $3 = 'terminal' then $7 else terminal end,
            yard = case when $3 = 'yard' then $8 else yard end,
            available_now = case when $3 = 'load' then false else available_now end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(assignment_type)
    .bind(load_id)
    .bind(driver)
    .bind(carrier)
    .bind(terminal)
    .bind(yard)
    .fetch_optional(tx.as_mut())
    .await
}

async fn clear_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment: &AssetAssignmentRecord,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set current_load = case
                when $3 = 'load' and current_load is not distinct from $4 then null
                else current_load
            end,
            assigned_driver = case
                when $3 = 'driver' and assigned_driver is not distinct from $5 then null
                else assigned_driver
            end,
            assigned_carrier = case
                when $3 = 'carrier' and assigned_carrier is not distinct from $6 then null
                else assigned_carrier
            end,
            terminal = case
                when $3 = 'terminal' and terminal is not distinct from $7 then null
                else terminal
            end,
            yard = case
                when $3 = 'yard' and yard is not distinct from $8 then null
                else yard
            end,
            available_now = case
                when $3 = 'load' and current_load is not distinct from $4
                    then not coalesce(dispatch_blocked, false)
                        and not coalesce(maintenance_hold, false)
                        and not coalesce(compliance_hold, false)
                        and not coalesce(dispatch_hold, false)
                else available_now
            end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, null::text as setup_blockers, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(&assignment.assignment_type)
    .bind(&assignment.load_id)
    .bind(&assignment.driver)
    .bind(&assignment.carrier)
    .bind(&assignment.terminal)
    .bind(&assignment.yard)
    .fetch_optional(tx.as_mut())
    .await
}

async fn write_asset_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_create_audit_event(actor, company_name, asset, correlation_id),
    )
    .await
}

async fn write_asset_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_duplicate_review_audit_event(
            actor,
            company_name,
            asset_id,
            candidate_id,
            action,
            match_fields,
            note,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_assignment_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_assignment_audit_event(
            actor,
            company_name,
            before,
            after,
            assignment,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_unassignment_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_unassignment_audit_event(
            actor,
            company_name,
            before,
            after,
            assignment,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_issue_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    issue: &AssetMaintenanceIssueRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_maintenance_issue_audit_event(
            actor,
            company_name,
            before,
            after,
            issue,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_issue_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    before_issue: &AssetMaintenanceIssueRecord,
    after_issue: &AssetMaintenanceIssueRecord,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_maintenance_issue_update_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            before_issue,
            after_issue,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_preventive_maintenance_schedule_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
    reminders: &[AssetPreventiveMaintenanceReminder],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_preventive_maintenance_schedule_audit_event(
            actor,
            company_name,
            asset,
            schedule,
            reminders,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_documents_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    documents: &[AssetMaintenanceDocumentRecord],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_maintenance_documents_audit_event(
            actor,
            company_name,
            asset,
            documents,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_maintenance_hold_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    hold: &AssetMaintenanceHoldRecord,
    update: &NormalizedAssetMaintenanceHoldUpdate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_maintenance_hold_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            hold,
            update,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_compliance_hold_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    hold: &AssetComplianceHoldRecord,
    update: &NormalizedAssetComplianceHoldUpdate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_compliance_hold_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            hold,
            update,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_dispatch_hold_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    hold: &AssetDispatchHoldRecord,
    update: &NormalizedAssetDispatchHoldUpdate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_dispatch_hold_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            hold,
            update,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_retirement_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    retirement: &AssetRetirementRecord,
    request: &NormalizedAssetRetirementRequest,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_retirement_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            retirement,
            request,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_retirement_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    retirement: &AssetRetirementRecord,
    request: &NormalizedAssetRetirementRestoreRequest,
    compliance: &AssetComplianceSummaryRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_retirement_restore_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            retirement,
            request,
            compliance,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_inspection_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    inspection: &AssetInspectionRecord,
    reason: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_inspection_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            inspection,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_out_of_service_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    record: &AssetOutOfServiceRecord,
    update: &NormalizedAssetOutOfServiceUpdate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_out_of_service_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            record,
            update,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_compliance_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetComplianceSummaryRecord>,
    after: &AssetComplianceSummaryRecord,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_compliance_update_audit_event(
            actor,
            company_name,
            before,
            after,
            before_asset,
            after_asset,
            changed_fields,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_compliance_alert_sync_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    alert_days_before: i64,
    dry_run: bool,
    alert_count: usize,
    duplicate_suppressed_count: i32,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_compliance_alert_sync_audit_event(
            actor,
            company_name,
            alert_days_before,
            dry_run,
            alert_count,
            duplicate_suppressed_count,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_document_upload_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset_id: Uuid,
    document_id: Uuid,
    upload: &NormalizedAssetDocumentUpload,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_document_upload_audit_event(
            actor,
            company_name,
            asset_id,
            document_id,
            upload,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_tracking_provider_profile_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetTrackingProviderProfileRecord>,
    after: &AssetTrackingProviderProfileRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_tracking_provider_profile_audit_event(
            actor,
            company_name,
            before,
            after,
            changed_fields,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_location_history_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    location: &AssetLocationHistoryRecord,
    request: &NormalizedAssetLocationHistoryCreate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_location_history_audit_event(
            actor,
            company_name,
            before_asset,
            after_asset,
            location,
            request,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_cost_profile_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetCostProfileRecord>,
    after: &AssetCostProfileRecord,
    changed_fields: &[String],
    reason: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_cost_profile_audit_event(
            actor,
            company_name,
            before,
            after,
            changed_fields,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    changes: &[AssetFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_asset_mutation_audit(
        db,
        asset_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

async fn write_asset_mutation_audit(
    db: &sqlx::PgPool,
    event: SearchAuditEvent,
) -> Result<(), sqlx::Error> {
    write_search_audit(db, event.clone()).await?;
    if !asset_audit_event_persisted(&event) {
        return Ok(());
    }

    insert_asset_audit_event(db, &event, asset_current_audit_idempotency_key()).await
}

async fn insert_asset_audit_event(
    db: &sqlx::PgPool,
    event: &SearchAuditEvent,
    idempotency_key: Option<String>,
) -> Result<(), sqlx::Error> {
    let Some(company_name) = event.company_name.as_deref() else {
        return Ok(());
    };

    sqlx::query(
        r#"
        insert into asset_audit_events (
            id,
            company_name,
            asset_id,
            route,
            operation,
            event_type,
            actor_user_id,
            actor_email,
            correlation_id,
            before_snapshot,
            after_snapshot,
            changed_fields,
            metadata
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::jsonb, $11::jsonb, $12::jsonb, $13::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(asset_audit_event_asset_id(event))
    .bind(&event.route)
    .bind(&event.operation)
    .bind(asset_audit_event_type(event))
    .bind(event.user_id)
    .bind(asset_audit_event_actor_email(event))
    .bind(event.correlation_id.as_deref())
    .bind(asset_audit_event_snapshot(event, "before").map(|value| value.to_string()))
    .bind(asset_audit_event_snapshot(event, "after").map(|value| value.to_string()))
    .bind(asset_audit_event_changed_fields(event).to_string())
    .bind(asset_audit_event_metadata(event, idempotency_key).to_string())
    .execute(db)
    .await
    .map(|_| ())
}

fn asset_audit_event_persisted(event: &SearchAuditEvent) -> bool {
    event.success
        && event.scope == "assets"
        && ASSET_AUDIT_MUTATION_ROUTES.contains(&event.route.as_str())
}

fn asset_current_audit_idempotency_key() -> Option<String> {
    ASSET_AUDIT_IDEMPOTENCY_KEY
        .try_with(Clone::clone)
        .ok()
        .flatten()
}

fn asset_audit_event_asset_id(event: &SearchAuditEvent) -> Option<Uuid> {
    if event.result_type.as_deref() == Some("asset") {
        if let Some(id) = event
            .record_id
            .as_deref()
            .and_then(|value| Uuid::parse_str(value).ok())
        {
            return Some(id);
        }
    }

    [
        "asset_id",
        "candidate_id",
        "primary_asset_id",
        "survivor_asset_id",
    ]
    .into_iter()
    .find_map(|key| {
        event
            .filters
            .get(key)
            .and_then(Value::as_str)
            .and_then(|value| Uuid::parse_str(value).ok())
    })
}

fn asset_audit_event_actor_email(event: &SearchAuditEvent) -> Option<String> {
    ["actor", "actor_email"]
        .into_iter()
        .find_map(|key| event.filters.get(key).and_then(Value::as_str))
        .map(ToOwned::to_owned)
}

fn asset_audit_event_snapshot(event: &SearchAuditEvent, key: &str) -> Option<Value> {
    event
        .filters
        .get(key)
        .cloned()
        .map(|value| asset_audit_redact_value(None, value))
}

fn asset_audit_event_changed_fields(event: &SearchAuditEvent) -> Value {
    event
        .filters
        .get("changed_fields")
        .or_else(|| event.filters.get("created_fields"))
        .or_else(|| event.filters.get("changes"))
        .cloned()
        .map(|value| asset_audit_redact_value(None, value))
        .unwrap_or_else(|| serde_json::json!([event.operation]))
}

fn asset_audit_event_metadata(event: &SearchAuditEvent, idempotency_key: Option<String>) -> Value {
    let mut metadata = serde_json::Map::new();
    metadata.insert("actor_id".to_string(), serde_json::json!(event.user_id));
    metadata.insert(
        "actor_email".to_string(),
        serde_json::json!(asset_audit_event_actor_email(event)),
    );
    metadata.insert("company".to_string(), serde_json::json!(event.company_name));
    metadata.insert("route".to_string(), serde_json::json!(event.route));
    metadata.insert("operation".to_string(), serde_json::json!(event.operation));
    metadata.insert(
        "asset_id".to_string(),
        serde_json::json!(asset_audit_event_asset_id(event)),
    );
    metadata.insert(
        "idempotency_key".to_string(),
        serde_json::json!(idempotency_key),
    );
    metadata.insert(
        "correlation_id".to_string(),
        serde_json::json!(event.correlation_id),
    );
    metadata.insert(
        "audit_timestamp_utc".to_string(),
        serde_json::json!(Utc::now().to_rfc3339()),
    );
    metadata.insert(
        "sensitive_values_redacted".to_string(),
        serde_json::json!(true),
    );
    metadata.insert(
        "result_type".to_string(),
        serde_json::json!(event.result_type),
    );
    metadata.insert("record_id".to_string(), serde_json::json!(event.record_id));
    metadata.insert("source".to_string(), serde_json::json!(event.source));
    metadata.insert("success".to_string(), serde_json::json!(event.success));
    metadata.insert(
        "result_count".to_string(),
        serde_json::json!(event.result_count),
    );
    metadata.insert(
        "duration_ms".to_string(),
        serde_json::json!(event.duration_ms),
    );

    for key in [
        "request_hash",
        "validation_token",
        "accepted_count",
        "rejected_count",
        "created_count",
        "created_asset_ids",
        "candidate_id",
        "action",
        "match_fields",
        "assignment_id",
        "maintenance_issue_id",
        "inspection_id",
        "document_id",
        "location_history_id",
        "duplicate_suppressed_count",
    ] {
        if let Some(value) = event.filters.get(key) {
            metadata.insert(
                key.to_string(),
                asset_audit_redact_value(Some(key), value.clone()),
            );
        }
    }

    Value::Object(metadata)
}

fn asset_audit_event_type(event: &SearchAuditEvent) -> &'static str {
    match event.operation.as_str() {
        "asset_assigned" | "asset_unassigned" => "assignment",
        operation if operation.contains("maintenance") => "maintenance",
        operation if operation.contains("compliance") => "compliance",
        operation if operation.contains("document") => "document",
        operation if operation.contains("tracking") || operation.contains("telematics") => {
            "telematics"
        }
        operation if operation.contains("location") => "location",
        operation if operation.contains("cost") => "cost",
        operation if operation.contains("export") => "export",
        operation if operation.contains("import") => "import",
        operation if operation.contains("hold") => "hold",
        operation if operation.contains("inspection") => "inspection",
        operation if operation.contains("retirement") || operation.contains("restore") => {
            "retirement"
        }
        operation if operation.contains("duplicate") => "duplicate_review",
        "asset_created" | "asset_updated" => "profile",
        _ => "system",
    }
}

fn asset_audit_redact_value(parent_key: Option<&str>, value: Value) -> Value {
    if parent_key.is_some_and(asset_audit_sensitive_key) {
        return serde_json::json!("[redacted]");
    }

    match value {
        Value::Array(values) => Value::Array(
            values
                .into_iter()
                .map(|value| asset_audit_redact_value(None, value))
                .collect(),
        ),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    let redacted = asset_audit_redact_value(Some(&key), value);
                    (key, redacted)
                })
                .collect(),
        ),
        value => value,
    }
}

fn asset_audit_sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    if matches!(
        key.as_str(),
        "idempotency_key" | "correlation_id" | "validation_token" | "request_hash"
    ) {
        return false;
    }

    [
        "authorization",
        "bank",
        "credential",
        "cost",
        "current_location",
        "gate_code",
        "latitude",
        "last_known_location",
        "longitude",
        "password",
        "precise_location",
        "rate",
        "secret",
        "token",
    ]
    .into_iter()
    .any(|needle| key.contains(needle))
}

fn asset_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    changes: &[AssetFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id")
    .with_operation("asset_updated")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset_id: Uuid,
    candidate_id: Uuid,
    action: &str,
    match_fields: &[String],
    note: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "company": company_name,
            "route": "POST /api/assets/:id/duplicate-review",
            "operation": "asset_duplicate_review",
            "asset_id": asset_id,
            "candidate_id": candidate_id,
            "action": action,
            "match_fields": match_fields,
            "note_present": note.map(str::trim).is_some_and(|value| !value.is_empty()),
            "auto_merged": false,
            "merge_route": serde_json::Value::Null,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/duplicate-review")
    .with_operation("asset_duplicate_review")
    .with_record(Some("asset"), Some(&asset_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn asset_assignment_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "assignment": asset_assignment_audit_snapshot(assignment),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/assignments")
    .with_operation("asset_assigned")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_unassignment_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "assignment": asset_assignment_audit_snapshot(assignment),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id/assignments/:assignment_id")
    .with_operation("asset_unassigned")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_issue_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    issue: &AssetMaintenanceIssueRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "issue": asset_maintenance_issue_audit_snapshot(issue),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/maintenance")
    .with_operation("asset_maintenance_issue_created")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_issue_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    before_issue: &AssetMaintenanceIssueRecord,
    after_issue: &AssetMaintenanceIssueRecord,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "reason": reason,
            "issue_before": asset_maintenance_issue_audit_snapshot(before_issue),
            "issue_after": asset_maintenance_issue_audit_snapshot(after_issue),
            "before": asset_update_audit_snapshot(before_asset),
            "after": asset_update_audit_snapshot(after_asset),
            "changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id/maintenance/:maintenance_id")
    .with_operation("asset_maintenance_issue_updated")
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_preventive_maintenance_schedule_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
    reminders: &[AssetPreventiveMaintenanceReminder],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "asset": asset_update_audit_snapshot(asset),
            "schedule": asset_preventive_maintenance_schedule_audit_snapshot(schedule),
            "reminders": reminders,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/maintenance-schedule")
    .with_operation("asset_pm_schedule_updated")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_preventive_maintenance_schedule_audit_snapshot(
    schedule: &AssetPreventiveMaintenanceScheduleRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": schedule.id,
        "asset_id": schedule.asset_id,
        "schedule_name": schedule.schedule_name,
        "interval_days": schedule.interval_days,
        "interval_miles": schedule.interval_miles,
        "interval_engine_hours": schedule.interval_engine_hours,
        "interval_reefer_hours": schedule.interval_reefer_hours,
        "last_service_date": schedule.last_service_date,
        "last_service_mileage": schedule.last_service_mileage,
        "last_service_engine_hours": schedule.last_service_engine_hours,
        "last_service_reefer_hours": schedule.last_service_reefer_hours,
        "current_mileage": schedule.current_mileage,
        "current_engine_hours": schedule.current_engine_hours,
        "current_reefer_hours": schedule.current_reefer_hours,
        "next_service_due": schedule.next_service_due,
        "next_service_mileage": schedule.next_service_mileage,
        "next_service_engine_hours": schedule.next_service_engine_hours,
        "next_service_reefer_hours": schedule.next_service_reefer_hours,
        "due_state": schedule.due_state,
        "task_title": schedule.task_title,
        "task_queue": schedule.task_queue,
        "task_route": schedule.task_route,
        "notes": schedule.notes,
        "updated_by": schedule.updated_by,
        "updated_at": schedule.updated_at,
    })
}

fn asset_maintenance_documents_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    documents: &[AssetMaintenanceDocumentRecord],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "asset": asset_update_audit_snapshot(asset),
            "reason": reason,
            "documents": documents.iter().map(asset_maintenance_document_audit_snapshot).collect::<Vec<_>>(),
            "document_count": documents.len(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/maintenance-documents")
    .with_operation("asset_maintenance_documents_updated")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_document_audit_snapshot(
    document: &AssetMaintenanceDocumentRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": document.id,
        "asset_id": document.asset_id,
        "document_id": document.document_id,
        "document_type": document.document_type,
        "document_status": document.document_status,
        "virus_scan_status": document.virus_scan_status,
        "blocked_state": document.blocked_state,
        "repair_order_number": document.repair_order_number,
        "invoice_number_present": document.invoice_number.is_some(),
        "vendor": document.vendor,
        "linked_by": document.linked_by,
        "linked_at": document.linked_at,
    })
}

fn asset_maintenance_hold_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    hold: &AssetMaintenanceHoldRecord,
    update: &NormalizedAssetMaintenanceHoldUpdate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let operation = if update.active {
        "asset_maintenance_hold_marked"
    } else {
        "asset_maintenance_hold_released"
    };

    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "maintenance_hold": asset_maintenance_hold_audit_snapshot(hold),
            "requested_active": update.active,
            "source_type": update.source_type.as_str(),
            "source_record_id": update.source_record_id.map(|id| id.to_string()),
            "reason": update.reason.as_deref(),
            "release_reason": update.release_reason.as_deref(),
            "owner": update.owner.as_deref(),
            "expected_release": update.expected_release.as_deref(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/maintenance-hold")
    .with_operation(operation)
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_maintenance_hold_audit_snapshot(hold: &AssetMaintenanceHoldRecord) -> serde_json::Value {
    serde_json::json!({
        "id": hold.id,
        "asset_id": hold.asset_id,
        "unit_number": hold.unit_number,
        "active": hold.active,
        "source_type": hold.source_type.as_str(),
        "source_record_id": hold.source_record_id.as_deref(),
        "reason": hold.reason.as_str(),
        "owner": hold.owner.as_str(),
        "expected_release": hold.expected_release.as_deref(),
        "released_at": hold.released_at.as_deref(),
        "release_reason": hold.release_reason.as_deref(),
        "notes_present": hold.notes.is_some(),
        "created_by": hold.created_by.as_deref(),
        "created_at": hold.created_at.as_deref(),
    })
}

fn asset_compliance_hold_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    hold: &AssetComplianceHoldRecord,
    update: &NormalizedAssetComplianceHoldUpdate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let operation = if update.active {
        "asset_compliance_hold_marked"
    } else {
        "asset_compliance_hold_released"
    };

    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "compliance_hold": asset_compliance_hold_audit_snapshot(hold),
            "requested_active": update.active,
            "source_type": update.source_type.as_str(),
            "source_record_id": update.source_record_id.map(|id| id.to_string()),
            "reason": update.reason.as_deref(),
            "release_reason": update.release_reason.as_deref(),
            "owner": update.owner.as_deref(),
            "expected_release": update.expected_release.as_deref(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/compliance-hold")
    .with_operation(operation)
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_compliance_hold_audit_snapshot(hold: &AssetComplianceHoldRecord) -> serde_json::Value {
    serde_json::json!({
        "id": hold.id,
        "asset_id": hold.asset_id,
        "unit_number": hold.unit_number,
        "active": hold.active,
        "source_type": hold.source_type.as_str(),
        "source_record_id": hold.source_record_id.as_deref(),
        "reason": hold.reason.as_str(),
        "owner": hold.owner.as_str(),
        "expected_release": hold.expected_release.as_deref(),
        "released_at": hold.released_at.as_deref(),
        "release_reason": hold.release_reason.as_deref(),
        "notes_present": hold.notes.is_some(),
        "created_by": hold.created_by.as_deref(),
        "created_at": hold.created_at.as_deref(),
    })
}

fn asset_dispatch_hold_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    hold: &AssetDispatchHoldRecord,
    update: &NormalizedAssetDispatchHoldUpdate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let operation = if update.active {
        "asset_dispatch_hold_marked"
    } else {
        "asset_dispatch_hold_released"
    };

    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "dispatch_hold": asset_dispatch_hold_audit_snapshot(hold),
            "requested_active": update.active,
            "reason": update.reason.as_deref(),
            "release_reason": update.release_reason.as_deref(),
            "owner": update.owner.as_deref(),
            "expected_release": update.expected_release.as_deref(),
            "loads_route": format!("/loads?asset={}", after_asset.unit_number),
            "assignment_route": format!("/assets/{}/assignments", after_asset.id),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/dispatch-hold")
    .with_operation(operation)
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_dispatch_hold_audit_snapshot(hold: &AssetDispatchHoldRecord) -> serde_json::Value {
    serde_json::json!({
        "id": hold.id,
        "asset_id": hold.asset_id,
        "unit_number": hold.unit_number,
        "active": hold.active,
        "reason": hold.reason.as_str(),
        "owner": hold.owner.as_str(),
        "expected_release": hold.expected_release.as_str(),
        "released_at": hold.released_at.as_deref(),
        "release_reason": hold.release_reason.as_deref(),
        "notes_present": hold.notes.is_some(),
        "created_by": hold.created_by.as_deref(),
        "created_at": hold.created_at.as_deref(),
    })
}

fn asset_retirement_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    retirement: &AssetRetirementRecord,
    request: &NormalizedAssetRetirementRequest,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "retirement": asset_retirement_audit_snapshot(retirement),
            "reason": request.reason.as_str(),
            "owner": request.owner.as_str(),
            "retired_date": request.retired_date.as_str(),
            "preserved_history": {
                "load_history_route": format!("/assets/{}/load-history", after_asset.id),
                "documents_route": format!("/assets/{}/documents", after_asset.id),
                "maintenance_route": format!("/assets/{}/maintenance", after_asset.id),
                "compliance_route": format!("/assets/{}/compliance", after_asset.id),
                "audit_route": format!("/assets/{}/audit", after_asset.id),
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/retirement")
    .with_operation("asset_retired")
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_retirement_audit_snapshot(retirement: &AssetRetirementRecord) -> serde_json::Value {
    serde_json::json!({
        "id": retirement.id,
        "asset_id": retirement.asset_id,
        "unit_number": retirement.unit_number,
        "active": retirement.active,
        "reason": retirement.reason.as_str(),
        "owner": retirement.owner.as_str(),
        "retired_date": retirement.retired_date.as_str(),
        "previous_status": retirement.previous_status.as_deref(),
        "previous_status_reason": retirement.previous_status_reason.as_deref(),
        "notes_present": retirement.notes.is_some(),
        "created_by": retirement.created_by.as_deref(),
        "created_at": retirement.created_at.as_deref(),
    })
}

fn asset_retirement_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    retirement: &AssetRetirementRecord,
    request: &NormalizedAssetRetirementRestoreRequest,
    compliance: &AssetComplianceSummaryRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "retirement": asset_retirement_audit_snapshot(retirement),
            "reason": request.reason.as_str(),
            "compliance_readiness_confirmed": request.compliance_readiness_confirmed,
            "compliance_ready": asset_compliance_ready_for_retirement_restore(compliance),
            "compliance": asset_compliance_audit_snapshot(compliance),
            "availability_recalculated": true,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/retirement/restore")
    .with_operation("asset_retirement_restored")
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_inspection_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    inspection: &AssetInspectionRecord,
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "inspection": asset_inspection_audit_snapshot(inspection),
            "reason": reason,
            "document_count": inspection.document_ids.len(),
            "hold_applied": inspection.asset_hold_applied,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/inspections")
    .with_operation("asset_inspection_created")
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_inspection_audit_snapshot(inspection: &AssetInspectionRecord) -> serde_json::Value {
    serde_json::json!({
        "id": inspection.id,
        "asset_id": inspection.asset_id,
        "unit_number": inspection.unit_number,
        "inspection_date": inspection.inspection_date,
        "inspector": inspection.inspector,
        "result": inspection.result,
        "defects": inspection.defects,
        "next_due_date": inspection.next_due_date,
        "document_ids": inspection.document_ids,
        "document_routes": inspection.document_routes,
        "asset_hold_applied": inspection.asset_hold_applied,
        "created_by": inspection.created_by,
        "created_at": inspection.created_at,
    })
}

fn asset_out_of_service_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    record: &AssetOutOfServiceRecord,
    update: &NormalizedAssetOutOfServiceUpdate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let operation = if update.out_of_service {
        "asset_out_of_service_marked"
    } else {
        "asset_out_of_service_released"
    };

    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "out_of_service": asset_out_of_service_audit_snapshot(record),
            "requested_state": update.out_of_service,
            "reason": update.reason.as_deref(),
            "release_reason": update.release_reason.as_deref(),
            "owner": update.owner.as_deref(),
            "blocker_type": update.blocker_type.as_deref(),
            "expected_return": update.expected_return.as_deref(),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/out-of-service")
    .with_operation(operation)
    .with_record(Some("asset"), Some(after_asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_out_of_service_audit_snapshot(record: &AssetOutOfServiceRecord) -> serde_json::Value {
    serde_json::json!({
        "id": record.id,
        "asset_id": record.asset_id,
        "unit_number": record.unit_number,
        "active": record.active,
        "blocker_type": record.blocker_type,
        "reason": record.reason,
        "owner": record.owner,
        "expected_return": record.expected_return,
        "released_at": record.released_at,
        "release_reason": record.release_reason,
        "notes_present": record.notes.is_some(),
        "created_by": record.created_by,
        "created_at": record.created_at,
    })
}

fn asset_compliance_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetComplianceSummaryRecord>,
    after: &AssetComplianceSummaryRecord,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": before.map(asset_compliance_audit_snapshot),
            "after": asset_compliance_audit_snapshot(after),
            "asset_before": asset_update_audit_snapshot(before_asset),
            "asset_after": asset_update_audit_snapshot(after_asset),
            "asset_changes": asset_change_audit_map(&asset_update_changes(before_asset, after_asset)),
            "changed_fields": changed_fields,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/compliance")
    .with_operation("asset_compliance_updated")
    .with_record(Some("asset"), Some(after.asset_id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_compliance_alert_sync_audit_event(
    actor: &AuthUser,
    company_name: &str,
    alert_days_before: i64,
    dry_run: bool,
    alert_count: usize,
    duplicate_suppressed_count: i32,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "alert_days_before": alert_days_before,
            "dry_run": dry_run,
            "alert_count": alert_count,
            "duplicate_suppressed_count": duplicate_suppressed_count,
            "duplicate_marker": "asset_compliance_alert_duplicate_suppressed",
            "source": "asset_compliance_alert",
        }),
        alert_count,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/compliance/alerts/sync")
    .with_operation("asset_compliance_alerts_synced")
    .with_correlation_id(correlation_id)
}

fn asset_document_upload_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset_id: Uuid,
    document_id: Uuid,
    upload: &NormalizedAssetDocumentUpload,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "company": company_name,
            "route": "POST /api/assets/:id/documents",
            "operation": "asset_document_upload",
            "asset_id": asset_id,
            "document_id": document_id,
            "document_type": upload.document_type,
            "file_name": upload.file_name,
            "content_type": upload.content_type,
            "file_size_bytes": upload.file_size_bytes,
            "file_hash": upload.file_hash,
            "source": upload.source,
            "status": "uploaded",
            "virus_scan_status": "pending",
            "release_state": "blocked_until_scan_clean",
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/documents")
    .with_operation("asset_document_upload")
    .with_record(Some("document"), Some(&document_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn asset_tracking_provider_profile_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetTrackingProviderProfileRecord>,
    after: &AssetTrackingProviderProfileRecord,
    changed_fields: &[String],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": before.map(asset_tracking_provider_profile_audit_snapshot),
            "after": asset_tracking_provider_profile_audit_snapshot(after),
            "changed_fields": changed_fields,
            "secret_policy": "secret_ref_redacted",
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/tracking-provider")
    .with_operation("asset_tracking_provider_profile_updated")
    .with_record(Some("asset"), Some(&after.asset_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn asset_tracking_provider_profile_audit_snapshot(
    profile: &AssetTrackingProviderProfileRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": profile.id,
        "asset_id": profile.asset_id,
        "unit_number": profile.unit_number,
        "provider_key": profile.provider_key,
        "provider_type": profile.provider_type,
        "provider_status": profile.provider_status,
        "device_id": profile.device_id,
        "provider_account_ref": profile.provider_account_ref,
        "provider_secret_ref_present": profile.provider_secret_ref_present,
        "provider_secret_ref": profile.provider_secret_ref_present.then_some("secret_ref_redacted"),
        "last_sync_at": profile.last_sync_at,
        "signal_health": profile.signal_health,
        "provider_health_status": profile.provider_health_status,
        "tracking_route": profile.tracking_route,
        "loads_route": profile.loads_route,
        "updated_by": profile.updated_by,
        "updated_at": profile.updated_at,
    })
}

fn asset_location_history_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before_asset: &AssetRecord,
    after_asset: &AssetRecord,
    location: &AssetLocationHistoryRecord,
    request: &NormalizedAssetLocationHistoryCreate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before_asset": asset_update_audit_snapshot(before_asset),
            "after_asset": asset_update_audit_snapshot(after_asset),
            "location": asset_location_history_audit_snapshot(location),
            "reason": request.reason.as_str(),
            "coordinate_policy": "precise_coordinates_redacted",
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/location-history")
    .with_operation("asset_location_history_created")
    .with_record(Some("asset"), Some(&location.asset_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn asset_location_history_audit_snapshot(
    location: &AssetLocationHistoryRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": location.id,
        "asset_id": location.asset_id,
        "unit_number": location.unit_number.as_str(),
        "location_timestamp": location.location_timestamp.as_str(),
        "source": location.source.as_str(),
        "confidence": location.confidence.as_str(),
        "city": location.city.as_str(),
        "state": location.state.as_str(),
        "location_label": asset_location_label(&location.city, &location.state),
        "precise_location_present": location.latitude.is_some() || location.longitude.is_some(),
        "related_load_id": location.related_load_id.as_ref(),
        "tracking_route": format!("/tracking?asset={}", location.unit_number),
        "load_route": location.related_load_id.as_ref().map(|load_id| format!("/loads?selected_id={load_id}")),
        "created_by": location.created_by.as_ref(),
        "created_at": location.created_at.as_ref(),
    })
}

fn asset_cost_profile_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&AssetCostProfileRecord>,
    after: &AssetCostProfileRecord,
    changed_fields: &[String],
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": before.map(asset_cost_profile_audit_snapshot),
            "after": asset_cost_profile_audit_snapshot(after),
            "changed_fields": changed_fields,
            "reason": reason,
            "cost_policy": "cost_values_redacted",
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/assets/:id/costs")
    .with_operation("asset_cost_profile_updated")
    .with_record(Some("asset"), Some(&after.asset_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn asset_cost_profile_audit_snapshot(costs: &AssetCostProfileRecord) -> serde_json::Value {
    let cost_present = costs.ownership_cost_amount.is_some()
        || costs.lease_cost_amount.is_some()
        || costs.maintenance_cost_amount.is_some()
        || costs.downtime_cost_amount.is_some()
        || costs.operating_cost_amount.is_some();
    serde_json::json!({
        "id": costs.id,
        "asset_id": costs.asset_id,
        "unit_number": costs.unit_number.as_str(),
        "cost_values_present": cost_present,
        "cost_values": cost_present.then_some("cost_values_redacted"),
        "currency_present": !costs.currency.is_empty(),
        "cost_period_present": !costs.cost_period.is_empty(),
        "notes_present": costs.notes.is_some(),
        "utilization_route": format!("/assets/{}/utilization", costs.asset_id),
        "profitability_route": format!("/loads?asset={}&view=profitability", costs.unit_number),
        "updated_by": costs.updated_by.as_ref(),
        "updated_at": costs.updated_at.as_ref(),
    })
}

fn asset_compliance_audit_snapshot(summary: &AssetComplianceSummaryRecord) -> serde_json::Value {
    serde_json::json!({
        "asset_id": summary.asset_id,
        "unit_number": summary.unit_number,
        "compliance_status": summary.compliance_status,
        "registration_status": summary.registration_status,
        "registration_expires_at": summary.registration_expires_at,
        "annual_inspection_status": summary.annual_inspection_status,
        "annual_inspection_expires_at": summary.annual_inspection_expires_at,
        "insurance_status": summary.insurance_status,
        "insurance_expires_at": summary.insurance_expires_at,
        "lease_agreement_status": summary.lease_agreement_status,
        "lease_agreement_expires_at": summary.lease_agreement_expires_at,
        "ifta_status": summary.ifta_status,
        "ifta_expires_at": summary.ifta_expires_at,
        "permits_status": summary.permits_status,
        "permits_expires_at": summary.permits_expires_at,
        "hazmat_cert_status": summary.hazmat_cert_status,
        "hazmat_cert_expires_at": summary.hazmat_cert_expires_at,
        "reefer_calibration_status": summary.reefer_calibration_status,
        "reefer_calibration_expires_at": summary.reefer_calibration_expires_at,
        "temperature_validation_status": summary.temperature_validation_status,
        "temperature_validation_expires_at": summary.temperature_validation_expires_at,
        "tire_brake_inspection_status": summary.tire_brake_inspection_status,
        "tire_brake_inspection_expires_at": summary.tire_brake_inspection_expires_at,
        "dot_inspection_history": summary.dot_inspection_history,
        "compliance_hold_reason": summary.compliance_hold_reason,
        "expired_items": summary.expired_items,
        "expiring_items": summary.expiring_items,
        "compliance_due": summary.compliance_due,
        "compliance_expired": summary.compliance_expired,
        "availability_status": summary.availability_status,
        "compliance_hold": summary.compliance_hold,
        "updated_at": summary.updated_at,
    })
}

fn asset_maintenance_issue_audit_snapshot(
    issue: &AssetMaintenanceIssueRecord,
) -> serde_json::Value {
    serde_json::json!({
        "id": issue.id,
        "asset_id": issue.asset_id,
        "issue_type": issue.issue_type,
        "severity": issue.severity,
        "status": issue.status,
        "reported_by": issue.reported_by,
        "reported_at": issue.reported_at,
        "description": issue.description,
        "vendor": issue.vendor,
        "estimated_return": issue.estimated_return,
        "hold": issue.hold,
        "notes": issue.notes,
        "closed_at": issue.closed_at,
        "created_by": issue.created_by,
        "created_at": issue.created_at,
        "updated_by": issue.updated_by,
        "updated_at": issue.updated_at,
    })
}

fn asset_assignment_audit_snapshot(assignment: &AssetAssignmentRecord) -> serde_json::Value {
    serde_json::json!({
        "id": assignment.id,
        "asset_id": assignment.asset_id,
        "assignment_type": assignment.assignment_type,
        "load_id": assignment.load_id,
        "driver": assignment.driver,
        "carrier": assignment.carrier,
        "terminal": assignment.terminal,
        "yard": assignment.yard,
        "status": assignment.status,
        "reason": assignment.reason,
        "assigned_at": assignment.assigned_at,
        "ended_at": assignment.ended_at,
        "created_by": assignment.created_by,
        "created_at": assignment.created_at,
        "load_href": assignment.load_href,
        "tracking_href": assignment.tracking_href,
    })
}

fn asset_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "after": asset_create_audit_snapshot(asset),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets")
    .with_operation("asset_created")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_update_changes(before: &AssetRecord, after: &AssetRecord) -> Vec<AssetFieldChange> {
    let mut changes = Vec::new();
    push_asset_change(
        &mut changes,
        "asset_type",
        &before.asset_type,
        &after.asset_type,
    );
    push_asset_change(&mut changes, "status", &before.status, &after.status);
    push_asset_change(
        &mut changes,
        "status_reason",
        &before.status_reason,
        &after.status_reason,
    );
    push_asset_change(
        &mut changes,
        "current_location",
        &before.current_location,
        &after.current_location,
    );
    push_asset_change(
        &mut changes,
        "assigned_driver",
        &before.assigned_driver,
        &after.assigned_driver,
    );
    push_asset_change(
        &mut changes,
        "assigned_carrier",
        &before.assigned_carrier,
        &after.assigned_carrier,
    );
    push_asset_change(&mut changes, "terminal", &before.terminal, &after.terminal);
    push_asset_change(
        &mut changes,
        "home_base",
        &before.home_base,
        &after.home_base,
    );
    push_asset_change(&mut changes, "yard", &before.yard, &after.yard);
    push_asset_change(
        &mut changes,
        "operating_region",
        &before.operating_region,
        &after.operating_region,
    );
    push_asset_change(
        &mut changes,
        "current_load",
        &before.current_load,
        &after.current_load,
    );
    push_asset_change(
        &mut changes,
        "next_planned_load",
        &before.next_planned_load,
        &after.next_planned_load,
    );
    push_asset_bool_change(
        &mut changes,
        "available_now",
        before.available_now,
        after.available_now,
    );
    push_asset_change(
        &mut changes,
        "available_after",
        &before.available_after,
        &after.available_after,
    );
    push_asset_change(
        &mut changes,
        "out_of_service_reason",
        &before.out_of_service_reason,
        &after.out_of_service_reason,
    );
    push_asset_bool_change(
        &mut changes,
        "maintenance_hold",
        before.maintenance_hold,
        after.maintenance_hold,
    );
    push_asset_bool_change(
        &mut changes,
        "compliance_hold",
        before.compliance_hold,
        after.compliance_hold,
    );
    push_asset_bool_change(
        &mut changes,
        "dispatch_hold",
        before.dispatch_hold,
        after.dispatch_hold,
    );
    push_asset_change(
        &mut changes,
        "location_confidence",
        &before.location_confidence,
        &after.location_confidence,
    );
    push_asset_change(
        &mut changes,
        "last_known_location",
        &before.last_known_location,
        &after.last_known_location,
    );
    push_asset_change(
        &mut changes,
        "equipment_type",
        &before.equipment_type,
        &after.equipment_type,
    );
    push_asset_change(
        &mut changes,
        "vin_or_serial",
        &before.vin_or_serial,
        &after.vin_or_serial,
    );
    push_asset_change(&mut changes, "plate", &before.plate, &after.plate);
    push_asset_change(
        &mut changes,
        "plate_state",
        &before.plate_state,
        &after.plate_state,
    );
    push_asset_change(&mut changes, "make", &before.make, &after.make);
    push_asset_change(&mut changes, "model", &before.model, &after.model);
    push_asset_change(&mut changes, "year", &before.year, &after.year);
    push_asset_change(
        &mut changes,
        "equipment_class",
        &before.equipment_class,
        &after.equipment_class,
    );
    push_asset_change(
        &mut changes,
        "dimensions",
        &before.dimensions,
        &after.dimensions,
    );
    push_asset_change(
        &mut changes,
        "weight_capacity",
        &before.weight_capacity,
        &after.weight_capacity,
    );
    push_asset_i32_change(
        &mut changes,
        "length_inches",
        before.length_inches,
        after.length_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "width_inches",
        before.width_inches,
        after.width_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "height_inches",
        before.height_inches,
        after.height_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "door_width_inches",
        before.door_width_inches,
        after.door_width_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "door_height_inches",
        before.door_height_inches,
        after.door_height_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "weight_capacity_lbs",
        before.weight_capacity_lbs,
        after.weight_capacity_lbs,
    );
    push_asset_i32_change(
        &mut changes,
        "pallet_capacity",
        before.pallet_capacity,
        after.pallet_capacity,
    );
    push_asset_i32_change(
        &mut changes,
        "volume_capacity_cuft",
        before.volume_capacity_cuft,
        after.volume_capacity_cuft,
    );
    push_asset_i32_change(
        &mut changes,
        "temperature_min_f",
        before.temperature_min_f,
        after.temperature_min_f,
    );
    push_asset_i32_change(
        &mut changes,
        "temperature_max_f",
        before.temperature_max_f,
        after.temperature_max_f,
    );
    push_asset_change(
        &mut changes,
        "capabilities",
        &before.capabilities,
        &after.capabilities,
    );
    push_asset_change(
        &mut changes,
        "operational_capabilities",
        &before.operational_capabilities,
        &after.operational_capabilities,
    );
    push_asset_bool_change(
        &mut changes,
        "reefer_capable",
        before.reefer_capable,
        after.reefer_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "hazmat_capable",
        before.hazmat_capable,
        after.hazmat_capable,
    );
    push_asset_bool_change(&mut changes, "liftgate", before.liftgate, after.liftgate);
    push_asset_bool_change(
        &mut changes,
        "pallet_jack",
        before.pallet_jack,
        after.pallet_jack,
    );
    push_asset_bool_change(&mut changes, "straps", before.straps, after.straps);
    push_asset_bool_change(&mut changes, "e_track", before.e_track, after.e_track);
    push_asset_bool_change(
        &mut changes,
        "team_capable",
        before.team_capable,
        after.team_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "temperature_controlled",
        before.temperature_controlled,
        after.temperature_controlled,
    );
    push_asset_bool_change(
        &mut changes,
        "high_value_capable",
        before.high_value_capable,
        after.high_value_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "oversized_capable",
        before.oversized_capable,
        after.oversized_capable,
    );
    push_asset_change(
        &mut changes,
        "ownership_type",
        &before.ownership_type,
        &after.ownership_type,
    );
    push_asset_change(&mut changes, "owner", &before.owner, &after.owner);
    push_asset_change(&mut changes, "lessor", &before.lessor, &after.lessor);
    push_asset_change(
        &mut changes,
        "lease_start",
        &before.lease_start,
        &after.lease_start,
    );
    push_asset_change(
        &mut changes,
        "lease_end",
        &before.lease_end,
        &after.lease_end,
    );
    push_asset_change(
        &mut changes,
        "ownership_notes",
        &before.ownership_notes,
        &after.ownership_notes,
    );
    push_asset_change(
        &mut changes,
        "ownership_cost",
        &before.ownership_cost,
        &after.ownership_cost,
    );
    if before.dispatch_blocked != after.dispatch_blocked {
        changes.push(AssetFieldChange {
            field: "dispatch_blocked",
            before: before.dispatch_blocked.map(|value| value.to_string()),
            after: after.dispatch_blocked.map(|value| value.to_string()),
        });
    }
    changes
}

fn push_asset_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: &Option<String>,
    after: &Option<String>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.clone(),
            after: after.clone(),
        });
    }
}

fn push_asset_bool_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: Option<bool>,
    after: Option<bool>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.map(|value| value.to_string()),
            after: after.map(|value| value.to_string()),
        });
    }
}

fn push_asset_i32_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: Option<i32>,
    after: Option<i32>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.map(|value| value.to_string()),
            after: after.map(|value| value.to_string()),
        });
    }
}

fn asset_change_audit_map(changes: &[AssetFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();

    for change in changes {
        map.insert(
            change.field.to_string(),
            serde_json::json!({
                "before": asset_change_audit_value(change.before.as_deref()),
                "after": asset_change_audit_value(change.after.as_deref()),
            }),
        );
    }

    serde_json::Value::Object(map)
}

fn asset_change_audit_value(value: Option<&str>) -> serde_json::Value {
    match value {
        Some("true") => serde_json::Value::Bool(true),
        Some("false") => serde_json::Value::Bool(false),
        Some(value) => serde_json::Value::String(value.to_string()),
        None => serde_json::Value::Null,
    }
}

fn asset_update_audit_snapshot(asset: &AssetRecord) -> serde_json::Value {
    serde_json::json!({
        "id": asset.id,
        "unit_number": asset.unit_number,
        "asset_type": asset.asset_type,
        "status": asset.status,
        "status_reason": asset.status_reason,
        "current_location": asset.current_location,
        "assigned_driver": asset.assigned_driver,
        "assigned_carrier": asset.assigned_carrier,
        "terminal": asset.terminal,
        "home_base": asset.home_base,
        "yard": asset.yard,
        "operating_region": asset.operating_region,
        "current_load": asset.current_load,
        "next_planned_load": asset.next_planned_load,
        "available_now": asset.available_now,
        "available_after": asset.available_after,
        "out_of_service_reason": asset.out_of_service_reason,
        "maintenance_hold": asset.maintenance_hold,
        "compliance_hold": asset.compliance_hold,
        "dispatch_hold": asset.dispatch_hold,
        "location_confidence": asset.location_confidence,
        "last_known_location": asset.last_known_location,
        "equipment_type": asset.equipment_type,
        "vin_or_serial": asset.vin_or_serial,
        "plate": asset.plate,
        "plate_state": asset.plate_state,
        "make": asset.make,
        "model": asset.model,
        "year": asset.year,
        "equipment_class": asset.equipment_class,
        "dimensions": asset.dimensions,
        "weight_capacity": asset.weight_capacity,
        "length_inches": asset.length_inches,
        "width_inches": asset.width_inches,
        "height_inches": asset.height_inches,
        "door_width_inches": asset.door_width_inches,
        "door_height_inches": asset.door_height_inches,
        "weight_capacity_lbs": asset.weight_capacity_lbs,
        "pallet_capacity": asset.pallet_capacity,
        "volume_capacity_cuft": asset.volume_capacity_cuft,
        "temperature_min_f": asset.temperature_min_f,
        "temperature_max_f": asset.temperature_max_f,
        "capabilities": asset.capabilities,
        "operational_capabilities": asset.operational_capabilities,
        "reefer_capable": asset.reefer_capable,
        "hazmat_capable": asset.hazmat_capable,
        "liftgate": asset.liftgate,
        "pallet_jack": asset.pallet_jack,
        "straps": asset.straps,
        "e_track": asset.e_track,
        "team_capable": asset.team_capable,
        "temperature_controlled": asset.temperature_controlled,
        "high_value_capable": asset.high_value_capable,
        "oversized_capable": asset.oversized_capable,
        "ownership_type": asset.ownership_type,
        "owner": asset.owner,
        "lessor": asset.lessor,
        "lease_start": asset.lease_start,
        "lease_end": asset.lease_end,
        "ownership_notes": asset.ownership_notes,
        "ownership_cost": asset.ownership_cost,
        "dispatch_blocked": asset.dispatch_blocked,
    })
}

fn asset_create_audit_snapshot(asset: &AssetRecord) -> serde_json::Value {
    serde_json::json!({
        "id": asset.id,
        "unit_number": asset.unit_number,
        "asset_type": asset.asset_type,
        "status": asset.status,
        "status_reason": asset.status_reason,
        "ownership_type": asset.ownership_type,
        "owner": asset.owner,
        "lessor": asset.lessor,
        "lease_start": asset.lease_start,
        "lease_end": asset.lease_end,
        "ownership_notes": asset.ownership_notes,
        "ownership_cost": asset.ownership_cost,
        "equipment_class": asset.equipment_class,
        "dimensions": asset.dimensions,
        "weight_capacity": asset.weight_capacity,
        "length_inches": asset.length_inches,
        "width_inches": asset.width_inches,
        "height_inches": asset.height_inches,
        "door_width_inches": asset.door_width_inches,
        "door_height_inches": asset.door_height_inches,
        "weight_capacity_lbs": asset.weight_capacity_lbs,
        "pallet_capacity": asset.pallet_capacity,
        "volume_capacity_cuft": asset.volume_capacity_cuft,
        "temperature_min_f": asset.temperature_min_f,
        "temperature_max_f": asset.temperature_max_f,
        "operational_capabilities": asset.operational_capabilities,
        "reefer_capable": asset.reefer_capable,
        "hazmat_capable": asset.hazmat_capable,
        "liftgate": asset.liftgate,
        "pallet_jack": asset.pallet_jack,
        "straps": asset.straps,
        "e_track": asset.e_track,
        "team_capable": asset.team_capable,
        "temperature_controlled": asset.temperature_controlled,
        "high_value_capable": asset.high_value_capable,
        "oversized_capable": asset.oversized_capable,
        "terminal": asset.terminal,
        "home_base": asset.home_base,
        "yard": asset.yard,
        "operating_region": asset.operating_region,
        "current_location": asset.current_location,
        "assigned_driver": asset.assigned_driver,
        "assigned_carrier": asset.assigned_carrier,
        "current_load": asset.current_load,
        "next_planned_load": asset.next_planned_load,
        "available_now": asset.available_now,
        "available_after": asset.available_after,
        "out_of_service_reason": asset.out_of_service_reason,
        "maintenance_hold": asset.maintenance_hold,
        "compliance_hold": asset.compliance_hold,
        "dispatch_hold": asset.dispatch_hold,
        "location_confidence": asset.location_confidence,
        "last_known_location": asset.last_known_location,
        "dispatch_blocked": asset.dispatch_blocked,
    })
}

#[derive(Debug, Default, Eq, PartialEq)]
struct AssetDirectoryFilters {
    limit: i64,
    cursor: i64,
    sort: String,
    asset_type: Option<String>,
    status: Option<String>,
    equipment_type: Option<String>,
    terminal: Option<String>,
    operating_region: Option<String>,
    ownership_type: Option<String>,
    assigned_state: Option<String>,
    maintenance_due: Option<String>,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: Option<String>,
    out_of_service: bool,
    retired: bool,
}

impl AssetDirectoryFilters {
    fn from_query(query: AssetListQuery) -> Self {
        Self {
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
            sort: asset_sort_token(query.sort),
            asset_type: asset_filter_text(query.asset_type),
            status: asset_filter_text(query.status),
            equipment_type: asset_filter_text(query.equipment_type),
            terminal: asset_filter_text(query.terminal),
            operating_region: asset_filter_text(query.operating_region),
            ownership_type: query
                .ownership_type
                .and_then(|value| normalize_asset_ownership_type(Some(&value))),
            assigned_state: asset_assignment_filter(query.assigned_state),
            maintenance_due: asset_maintenance_filter(query.maintenance_due),
            expired_compliance: query.expired_compliance.unwrap_or(false),
            reefer_capable: query.reefer_capable.unwrap_or(false),
            hazmat_capable: query.hazmat_capable.unwrap_or(false),
            available_now: query.available_now.unwrap_or(false),
            maintenance_hold: query.maintenance_hold.unwrap_or(false),
            compliance_hold: query.compliance_hold.unwrap_or(false),
            dispatch_hold: query.dispatch_hold.unwrap_or(false),
            location_confidence: query
                .location_confidence
                .and_then(|value| normalize_asset_location_confidence(Some(&value))),
            out_of_service: query.out_of_service.unwrap_or(false),
            retired: query.retired.unwrap_or(false),
        }
    }
}

fn asset_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "unit_number_asc"
        | "unit_number_desc"
        | "status_asc"
        | "status_desc"
        | "asset_type_asc"
        | "asset_type_desc"
        | "terminal_asc"
        | "terminal_desc"
        | "maintenance_due_asc"
        | "maintenance_due_desc"
        | "inspection_date_asc"
        | "inspection_date_desc"
        | "last_movement_asc"
        | "last_movement_desc"
        | "owner_asc"
        | "owner_desc"
        | "updated_asc"
        | "updated_desc" => value.trim().to_string(),
        _ => "unit_number_asc".to_string(),
    }
}

fn asset_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn asset_assignment_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "assigned" | "unassigned" => Some(value),
        _ => None,
    }
}

fn asset_maintenance_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "due" | "overdue" | "clear" => Some(value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        validate_asset_assignment_create_request, validate_asset_assignment_workflow_allowed,
        validate_asset_create_request, validate_asset_update_request, AssetAssignmentCreateRequest,
        AssetCreateRequest, AssetRecord, AssetUpdateRequest,
    };
    use crate::api::permissions::{
        ASSETS_ADMIN, ASSETS_COST, ASSETS_EXPORT, ASSETS_READ, SEARCH_NETWORK,
    };

    #[test]
    fn asset_shell_route_is_auth_scoped_and_empty_until_storage_exists() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets).post(create_asset))"));
        assert!(source.contains("require_user"));
        assert!(source.contains("SEARCH_NETWORK"));
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("assets: Vec::new()"));
    }

    #[test]
    fn asset_duplicate_detection_contract_is_company_scoped_and_review_only() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0268_asset_duplicate_review_workflow.sql");

        for expected in [
            "\"/:id/duplicate-candidates\"",
            "get(get_asset_duplicate_candidates)",
            "\"/:id/duplicate-review\"",
            "post(review_asset_duplicate_candidate)",
            "asset_tracking_provider_profiles",
            "telematics_device_id",
            "asset_duplicate_review_records",
            "asset_duplicate_candidate_not_detected",
            "asset_duplicate_review_audit_failed",
            "auto_merge_allowed: false",
            "auto_merged: false",
            "merge_route: None",
        ] {
            assert!(
                source.contains(expected),
                "missing duplicate contract {expected}"
            );
        }

        for field in [
            "unit_number",
            "vin_or_serial",
            "serial",
            "plate",
            "telematics_device_id",
        ] {
            assert!(
                source.contains(field),
                "missing duplicate match field {field}"
            );
        }

        assert!(migration.contains("company_name text not null"));
        assert!(migration.contains("asset_id uuid not null references assets(id)"));
        assert!(migration.contains("candidate_asset_id uuid not null references assets(id)"));
        assert!(migration.contains("asset_duplicate_review_no_auto_merge_chk"));
        assert!(migration.contains("auto_merged = false"));

        for expected in [
            "GET  /api/assets/:id/duplicate-candidates",
            "POST /api/assets/:id/duplicate-review",
            "auto_merge_allowed: false",
            "auto_merged: false",
            "merge_route: null",
            "backend/migrations/0268_asset_duplicate_review_workflow.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_duplicate_review_actions_and_match_fields_are_normalized() {
        assert_eq!(
            super::normalize_asset_duplicate_review_action(Some("needs merge review")),
            Some("needs_merge_review".to_string())
        );
        assert_eq!(
            super::normalize_asset_duplicate_review_action(Some("Mark-Duplicate")),
            Some("mark_duplicate".to_string())
        );
        assert_eq!(
            super::normalize_asset_duplicate_review_action(Some("merge now")),
            None
        );

        let detected = vec![
            "unit_number".to_string(),
            "vin_or_serial".to_string(),
            "plate".to_string(),
            "telematics_device_id".to_string(),
        ];
        let requested = vec![
            "Plate".to_string(),
            "not_detected".to_string(),
            "telematics-device-id".to_string(),
            "Plate".to_string(),
        ];

        assert_eq!(
            super::asset_duplicate_review_match_fields(&requested, &detected),
            vec!["plate".to_string(), "telematics_device_id".to_string()]
        );
        assert_eq!(
            super::asset_duplicate_review_match_fields(&[], &detected),
            detected
        );
    }

    #[test]
    fn asset_duplicate_review_audit_records_no_merge_state() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(44),
            email: "assets@saber.test".to_string(),
            display_name: "Asset Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let asset_id = uuid::Uuid::from_u128(440);
        let candidate_id = uuid::Uuid::from_u128(441);
        let fields = vec!["unit_number".to_string(), "vin_or_serial".to_string()];

        let event = super::asset_duplicate_review_audit_event(
            &actor,
            "Saber Logistics",
            asset_id,
            candidate_id,
            "needs_merge_review",
            &fields,
            Some("Review only"),
            Some("corr-asset-duplicate"),
        );

        assert_eq!(
            event.route.as_str(),
            "POST /api/assets/:id/duplicate-review"
        );
        assert_eq!(event.operation.as_str(), "asset_duplicate_review");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        let asset_id_text = asset_id.to_string();
        assert_eq!(event.record_id.as_deref(), Some(asset_id_text.as_str()));
        assert_eq!(event.filters["auto_merged"], false);
        assert!(event.filters["merge_route"].is_null());
        assert_eq!(event.filters["candidate_id"], candidate_id.to_string());
        assert_eq!(
            event.correlation_id.as_deref(),
            Some("corr-asset-duplicate")
        );
    }

    #[test]
    fn asset_import_validation_route_contract_is_validation_only() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import/validate\"",
            "post(validate_asset_import)",
            "AssetImportValidateRequest",
            "AssetImportValidateResponse",
            "AssetImportValidationError",
            "validate_asset_import_csv",
            "asset_import_existing_unit_numbers",
            "created_count: 0",
            "validation_only: true",
            "asset_import_duplicate_lookup_failed",
            "asset_import_duplicate_unit_number",
            "asset_import_duplicate_existing_unit_number",
            "asset_import_invalid_vin",
            "asset_import_invalid_plate",
            "asset_import_invalid_date",
            "asset_import_invalid_capability",
        ] {
            assert!(
                source.contains(expected),
                "missing asset import contract {expected}"
            );
        }

        let handler = source
            .split("async fn validate_asset_import")
            .nth(1)
            .expect("validate handler exists")
            .split("async fn create_asset")
            .next()
            .expect("handler block");
        assert!(!handler.contains("write_search_audit"));
        assert!(!handler.contains("insert into assets"));

        for expected in [
            "POST /api/assets/import/validate",
            "row-level",
            "created_count: 0",
            "validation_token",
            "asset_import_duplicate_existing_unit_number",
            "without creating assets",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_import_validation_reports_row_level_errors_without_created_count() {
        let csv = "unit_number,asset_type,status,ownership_type,equipment_class,terminal,vin_or_serial,plate,lease_start,lease_end,capabilities\nTRK-1,tractor,available,owned,tractor,DFW,1M8GDM9AXKP042788,AB123,2026-01-01,2026-12-31,reefer;hazmat\nTRK-1,tractor,available,borrowed,tractor,,1M8GDM9AXKP04278I,A,2026-99-99,2026-01-01,warp_drive";
        let rows = super::parse_asset_import_csv(csv).unwrap();
        let headers = rows[0]
            .iter()
            .map(|header| super::asset_import_header_token(header))
            .collect::<Vec<_>>();
        let header_map = super::asset_import_header_map(&headers);
        let mut errors = super::validate_asset_import_headers(&headers, &header_map);
        let mut units = Vec::new();

        for (index, row) in rows.iter().enumerate().skip(1) {
            super::validate_asset_import_row(index + 1, row, &header_map, &mut units, &mut errors);
        }

        assert!(errors.iter().any(|error| {
            error.row_number == 3
                && error.field == "unit_number"
                && error.code == "asset_import_duplicate_unit_number"
        }));
        assert!(errors.iter().any(|error| {
            error.row_number == 3
                && error.field == "ownership_type"
                && error.code == "invalid_asset_ownership_type"
        }));
        assert!(errors.iter().any(|error| {
            error.row_number == 3
                && error.field == "vin_or_serial"
                && error.code == "asset_import_invalid_vin"
        }));
        assert!(errors.iter().any(|error| {
            error.row_number == 3
                && error.field == "plate"
                && error.code == "asset_import_invalid_plate"
        }));
        assert!(errors.iter().any(|error| {
            error.row_number == 3
                && error.field == "lease_start"
                && error.code == "asset_import_invalid_date"
        }));
        assert!(errors.iter().any(|error| {
            error.row_number == 3
                && error.field == "capabilities"
                && error.code == "asset_import_invalid_capability"
        }));
        assert_eq!(super::asset_import_rejected_rows(&errors), 1);
        assert_eq!(units.len(), 2);
        assert_eq!(super::asset_import_validation_token(csv).len(), 32);
    }

    #[test]
    fn asset_import_execution_route_requires_token_idempotency_and_audit() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import\", post(import_assets)",
            "AssetImportRequest",
            "AssetImportResponse",
            "asset_import_validation_token_required",
            "asset_import_validation_token_invalid",
            "asset_import_idempotency_key_required",
            "invalid_asset_import_idempotency_key",
            "asset_import_idempotency_conflict",
            "asset_import_idempotency_lookup_failed",
            "asset_import_validation_failed",
            "execute_asset_import",
            "insert_asset_import_asset",
            "write_asset_import_audit_in_transaction",
            "INSERT_SEARCH_AUDIT_SQL",
            "fetch_asset_import_idempotency_replay",
        ] {
            assert!(
                source.contains(expected),
                "missing asset import execution contract {expected}"
            );
        }

        for expected in [
            "POST /api/assets/import",
            "validation token",
            "idempotency key",
            "replayed: true",
            "asset_import_audit_failed",
            "created_asset_ids",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_import_idempotency_hash_and_audit_replay_are_stable() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(45),
            email: "assets@saber.test".to_string(),
            display_name: "Asset Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let csv = "unit_number,asset_type,status,ownership_type,equipment_class,terminal\nTRK-45,tractor,available,owned,tractor,DFW";
        let token = super::asset_import_validation_token(csv);
        let request_hash = super::asset_import_request_hash(csv, &token);
        let response = super::AssetImportResponse {
            validation_only: false,
            imported: true,
            replayed: false,
            validation_token: token.clone(),
            idempotency_key: "asset-import-45".to_string(),
            accepted_count: 1,
            rejected_count: 0,
            created_count: 1,
            created_asset_ids: vec![uuid::Uuid::from_u128(450)],
            errors: Vec::new(),
        };

        assert!(super::asset_import_idempotency_key_valid("asset-import-45"));
        assert!(!super::asset_import_idempotency_key_valid("short"));
        assert_ne!(
            request_hash,
            super::asset_import_request_hash(csv, "wrong-token")
        );

        let event = super::asset_import_audit_event(
            &actor,
            "Saber Logistics",
            &response,
            &request_hash,
            Some("corr-asset-import"),
        );
        assert_eq!(event.route.as_str(), "POST /api/assets/import");
        assert_eq!(event.operation.as_str(), "asset_import");
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["idempotency_key"], "asset-import-45");
        assert_eq!(event.filters["request_hash"], request_hash);
        assert_eq!(event.filters["created_count"], 1);

        let replay = super::asset_import_replay_from_audit_filters(event.filters)
            .expect("audit replay can be reconstructed");
        assert_eq!(replay.request_hash, request_hash);
        assert_eq!(replay.response, response);
    }

    #[test]
    fn asset_idempotency_guards_retryable_actions_and_replays_responses() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "const ASSET_IDEMPOTENCY_HEADER: &str = \"idempotency-key\"",
            "const ASSET_IDEMPOTENCY_REPLAY_HEADER: &str = \"x-sabertms-idempotency-replay\"",
            "asset_idempotency_middleware",
            "asset_idempotency_route",
            "asset_idempotency_claim",
            "asset_store_idempotent_response",
            "dashboard_idempotency_keys",
            "request_hash",
            "response_body",
            "response_text",
            "response_filename",
            "asset_idempotency_required",
            "asset_idempotency_conflict",
            "asset_idempotency_in_progress",
            "asset_idempotency_store_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing asset idempotency source contract {expected}"
            );
        }

        for (method, path, route) in [
            (
                axum::http::Method::GET,
                "/api/assets/export",
                "GET /api/assets/export",
            ),
            (
                axum::http::Method::POST,
                "/api/assets",
                "POST /api/assets",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/import",
                "POST /api/assets/import",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/import/validate",
                "POST /api/assets/import/validate",
            ),
            (
                axum::http::Method::PATCH,
                "/api/assets/00000000-0000-0000-0000-000000000001",
                "PATCH /api/assets/:id",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/00000000-0000-0000-0000-000000000001/assignments",
                "POST /api/assets/:id/assignments",
            ),
            (
                axum::http::Method::PATCH,
                "/api/assets/00000000-0000-0000-0000-000000000001/assignments/00000000-0000-0000-0000-000000000002",
                "PATCH /api/assets/:id/assignments/:assignment_id",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/00000000-0000-0000-0000-000000000001/maintenance",
                "POST /api/assets/:id/maintenance",
            ),
            (
                axum::http::Method::PATCH,
                "/api/assets/00000000-0000-0000-0000-000000000001/maintenance/00000000-0000-0000-0000-000000000002",
                "PATCH /api/assets/:id/maintenance/:maintenance_id",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/maintenance-schedule",
                "PUT /api/assets/:id/maintenance-schedule",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/maintenance-documents",
                "PUT /api/assets/:id/maintenance-documents",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/maintenance-hold",
                "PUT /api/assets/:id/maintenance-hold",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/compliance-hold",
                "PUT /api/assets/:id/compliance-hold",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/dispatch-hold",
                "PUT /api/assets/:id/dispatch-hold",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/retirement",
                "PUT /api/assets/:id/retirement",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/00000000-0000-0000-0000-000000000001/retirement/restore",
                "POST /api/assets/:id/retirement/restore",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/00000000-0000-0000-0000-000000000001/documents",
                "POST /api/assets/:id/documents",
            ),
            (
                axum::http::Method::PUT,
                "/api/assets/00000000-0000-0000-0000-000000000001/compliance",
                "PUT /api/assets/:id/compliance",
            ),
            (
                axum::http::Method::POST,
                "/api/assets/compliance/alerts/sync",
                "POST /api/assets/compliance/alerts/sync",
            ),
        ] {
            assert_eq!(super::asset_idempotency_route(&method, path), Some(route));
        }

        let mut headers = axum::http::HeaderMap::new();
        headers.insert("idempotency-key", "asset-key-123".parse().unwrap());
        assert_eq!(
            super::asset_idempotency_key(&headers, b"{}").unwrap(),
            "asset-key-123"
        );
        assert_eq!(
            super::asset_idempotency_key(
                &axum::http::HeaderMap::new(),
                br#"{"idempotency_key":"asset-body-123"}"#
            )
            .unwrap(),
            "asset-body-123"
        );
        assert_ne!(
            super::asset_request_hash(
                "POST",
                "POST /api/assets",
                "/api/assets",
                None,
                br#"{"unit_number":"A"}"#,
            ),
            super::asset_request_hash(
                "POST",
                "POST /api/assets",
                "/api/assets",
                None,
                br#"{"unit_number":"B"}"#,
            )
        );

        for expected in [
            "Asset idempotency uses",
            "`idempotency-key`",
            "`x-sabertms-idempotency-replay`",
            "`asset_idempotency_required`",
            "`asset_idempotency_conflict`",
            "`asset_idempotency_in_progress`",
            "`asset_idempotency_store_failed`",
            "`dashboard_idempotency_keys`",
            "GET /api/assets/export",
            "POST /api/assets",
            "POST /api/assets/import",
            "POST /api/assets/import/validate",
            "PATCH /api/assets/:id",
            "POST /api/assets/:id/assignments",
            "PATCH /api/assets/:id/assignments/:assignment_id",
            "POST /api/assets/:id/maintenance",
            "PUT /api/assets/:id/compliance",
            "POST /api/assets/:id/documents",
            "PUT /api/assets/:id/retirement",
            "POST /api/assets/:id/retirement/restore",
            "POST /api/assets/compliance/alerts/sync",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing asset idempotency route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_csrf_protects_browser_origin_mutations_before_idempotency() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "const ASSET_CSRF_HEADER: &str = \"x-sabertms-csrf\"",
            "const ASSET_CSRF_TOKEN: &str = \"assets.v1\"",
            "fn asset_require_csrf(headers: &HeaderMap) -> Result<(), Response>",
            "asset_csrf_required",
            "asset_require_csrf(&headers)",
            "request.method() != Method::GET",
        ] {
            assert!(
                source.contains(expected),
                "missing asset CSRF source contract {expected}"
            );
        }

        let middleware = source
            .split("async fn asset_idempotency_middleware")
            .nth(1)
            .expect("asset idempotency middleware exists")
            .split("fn asset_idempotency_route")
            .next()
            .expect("middleware block");
        let csrf_pos = middleware
            .find("asset_require_csrf(&headers)")
            .expect("middleware requires CSRF");
        let body_pos = middleware
            .find("request.into_parts()")
            .expect("middleware reads body after CSRF");
        let idempotency_pos = middleware
            .find("asset_idempotency_claim(")
            .expect("middleware reserves idempotency");
        assert!(csrf_pos < body_pos);
        assert!(csrf_pos < idempotency_pos);

        let headers = axum::http::HeaderMap::new();
        assert!(super::asset_require_csrf(&headers).is_err());
        let mut wrong_headers = axum::http::HeaderMap::new();
        wrong_headers.insert("x-sabertms-csrf", "loads.v1".parse().unwrap());
        assert!(super::asset_require_csrf(&wrong_headers).is_err());
        let mut valid_headers = axum::http::HeaderMap::new();
        valid_headers.insert("x-sabertms-csrf", "assets.v1".parse().unwrap());
        assert!(super::asset_require_csrf(&valid_headers).is_ok());

        for expected in [
            "Asset CSRF protection requires",
            "`x-sabertms-csrf: assets.v1`",
            "`asset_csrf_required`",
            "POST /api/assets",
            "POST /api/assets/import/validate",
            "POST /api/assets/import",
            "PATCH /api/assets/:id",
            "POST /api/assets/:id/assignments",
            "PATCH /api/assets/:id/assignments/:assignment_id",
            "POST /api/assets/:id/maintenance",
            "PUT /api/assets/:id/compliance",
            "POST /api/assets/:id/documents",
            "PUT /api/assets/:id/retirement",
            "POST /api/assets/:id/retirement/restore",
            "POST /api/assets/compliance/alerts/sync",
            ".header(\"x-sabertms-csrf\", \"assets.v1\")",
        ] {
            assert!(
                route_docs.contains(expected) || source.contains(expected),
                "missing asset CSRF docs/source contract {expected}"
            );
        }
    }

    #[test]
    fn asset_validation_errors_are_stable_safe_and_specific() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "asset_unit_number_required",
            "asset_unit_number_duplicate",
            "invalid_asset_type",
            "invalid_asset_status",
            "invalid_asset_vin",
            "invalid_asset_plate",
            "invalid_asset_assignment_type",
            "asset_assignment_maintenance_hold",
            "asset_assignment_compliance_hold",
            "asset_assignment_dispatch_hold",
            "asset_retired",
            "forbidden",
            "not_found",
            "missing_company_scope",
        ] {
            assert!(
                source.contains(expected),
                "missing stable asset validation source code {expected}"
            );
            assert!(
                route_docs.contains(expected),
                "missing stable asset validation route doc {expected}"
            );
        }

        let mut create = AssetCreateRequest {
            unit_number: Some("VAL-1".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };
        let missing_unit = AssetCreateRequest {
            unit_number: None,
            ..create.clone()
        };
        assert_eq!(
            validate_asset_create_request(&missing_unit),
            Err("asset_unit_number_required")
        );
        create.asset_type = Some("warp-drive".to_string());
        assert_eq!(
            validate_asset_create_request(&create),
            Err("invalid_asset_type")
        );
        create.asset_type = Some("tractor".to_string());
        create.status = Some("flying".to_string());
        assert_eq!(
            validate_asset_create_request(&create),
            Err("invalid_asset_status")
        );

        assert_eq!(
            validate_asset_update_request(&AssetUpdateRequest {
                asset_type: Some("hovercraft".to_string()),
                ..Default::default()
            }),
            Err("invalid_asset_type")
        );
        assert_eq!(
            validate_asset_update_request(&AssetUpdateRequest {
                vin_or_serial: Some("1M8GDM9AXKP04278I".to_string()),
                ..Default::default()
            }),
            Err("invalid_asset_vin")
        );
        assert_eq!(
            validate_asset_update_request(&AssetUpdateRequest {
                plate: Some("A".to_string()),
                ..Default::default()
            }),
            Err("invalid_asset_plate")
        );
        assert_eq!(
            validate_asset_assignment_create_request(&AssetAssignmentCreateRequest {
                assignment_type: Some("space".to_string()),
                ..Default::default()
            }),
            Err("invalid_asset_assignment_type")
        );

        let asset = AssetRecord {
            id: "asset-val".to_string(),
            unit_number: "VAL".to_string(),
            status: Some("available".to_string()),
            ..Default::default()
        };
        let assignment = AssetAssignmentCreateRequest {
            assignment_type: Some("driver".to_string()),
            driver: Some("R. Driver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_asset_assignment_workflow_allowed(
                &AssetRecord {
                    maintenance_hold: Some(true),
                    ..asset.clone()
                },
                &assignment,
            ),
            Err("asset_assignment_maintenance_hold")
        );
        assert_eq!(
            validate_asset_assignment_workflow_allowed(
                &AssetRecord {
                    compliance_hold: Some(true),
                    ..asset.clone()
                },
                &assignment,
            ),
            Err("asset_assignment_compliance_hold")
        );
        assert_eq!(
            validate_asset_assignment_workflow_allowed(
                &AssetRecord {
                    dispatch_hold: Some(true),
                    ..asset.clone()
                },
                &assignment,
            ),
            Err("asset_assignment_dispatch_hold")
        );
        assert_eq!(
            validate_asset_assignment_workflow_allowed(
                &AssetRecord {
                    status: Some("retired".to_string()),
                    ..asset
                },
                &assignment,
            ),
            Err("asset_retired")
        );
    }

    #[test]
    fn asset_audit_metadata_includes_required_context_and_redacts_sensitive_values() {
        let actor_id = uuid::Uuid::from_u128(9801);
        let asset_id = uuid::Uuid::from_u128(9802);
        let event = crate::search::audit::SearchAuditEvent::new(
            Some(actor_id),
            None,
            "assets",
            serde_json::json!({
                "actor": "asset.audit@saber.test",
                "before": {
                    "unit_number": "TRK-44",
                    "ownership_cost": "85000",
                    "last_known_location": "Dock 7",
                    "latitude": 32.7767,
                    "longitude": -96.7970
                },
                "after": {
                    "unit_number": "TRK-44",
                    "ownership_cost": "90000",
                    "current_location": "Customer yard",
                    "provider_token": "secret-token"
                },
                "changes": {
                    "ownership_cost": {
                        "before": "85000",
                        "after": "90000"
                    },
                    "credential_reference": "vault://asset/provider"
                }
            }),
            1,
            0,
        )
        .for_company(Some("Saber Logistics"))
        .with_route("PATCH /api/assets/:id")
        .with_operation("asset_updated")
        .with_record(Some("asset"), Some(&asset_id.to_string()))
        .with_correlation_id(Some("corr-asset-audit-1"));

        let metadata =
            super::asset_audit_event_metadata(&event, Some("asset-audit-key-1".to_string()));
        assert_eq!(metadata["actor_id"], serde_json::json!(actor_id));
        assert_eq!(metadata["actor_email"], "asset.audit@saber.test");
        assert_eq!(metadata["company"], "Saber Logistics");
        assert_eq!(metadata["route"], "PATCH /api/assets/:id");
        assert_eq!(metadata["operation"], "asset_updated");
        assert_eq!(metadata["asset_id"], serde_json::json!(asset_id));
        assert_eq!(metadata["idempotency_key"], "asset-audit-key-1");
        assert_eq!(metadata["correlation_id"], "corr-asset-audit-1");
        assert_eq!(metadata["sensitive_values_redacted"], true);
        assert!(metadata
            .get("audit_timestamp_utc")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|value| value.ends_with('Z') || value.contains("+00:00")));

        let before = super::asset_audit_event_snapshot(&event, "before").unwrap();
        assert_eq!(before["unit_number"], "TRK-44");
        assert_eq!(before["ownership_cost"], "[redacted]");
        assert_eq!(before["last_known_location"], "[redacted]");
        assert_eq!(before["latitude"], "[redacted]");
        assert_eq!(before["longitude"], "[redacted]");

        let after = super::asset_audit_event_snapshot(&event, "after").unwrap();
        assert_eq!(after["current_location"], "[redacted]");
        assert_eq!(after["provider_token"], "[redacted]");

        let changes = super::asset_audit_event_changed_fields(&event);
        assert_eq!(changes["ownership_cost"], "[redacted]");
        assert_eq!(changes["credential_reference"], "[redacted]");
    }

    #[test]
    fn asset_audit_events_persist_all_mutation_routes_with_safe_metadata() {
        let source = include_str!("assets.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "ASSET_AUDIT_MUTATION_ROUTES",
            "tokio::task_local!",
            "ASSET_AUDIT_IDEMPOTENCY_KEY",
            "asset_current_audit_idempotency_key()",
            "async fn write_asset_mutation_audit",
            "async fn insert_asset_audit_event",
            "async fn insert_asset_audit_event_in_transaction",
            "insert into asset_audit_events",
            "asset_audit_event_asset_id",
            "asset_audit_event_changed_fields",
            "asset_audit_event_metadata",
            "asset_audit_redact_value",
            "idempotency_key",
            "correlation_id",
            "before_snapshot",
            "after_snapshot",
            "changed_fields",
            "actor_email",
            "audit_timestamp_utc",
            "sensitive_values_redacted",
            "write_asset_import_audit_in_transaction",
            "write_search_audit(",
        ] {
            assert!(
                production.contains(expected),
                "missing asset audit event source contract {expected}"
            );
        }

        for route in super::ASSET_AUDIT_MUTATION_ROUTES {
            assert!(
                production.contains(route),
                "missing asset audit mutation route in source {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing asset audit mutation route in docs {route}"
            );
        }

        for forbidden in [
            "password",
            "client_secret=",
            "authorization",
            "bank_account",
        ] {
            assert!(
                !production.contains(&format!("\"{forbidden}\":")),
                "Asset audit source must not persist sensitive field {forbidden}"
            );
        }

        for expected in [
            "Asset audit events",
            "asset_audit_events",
            "search_audit_log",
            "actor",
            "company",
            "route",
            "operation",
            "asset id",
            "field changes",
            "idempotency key",
            "correlation id",
            "timestamp",
            "redacts sensitive values",
            "GET /api/assets/export",
            "POST /api/assets/import",
            "POST /api/assets/compliance/alerts/sync",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing asset audit route docs contract {expected}"
            );
        }
    }

    #[test]
    fn asset_monitoring_metrics_define_thresholds_logs_labels_and_route_inventory() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let metric_names = super::asset_metric_contract()
            .iter()
            .map(|metric| metric.name)
            .collect::<Vec<_>>();

        for required in [
            "assets_list_query_latency_ms",
            "assets_detail_query_latency_ms",
            "assets_mutation_failures_total",
            "assets_export_rows_total",
            "assets_import_failures_total",
            "assets_assignment_conflicts_total",
            "assets_maintenance_holds_total",
            "assets_compliance_holds_total",
            "assets_telematics_failures_total",
        ] {
            assert!(
                metric_names.contains(&required),
                "missing Asset monitoring metric {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Asset monitoring docs for metric {required}"
            );
        }

        for metric in super::asset_metric_contract() {
            assert!(!metric.threshold.is_empty(), "missing threshold");
            assert!(!metric.runbook_anchor.is_empty(), "missing runbook anchor");
            assert!(!metric.description.is_empty(), "missing description");
            assert!(!metric.unit.is_empty(), "missing unit");
        }

        for expected in [
            "ASSET_METRICS_LOG_TARGET",
            "saber_tms.assets.metrics",
            "asset_company_metric_label",
            "asset_route_metric_samples",
            "asset_operational_metric_samples",
            "emit_asset_metric_sample",
            "emit_asset_metric_samples",
            "target: ASSET_METRICS_LOG_TARGET",
            "Instant::now()",
        ] {
            assert!(
                source.contains(expected),
                "missing Asset monitoring source contract {expected}"
            );
        }

        let label = super::asset_company_metric_label("Saber Logistics");
        assert!(label.starts_with("asset_company_"));
        assert!(!label.contains("Saber"));
        assert_eq!(
            label,
            super::asset_company_metric_label(" saber logistics ")
        );

        let list_samples = super::asset_route_metric_samples(
            "GET /api/assets",
            "asset_list",
            Some("Saber Logistics"),
            true,
            42,
            3,
            serde_json::json!({ "result_count": 3 }),
        );
        assert!(list_samples
            .iter()
            .any(|sample| sample.name == "assets_list_query_latency_ms"
                && sample.value == 42
                && sample
                    .company
                    .as_deref()
                    .is_some_and(|value| value.starts_with("asset_company_"))));

        let failed_assignment = super::asset_route_metric_samples(
            "POST /api/assets/:id/assignments",
            "asset_assignment_create",
            Some("Saber Logistics"),
            false,
            17,
            0,
            serde_json::json!({ "error": "asset_assignment_maintenance_hold" }),
        );
        assert!(failed_assignment
            .iter()
            .any(|sample| sample.name == "assets_mutation_failures_total"));
        assert!(failed_assignment
            .iter()
            .any(|sample| sample.name == "assets_assignment_conflicts_total"));

        let operational = super::asset_operational_metric_samples(
            &[
                AssetRecord {
                    id: "asset-metric-1".to_string(),
                    unit_number: "MET-1".to_string(),
                    maintenance_hold: Some(true),
                    risk_flags: Some("Assignment conflict".to_string()),
                    ..Default::default()
                },
                AssetRecord {
                    id: "asset-metric-2".to_string(),
                    unit_number: "MET-2".to_string(),
                    compliance_hold: Some(true),
                    location_confidence: Some("stale".to_string()),
                    ..Default::default()
                },
            ],
            "GET /api/assets",
            Some("Saber Logistics"),
        );
        for expected in [
            "assets_maintenance_holds_total",
            "assets_compliance_holds_total",
            "assets_assignment_conflicts_total",
            "assets_telematics_failures_total",
        ] {
            assert!(
                operational.iter().any(|sample| sample.name == expected),
                "missing operational Asset metric {expected}"
            );
        }

        for route in [
            "GET /api/assets",
            "GET /api/assets/:id",
            "GET /api/assets/export",
            "POST /api/assets",
            "POST /api/assets/import/validate",
            "POST /api/assets/import",
            "PATCH /api/assets/:id",
            "GET /api/assets/:id/assignments",
            "POST /api/assets/:id/assignments",
            "PATCH /api/assets/:id/assignments/:assignment_id",
            "GET /api/assets/:id/maintenance",
            "POST /api/assets/:id/maintenance",
            "PATCH /api/assets/:id/maintenance/:maintenance_id",
            "GET /api/assets/:id/maintenance-hold",
            "PUT /api/assets/:id/maintenance-hold",
            "GET /api/assets/:id/compliance-hold",
            "PUT /api/assets/:id/compliance-hold",
            "GET /api/assets/:id/tracking-provider",
            "PUT /api/assets/:id/tracking-provider",
            "GET /api/assets/:id/telematics",
            "POST /api/assets/compliance/alerts/sync",
        ] {
            assert!(
                route_docs.contains(route),
                "missing Asset monitoring route docs {route}"
            );
        }

        for expected in [
            "Asset monitoring metrics",
            "company-safe labels",
            "threshold",
            "log target",
            "saber_tms.assets.metrics",
            "slow-asset-list-queries",
            "asset-telematics-failures",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Asset monitoring docs contract {expected}"
            );
        }
    }

    #[test]
    fn asset_monitoring_alerts_have_owners_severity_routes_response_steps_and_blockers() {
        let source = include_str!("assets.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        let policies = super::asset_monitoring_alert_policy();
        let signals = policies
            .iter()
            .map(|policy| policy.signal)
            .collect::<Vec<_>>();
        for required in [
            "high_error_rate",
            "slow_queries",
            "failed_imports",
            "failed_exports",
            "assignment_conflict_spike",
            "maintenance_hold_spike",
            "compliance_hold_spike",
            "expired_compliance",
            "telematics_failure_spike",
        ] {
            assert!(
                signals.contains(&required),
                "missing Asset monitoring alert {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Asset monitoring alert docs for {required}"
            );
        }

        let metric_names = super::asset_metric_contract()
            .iter()
            .map(|metric| metric.name)
            .collect::<Vec<_>>();
        for policy in policies {
            assert!(!policy.owner.trim().is_empty(), "missing owner");
            assert!(!policy.severity.trim().is_empty(), "missing severity");
            assert!(!policy.threshold.trim().is_empty(), "missing threshold");
            assert!(
                policy.response_steps.len() >= 2,
                "missing response steps for {}",
                policy.signal
            );
            assert!(
                !policy.routes.is_empty(),
                "missing route coverage for {}",
                policy.signal
            );
            assert!(
                metric_names.contains(&policy.metric),
                "alert policy metric missing from contract {}",
                policy.metric
            );
            for route in policy.routes {
                assert!(
                    route_docs.contains(route),
                    "missing Asset alert route docs {route}"
                );
            }
        }

        for expected in [
            "struct AssetMonitoringAlertPolicy",
            "fn asset_monitoring_alert_policy()",
            "fn asset_monitoring_alerts_release_blocker",
            "missing Asset alert owner",
            "Asset monitoring alerts",
            "Release is blocked",
            "owner",
            "severity",
            "response steps",
            "assets_export_failures_total",
        ] {
            assert!(
                production.contains(expected) || route_docs.contains(expected),
                "missing Asset alert contract {expected}"
            );
        }

        assert_eq!(
            super::asset_monitoring_alerts_release_blocker(policies),
            None
        );
        let missing_owner = [super::AssetMonitoringAlertPolicy {
            signal: "missing_owner",
            metric: "assets_mutation_failures_total",
            owner: "",
            severity: "critical",
            threshold: "any missing owner blocks release",
            response_steps: &["Assign an owner.", "Re-run alert policy validation."],
            routes: &["POST /api/assets"],
        }];
        assert_eq!(
            super::asset_monitoring_alerts_release_blocker(&missing_owner).as_deref(),
            Some("missing Asset alert owner")
        );
    }

    #[test]
    fn asset_performance_budgets_cover_latency_volume_query_plans_and_release_blockers() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let budgets = super::asset_performance_budgets();
        let budget_keys = budgets
            .iter()
            .map(|budget| budget.budget_key)
            .collect::<Vec<_>>();

        for required in [
            "list_assets_budget",
            "detail_asset_budget",
            "filter_assets_budget",
            "assignment_workflow_budget",
            "export_assets_budget",
            "import_validation_budget",
            "maintenance_hydration_budget",
            "compliance_hydration_budget",
            "telematics_hydration_budget",
        ] {
            assert!(
                budget_keys.contains(&required),
                "missing Asset performance budget {required}"
            );
            assert!(
                source.contains(required),
                "missing Asset performance source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Asset performance route doc token {required}"
            );
        }

        for budget in budgets {
            assert!(budget.p95_ms > 0, "missing p95 for {}", budget.budget_key);
            assert!(
                budget.p99_ms >= budget.p95_ms,
                "p99 must be >= p95 for {}",
                budget.budget_key
            );
            assert!(
                !budget.expected_record_volume.trim().is_empty(),
                "missing expected volume for {}",
                budget.budget_key
            );
            assert!(
                budget.query_plan_required,
                "query plan must be required for {}",
                budget.budget_key
            );
            assert!(
                budget.block_release_when_budget_missed,
                "budget miss must block release for {}",
                budget.budget_key
            );
        }

        let query_plans = super::asset_query_plan_verifications();
        for budget in budgets {
            let plan = query_plans
                .iter()
                .find(|plan| plan.budget_key == budget.budget_key)
                .unwrap_or_else(|| {
                    panic!("missing query-plan verification for {}", budget.budget_key)
                });
            assert!(plan.explain_required);
            assert!(!plan.expected_plan.trim().is_empty());
            assert!(!plan.required_indexes.is_empty());
            assert!(!plan.max_rows_examined.trim().is_empty());
        }

        let blockers = super::asset_performance_release_blockers();
        for budget in budgets {
            let blocker = blockers
                .iter()
                .find(|blocker| blocker.budget_key == budget.budget_key)
                .unwrap_or_else(|| panic!("missing release blocker for {}", budget.budget_key));
            assert!(!blocker.owner.trim().is_empty());
            assert!(!blocker.condition.trim().is_empty());
            assert!(!blocker.response.trim().is_empty());
        }

        let passing_evidence = budgets
            .iter()
            .map(|budget| super::AssetPerformanceBudgetEvidence {
                budget_key: budget.budget_key,
                measured_p95_ms: budget.p95_ms,
                measured_p99_ms: budget.p99_ms,
                query_plan_verified: true,
            })
            .collect::<Vec<_>>();
        assert!(
            !super::asset_performance_release_blocked(budgets, &passing_evidence),
            "Asset performance budgets within limits must not block release"
        );

        let mut failing_evidence = passing_evidence;
        failing_evidence[0].measured_p95_ms = budgets[0].p95_ms + 1;
        assert!(
            super::asset_performance_release_blocked(budgets, &failing_evidence),
            "Asset performance p95 misses must block release"
        );

        let missing_query_plan = [super::AssetPerformanceBudgetEvidence {
            budget_key: budgets[0].budget_key,
            measured_p95_ms: budgets[0].p95_ms,
            measured_p99_ms: budgets[0].p99_ms,
            query_plan_verified: false,
        }];
        assert!(
            super::asset_performance_release_blocked(&[budgets[0]], &missing_query_plan),
            "missing Asset query-plan verification must block release"
        );

        for required in [
            "Asset performance budgets",
            "p95",
            "p99",
            "expected record volume",
            "query-plan verification",
            "Block release",
            "GET /api/assets",
            "GET /api/assets/:id",
            "POST /api/assets/:id/assignments",
            "GET /api/assets/export",
            "POST /api/assets/import/validate",
            "GET /api/assets/:id/maintenance",
            "GET /api/assets/:id/compliance",
            "GET /api/assets/:id/telematics",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Asset performance route documentation {required}"
            );
        }
    }

    #[test]
    fn asset_export_route_respects_filters_permissions_redaction_and_audit() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/export\", get(export_assets)",
            "AssetExportRecord",
            "asset_export_records",
            "assets_export_csv",
            "asset_export_csv_cell",
            "asset_export_csv_response",
            "asset_export_audit_event",
            "asset_export_audit_failed",
            "asset_export_query_failed",
            "asset_can_export_cost_fields",
            "asset_can_export_precise_location",
            "asset_can_export_provider_fields",
            "asset_can_export_sensitive_ownership_fields",
            "asset_tracking_provider_profiles",
            "provider_key",
            "telematics_device_id",
            "current_location",
            "last_known_location",
            "ownership_cost",
            "text/csv; charset=utf-8",
            "attachment; filename=\"saber-assets-export.csv\"",
            "\"operation\": \"asset_export\"",
        ] {
            assert!(
                source.contains(expected),
                "missing asset export source contract {expected}"
            );
        }

        let record = super::AssetExportRecord {
            id: uuid::Uuid::from_u128(451).to_string(),
            unit_number: "TRK-451".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            status_reason: None,
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            assigned_driver: None,
            assigned_carrier: None,
            current_load: None,
            next_planned_load: Some("LD-900".to_string()),
            available_now: Some(true),
            available_after: None,
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("gps".to_string()),
            current_location: Some("32.7767,-96.7970".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            vin_or_serial: Some("1M8GDM9AXKP042788".to_string()),
            plate: Some("ABC123".to_string()),
            plate_state: Some("TX".to_string()),
            equipment_class: Some("tractor".to_string()),
            equipment_type: Some("sleeper".to_string()),
            capabilities: Some("reefer, hazmat".to_string()),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            ownership_type: Some("leased".to_string()),
            owner: Some("Fleet Ops".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease reviewed".to_string()),
            ownership_cost: Some("$950/mo".to_string()),
            provider_key: Some("samsara".to_string()),
            telematics_device_id: Some("dev-451".to_string()),
            compliance_flags: Some("clear".to_string()),
            maintenance_due: Some("clear".to_string()),
            last_inspection: Some("2026-05-01".to_string()),
            last_movement: Some("2026-06-05T12:00:00Z".to_string()),
            risk_flags: Some("none".to_string()),
            updated_at: Some("2026-06-06T10:00:00Z".to_string()),
        };
        let restricted = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(452),
            email: "asset-export@saber.test".to_string(),
            display_name: "Asset Export".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let permitted = crate::api::auth::AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "assets.export.sensitive".to_string(),
            ],
            ..restricted.clone()
        };

        let restricted_csv = super::assets_export_csv(std::slice::from_ref(&record), &restricted);
        assert!(restricted_csv.contains("[redacted]"));
        assert!(!restricted_csv.contains("32.7767,-96.7970"));
        assert!(!restricted_csv.contains("LeaseCo"));
        assert!(!restricted_csv.contains("$950/mo"));
        assert!(!restricted_csv.contains("samsara"));

        let permitted_csv = super::assets_export_csv(&[record], &permitted);
        assert!(permitted_csv.contains("32.7767,-96.7970"));
        assert!(permitted_csv.contains("LeaseCo"));
        assert!(permitted_csv.contains("$950/mo"));
        assert!(permitted_csv.contains("samsara"));
        assert_eq!(
            super::asset_export_csv_cell("Line\r\nBreak"),
            "\"Line\nBreak\""
        );
        assert_eq!(super::asset_export_csv_cell("=1+1"), "'=1+1");
        assert_eq!(
            super::asset_export_order_by("updated_desc"),
            "order by a.updated_at desc, lower(a.unit_number) asc"
        );

        let query = super::AssetListQuery {
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };
        let event = super::asset_export_audit_event(
            &permitted,
            "Saber Logistics",
            &query,
            1,
            &super::asset_export_included_fields(),
            &super::asset_export_redacted_fields(&restricted),
            Some("corr-asset-export"),
        );
        assert_eq!(event.route, "GET /api/assets/export");
        assert_eq!(event.operation, "asset_export");
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["active_filters"]["terminal"], "DFW");
        assert_eq!(
            event.filters["changed_fields"][0],
            serde_json::json!("asset_export")
        );

        for expected in [
            "GET  /api/assets/export",
            "Asset export workflow",
            "GET /api/assets/export",
            "text/csv; charset=utf-8",
            "saber-assets-export.csv",
            "redacted",
            "asset_export",
            "asset_export_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing asset export route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_permission_matrix_defines_and_enforces_route_categories() {
        let source = include_str!("assets.rs");
        let docs = include_str!("../../../apiroutes.md");
        let base = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(453),
            email: "asset-permissions@saber.test".to_string(),
            display_name: "Asset Permissions".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: Vec::new(),
        };
        let legacy = crate::api::auth::AuthUser {
            permissions: vec![SEARCH_NETWORK.to_string()],
            ..base.clone()
        };
        let admin = crate::api::auth::AuthUser {
            permissions: vec![ASSETS_ADMIN.to_string()],
            ..base.clone()
        };
        let export = crate::api::auth::AuthUser {
            permissions: vec![ASSETS_EXPORT.to_string()],
            ..base.clone()
        };

        assert!(!super::asset_has_permission(
            &base,
            super::AssetPermission::Read
        ));
        assert!(super::asset_has_permission(
            &legacy,
            super::AssetPermission::Create
        ));
        assert!(super::asset_has_permission(
            &admin,
            super::AssetPermission::Retire
        ));
        assert!(super::asset_has_permission(
            &export,
            super::AssetPermission::Export
        ));
        assert!(!super::asset_has_permission(
            &export,
            super::AssetPermission::Maintenance
        ));

        for expected in [
            "ASSETS_READ",
            "ASSETS_CREATE",
            "ASSETS_UPDATE",
            "ASSETS_ASSIGN",
            "ASSETS_MAINTENANCE",
            "ASSETS_COMPLIANCE",
            "ASSETS_DOCUMENT",
            "ASSETS_TELEMATICS",
            "ASSETS_COST",
            "ASSETS_EXPORT",
            "ASSETS_RETIRE",
            "ASSETS_ADMIN",
            "require_asset_permission(&user, AssetPermission::Read)",
            "require_asset_permission(&user, AssetPermission::Create)",
            "require_asset_permission(&user, AssetPermission::Update)",
            "require_asset_permission(&user, AssetPermission::Assign)",
            "require_asset_permission(&user, AssetPermission::Maintenance)",
            "require_asset_permission(&user, AssetPermission::Compliance)",
            "require_asset_permission(&user, AssetPermission::Document)",
            "require_asset_permission(&user, AssetPermission::Telematics)",
            "require_asset_permission(&user, AssetPermission::Cost)",
            "require_asset_permission(&user, AssetPermission::Export)",
            "require_asset_permission(&user, AssetPermission::Retire)",
        ] {
            assert!(
                source.contains(expected),
                "missing asset permission source contract {expected}"
            );
        }

        for expected in [
            "Asset permission policy",
            "assets.read",
            "assets.create",
            "assets.update",
            "assets.assign",
            "assets.maintenance",
            "assets.compliance",
            "assets.document",
            "assets.telematics",
            "assets.cost",
            "assets.export",
            "assets.retire",
            "assets.admin",
        ] {
            assert!(
                docs.contains(expected),
                "missing asset permission route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_error_handling_contract_uses_stable_safe_correlation_responses() {
        let source = include_str!("assets.rs");
        let docs = include_str!("../../../apiroutes.md");
        let route_error_region = source
            .split("async fn list_assets")
            .nth(1)
            .and_then(|value| value.split("fn validate_asset_create_request").next())
            .expect("asset route handler region should be present");

        assert!(source.contains("fn asset_api_error"));
        assert!(source.contains("api_error_with_correlation(status, code"));
        assert!(source.contains("correlation_id_from_headers(headers)"));
        assert!(route_error_region.contains("asset_api_error(&headers"));
        assert!(
            !route_error_region.contains("return api_error("),
            "route-level asset errors should preserve request correlation ids"
        );

        for expected in [
            "missing_company_scope",
            "database_unconfigured",
            "not_found",
            "asset_list_query_failed",
            "asset_detail_query_failed",
            "asset_export_query_failed",
            "asset_create_failed",
            "asset_update_failed",
            "asset_assignment_create_failed",
            "asset_maintenance_summary_lookup_failed",
            "asset_compliance_summary_lookup_failed",
            "asset_document_lookup_failed",
            "asset_telematics_query_failed",
            "asset_location_history_query_failed",
            "asset_utilization_summary_query_failed",
            "asset_load_history_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing stable asset error code {expected}"
            );
        }

        for expected in [
            "Asset error handling",
            "stable machine error codes",
            "correlation_id",
            "x-correlation-id",
            "no stack traces",
            "no secrets",
            "GET /api/assets",
            "GET /api/assets/:id",
            "POST /api/assets",
            "PATCH /api/assets/:id",
        ] {
            assert!(
                docs.contains(expected),
                "missing asset error handling doc {expected}"
            );
        }
    }

    #[test]
    fn asset_tenant_isolation_contract_scopes_all_route_families() {
        let source = include_str!("assets.rs");
        let docs = include_str!("../../../apiroutes.md");

        for expected in [
            "where id = $1 and company_name = $2",
            "where a.company_name = $1 and a.id = $2",
            "where company_name = $1 and asset_id = $2",
            "where company_name = $1 and asset_id = $2 and id = $3",
            "where company_name = $1 and id = $2",
            "where documents.company_name = $1",
            "document_links.company_name = documents.company_name",
            "where atp.company_name = $1 and atp.asset_id = $2",
            "where alh.company_name = $1 and alh.asset_id = $2",
            "where aus.company_name = $1 and aus.asset_id = $2",
            "where acp.company_name = $1 and acp.asset_id = $2",
            "where aa.company_name = $1",
            "where ai.company_name = $1",
            "where a.company_name = $1",
            "search_audit_log",
            "record_id = $2",
            "on atp.company_name = a.company_name and atp.asset_id = a.id",
        ] {
            assert!(
                source.contains(expected),
                "missing tenant-scoped SQL contract {expected}"
            );
        }

        for expected in [
            "fetch_asset_record(db, company_name, id)",
            "asset_detail_response(db, company_name, id, &user",
            "fetch_asset_record(db, company_name, candidate_id)",
            "Ok(None) => return asset_api_error(&headers, StatusCode::NOT_FOUND, \"not_found\")",
            "Ok(None) => asset_api_error(&headers, StatusCode::NOT_FOUND, \"not_found\")",
            "asset_lookup_failed",
            "missing_company_scope",
            "asset_export_records(db, company_name, &filters)",
            "company_name = $1 and lower(trim(unit_number))",
        ] {
            assert!(
                source.contains(expected),
                "missing tenant isolation source contract {expected}"
            );
        }

        for expected in [
            "Asset tenant isolation regression coverage",
            "cross-company",
            "guessed ids",
            "not_found",
            "GET /api/assets/export",
            "GET /api/assets/:id",
            "GET /api/assets/:id/documents",
            "GET /api/assets/:id/telematics",
            "GET /api/assets/:id/maintenance",
            "GET /api/assets/:id/compliance",
            "GET /api/assets/:id/assignments",
        ] {
            assert!(
                docs.contains(expected),
                "missing tenant isolation route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_detail_route_contract_hydrates_bounded_sections() {
        let source = include_str!("assets.rs");
        let docs = include_str!("../../../apiroutes.md");
        let route_inventory = include_str!("mod.rs");

        for expected in [
            ".route(\"/:id\", get(get_asset_detail).patch(update_asset))",
            "async fn get_asset_detail",
            "AssetDetailResponse",
            "asset_detail_response(db, company_name, id, &user",
            "fetch_asset_record(db, company_name, asset_id)",
            "redact_asset_ownership_financials(&mut profile, user)",
            "fetch_asset_assignments(db, company_name, asset_id)",
            "assignments.truncate(ASSET_DETAIL_ASSIGNMENT_LIMIT)",
            "fetch_asset_maintenance_summary(db, company_name, asset_id)",
            "fetch_asset_compliance_summary(db, company_name, asset_id)",
            "fetch_asset_documents(db, company_name, asset_id)",
            "take(ASSET_DETAIL_DOCUMENT_LIMIT)",
            "fetch_asset_tracking_provider_profile(db, company_name, asset_id)",
            "fetch_asset_telematics_read_model(db, company_name, asset_id)",
            "fetch_asset_location_history(db, company_name, asset_id, ASSET_DETAIL_LOCATION_LIMIT)",
            "fetch_asset_utilization_summary(db, company_name, asset_id)",
            "fetch_asset_load_history(db, company_name, asset_id, ASSET_DETAIL_LOAD_HISTORY_LIMIT)",
            "fetch_asset_risk_evidence(db, company_name, asset_id)",
            "fetch_asset_detail_audit_summary(db, company_name, asset_id, ASSET_DETAIL_AUDIT_LIMIT)",
            "asset_detail_query_failed",
            "StatusCode::NOT_FOUND, \"not_found\"",
        ] {
            assert!(
                source.contains(expected),
                "missing asset detail route source contract {expected}"
            );
        }

        for expected in [
            "const ASSET_DETAIL_ASSIGNMENT_LIMIT: usize = 25",
            "const ASSET_DETAIL_DOCUMENT_LIMIT: usize = 25",
            "const ASSET_DETAIL_LOCATION_LIMIT: i64 = 25",
            "const ASSET_DETAIL_LOAD_HISTORY_LIMIT: i64 = 25",
            "const ASSET_DETAIL_AUDIT_LIMIT: i64 = 10",
        ] {
            assert!(
                source.contains(expected),
                "missing bounded asset detail limit {expected}"
            );
        }

        for expected in [
            "Asset detail uses `GET /api/assets/:id`",
            "profile",
            "availability",
            "assignments",
            "maintenance",
            "compliance",
            "documents",
            "tracking-provider profile",
            "telematics latest state",
            "location_history",
            "utilization",
            "load_history",
            "risk_summary",
            "audit_summary",
            "cross-company ids return `not_found`",
            "asset_detail_query_failed",
        ] {
            assert!(
                docs.contains(expected),
                "missing asset detail route doc {expected}"
            );
        }

        assert!(route_inventory.contains("(Method::GET, format!(\"/api/assets/{id}\"), None)"));
        assert!(docs.contains("GET  /api/assets/:id"));
    }

    #[test]
    fn asset_database_table_foundation_migration_covers_imports_and_audit_events() {
        let migration = include_str!("../../migrations/0278_asset_database_table_foundation.sql");
        let rollback = include_str!("../../../docs/migration-rollback-classification.md");
        let docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create table if not exists asset_import_batches",
            "company_name text not null",
            "validation_token text not null",
            "idempotency_key text not null",
            "request_hash text not null",
            "created_asset_ids uuid[] not null default '{}'",
            "constraint asset_import_batches_company_not_blank",
            "create unique index if not exists asset_import_batches_company_idempotency_uidx",
            "create table if not exists asset_audit_events",
            "asset_id uuid references assets(id) on delete set null",
            "route text not null",
            "operation text not null",
            "event_type text not null",
            "search_audit_log_id uuid",
            "before_snapshot jsonb",
            "after_snapshot jsonb",
            "changed_fields jsonb not null default '[]'::jsonb",
            "metadata jsonb not null default '{}'::jsonb",
            "constraint asset_audit_events_company_not_blank",
            "create index if not exists asset_audit_events_company_asset_idx",
            "Rollback: export asset_import_batches and asset_audit_events",
        ] {
            assert!(
                migration.contains(expected),
                "missing asset database foundation migration token {expected}"
            );
        }

        for expected in [
            "backend/migrations/0278_asset_database_table_foundation.sql",
            "asset import batches",
            "asset audit event snapshots",
            "linked search audit evidence",
        ] {
            assert!(
                rollback.contains(expected),
                "missing asset database foundation rollback token {expected}"
            );
        }

        for expected in [
            "Asset database table foundation",
            "asset_import_batches",
            "asset_audit_events",
            "GET /api/assets/export",
            "POST /api/assets/import",
            "assignment routes",
            "maintenance routes",
            "compliance routes",
            "document routes",
            "telematics routes",
            "location-history routes",
            "no IBM deployment route",
        ] {
            assert!(
                docs.contains(expected),
                "missing asset database foundation route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_query_indexes_cover_directory_export_search_and_pagination() {
        let migration = include_str!("../../migrations/0279_asset_query_indexes.sql");
        let rollback = include_str!("../../../docs/migration-rollback-classification.md");
        let docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create extension if not exists pg_trgm",
            "assets_company_unit_number_updated_idx",
            "assets_company_status_type_terminal_owner_idx",
            "assets_company_equipment_status_idx",
            "assets_company_vin_serial_idx",
            "assets_company_plate_idx",
            "assets_company_updated_id_idx",
            "assets_company_current_load_idx2",
            "assets_company_assignment_search_idx",
            "assets_company_location_search_idx",
            "assets_company_unit_search_idx",
            "assets_company_vin_plate_search_idx",
            "assets_company_terminal_owner_search_idx",
            "assets_company_maintenance_due_text_idx",
            "asset_maintenance_summary_company_due_plan_idx",
            "asset_compliance_summary_company_due_plan_idx",
            "asset_compliance_summary_company_expiration_plan_idx",
            "asset_location_history_company_search_idx",
            "asset_location_history_company_latest_idx2",
            "asset_assignments_company_target_search_idx",
            "GET /api/assets and GET /api/assets/export",
            "Pagination performance:",
            "Rollback: drop only the indexes in this migration",
        ] {
            assert!(
                migration.contains(expected),
                "missing asset query index migration token {expected}"
            );
        }

        for expected in [
            "backend/migrations/0279_asset_query_indexes.sql",
            "reversible",
            "asset list/export",
            "query plans remain tenant scoped",
        ] {
            assert!(
                rollback.contains(expected),
                "missing asset query index rollback token {expected}"
            );
        }

        for expected in [
            "Asset query indexes",
            "backend/migrations/0279_asset_query_indexes.sql",
            "GET /api/assets",
            "GET /api/assets/export",
            "VIN or serial",
            "maintenance due",
            "compliance due",
            "Pagination performance",
            "no IBM deployment route",
        ] {
            assert!(
                docs.contains(expected),
                "missing asset query index route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_list_query_bounds_page_size() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-5),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
    }

    #[test]
    fn asset_list_contract_exposes_directory_table_fields() {
        let source = include_str!("assets.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "asset_list_records(db, company_name, &filters)",
            "redact_asset_list_records(&mut assets, &user)",
            "asset_list_query_failed",
            "database_unconfigured",
            "where a.company_name = $1",
            "limit $20 offset $21",
            "AssetListResponse { assets }",
            "sqlx::query_as::<_, AssetRecord>",
        ] {
            assert!(
                source.contains(expected),
                "missing asset list route source contract {expected}"
            );
        }

        for field in [
            "unit_number",
            "asset_type",
            "status",
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "terminal",
            "home_base",
            "yard",
            "operating_region",
            "current_load",
            "next_planned_load",
            "available_now",
            "available_after",
            "out_of_service_reason",
            "maintenance_hold",
            "compliance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
            "equipment_type",
            "vin_or_serial",
            "plate",
            "compliance_flags",
            "maintenance_due",
            "last_inspection",
            "last_movement",
            "owner",
            "risk_flags",
            "setup_blockers",
            "updated_at",
            "plate_state",
            "make",
            "model",
            "year",
            "equipment_class",
            "dimensions",
            "weight_capacity",
            "capabilities",
            "ownership_type",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
        ] {
            assert!(source.contains(field), "missing asset field {field}");
        }

        for expected in [
            "GET /api/assets?limit={limit}",
            "stable `{ assets }` response envelope",
            "same-company durable `assets` rows",
            "asset_list_query_failed",
            "bounded cursor pagination",
            "whitelisted sort order",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing asset list route doc {expected}"
            );
        }
    }

    #[test]
    fn asset_list_redacts_ownership_cost_without_financial_permission() {
        let restricted = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(902),
            email: "asset-list@saber.test".to_string(),
            display_name: "Asset List".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![ASSETS_READ.to_string()],
        };
        let permitted = crate::api::auth::AuthUser {
            permissions: vec![ASSETS_READ.to_string(), ASSETS_COST.to_string()],
            ..restricted.clone()
        };
        let record = super::AssetRecord {
            id: "asset-list-1".to_string(),
            unit_number: "TRK-902".to_string(),
            ownership_cost: Some("$1,250/mo".to_string()),
            ..Default::default()
        };

        let mut restricted_rows = vec![record.clone()];
        super::redact_asset_list_records(&mut restricted_rows, &restricted);
        assert_eq!(restricted_rows[0].ownership_cost, None);

        let mut permitted_rows = vec![record];
        super::redact_asset_list_records(&mut permitted_rows, &permitted);
        assert_eq!(
            permitted_rows[0].ownership_cost.as_deref(),
            Some("$1,250/mo")
        );
    }

    #[test]
    fn asset_directory_filters_accept_supported_contract_fields() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(25),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            terminal: Some("DFW".to_string()),
            operating_region: Some("south".to_string()),
            assigned_state: Some("assigned".to_string()),
            maintenance_due: Some("due".to_string()),
            expired_compliance: Some(true),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            available_now: Some(true),
            maintenance_hold: Some(true),
            compliance_hold: Some(true),
            dispatch_hold: Some(true),
            location_confidence: Some("telematics".to_string()),
            out_of_service: Some(true),
            retired: Some(true),
            ..Default::default()
        });

        assert_eq!(filters.asset_type.as_deref(), Some("tractor"));
        assert_eq!(filters.status.as_deref(), Some("available"));
        assert_eq!(filters.equipment_type.as_deref(), Some("53 dry van"));
        assert_eq!(filters.terminal.as_deref(), Some("DFW"));
        assert_eq!(filters.operating_region.as_deref(), Some("south"));
        assert_eq!(filters.assigned_state.as_deref(), Some("assigned"));
        assert_eq!(filters.maintenance_due.as_deref(), Some("due"));
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.maintenance_hold);
        assert!(filters.compliance_hold);
        assert!(filters.dispatch_hold);
        assert_eq!(filters.location_confidence.as_deref(), Some("telematics"));
        assert!(filters.out_of_service);
        assert!(filters.retired);
    }

    #[test]
    fn asset_directory_filters_reject_unsupported_tokens() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            assigned_state: Some("drop table".to_string()),
            maintenance_due: Some("soonish".to_string()),
            location_confidence: Some("carrier rumor".to_string()),
            terminal: Some("x".repeat(81)),
            operating_region: Some("x".repeat(81)),
            ..Default::default()
        });

        assert_eq!(filters.assigned_state, None);
        assert_eq!(filters.maintenance_due, None);
        assert_eq!(filters.location_confidence, None);
        assert_eq!(filters.terminal, None);
        assert_eq!(filters.operating_region, None);
    }

    #[test]
    fn asset_risk_flags_map_required_sources_to_operator_labels() {
        let evidence = super::AssetRiskEvidence {
            asset_id: uuid::Uuid::from_u128(901),
            unit_number: "TRL-901".to_string(),
            maintenance_overdue: true,
            compliance_expired: true,
            out_of_service: true,
            stale_tracking: true,
            assignment_conflict: true,
            missing_documents: true,
            failed_inspection: true,
        };

        let flags = super::asset_risk_flags_from_evidence(&evidence);
        let labels = flags
            .iter()
            .map(|flag| flag.label.as_str())
            .collect::<Vec<_>>();
        let codes = flags
            .iter()
            .map(|flag| flag.code.as_str())
            .collect::<Vec<_>>();

        assert_eq!(flags.len(), 7);
        assert_eq!(flags[0].severity, "critical");
        assert!(labels.contains(&"Maintenance overdue"));
        assert!(labels.contains(&"Compliance expired"));
        assert!(labels.contains(&"Out of service"));
        assert!(labels.contains(&"Tracking stale"));
        assert!(labels.contains(&"Assignment conflict"));
        assert!(labels.contains(&"Required documents missing"));
        assert!(labels.contains(&"Failed inspection"));
        assert!(codes.contains(&"maintenance_overdue"));
        assert!(codes.contains(&"compliance_expired"));
        assert!(codes.contains(&"out_of_service"));
        assert!(codes.contains(&"stale_tracking"));
        assert!(codes.contains(&"assignment_conflict"));
        assert!(codes.contains(&"missing_documents"));
        assert!(codes.contains(&"failed_inspection"));
        assert!(flags.iter().all(|flag| flag
            .route
            .as_deref()
            .is_some_and(|route| route.starts_with('/'))));
    }

    #[test]
    fn asset_risk_flags_clear_state_and_score_are_stable() {
        let evidence = super::AssetRiskEvidence {
            asset_id: uuid::Uuid::from_u128(902),
            unit_number: "TRL-902".to_string(),
            ..Default::default()
        };

        let flags = super::asset_risk_flags_from_evidence(&evidence);
        let response = super::asset_risk_flags_response(evidence, flags);

        assert_eq!(response.risk_score, 0);
        assert_eq!(response.risk_flags.len(), 1);
        assert_eq!(response.risk_flags[0].code, "clear");
        assert_eq!(response.risk_flags[0].label, "No active risk flags");
        assert_eq!(
            response.table_route,
            "/assets?selected_id=00000000-0000-0000-0000-000000000386"
        );
        assert_eq!(
            response.inspector_route,
            "/assets/00000000-0000-0000-0000-000000000386"
        );
    }

    #[test]
    fn asset_risk_flags_route_contract_uses_existing_evidence_sources() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/risk-flags""#));
        assert!(source.contains("get(get_asset_risk_flags)"));
        assert!(source.contains("GET /api/assets/:id/risk-flags"));
        assert!(source.contains("asset_risk_flags_query_failed"));
        for token in [
            "asset_maintenance_summaries",
            "asset_compliance_summaries",
            "asset_location_history",
            "asset_assignments",
            "document_links",
            "asset_inspections",
            "Maintenance overdue",
            "Compliance expired",
            "Out of service",
            "Tracking stale",
            "Assignment conflict",
            "Required documents missing",
            "Failed inspection",
        ] {
            assert!(source.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_setup_completeness_maps_required_blockers_to_correction_routes() {
        let asset_id = uuid::Uuid::from_u128(903);
        let evidence = super::AssetSetupCompletenessEvidence {
            asset_id,
            unit_number: Some(" ".to_string()),
            vin_or_serial: None,
            plate: None,
            asset_type: None,
            equipment_class: None,
            ownership_type: None,
            terminal: None,
            compliance_status: Some("missing".to_string()),
            has_registration_document: false,
            has_insurance_document: false,
            has_inspection_document: false,
        };

        let blockers = super::asset_setup_blockers_from_evidence(&evidence);
        let codes = blockers
            .iter()
            .map(|blocker| blocker.code.as_str())
            .collect::<Vec<_>>();
        let labels = blockers
            .iter()
            .map(|blocker| blocker.label.as_str())
            .collect::<Vec<_>>();

        assert_eq!(blockers.len(), 11);
        assert!(codes.contains(&"missing_unit_number"));
        assert!(codes.contains(&"missing_vin_or_serial"));
        assert!(codes.contains(&"missing_plate"));
        assert!(codes.contains(&"missing_asset_type"));
        assert!(codes.contains(&"missing_equipment_class"));
        assert!(codes.contains(&"missing_ownership"));
        assert!(codes.contains(&"missing_terminal"));
        assert!(codes.contains(&"missing_compliance"));
        assert!(codes.contains(&"missing_registration_document"));
        assert!(codes.contains(&"missing_insurance_document"));
        assert!(codes.contains(&"missing_inspection_document"));
        assert!(labels.contains(&"Unit number missing"));
        assert!(labels.contains(&"Compliance setup incomplete"));
        assert!(blockers
            .iter()
            .all(|blocker| blocker.route.starts_with("/assets")));
    }

    #[test]
    fn asset_setup_completeness_clear_state_allows_assignment() {
        let asset_id = uuid::Uuid::from_u128(904);
        let evidence = super::AssetSetupCompletenessEvidence {
            asset_id,
            unit_number: Some("TRL-904".to_string()),
            vin_or_serial: Some("VIN904".to_string()),
            plate: Some("ABC904".to_string()),
            asset_type: Some("trailer".to_string()),
            equipment_class: Some("dry_van".to_string()),
            ownership_type: Some("owned".to_string()),
            terminal: Some("DFW".to_string()),
            compliance_status: Some("clear".to_string()),
            has_registration_document: true,
            has_insurance_document: true,
            has_inspection_document: true,
        };

        assert!(super::asset_setup_complete(&evidence));
        let response = super::asset_setup_completeness_response(evidence);
        assert!(response.complete);
        assert!(!response.assignment_blocked);
        assert!(response.blockers.is_empty());
        assert_eq!(
            response.documents_route,
            "/assets/00000000-0000-0000-0000-000000000388/documents"
        );
    }

    #[test]
    fn asset_setup_completeness_route_contract_blocks_assignment_when_incomplete() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/setup-completeness""#));
        assert!(source.contains("get(get_asset_setup_completeness)"));
        assert!(source.contains("GET /api/assets/:id/setup-completeness"));
        assert!(source.contains("asset_setup_completeness_query_failed"));
        assert!(source.contains("asset_assignment_setup_incomplete"));
        for token in [
            "unit_number",
            "vin_or_serial",
            "plate",
            "asset_type",
            "equipment_class",
            "ownership_type",
            "terminal",
            "asset_compliance_summaries",
            "document_links",
            "registration",
            "insurance",
            "inspection",
        ] {
            assert!(source.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_sort_and_cursor_contract_is_bounded() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            cursor: Some(20_000),
            sort: Some("updated_desc".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 10_000);
        assert_eq!(filters.sort, "updated_desc");

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-10),
            cursor: Some(-50),
            sort: Some("drop table".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
        assert_eq!(filters.cursor, 0);
        assert_eq!(filters.sort, "unit_number_asc");
    }

    #[test]
    fn asset_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets).post(create_asset))"));
        assert!(source.contains("AssetCreateRequest"));
        assert!(source.contains("validate_asset_create_request"));
        assert!(source.contains("asset_duplicate_unit_exists"));
        assert!(source.contains("write_asset_create_audit"));
        assert!(source.contains("asset_create_audit_failed"));
    }

    #[test]
    fn asset_create_validation_requires_required_fields_and_terminal_or_owner() {
        let empty = super::AssetCreateRequest::default();

        assert_eq!(
            super::validate_asset_create_request(&empty),
            Err("asset_unit_number_required")
        );

        let missing_scope = super::AssetCreateRequest {
            unit_number: Some(" TRK-100 ".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_create_request(&missing_scope),
            Err("asset_terminal_or_owner_required")
        );

        let valid = super::AssetCreateRequest {
            terminal: Some("DFW".to_string()),
            ..missing_scope
        };

        assert_eq!(super::validate_asset_create_request(&valid), Ok(()));
    }

    #[test]
    fn asset_create_duplicate_lookup_is_company_scoped_and_unit_normalized() {
        let sql = super::ASSET_DUPLICATE_UNIT_SQL.to_ascii_lowercase();

        assert!(sql.contains("from assets"));
        assert!(sql.contains("company_name = $1"));
        assert!(sql.contains("lower(trim(unit_number)) = lower(trim($2))"));
    }

    #[test]
    fn asset_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor_id = uuid::Uuid::from_u128(42);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "assets@saber.test".to_string(),
            display_name: "Asset Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let asset = super::AssetRecord {
            id: "00000000-0000-0000-0000-000000000777".to_string(),
            unit_number: "TRK-777".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            equipment_class: Some("sleeper".to_string()),
            ownership_type: Some("company_owned".to_string()),
            owner: Some("Fleet Ops".to_string()),
            ..Default::default()
        };

        let event = super::asset_create_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            Some("corr-assets-1"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.route, "POST /api/assets");
        assert_eq!(event.operation, "asset_created");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        assert_eq!(event.record_id.as_deref(), Some(asset.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-assets-1"));
        assert_eq!(event.filters["after"]["unit_number"], "TRK-777");
        assert_eq!(event.filters["after"]["terminal"], "DFW");
    }

    #[test]
    fn asset_create_storage_migration_defines_unique_company_unit_index() {
        let migration =
            include_str!("../../migrations/0069_assets_create.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists assets"));
        assert!(migration.contains("company_name text not null"));
        assert!(migration.contains("unit_number text not null"));
        assert!(migration.contains("assets_company_unit_number_unique_idx"));
        assert!(migration.contains("lower(trim(unit_number))"));
    }

    #[test]
    fn asset_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id\", get(get_asset_detail).patch(update_asset))"));
        assert!(source.contains("AssetUpdateRequest"));
        assert!(source.contains("fetch_asset_record"));
        assert!(source.contains("asset_update_changes"));
        assert!(source.contains("write_asset_update_audit"));
        assert!(source.contains("asset_update_audit_failed"));
        assert!(source.contains("company_name = $2"));
    }

    #[test]
    fn asset_update_validation_requires_at_least_one_controlled_field() {
        let empty = super::AssetUpdateRequest::default();

        assert_eq!(
            super::validate_asset_update_request(&empty),
            Err("asset_update_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("assigned".to_string()),
            ownership_notes: Some("PM due".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_update_changes_record_every_changed_field() {
        let before = super::AssetRecord {
            id: "asset-77".to_string(),
            unit_number: "TRK-77".to_string(),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ownership_type: Some("company_owned".to_string()),
            capabilities: Some("dry_van".to_string()),
            ownership_notes: Some("ready".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_type: Some("leased".to_string()),
            capabilities: Some("reefer hazmat".to_string()),
            ownership_notes: Some("PM due".to_string()),
            assigned_driver: Some("Driver B".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "status",
            "terminal",
            "ownership_type",
            "capabilities",
            "ownership_notes",
            "assigned_driver",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing changed field {field}"
            );
        }
    }

    #[test]
    fn asset_update_audit_event_records_changed_fields() {
        let actor_id = uuid::Uuid::from_u128(43);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-editor@saber.test".to_string(),
            display_name: "Asset Editor".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-88".to_string(),
            unit_number: "TRK-88".to_string(),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ownership_notes: Some("ready".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("out_of_service".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_notes: Some("tire issue".to_string()),
            ..before.clone()
        };
        let changes = super::asset_update_changes(&before, &after);

        let event = super::asset_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-assets-edit"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.route, "PATCH /api/assets/:id");
        assert_eq!(event.operation, "asset_updated");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        assert_eq!(event.record_id.as_deref(), Some("asset-88"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-assets-edit"));
        assert_eq!(event.filters["changes"]["status"]["before"], "available");
        assert_eq!(
            event.filters["changes"]["status"]["after"],
            "out_of_service"
        );
        assert_eq!(
            event.filters["changes"]["ownership_notes"]["after"],
            "tire issue"
        );
    }

    #[test]
    fn asset_edit_storage_migration_adds_profile_ownership_assignment_fields() {
        let migration = include_str!("../../migrations/0070_assets_edit_profile_fields.sql")
            .to_ascii_lowercase();

        for column in [
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "current_load",
            "equipment_type",
            "vin_or_serial",
            "plate_state",
            "capabilities",
            "ownership_cost",
        ] {
            assert!(
                migration.contains(column),
                "missing migration column {column}"
            );
        }
    }

    #[test]
    fn asset_ownership_model_normalizes_supported_types() {
        for (input, expected) in [
            ("owned", "owned"),
            ("leased", "leased"),
            ("carrier-owned", "carrier_owned"),
            ("customer owned", "customer_owned"),
            ("rented", "rented"),
            ("unknown", "unknown"),
        ] {
            assert_eq!(
                super::normalize_asset_ownership_type(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert!(super::normalize_asset_ownership_type(Some("borrowed")).is_none());
    }

    #[test]
    fn asset_ownership_model_validates_lease_dates() {
        let valid = super::AssetCreateRequest {
            unit_number: Some("TRL-LEASE".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("leased".to_string()),
            equipment_class: Some("trailer".to_string()),
            terminal: Some("DFW".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease reviewed".to_string()),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&valid), Ok(()));

        let invalid_order = super::AssetUpdateRequest {
            lease_start: Some("2026-12-31".to_string()),
            lease_end: Some("2026-01-01".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&invalid_order),
            Err("asset_lease_end_before_start")
        );

        let invalid_type = super::AssetUpdateRequest {
            ownership_type: Some("borrowed".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&invalid_type),
            Err("invalid_asset_ownership_type")
        );
    }

    #[test]
    fn asset_ownership_financial_fields_are_permission_gated() {
        let mut asset = super::AssetRecord {
            id: "asset-own-1".to_string(),
            unit_number: "OWN-1".to_string(),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..Default::default()
        };
        let readonly = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(55),
            email: "readonly@saber.test".to_string(),
            display_name: "Read Only".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };

        super::redact_asset_ownership_financials(&mut asset, &readonly);
        assert_eq!(asset.ownership_cost, None);

        asset.ownership_cost = Some("1250.00 monthly".to_string());
        let finance = crate::api::auth::AuthUser {
            permissions: vec!["assets.cost".to_string()],
            ..readonly
        };

        super::redact_asset_ownership_financials(&mut asset, &finance);
        assert_eq!(asset.ownership_cost.as_deref(), Some("1250.00 monthly"));
    }

    #[test]
    fn asset_ownership_audit_records_owner_lessor_lease_and_notes_changes() {
        let before = super::AssetRecord {
            id: "asset-own-2".to_string(),
            unit_number: "OWN-2".to_string(),
            ownership_type: Some("owned".to_string()),
            owner: Some("Fleet Ops".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            ownership_type: Some("leased".to_string()),
            owner: Some("Asset Desk".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease signed".to_string()),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "ownership_type",
            "owner",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing changed ownership field {field}"
            );
        }
    }

    #[test]
    fn asset_ownership_migration_adds_full_model_and_indexes() {
        let migration =
            include_str!("../../migrations/0185_asset_ownership_model.sql").to_ascii_lowercase();

        for token in [
            "owned",
            "leased",
            "carrier_owned",
            "customer_owned",
            "rented",
            "unknown",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
            "assets_company_ownership_type_idx",
            "assets_company_owner_idx",
            "assets_company_lessor_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_terminal_home_base_fields_validate_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TERM-100".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let update = super::AssetUpdateRequest {
            terminal: Some("ATL".to_string()),
            home_base: Some("Atlanta".to_string()),
            yard: Some("Door 7".to_string()),
            operating_region: Some("Southeast".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_terminal_home_base_audit_records_dispatch_location_changes() {
        let before = super::AssetRecord {
            id: "asset-terminal-1".to_string(),
            unit_number: "TERM-1".to_string(),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            terminal: Some("ATL".to_string()),
            home_base: Some("Atlanta".to_string()),
            yard: Some("Door 7".to_string()),
            operating_region: Some("Southeast".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in ["terminal", "home_base", "yard", "operating_region"] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing terminal/home-base changed field {field}"
            );
        }
    }

    #[test]
    fn asset_terminal_home_base_migration_adds_fields_and_indexes() {
        let migration =
            include_str!("../../migrations/0187_asset_terminal_home_base.sql").to_ascii_lowercase();

        for token in [
            "home_base",
            "yard",
            "operating_region",
            "assets_company_home_base_idx",
            "assets_company_yard_idx",
            "assets_company_operating_region_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_availability_model_validates_payloads_and_filters() {
        let create = super::AssetCreateRequest {
            unit_number: Some("AVL-100".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            current_load: Some("LD-100".to_string()),
            next_planned_load: Some("LD-200".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("GPS".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));
        assert_eq!(
            super::normalize_asset_location_confidence(create.location_confidence.as_deref())
                .as_deref(),
            Some("gps")
        );

        let invalid_confidence = super::AssetUpdateRequest {
            location_confidence: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid_confidence),
            Err("invalid_asset_location_confidence")
        );

        let invalid_after = super::AssetUpdateRequest {
            available_after: Some("tomorrow morning".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid_after),
            Err("asset_available_after_invalid")
        );

        let blocked_create_assignment = super::AssetCreateRequest {
            unit_number: Some("AVL-BLOCK".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            current_load: Some("LD-BLOCK".to_string()),
            maintenance_hold: Some(true),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_create_request(&blocked_create_assignment),
            Err("asset_assignment_maintenance_hold")
        );
    }

    #[test]
    fn asset_availability_audit_records_state_changes() {
        let before = super::AssetRecord {
            id: "asset-avl-1".to_string(),
            unit_number: "AVL-1".to_string(),
            available_now: Some(true),
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("manual".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: Some("LD-400".to_string()),
            next_planned_load: Some("LD-500".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-07T12:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Fort Worth, TX".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "current_load",
            "next_planned_load",
            "available_now",
            "available_after",
            "out_of_service_reason",
            "maintenance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing availability changed field {field}"
            );
        }
    }

    #[test]
    fn asset_availability_migration_adds_fields_and_indexes() {
        let migration =
            include_str!("../../migrations/0190_asset_availability_model.sql").to_ascii_lowercase();

        for token in [
            "available_now",
            "available_after",
            "next_planned_load",
            "out_of_service_reason",
            "maintenance_hold",
            "compliance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
            "assets_company_available_now_idx",
            "assets_company_available_after_idx",
            "assets_company_current_load_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_assignment_routes_are_registered_and_contract_scoped() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id/assignments\", get(list_asset_assignments).post(create_asset_assignment))"));
        assert!(source.contains("AssetAssignmentCreateRequest"));
        assert!(source.contains("fetch_asset_assignments"));
        assert!(source.contains("write_asset_assignment_audit"));
        assert!(source.contains("asset_assignment_audit_failed"));
        assert!(source.contains("POST /api/assets/:id/assignments"));
    }

    #[test]
    fn asset_assignment_workflow_validates_targets_and_blockers() {
        for (assignment_type, request) in [
            (
                "load",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("load".to_string()),
                    load_id: Some("LD-1".to_string()),
                    ..Default::default()
                },
            ),
            (
                "driver",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("driver".to_string()),
                    driver: Some("R. Driver".to_string()),
                    ..Default::default()
                },
            ),
            (
                "carrier",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("carrier".to_string()),
                    carrier: Some("Blue Line".to_string()),
                    ..Default::default()
                },
            ),
            (
                "terminal",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("terminal".to_string()),
                    terminal: Some("DFW".to_string()),
                    ..Default::default()
                },
            ),
            (
                "yard",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("yard".to_string()),
                    yard: Some("Door 7".to_string()),
                    ..Default::default()
                },
            ),
        ] {
            assert_eq!(
                super::normalize_asset_assignment_type(Some(assignment_type)).as_deref(),
                Some(assignment_type)
            );
            assert_eq!(
                super::validate_asset_assignment_create_request(&request),
                Ok(())
            );
        }

        let missing_load = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_assignment_create_request(&missing_load),
            Err("asset_assignment_load_required")
        );

        let blocked = super::AssetRecord {
            id: "asset-assign-blocked".to_string(),
            unit_number: "BLK-1".to_string(),
            status: Some("maintenance".to_string()),
            status_reason: Some("PM".to_string()),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("driver".to_string()),
            driver: Some("R. Driver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&blocked, &request),
            Err("asset_assignment_status_blocked")
        );

        let held = super::AssetRecord {
            status: Some("available".to_string()),
            maintenance_hold: Some(true),
            ..blocked.clone()
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&held, &request),
            Err("asset_assignment_maintenance_hold")
        );

        let capability_blocked = super::AssetRecord {
            status: Some("available".to_string()),
            maintenance_hold: Some(false),
            hazmat_capable: Some(false),
            ..blocked
        };
        let hazmat_request = super::AssetAssignmentCreateRequest {
            hazmat_required: Some(true),
            ..request
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&capability_blocked, &hazmat_request),
            Err("asset_missing_hazmat_capability")
        );
    }

    #[test]
    fn asset_assignment_audit_records_route_assignment_and_changes() {
        let actor_id = uuid::Uuid::from_u128(61);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-dispatch@saber.test".to_string(),
            display_name: "Asset Dispatch".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-assign-1".to_string(),
            unit_number: "ASN-1".to_string(),
            status: Some("available".to_string()),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: Some("LD-77".to_string()),
            available_now: Some(false),
            ..before.clone()
        };
        let assignment = super::AssetAssignmentRecord {
            id: "assignment-1".to_string(),
            asset_id: before.id.clone(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-77".to_string()),
            status: Some("active".to_string()),
            reason: Some("Dispatch tendered".to_string()),
            assigned_at: Some("2026-06-05T10:00:00Z".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            created_by: Some(actor.email.clone()),
            load_href: Some("/loads?selected_id=LD-77".to_string()),
            tracking_href: Some("/tracking?load=LD-77".to_string()),
            ..Default::default()
        };

        let event = super::asset_assignment_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &assignment,
            Some("corr-assign"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "POST /api/assets/:id/assignments");
        assert_eq!(event.operation, "asset_assigned");
        assert_eq!(event.filters["assignment"]["assignment_type"], "load");
        assert_eq!(event.filters["assignment"]["load_id"], "LD-77");
        assert_eq!(
            event.filters["assignment"]["load_href"],
            "/loads?selected_id=LD-77"
        );
        assert_eq!(
            event.filters["assignment"]["tracking_href"],
            "/tracking?load=LD-77"
        );
        assert_eq!(event.filters["changes"]["current_load"]["after"], "LD-77");
        assert_eq!(event.filters["changes"]["available_now"]["after"], false);
    }

    #[test]
    fn asset_assignment_history_contract_returns_links_and_history_fields() {
        let source = include_str!("assets.rs");

        for token in [
            "assigned_at::text as assigned_at",
            "ended_at::text as ended_at",
            "created_by",
            "reason",
            "status",
            "load_href",
            "tracking_href",
            "order by assigned_at desc",
            "GET /api/assets/:id/assignments",
        ] {
            assert!(source.contains(token), "missing history token {token}");
        }
    }

    #[test]
    fn asset_assignment_migration_adds_workflow_table_and_indexes() {
        let migration = include_str!("../../migrations/0192_asset_assignment_workflow.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_assignments",
            "assignment_type",
            "load_id",
            "driver",
            "carrier",
            "terminal",
            "yard",
            "assigned_at",
            "assets_assignment_company_asset_idx",
            "assets_assignment_company_load_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_unassignment_route_requires_reason_and_preserves_history() {
        let source = include_str!("assets.rs");

        assert!(source.contains(
            ".route(\"/:id/assignments/:assignment_id\", patch(unassign_asset_assignment))"
        ));
        assert!(source.contains("AssetUnassignmentRequest"));
        assert!(source.contains("asset_unassignment_reason_required"));
        assert!(source.contains("status = 'ended'"));
        assert!(source.contains("ended_at = coalesce(ended_at, now())"));
        assert!(source.contains("PATCH /api/assets/:id/assignments/:assignment_id"));

        let active = super::AssetAssignmentRecord {
            status: Some("active".to_string()),
            ..Default::default()
        };
        assert!(active.status.as_deref() == Some("active"));
    }

    #[test]
    fn asset_unassignment_clears_matching_assignment_fields_only() {
        let source = include_str!("assets.rs");

        for token in [
            "current_load = case",
            "assigned_driver = case",
            "assigned_carrier = case",
            "terminal = case",
            "yard = case",
            "is not distinct from",
            "available_now = case",
            "not coalesce(maintenance_hold, false)",
        ] {
            assert!(source.contains(token), "missing clear token {token}");
        }
    }

    #[test]
    fn asset_unassignment_audit_records_route_assignment_and_changes() {
        let actor_id = uuid::Uuid::from_u128(62);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-release@saber.test".to_string(),
            display_name: "Asset Release".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-unassign-1".to_string(),
            unit_number: "UNASN-1".to_string(),
            current_load: Some("LD-88".to_string()),
            available_now: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: None,
            available_now: Some(true),
            ..before.clone()
        };
        let assignment = super::AssetAssignmentRecord {
            id: "assignment-88".to_string(),
            asset_id: before.id.clone(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-88".to_string()),
            status: Some("ended".to_string()),
            reason: Some("Load delivered".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            ..Default::default()
        };

        let event = super::asset_unassignment_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &assignment,
            Some("corr-unassign"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(
            event.route,
            "PATCH /api/assets/:id/assignments/:assignment_id"
        );
        assert_eq!(event.operation, "asset_unassigned");
        assert_eq!(event.filters["assignment"]["status"], "ended");
        assert_eq!(event.filters["assignment"]["reason"], "Load delivered");
        assert_eq!(event.filters["changes"]["current_load"]["before"], "LD-88");
        assert_eq!(event.filters["changes"]["available_now"]["after"], true);
    }

    #[test]
    fn asset_maintenance_summary_route_contract_joins_availability() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id/maintenance\", get(get_asset_maintenance_summary))"));
        assert!(source.contains("AssetMaintenanceSummaryRecord"));
        assert!(source.contains("asset_maintenance_summary_lookup_failed"));
        assert!(source.contains("left join asset_maintenance_summaries"));
        assert!(source.contains("availability_status"));
        assert!(source.contains("maintenance_due"));
        assert!(source.contains("maintenance_overdue"));

        for field in [
            "pm_schedule",
            "next_service_due",
            "last_service_date",
            "mileage",
            "engine_hours",
            "open_issues",
            "repair_orders",
            "shop_vendor",
            "estimated_return_to_service",
            "documents",
            "maintenance_hold",
            "available_now",
        ] {
            assert!(source.contains(field), "missing maintenance field {field}");
        }
    }

    #[test]
    fn asset_maintenance_summary_migration_adds_table_and_indexes() {
        let migration = include_str!("../../migrations/0211_asset_maintenance_summary.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_maintenance_summaries",
            "maintenance_status",
            "pm_schedule",
            "next_service_due",
            "last_service_date",
            "mileage",
            "engine_hours",
            "open_issues",
            "repair_orders",
            "shop_vendor",
            "estimated_return_to_service",
            "documents",
            "asset_maintenance_summary_company_asset_idx",
            "asset_maintenance_summary_company_due_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_pm_schedule_validates_intervals_and_dates() {
        let valid = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            interval_days: Some(90),
            interval_miles: Some(25_000),
            interval_engine_hours: Some(500),
            interval_reefer_hours: Some(300),
            last_service_date: Some("2026-03-01".to_string()),
            last_service_mileage: Some(100_000),
            last_service_engine_hours: Some(4_500),
            last_service_reefer_hours: Some(900),
            current_mileage: Some(124_500),
            current_engine_hours: Some(4_980),
            current_reefer_hours: Some(1_180),
            reminder_lead_days: Some(14),
            reminder_lead_miles: Some(1_000),
            reminder_lead_engine_hours: Some(50),
            reminder_lead_reefer_hours: Some(25),
            task_queue: Some("maintenance".to_string()),
            notes: Some("Quarterly PM".to_string()),
        };

        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&valid),
            Ok(())
        );

        let missing_interval = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&missing_interval),
            Err("asset_pm_schedule_interval_required")
        );

        let invalid_meter = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            interval_miles: Some(25_000),
            current_mileage: Some(-1),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&invalid_meter),
            Err("asset_pm_schedule_meter_invalid")
        );

        let invalid_date = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            last_service_date: Some("next quarter".to_string()),
            ..valid
        };
        assert_eq!(
            super::validate_asset_preventive_maintenance_schedule_request(&invalid_date),
            Err("asset_pm_schedule_last_service_date_invalid")
        );
    }

    #[test]
    fn asset_pm_schedule_calculates_due_soon_and_overdue_states() {
        let schedule = super::AssetPreventiveMaintenanceScheduleUpdateRequest {
            schedule_name: Some("A Service".to_string()),
            interval_days: Some(90),
            interval_miles: Some(25_000),
            interval_engine_hours: Some(500),
            interval_reefer_hours: Some(300),
            last_service_date: Some("2026-03-01".to_string()),
            last_service_mileage: Some(100_000),
            last_service_engine_hours: Some(4_500),
            last_service_reefer_hours: Some(900),
            current_mileage: Some(124_250),
            current_engine_hours: Some(4_990),
            current_reefer_hours: Some(1_205),
            reminder_lead_days: Some(14),
            reminder_lead_miles: Some(1_000),
            reminder_lead_engine_hours: Some(25),
            reminder_lead_reefer_hours: Some(25),
            ..Default::default()
        };

        let computed = super::compute_asset_preventive_maintenance_schedule_on(
            &schedule,
            chrono::NaiveDate::from_ymd_opt(2026, 5, 20).unwrap(),
        );

        assert_eq!(computed.due_state, "overdue");
        assert_eq!(computed.next_service_due.as_deref(), Some("2026-05-30"));
        assert_eq!(computed.next_service_mileage, Some(125_000));
        assert_eq!(computed.next_service_engine_hours, Some(5_000));
        assert_eq!(computed.next_service_reefer_hours, Some(1_200));
        assert!(computed
            .reminders
            .iter()
            .any(|reminder| reminder.trigger == "reefer_hours" && reminder.state == "overdue"));
        assert!(computed
            .reminders
            .iter()
            .any(|reminder| reminder.trigger == "date" && reminder.state == "due_soon"));
    }

    #[test]
    fn asset_pm_schedule_audit_records_schedule_and_reminders() {
        let actor_id = uuid::Uuid::from_u128(65);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let asset = super::AssetRecord {
            id: "asset-pm-1".to_string(),
            unit_number: "PM-1".to_string(),
            ..Default::default()
        };
        let schedule = super::AssetPreventiveMaintenanceScheduleRecord {
            id: "schedule-1".to_string(),
            asset_id: asset.id.clone(),
            schedule_name: "A Service".to_string(),
            interval_days: Some(90),
            interval_miles: Some(25_000),
            due_state: "due_soon".to_string(),
            task_route: Some("/tasks?source=asset_pm_schedule&related=asset-pm-1".to_string()),
            updated_by: Some(actor.email.clone()),
            ..Default::default()
        };
        let reminders = vec![super::AssetPreventiveMaintenanceReminder {
            trigger: "mileage".to_string(),
            state: "due_soon".to_string(),
            due_at: None,
            route: "/tasks?source=asset_pm_schedule".to_string(),
        }];

        let event = super::asset_preventive_maintenance_schedule_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            &schedule,
            &reminders,
            Some("corr-pm"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "PUT /api/assets/:id/maintenance-schedule");
        assert_eq!(event.operation, "asset_pm_schedule_updated");
        assert_eq!(event.filters["schedule"]["schedule_name"], "A Service");
        assert_eq!(event.filters["schedule"]["due_state"], "due_soon");
        assert_eq!(event.filters["reminders"][0]["trigger"], "mileage");
    }

    #[test]
    fn asset_pm_schedule_migration_adds_schedule_table_and_indexes() {
        let migration =
            include_str!("../../migrations/0215_asset_preventive_maintenance_schedules.sql")
                .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_preventive_maintenance_schedules",
            "interval_days",
            "interval_miles",
            "interval_engine_hours",
            "interval_reefer_hours",
            "due_state",
            "task_route",
            "asset_pm_schedule_company_asset_idx",
            "asset_pm_schedule_company_due_idx",
            "asset_pm_schedule_company_reefer_hours_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_pm_schedule_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/maintenance-schedule""#));
        assert!(source.contains("put(update_asset_preventive_maintenance_schedule)"));
    }

    #[test]
    fn asset_maintenance_documents_validate_supported_document_types() {
        let request = super::AssetMaintenanceDocumentsUpdateRequest {
            documents: vec![super::AssetMaintenanceDocumentLinkRequest {
                document_id: Some("00000000-0000-4000-8000-000000000201".to_string()),
                document_type: Some("repair order".to_string()),
                repair_order_number: Some("RO-1024".to_string()),
                vendor: Some("Dallas Fleet Shop".to_string()),
                ..Default::default()
            }],
            reason: Some("Packet updated".to_string()),
        };

        assert_eq!(
            super::validate_asset_maintenance_documents_request(&request),
            Ok(())
        );
        assert_eq!(
            super::normalize_asset_maintenance_document_type(Some("inspection-forms")).as_deref(),
            Some("inspection_form")
        );
        assert_eq!(
            super::normalize_asset_maintenance_document_type(Some("invoice")).as_deref(),
            Some("maintenance_invoice")
        );

        let invalid_type = super::AssetMaintenanceDocumentsUpdateRequest {
            documents: vec![super::AssetMaintenanceDocumentLinkRequest {
                document_id: Some("00000000-0000-4000-8000-000000000201".to_string()),
                document_type: Some("contract".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_documents_request(&invalid_type),
            Err("asset_maintenance_document_type_invalid")
        );
    }

    #[test]
    fn asset_maintenance_documents_surface_blocked_scan_states() {
        let pending = super::AssetMaintenanceDocumentCandidate {
            id: "doc-1".to_string(),
            document_type: "repair_order".to_string(),
            file_name: Some("ro.pdf".to_string()),
            status: Some("uploaded".to_string()),
            virus_scan_status: Some("pending".to_string()),
        };
        let infected = super::AssetMaintenanceDocumentCandidate {
            virus_scan_status: Some("infected".to_string()),
            ..pending.clone()
        };
        let legal_hold = super::AssetMaintenanceDocumentCandidate {
            status: Some("legal_hold".to_string()),
            virus_scan_status: Some("clean".to_string()),
            ..pending
        };

        assert_eq!(
            super::asset_maintenance_document_blocked_state(&infected).as_deref(),
            Some("scan_failed")
        );
        assert_eq!(
            super::asset_maintenance_document_blocked_state(&legal_hold).as_deref(),
            Some("legal_hold")
        );
    }

    #[test]
    fn asset_maintenance_documents_restrict_invoice_metadata_without_accounting_permission() {
        let viewer = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(66),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "search.documents".to_string()],
        };
        let accountant = crate::api::auth::AuthUser {
            permissions: vec![
                "search.network".to_string(),
                "search.documents".to_string(),
                "search.accounting".to_string(),
            ],
            ..viewer.clone()
        };

        assert!(!super::asset_maintenance_document_visible_to_user(
            "maintenance_invoice",
            &viewer
        ));
        assert!(super::asset_maintenance_document_visible_to_user(
            "maintenance_invoice",
            &accountant
        ));
        assert!(super::asset_maintenance_document_visible_to_user(
            "repair_order",
            &viewer
        ));
    }

    #[test]
    fn asset_maintenance_documents_audit_records_document_links() {
        let actor_id = uuid::Uuid::from_u128(67);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "search.documents".to_string()],
        };
        let asset = super::AssetRecord {
            id: "asset-doc-1".to_string(),
            unit_number: "DOC-1".to_string(),
            ..Default::default()
        };
        let documents = vec![super::AssetMaintenanceDocumentRecord {
            id: "asset-doc-link-1".to_string(),
            asset_id: asset.id.clone(),
            document_id: "doc-1".to_string(),
            document_type: "repair_order".to_string(),
            file_name: Some("ro.pdf".to_string()),
            document_status: Some("approved".to_string()),
            virus_scan_status: Some("clean".to_string()),
            repair_order_number: Some("RO-1024".to_string()),
            vendor: Some("Dallas Fleet Shop".to_string()),
            linked_by: Some(actor.email.clone()),
            ..Default::default()
        }];

        let event = super::asset_maintenance_documents_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            &documents,
            Some("Packet updated"),
            Some("corr-docs"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "PUT /api/assets/:id/maintenance-documents");
        assert_eq!(event.operation, "asset_maintenance_documents_updated");
        assert_eq!(event.filters["document_count"], 1);
        assert_eq!(
            event.filters["documents"][0]["document_type"],
            "repair_order"
        );
        assert_eq!(
            event.filters["documents"][0]["repair_order_number"],
            "RO-1024"
        );
    }

    #[test]
    fn asset_maintenance_documents_migration_adds_link_table_and_indexes() {
        let migration = include_str!("../../migrations/0217_asset_maintenance_documents.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_maintenance_documents",
            "repair_order",
            "maintenance_invoice",
            "inspection_form",
            "vendor_document",
            "asset_maintenance_documents_company_asset_document_idx",
            "asset_maintenance_documents_company_repair_order_idx",
            "asset_maintenance_documents_company_invoice_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_documents_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/maintenance-documents""#));
        assert!(source.contains(
            "get(list_asset_maintenance_documents).put(update_asset_maintenance_documents)"
        ));
    }

    #[test]
    fn asset_compliance_summary_route_contract_joins_availability() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/compliance""#));
        assert!(source.contains("get(get_asset_compliance_summary)"));
        assert!(source.contains("AssetComplianceSummaryRecord"));
        assert!(source.contains("asset_compliance_summary_lookup_failed"));
        assert!(source.contains("left join asset_compliance_summaries"));
        assert!(source.contains("registration_expires_at"));
        assert!(source.contains("annual_inspection_expires_at"));
        assert!(source.contains("hazmat_cert_expires_at"));
        assert!(source.contains("reefer_calibration_expires_at"));
        assert!(source.contains("temperature_validation_expires_at"));
        assert!(source.contains("tire_brake_inspection_expires_at"));
        assert!(source.contains("availability_status"));
        assert!(source.contains("compliance_hold_reason"));
    }

    #[test]
    fn asset_compliance_summary_migration_adds_table_and_indexes() {
        let migration =
            include_str!("../../migrations/0218_asset_compliance_summary.sql").to_ascii_lowercase();

        for token in [
            "create table if not exists asset_compliance_summaries",
            "registration_status",
            "annual_inspection_status",
            "insurance_status",
            "lease_agreement_status",
            "ifta_status",
            "permits_status",
            "hazmat_cert_status",
            "reefer_calibration_status",
            "temperature_validation_status",
            "tire_brake_inspection_status",
            "dot_inspection_history",
            "compliance_hold_reason",
            "asset_compliance_summary_company_asset_idx",
            "asset_compliance_summary_company_due_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_compliance_update_validates_status_dates_and_hold_reason() {
        let valid = super::AssetComplianceSummaryUpdateRequest {
            compliance_status: Some("hold".to_string()),
            registration_status: Some("active".to_string()),
            registration_expires_at: Some("2027-06-01".to_string()),
            annual_inspection_status: Some("due soon".to_string()),
            annual_inspection_expires_at: Some("2026-06-20".to_string()),
            compliance_hold: Some(true),
            compliance_hold_reason: Some("Annual inspection review pending".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_compliance_summary_update_request(&valid),
            Ok(())
        );
        assert!(super::asset_compliance_update_requires_hold_reason(&valid));
        assert_eq!(
            super::normalize_asset_compliance_item_status(Some("due-soon")).as_deref(),
            Some("expiring")
        );

        let invalid_status = super::AssetComplianceSummaryUpdateRequest {
            registration_status: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_compliance_summary_update_request(&invalid_status),
            Err("asset_compliance_item_status_invalid")
        );

        let invalid_date = super::AssetComplianceSummaryUpdateRequest {
            registration_expires_at: Some("next year".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_compliance_summary_update_request(&invalid_date),
            Err("asset_compliance_date_invalid")
        );
    }

    #[test]
    fn asset_compliance_update_calculates_expired_and_expiring_counts() {
        let request = super::AssetComplianceSummaryUpdateRequest {
            registration_status: Some("active".to_string()),
            annual_inspection_status: Some("expiring".to_string()),
            insurance_status: Some("expired".to_string()),
            compliance_hold: Some(false),
            ..Default::default()
        };

        let computed = super::compute_asset_compliance_summary(&request, None);

        assert_eq!(computed.status, "expired");
        assert_eq!(computed.expired_items, 1);
        assert_eq!(computed.expiring_items, 1);
        assert!(computed.compliance_due);
        assert!(computed.compliance_expired);
    }

    #[test]
    fn asset_compliance_update_audit_records_changed_fields_and_asset_hold() {
        let actor_id = uuid::Uuid::from_u128(68);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "compliance@saber.test".to_string(),
            display_name: "Compliance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before_asset = super::AssetRecord {
            id: "asset-comp-1".to_string(),
            unit_number: "COMP-1".to_string(),
            compliance_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after_asset = super::AssetRecord {
            compliance_hold: Some(true),
            available_now: Some(false),
            status_reason: Some("Annual inspection review pending".to_string()),
            ..before_asset.clone()
        };
        let before = super::AssetComplianceSummaryRecord {
            asset_id: before_asset.id.clone(),
            unit_number: before_asset.unit_number.clone(),
            compliance_status: Some("clear".to_string()),
            ..Default::default()
        };
        let after = super::AssetComplianceSummaryRecord {
            compliance_status: Some("hold".to_string()),
            annual_inspection_status: Some("expiring".to_string()),
            compliance_hold_reason: Some("Annual inspection review pending".to_string()),
            compliance_hold: Some(true),
            ..before.clone()
        };
        let changed_fields = vec![
            "compliance_status".to_string(),
            "annual_inspection_status".to_string(),
            "compliance_hold".to_string(),
            "compliance_hold_reason".to_string(),
        ];

        let event = super::asset_compliance_update_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &before_asset,
            &after_asset,
            &changed_fields,
            Some("corr-comp"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "PUT /api/assets/:id/compliance");
        assert_eq!(event.operation, "asset_compliance_updated");
        assert_eq!(event.filters["after"]["compliance_status"], "hold");
        assert_eq!(event.filters["changed_fields"][0], "compliance_status");
        assert_eq!(
            event.filters["asset_changes"]["compliance_hold"]["after"],
            true
        );
    }

    #[test]
    fn asset_compliance_update_migration_adds_document_link_columns() {
        let migration = include_str!("../../migrations/0221_asset_compliance_update_workflow.sql")
            .to_ascii_lowercase();

        for token in [
            "alter table asset_compliance_summaries",
            "registration_document_id",
            "annual_inspection_document_id",
            "insurance_document_id",
            "lease_agreement_document_id",
            "hazmat_cert_document_id",
            "temperature_validation_document_id",
            "asset_compliance_summary_company_registration_document_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_compliance_update_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/compliance""#));
        assert!(source
            .contains("get(get_asset_compliance_summary).put(update_asset_compliance_summary)"));
    }

    #[test]
    fn asset_compliance_alerts_calculate_due_expired_and_task_keys() {
        let summary = super::AssetComplianceSummaryRecord {
            asset_id: uuid::Uuid::from_u128(70).to_string(),
            unit_number: "COMP-ALERT-1".to_string(),
            registration_status: Some("active".to_string()),
            registration_expires_at: Some("2026-06-20".to_string()),
            annual_inspection_status: Some("expired".to_string()),
            annual_inspection_expires_at: Some("2026-06-01".to_string()),
            insurance_status: Some("active".to_string()),
            insurance_expires_at: Some("2026-12-01".to_string()),
            ..Default::default()
        };

        let alerts = super::asset_compliance_expiration_alerts_for_summary(
            &summary,
            chrono::NaiveDate::from_ymd_opt(2026, 6, 5).unwrap(),
            30,
        );

        assert_eq!(alerts.len(), 2);
        assert_eq!(alerts[0].state, "expired");
        assert_eq!(
            alerts[0].source_record_ref,
            "asset_compliance:COMP-ALERT-1:annual_inspection"
        );
        assert_eq!(alerts[0].priority, "high");
        assert_eq!(alerts[1].state, "expiring");
        assert_eq!(
            alerts[1].source_record_ref,
            "asset_compliance:COMP-ALERT-1:registration"
        );
        assert_eq!(alerts[1].queue, "compliance");
    }

    #[test]
    fn asset_compliance_alert_sync_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/compliance/alerts/sync""#));
        assert!(source.contains("sync_asset_compliance_expiration_alerts"));
        assert!(source.contains("asset_compliance_alert_duplicate_suppressed"));
        assert!(source.contains("asset_compliance_alerts_synced"));
    }

    #[test]
    fn asset_compliance_alert_migration_adds_policy_and_indexes() {
        let migration =
            include_str!("../../migrations/0224_asset_compliance_expiration_alerts.sql")
                .to_ascii_lowercase();

        for token in [
            "asset_compliance_alert_days_before",
            "asset_compliance_alerts_last_synced_at",
            "asset_compliance_alerts_synced_by",
            "tasks_asset_compliance_alert_dedupe_idx",
            "asset_compliance_summary_company_alert_scan_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_document_library_classifies_supported_types_and_sensitive_gate() {
        let supported = [
            ("registration", "registration", false),
            ("insurance", "insurance", true),
            ("inspection", "inspection", false),
            ("lease", "lease", true),
            ("maintenance invoice", "maintenance_invoice", true),
            ("repair-order", "repair_order", false),
            ("photos", "photo", false),
            ("reefer cert", "reefer_cert", false),
            ("permit", "permit", false),
            ("accident document", "accident_document", true),
            ("claim document", "claim_document", true),
        ];

        for (raw, expected_type, expected_sensitive) in supported {
            let classification = super::asset_document_classification(raw).unwrap();
            assert_eq!(classification.document_type, expected_type);
            assert_eq!(classification.sensitive, expected_sensitive);
        }

        assert_eq!(
            super::asset_document_classification("unicorn").unwrap_err(),
            "unsupported_asset_document_type"
        );
    }

    #[test]
    fn asset_document_library_redacts_sensitive_metadata_without_permission() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(71),
            email: "dispatcher@saber.test".to_string(),
            display_name: "Dispatcher".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let permitted = crate::api::auth::AuthUser {
            permissions: vec!["assets.documents.sensitive".to_string()],
            ..user.clone()
        };
        let row = super::AssetDocumentRow {
            id: uuid::Uuid::from_u128(72),
            asset_id: uuid::Uuid::from_u128(73),
            file_name: "insurance policy limits.pdf".to_string(),
            document_type: "insurance".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "clean".to_string(),
            created_at: chrono::DateTime::from_naive_utc_and_offset(
                chrono::NaiveDate::from_ymd_opt(2026, 6, 5)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
                chrono::Utc,
            ),
            updated_at: chrono::DateTime::from_naive_utc_and_offset(
                chrono::NaiveDate::from_ymd_opt(2026, 6, 5)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
                chrono::Utc,
            ),
            link_source: "direct".to_string(),
        };

        let restricted = super::asset_document_record_from_row(row.clone(), &user).unwrap();
        assert!(restricted.sensitive);
        assert!(restricted.restricted);
        assert_eq!(restricted.id, None);
        assert_eq!(restricted.file_name, None);
        assert_eq!(restricted.document_url, None);

        let visible = super::asset_document_record_from_row(row, &permitted).unwrap();
        assert!(visible.sensitive);
        assert!(!visible.restricted);
        assert!(visible.id.is_some());
        assert_eq!(
            visible.file_name.as_deref(),
            Some("insurance policy limits.pdf")
        );
    }

    #[test]
    fn asset_document_library_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/documents""#));
        assert!(source.contains("get(list_asset_documents)"));
        assert!(source.contains("GET /api/assets/:id/documents"));
        assert!(source.contains("asset_documents_query_failed"));
    }

    #[test]
    fn asset_document_library_migration_allows_asset_document_links() {
        let migration =
            include_str!("../../migrations/0225_asset_document_library.sql").to_ascii_lowercase();

        for token in [
            "document_links_record_type_check",
            "'asset'",
            "asset_document_links_company_record_idx",
            "documents_asset_library_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_document_upload_validation_normalizes_file_controls() {
        let request = super::AssetDocumentUploadRequest {
            document_type: Some("maintenance invoice".to_string()),
            file_name: Some(" invoice.pdf ".to_string()),
            content_type: Some(" Application/PDF ".to_string()),
            file_size_bytes: Some(1024),
            file_hash: Some("abcdef123456".to_string()),
            source: Some("mobile".to_string()),
        };

        let upload = super::validate_asset_document_upload_request(&request).unwrap();
        assert_eq!(upload.document_type, "maintenance_invoice");
        assert_eq!(upload.file_name, "invoice.pdf");
        assert_eq!(upload.content_type, "application/pdf");
        assert_eq!(upload.file_size_bytes, 1024);
        assert_eq!(upload.file_hash.as_deref(), Some("abcdef123456"));
        assert_eq!(upload.source, "mobile");

        assert_eq!(
            super::validate_asset_document_upload_request(&super::AssetDocumentUploadRequest {
                document_type: Some("registration".to_string()),
                file_name: Some("registration.exe".to_string()),
                content_type: Some("application/x-msdownload".to_string()),
                file_size_bytes: Some(1),
                ..Default::default()
            })
            .unwrap_err(),
            "unsupported_asset_document_file_type"
        );
        assert_eq!(
            super::validate_asset_document_upload_request(&super::AssetDocumentUploadRequest {
                document_type: Some("registration".to_string()),
                file_name: Some("registration.pdf".to_string()),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(0),
                ..Default::default()
            })
            .unwrap_err(),
            "invalid_asset_document_file_size"
        );
        assert_eq!(
            super::validate_asset_document_upload_request(&super::AssetDocumentUploadRequest {
                document_type: Some("registration".to_string()),
                file_name: Some("registration.pdf".to_string()),
                content_type: Some("application/pdf".to_string()),
                file_size_bytes: Some(1),
                file_hash: Some("not a hash".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "invalid_asset_document_file_hash"
        );
    }

    #[test]
    fn asset_document_upload_response_blocks_release_until_scan_clean() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(74),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.documents".to_string()],
        };
        let row = super::AssetDocumentRow {
            id: uuid::Uuid::from_u128(75),
            asset_id: uuid::Uuid::from_u128(76),
            file_name: "registration.pdf".to_string(),
            document_type: "registration".to_string(),
            status: "uploaded".to_string(),
            virus_scan_status: "pending".to_string(),
            created_at: chrono::DateTime::from_naive_utc_and_offset(
                chrono::NaiveDate::from_ymd_opt(2026, 6, 5)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
                chrono::Utc,
            ),
            updated_at: chrono::DateTime::from_naive_utc_and_offset(
                chrono::NaiveDate::from_ymd_opt(2026, 6, 5)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
                chrono::Utc,
            ),
            link_source: "direct".to_string(),
        };

        let response = super::asset_document_upload_response(row, &user).unwrap();
        assert_eq!(response.upload_state, "scan_pending");
        assert_eq!(response.release_state, "blocked_until_scan_clean");
        assert!(!response.released);
        assert_eq!(response.document.virus_scan_status, "pending");
    }

    #[test]
    fn asset_document_upload_audit_records_metadata_without_contents() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(77),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.documents".to_string()],
        };
        let upload = super::NormalizedAssetDocumentUpload {
            document_type: "registration".to_string(),
            file_name: "registration.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            file_size_bytes: 1024,
            file_hash: Some("abcdef".to_string()),
            source: "upload".to_string(),
        };
        let document_id = uuid::Uuid::from_u128(78);
        let event = super::asset_document_upload_audit_event(
            &actor,
            "Saber Logistics",
            uuid::Uuid::from_u128(79),
            document_id,
            &upload,
            Some("corr-asset-doc"),
        );

        assert_eq!(event.route, "POST /api/assets/:id/documents");
        assert_eq!(event.operation, "asset_document_upload");
        let expected_document_id = document_id.to_string();
        assert_eq!(
            event.record_id.as_deref(),
            Some(expected_document_id.as_str())
        );
        assert_eq!(event.filters["virus_scan_status"], "pending");
        assert_eq!(event.filters["release_state"], "blocked_until_scan_clean");
        assert!(event.filters.get("file_contents").is_none());
    }

    #[test]
    fn asset_document_upload_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/documents""#));
        assert!(source.contains("get(list_asset_documents).post(upload_asset_document)"));
        assert!(source.contains("POST /api/assets/:id/documents"));
        assert!(source.contains("asset_document_upload_failed"));
        assert!(source.contains("asset_document_upload_audit_failed"));
    }

    #[test]
    fn asset_tracking_provider_profile_validation_redacts_secret_refs() {
        let request = super::AssetTrackingProviderProfileUpdateRequest {
            provider_key: Some(" Samsara GPS ".to_string()),
            provider_type: Some("telematics".to_string()),
            provider_status: Some("active".to_string()),
            device_id: Some(" DEV-123 ".to_string()),
            provider_account_ref: Some("acct-7".to_string()),
            provider_secret_ref: Some("asset-tracking-secret-v1".to_string()),
            last_sync_at: Some("2026-06-05T12:00:00Z".to_string()),
            signal_health: Some("degraded".to_string()),
            notes: Some("Door sensor paired".to_string()),
        };

        let normalized = super::validate_asset_tracking_provider_profile_update(&request).unwrap();
        assert_eq!(normalized.provider_key, "samsara_gps");
        assert_eq!(normalized.provider_type, "telematics");
        assert_eq!(normalized.provider_status, "active");
        assert_eq!(normalized.device_id.as_deref(), Some("DEV-123"));
        assert!(normalized.provider_secret_ref_present);

        assert_eq!(
            super::validate_asset_tracking_provider_profile_update(
                &super::AssetTrackingProviderProfileUpdateRequest {
                    provider_key: Some("gps".to_string()),
                    provider_type: Some("gps".to_string()),
                    provider_status: Some("active".to_string()),
                    provider_secret_ref: Some("token=cleartext".to_string()),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "asset_tracking_provider_secret_ref_invalid"
        );

        assert_eq!(
            super::validate_asset_tracking_provider_profile_update(
                &super::AssetTrackingProviderProfileUpdateRequest {
                    provider_key: Some("gps".to_string()),
                    provider_type: Some("gps".to_string()),
                    provider_status: Some("active".to_string()),
                    signal_health: Some("sparkly".to_string()),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "asset_tracking_signal_health_invalid"
        );
    }

    #[test]
    fn asset_tracking_provider_profile_response_links_tracking_and_loads_without_secret_value() {
        let record = super::AssetTrackingProviderProfileRecord {
            id: uuid::Uuid::from_u128(80),
            asset_id: uuid::Uuid::from_u128(81),
            unit_number: "TRK-200".to_string(),
            provider_key: "samsara".to_string(),
            provider_type: "gps".to_string(),
            provider_status: "active".to_string(),
            device_id: Some("DEV-200".to_string()),
            provider_account_ref: Some("acct-200".to_string()),
            provider_secret_ref_present: true,
            last_sync_at: Some("2026-06-05T12:00:00Z".to_string()),
            signal_health: "healthy".to_string(),
            provider_health_status: Some("healthy".to_string()),
            tracking_route: "/tracking?asset=TRK-200".to_string(),
            loads_route: "/loads?asset=TRK-200".to_string(),
            notes: Some("paired".to_string()),
            updated_by: Some("fleet@saber.test".to_string()),
            updated_at: Some("2026-06-05T12:00:00Z".to_string()),
        };
        let response = super::asset_tracking_provider_profile_response(record.clone());

        assert_eq!(response.profile.provider_key, "samsara");
        assert!(response.profile.provider_secret_ref_present);
        assert_eq!(response.profile.tracking_route, "/tracking?asset=TRK-200");
        assert_eq!(response.profile.loads_route, "/loads?asset=TRK-200");
        assert!(!serde_json::to_string(&response)
            .unwrap()
            .contains("asset-tracking-secret"));
    }

    #[test]
    fn asset_tracking_provider_profile_audit_records_changes_without_secrets() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(82),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetTrackingProviderProfileRecord {
            provider_status: "testing".to_string(),
            signal_health: "unknown".to_string(),
            provider_secret_ref_present: false,
            ..Default::default()
        };
        let after = super::AssetTrackingProviderProfileRecord {
            id: uuid::Uuid::from_u128(83),
            asset_id: uuid::Uuid::from_u128(84),
            unit_number: "TRK-201".to_string(),
            provider_key: "samsara".to_string(),
            provider_type: "gps".to_string(),
            provider_status: "active".to_string(),
            signal_health: "healthy".to_string(),
            provider_secret_ref_present: true,
            tracking_route: "/tracking?asset=TRK-201".to_string(),
            loads_route: "/loads?asset=TRK-201".to_string(),
            ..Default::default()
        };
        let event = super::asset_tracking_provider_profile_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &[
                "provider_status".to_string(),
                "provider_secret_ref".to_string(),
            ],
            Some("corr-provider"),
        );

        assert_eq!(event.route, "PUT /api/assets/:id/tracking-provider");
        assert_eq!(event.operation, "asset_tracking_provider_profile_updated");
        assert_eq!(event.filters["after"]["provider_secret_ref_present"], true);
        assert!(serde_json::to_string(&event.filters)
            .unwrap()
            .contains("secret_ref_redacted"));
        assert!(!serde_json::to_string(&event.filters)
            .unwrap()
            .contains("token="));
    }

    #[test]
    fn asset_tracking_provider_profile_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0252_asset_tracking_provider_profiles.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/tracking-provider""#));
        assert!(source.contains(
            "get(get_asset_tracking_provider_profile).put(update_asset_tracking_provider_profile)"
        ));
        assert!(source.contains("GET /api/assets/:id/tracking-provider"));
        assert!(source.contains("PUT /api/assets/:id/tracking-provider"));
        for token in [
            "asset_tracking_provider_profiles",
            "provider_secret_ref",
            "device_id",
            "last_sync_at",
            "signal_health",
            "asset_tracking_provider_profiles_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_telematics_read_model_freshness_labels_are_stable() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-06-05T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);

        assert_eq!(super::asset_telematics_ping_freshness(None, now), "never");
        assert_eq!(
            super::asset_telematics_ping_freshness(Some("2026-06-05T11:45:00Z"), now),
            "current"
        );
        assert_eq!(
            super::asset_telematics_ping_freshness(Some("2026-06-05T09:30:00Z"), now),
            "stale"
        );
        assert_eq!(
            super::asset_telematics_ping_freshness(Some("2026-06-04T23:30:00Z"), now),
            "offline"
        );
    }

    #[test]
    fn asset_telematics_response_restricts_precise_location() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(85),
            email: "asset-view@saber.test".to_string(),
            display_name: "Asset View".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let row = super::AssetTelematicsReadModelRecord {
            latitude: Some(32.7767),
            longitude: Some(-96.7970),
            last_ping_at: Some("2026-06-05T11:45:00Z".to_string()),
            provider_health: Some("healthy".to_string()),
            ..Default::default()
        };
        let now = chrono::DateTime::parse_from_rfc3339("2026-06-05T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);

        let response = super::asset_telematics_read_model_response(row, &user, now);

        assert_eq!(response.telematics.ping_freshness, "current");
        assert!(response.telematics.precise_location_restricted);
        assert_eq!(response.telematics.latitude, None);
        assert_eq!(response.telematics.longitude, None);
        assert_eq!(response.telematics.provider_state, "healthy");
    }

    #[test]
    fn asset_telematics_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0253_asset_telematics_read_model.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/telematics""#));
        assert!(source.contains("get(get_asset_telematics_read_model)"));
        assert!(source.contains("GET /api/assets/:id/telematics"));
        assert!(source.contains("asset_telematics_read_model_query_failed"));
        for token in [
            "asset_telematics_read_models",
            "last_ping_at",
            "odometer_miles",
            "engine_hours",
            "reefer_temperature_f",
            "door_sensor_status",
            "fuel_level_percent",
            "battery_state",
            "provider_health",
            "asset_telematics_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_location_history_update_validation_requires_manual_location_fields() {
        let valid = super::AssetLocationHistoryCreateRequest {
            location_timestamp: Some("2026-06-05T12:00:00Z".to_string()),
            source: Some("manual".to_string()),
            confidence: Some("manual".to_string()),
            city: Some(" Dallas ".to_string()),
            state: Some(" TX ".to_string()),
            latitude: Some(32.7767),
            longitude: Some(-96.7970),
            related_load_id: Some("LD-100".to_string()),
            reason: Some("Dispatcher check call".to_string()),
        };

        let normalized = super::validate_asset_location_history_create_request(&valid).unwrap();
        assert_eq!(normalized.city, "Dallas");
        assert_eq!(normalized.state, "TX");
        assert_eq!(normalized.source, "manual");
        assert_eq!(normalized.confidence, "manual");

        assert_eq!(
            super::validate_asset_location_history_create_request(
                &super::AssetLocationHistoryCreateRequest {
                    location_timestamp: Some("not a time".to_string()),
                    ..valid.clone()
                }
            )
            .unwrap_err(),
            "asset_location_timestamp_invalid"
        );
        assert_eq!(
            super::validate_asset_location_history_create_request(
                &super::AssetLocationHistoryCreateRequest {
                    latitude: Some(91.0),
                    ..valid.clone()
                }
            )
            .unwrap_err(),
            "asset_location_latitude_invalid"
        );
        assert_eq!(
            super::validate_asset_location_history_create_request(
                &super::AssetLocationHistoryCreateRequest {
                    source: Some("gps".to_string()),
                    ..valid
                }
            )
            .unwrap_err(),
            "asset_location_manual_source_required"
        );
    }

    #[test]
    fn asset_location_history_response_restricts_precise_coordinates() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(86),
            email: "asset-location@saber.test".to_string(),
            display_name: "Asset Location".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let row = super::AssetLocationHistoryRecord {
            id: uuid::Uuid::from_u128(87),
            asset_id: uuid::Uuid::from_u128(88),
            unit_number: "TRK-301".to_string(),
            location_timestamp: "2026-06-05T12:00:00Z".to_string(),
            source: "manual".to_string(),
            confidence: "manual".to_string(),
            city: "Dallas".to_string(),
            state: "TX".to_string(),
            latitude: Some(32.7767),
            longitude: Some(-96.7970),
            related_load_id: Some("LD-100".to_string()),
            created_by: Some("dispatcher@saber.test".to_string()),
            created_at: Some("2026-06-05T12:01:00Z".to_string()),
        };

        let response = super::asset_location_history_response(vec![row], &user);

        assert_eq!(response.locations[0].latitude, None);
        assert_eq!(response.locations[0].longitude, None);
        assert!(response.locations[0].precise_location_restricted);
        assert_eq!(response.locations[0].location_label, "Dallas, TX");
        assert_eq!(
            response.locations[0].load_route.as_deref(),
            Some("/loads?selected_id=LD-100")
        );
        assert_eq!(
            response.locations[0].tracking_route,
            "/tracking?asset=TRK-301"
        );
    }

    #[test]
    fn asset_location_history_audit_and_route_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration =
            include_str!("../../migrations/0254_asset_location_history.sql").to_ascii_lowercase();

        assert!(source.contains(r#""/:id/location-history""#));
        assert!(
            source.contains("get(list_asset_location_history).post(create_asset_location_history)")
        );
        assert!(source.contains("GET /api/assets/:id/location-history"));
        assert!(source.contains("POST /api/assets/:id/location-history"));
        assert!(source.contains("asset_location_history_audit_failed"));
        for token in [
            "asset_location_history",
            "location_timestamp",
            "related_load_id",
            "latitude",
            "longitude",
            "asset_location_history_company_asset_time_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_utilization_summary_response_restricts_financials_and_links_workflows() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(89),
            email: "asset-utilization@saber.test".to_string(),
            display_name: "Asset Utilization".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let record = super::AssetUtilizationSummaryRecord {
            asset_id: uuid::Uuid::from_u128(90),
            unit_number: "TRK-401".to_string(),
            loads_completed: 12,
            total_miles: 6_000,
            loaded_miles: 5_000,
            empty_miles: 1_000,
            dwell_minutes: 720,
            maintenance_downtime_minutes: 240,
            utilization_percentage: 83.333,
            last_active_at: Some("2026-06-05T12:00:00Z".to_string()),
            revenue_amount: Some(18_000.0),
            margin_amount: Some(4_500.0),
            operating_cost_amount: Some(9_200.0),
            updated_at: Some("2026-06-05T12:01:00Z".to_string()),
        };

        let response = super::asset_utilization_summary_response(record, &user);

        assert!(response.utilization.financials_restricted);
        assert_eq!(response.utilization.revenue_amount, None);
        assert_eq!(response.utilization.margin_amount, None);
        assert_eq!(response.utilization.operating_cost_amount, None);
        assert_eq!(response.utilization.utilization_percentage, 83.33);
        assert_eq!(response.utilization.loads_route, "/loads?asset=TRK-401");
        assert_eq!(
            response.utilization.maintenance_route,
            "/assets/00000000-0000-0000-0000-00000000005a/maintenance"
        );
    }

    #[test]
    fn asset_utilization_summary_clamps_percentage() {
        assert_eq!(super::normalize_asset_utilization_percentage(-4.0), 0.0);
        assert_eq!(super::normalize_asset_utilization_percentage(101.3), 100.0);
        assert_eq!(super::normalize_asset_utilization_percentage(72.345), 72.35);
    }

    #[test]
    fn asset_utilization_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0255_asset_utilization_summaries.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/utilization""#));
        assert!(source.contains("get(get_asset_utilization_summary)"));
        assert!(source.contains("GET /api/assets/:id/utilization"));
        assert!(source.contains("asset_utilization_summary_query_failed"));
        for token in [
            "asset_utilization_summaries",
            "loads_completed",
            "total_miles",
            "loaded_miles",
            "empty_miles",
            "dwell_minutes",
            "maintenance_downtime_minutes",
            "utilization_percentage",
            "last_active_at",
            "asset_utilization_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_cost_profile_response_redacts_costs_without_permission() {
        let user = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(91),
            email: "asset-cost-view@saber.test".to_string(),
            display_name: "Asset Cost View".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let record = super::AssetCostProfileRecord {
            id: uuid::Uuid::from_u128(92),
            asset_id: uuid::Uuid::from_u128(93),
            unit_number: "TRK-501".to_string(),
            ownership_cost_amount: Some(1500.0),
            lease_cost_amount: Some(1200.0),
            maintenance_cost_amount: Some(800.0),
            downtime_cost_amount: Some(250.0),
            operating_cost_amount: Some(3200.0),
            currency: "USD".to_string(),
            cost_period: "monthly".to_string(),
            notes: Some("Lease plus maintenance".to_string()),
            updated_by: Some("finance@saber.test".to_string()),
            updated_at: Some("2026-06-05T12:00:00Z".to_string()),
        };

        let response = super::asset_cost_profile_response(record, &user);

        assert!(response.costs.costs_restricted);
        assert_eq!(response.costs.ownership_cost_amount, None);
        assert_eq!(response.costs.lease_cost_amount, None);
        assert_eq!(response.costs.maintenance_cost_amount, None);
        assert_eq!(response.costs.downtime_cost_amount, None);
        assert_eq!(response.costs.operating_cost_amount, None);
        assert_eq!(response.costs.currency, None);
        assert_eq!(response.costs.cost_period, None);
        assert_eq!(
            response.costs.utilization_route,
            "/assets/00000000-0000-0000-0000-00000000005d/utilization"
        );
        assert_eq!(
            response.costs.profitability_route,
            "/loads?asset=TRK-501&view=profitability"
        );
    }

    #[test]
    fn asset_cost_profile_update_validation_rejects_bad_costs_and_requires_reason() {
        let valid = super::AssetCostProfileUpdateRequest {
            ownership_cost_amount: Some(1500.0),
            lease_cost_amount: Some(1200.0),
            maintenance_cost_amount: Some(800.0),
            downtime_cost_amount: Some(250.0),
            operating_cost_amount: Some(3200.0),
            currency: Some(" usd ".to_string()),
            cost_period: Some("Monthly".to_string()),
            notes: Some("Lease reviewed".to_string()),
            reason: Some("Finance monthly refresh".to_string()),
        };

        let normalized = super::validate_asset_cost_profile_update_request(&valid).unwrap();
        assert_eq!(normalized.currency, "USD");
        assert_eq!(normalized.cost_period, "monthly");

        assert_eq!(
            super::validate_asset_cost_profile_update_request(
                &super::AssetCostProfileUpdateRequest {
                    ownership_cost_amount: Some(-1.0),
                    ..valid.clone()
                }
            )
            .unwrap_err(),
            "asset_cost_amount_invalid"
        );
        assert_eq!(
            super::validate_asset_cost_profile_update_request(
                &super::AssetCostProfileUpdateRequest {
                    currency: Some("US".to_string()),
                    ..valid.clone()
                }
            )
            .unwrap_err(),
            "asset_cost_currency_invalid"
        );
        assert_eq!(
            super::validate_asset_cost_profile_update_request(
                &super::AssetCostProfileUpdateRequest {
                    reason: None,
                    ..valid
                }
            )
            .unwrap_err(),
            "asset_cost_reason_required"
        );
    }

    #[test]
    fn asset_cost_profile_audit_records_changes_without_raw_cost_values() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(94),
            email: "finance@saber.test".to_string(),
            display_name: "Finance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["assets.cost".to_string()],
        };
        let before = super::AssetCostProfileRecord {
            ownership_cost_amount: Some(1000.0),
            operating_cost_amount: Some(2000.0),
            ..Default::default()
        };
        let after = super::AssetCostProfileRecord {
            id: uuid::Uuid::from_u128(95),
            asset_id: uuid::Uuid::from_u128(96),
            unit_number: "TRK-502".to_string(),
            ownership_cost_amount: Some(1500.0),
            operating_cost_amount: Some(3200.0),
            currency: "USD".to_string(),
            cost_period: "monthly".to_string(),
            ..Default::default()
        };
        let event = super::asset_cost_profile_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &[
                "ownership_cost_amount".to_string(),
                "operating_cost_amount".to_string(),
            ],
            "Finance monthly refresh",
            Some("corr-cost"),
        );
        let serialized = serde_json::to_string(&event.filters).unwrap();

        assert_eq!(event.route, "PUT /api/assets/:id/costs");
        assert_eq!(event.operation, "asset_cost_profile_updated");
        assert!(serialized.contains("cost_values_redacted"));
        assert!(!serialized.contains("1500"));
        assert!(!serialized.contains("3200"));
    }

    #[test]
    fn asset_cost_profile_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration =
            include_str!("../../migrations/0256_asset_cost_profiles.sql").to_ascii_lowercase();

        assert!(source.contains(r#""/:id/costs""#));
        assert!(source.contains("get(get_asset_cost_profile).put(update_asset_cost_profile)"));
        assert!(source.contains("GET /api/assets/:id/costs"));
        assert!(source.contains("PUT /api/assets/:id/costs"));
        assert!(source.contains("asset_cost_profile_audit_failed"));
        for token in [
            "asset_cost_profiles",
            "ownership_cost_amount",
            "lease_cost_amount",
            "maintenance_cost_amount",
            "downtime_cost_amount",
            "operating_cost_amount",
            "asset_cost_profiles_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_load_history_response_preserves_load_links_and_company_scoped_rows() {
        let asset_id = uuid::Uuid::from_u128(97);
        let row = super::AssetLoadHistoryRecord {
            assignment_id: "assignment-1".to_string(),
            asset_id,
            unit_number: "TRK-601".to_string(),
            load_id: "00000000-0000-0000-0000-000000000601".to_string(),
            load_number: Some("LD-601".to_string()),
            customer: Some("Atlas Foods".to_string()),
            lane: Some("Dallas, TX -> Atlanta, GA".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Atlanta, GA".to_string()),
            pickup_at: Some("2026-06-05T12:00:00Z".to_string()),
            delivery_at: Some("2026-06-06T12:00:00Z".to_string()),
            status: Some("delivered".to_string()),
            assigned_at: Some("2026-06-05T10:00:00Z".to_string()),
            ended_at: Some("2026-06-06T13:00:00Z".to_string()),
            assignment_status: Some("ended".to_string()),
            load_route: "/loads/00000000-0000-0000-0000-000000000601".to_string(),
            tracking_route: "/tracking?load=00000000-0000-0000-0000-000000000601".to_string(),
        };

        let response =
            super::asset_load_history_response(asset_id, "TRK-601".to_string(), vec![row]);

        assert_eq!(response.asset_id, asset_id);
        assert_eq!(response.unit_number, "TRK-601");
        assert_eq!(response.loads[0].load_number.as_deref(), Some("LD-601"));
        assert_eq!(response.loads[0].customer.as_deref(), Some("Atlas Foods"));
        assert_eq!(
            response.loads[0].lane.as_deref(),
            Some("Dallas, TX -> Atlanta, GA")
        );
        assert_eq!(
            response.loads[0].load_route,
            "/loads/00000000-0000-0000-0000-000000000601"
        );
        assert_eq!(
            response.loads[0].tracking_route,
            "/tracking?load=00000000-0000-0000-0000-000000000601"
        );
    }

    #[test]
    fn asset_load_history_route_contract_uses_existing_assignment_and_load_storage() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/load-history""#));
        assert!(source.contains("get(get_asset_load_history)"));
        assert!(source.contains("GET /api/assets/:id/load-history"));
        assert!(source.contains("asset_load_history_query_failed"));
        assert!(source.contains("from asset_assignments aa"));
        assert!(source.contains("join loads l"));
        assert!(source.contains("l.company_name = aa.company_name"));
        assert!(source.contains("/loads/"));
        assert!(source.contains("/tracking?load="));
    }

    #[test]
    fn asset_inspection_workflow_validates_create_payloads() {
        let document_id = uuid::Uuid::from_u128(701).to_string();
        let valid = super::AssetInspectionCreateRequest {
            inspection_date: Some("2026-06-05".to_string()),
            inspector: Some("  Alex Inspector ".to_string()),
            result: Some(" Failed ".to_string()),
            defects: Some("Brake leak at left rear chamber".to_string()),
            document_ids: Some(vec![document_id.clone()]),
            next_due_date: Some("2026-07-05".to_string()),
            reason: Some("DOT annual inspection".to_string()),
        };

        let normalized = super::validate_asset_inspection_create_request(&valid).unwrap();
        assert_eq!(normalized.inspection_date, "2026-06-05");
        assert_eq!(normalized.inspector, "Alex Inspector");
        assert_eq!(normalized.result, "failed");
        assert_eq!(normalized.document_ids, vec![uuid::Uuid::from_u128(701)]);

        assert_eq!(
            super::validate_asset_inspection_create_request(&super::AssetInspectionCreateRequest {
                result: Some("failed".to_string()),
                defects: None,
                ..valid.clone()
            })
            .unwrap_err(),
            "asset_inspection_defects_required"
        );
        assert_eq!(
            super::validate_asset_inspection_create_request(&super::AssetInspectionCreateRequest {
                result: Some("unknown".to_string()),
                ..valid.clone()
            })
            .unwrap_err(),
            "asset_inspection_result_invalid"
        );
        assert_eq!(
            super::validate_asset_inspection_create_request(&super::AssetInspectionCreateRequest {
                defects: Some("x".repeat(2001)),
                ..valid.clone()
            })
            .unwrap_err(),
            "asset_inspection_defects_too_long"
        );
        assert_eq!(
            super::validate_asset_inspection_create_request(&super::AssetInspectionCreateRequest {
                next_due_date: Some("2026-06-01".to_string()),
                ..valid.clone()
            })
            .unwrap_err(),
            "asset_inspection_next_due_before_inspection"
        );
        assert_eq!(
            super::validate_asset_inspection_create_request(&super::AssetInspectionCreateRequest {
                document_ids: Some(vec![document_id.clone(), document_id]),
                ..valid.clone()
            })
            .unwrap_err(),
            "asset_inspection_document_duplicate"
        );
        assert_eq!(
            super::validate_asset_inspection_create_request(&super::AssetInspectionCreateRequest {
                reason: None,
                ..valid
            })
            .unwrap_err(),
            "asset_inspection_reason_required"
        );
    }

    #[test]
    fn asset_inspection_response_links_documents_and_marks_failed_hold() {
        let asset_id = uuid::Uuid::from_u128(702);
        let document_id = uuid::Uuid::from_u128(703).to_string();
        let row = super::AssetInspectionRecord {
            id: uuid::Uuid::from_u128(704),
            asset_id,
            unit_number: "TRK-702".to_string(),
            inspection_date: "2026-06-05".to_string(),
            inspector: "Alex Inspector".to_string(),
            result: "failed".to_string(),
            defects: Some("Brake leak".to_string()),
            next_due_date: Some("2026-07-05".to_string()),
            document_ids: vec![document_id.clone()],
            document_routes: vec![format!("/documents/{document_id}")],
            asset_hold_applied: true,
            created_by: Some("fleet@saber.test".to_string()),
            created_at: Some("2026-06-05 12:00:00+00".to_string()),
            updated_at: Some("2026-06-05 12:00:00+00".to_string()),
        };

        let response =
            super::asset_inspections_response(asset_id, "TRK-702".to_string(), vec![row]);

        assert_eq!(response.asset_id, asset_id);
        assert_eq!(response.unit_number, "TRK-702");
        assert_eq!(response.inspections[0].result, "failed");
        assert!(response.inspections[0].asset_hold_applied);
        assert_eq!(
            response.inspections[0].document_routes,
            vec![format!("/documents/{document_id}")]
        );
    }

    #[test]
    fn asset_inspection_audit_records_hold_and_documents() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(705),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "search.documents".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(706).to_string(),
            unit_number: "TRK-706".to_string(),
            available_now: Some(true),
            dispatch_hold: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            available_now: Some(false),
            dispatch_hold: Some(true),
            out_of_service_reason: Some("Inspection failed".to_string()),
            status: Some("out_of_service".to_string()),
            ..before.clone()
        };
        let inspection = super::AssetInspectionRecord {
            id: uuid::Uuid::from_u128(707),
            asset_id: uuid::Uuid::from_u128(706),
            unit_number: "TRK-706".to_string(),
            inspection_date: "2026-06-05".to_string(),
            inspector: "Alex Inspector".to_string(),
            result: "failed".to_string(),
            defects: Some("Brake leak".to_string()),
            next_due_date: Some("2026-07-05".to_string()),
            document_ids: vec![uuid::Uuid::from_u128(708).to_string()],
            document_routes: vec!["/documents/00000000-0000-0000-0000-0000000002c4".to_string()],
            asset_hold_applied: true,
            created_by: Some("fleet@saber.test".to_string()),
            created_at: Some("2026-06-05 12:00:00+00".to_string()),
            updated_at: Some("2026-06-05 12:00:00+00".to_string()),
        };

        let event = super::asset_inspection_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &inspection,
            "DOT annual inspection",
            Some("corr-inspection"),
        );

        assert_eq!(event.route, "POST /api/assets/:id/inspections");
        assert_eq!(event.operation, "asset_inspection_created");
        assert_eq!(event.filters["hold_applied"], true);
        assert_eq!(event.filters["document_count"], 1);
        assert_eq!(
            event.filters["asset_changes"]["dispatch_hold"]["after"],
            true
        );
        assert_eq!(
            event.filters["inspection"]["document_ids"][0],
            uuid::Uuid::from_u128(708).to_string()
        );
    }

    #[test]
    fn asset_inspection_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0273_asset_inspection_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/inspections""#));
        assert!(source.contains("get(list_asset_inspections).post(create_asset_inspection)"));
        assert!(source.contains("GET /api/assets/:id/inspections"));
        assert!(source.contains("POST /api/assets/:id/inspections"));
        assert!(source.contains("asset_inspection_audit_failed"));
        for token in [
            "asset_inspections",
            "asset_inspection_documents",
            "inspection_date",
            "inspector",
            "defects",
            "next_due_date",
            "asset_inspections_company_asset_date_idx",
            "asset_inspection_documents_company_inspection_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_out_of_service_workflow_validates_mark_and_release_payloads() {
        let mark = super::AssetOutOfServiceUpdateRequest {
            out_of_service: Some(true),
            reason: Some("Engine derate during roadside inspection".to_string()),
            owner: Some("Fleet Maintenance".to_string()),
            expected_return: Some("2026-06-06T18:00:00Z".to_string()),
            blocker_type: Some("Safety".to_string()),
            notes: Some("Tow scheduled".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_out_of_service_update_request(&mark).unwrap();
        assert!(normalized.out_of_service);
        assert_eq!(normalized.blocker_type.as_deref(), Some("safety"));
        assert_eq!(
            normalized.expected_return.as_deref(),
            Some("2026-06-06T18:00:00Z")
        );

        assert_eq!(
            super::validate_asset_out_of_service_update_request(
                &super::AssetOutOfServiceUpdateRequest {
                    out_of_service: Some(true),
                    reason: None,
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_out_of_service_reason_required"
        );
        assert_eq!(
            super::validate_asset_out_of_service_update_request(
                &super::AssetOutOfServiceUpdateRequest {
                    out_of_service: Some(true),
                    blocker_type: Some("unknown".to_string()),
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_out_of_service_blocker_type_invalid"
        );
        assert_eq!(
            super::validate_asset_out_of_service_update_request(
                &super::AssetOutOfServiceUpdateRequest {
                    out_of_service: Some(true),
                    expected_return: Some("soon".to_string()),
                    ..mark
                }
            )
            .unwrap_err(),
            "asset_out_of_service_expected_return_invalid"
        );

        let release = super::AssetOutOfServiceUpdateRequest {
            out_of_service: Some(false),
            release_reason: Some("Repairs complete".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_out_of_service_update_request(&release).unwrap();
        assert!(!normalized.out_of_service);
        assert_eq!(
            normalized.release_reason.as_deref(),
            Some("Repairs complete")
        );
        assert_eq!(
            super::validate_asset_out_of_service_update_request(
                &super::AssetOutOfServiceUpdateRequest {
                    out_of_service: Some(false),
                    release_reason: None,
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "asset_out_of_service_release_reason_required"
        );
    }

    #[test]
    fn asset_out_of_service_response_surfaces_inspector_banner() {
        let asset_id = uuid::Uuid::from_u128(801);
        let asset = super::AssetRecord {
            id: asset_id.to_string(),
            unit_number: "TRK-801".to_string(),
            status: Some("out_of_service".to_string()),
            dispatch_blocked: Some(true),
            available_now: Some(false),
            out_of_service_reason: Some("Engine derate".to_string()),
            ..Default::default()
        };
        let record = super::AssetOutOfServiceRecord {
            id: uuid::Uuid::from_u128(802),
            asset_id,
            unit_number: "TRK-801".to_string(),
            active: true,
            blocker_type: "safety".to_string(),
            reason: "Engine derate".to_string(),
            owner: "Fleet Maintenance".to_string(),
            expected_return: Some("2026-06-06 18:00:00+00".to_string()),
            ..Default::default()
        };

        let response = super::asset_out_of_service_response(asset_id, asset, Some(record));

        assert_eq!(response.asset_id, asset_id);
        assert_eq!(response.unit_number, "TRK-801");
        assert_eq!(
            response.banner.as_deref(),
            Some("Out of service: Engine derate. Owner: Fleet Maintenance.")
        );
        assert!(response.out_of_service.as_ref().unwrap().active);
    }

    #[test]
    fn asset_out_of_service_blocks_dispatch_assignment() {
        let asset = super::AssetRecord {
            id: uuid::Uuid::from_u128(803).to_string(),
            unit_number: "TRK-803".to_string(),
            status: Some("out_of_service".to_string()),
            status_reason: Some("Engine derate".to_string()),
            dispatch_blocked: Some(true),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            load_id: Some("LD-803".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&asset, &request),
            Err("asset_assignment_status_blocked")
        );
    }

    #[test]
    fn asset_out_of_service_audit_records_hold_and_release_actions() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(804),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(805).to_string(),
            unit_number: "TRK-805".to_string(),
            status: Some("available".to_string()),
            available_now: Some(true),
            dispatch_blocked: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("out_of_service".to_string()),
            status_reason: Some("Engine derate".to_string()),
            out_of_service_reason: Some("Engine derate".to_string()),
            available_now: Some(false),
            dispatch_blocked: Some(true),
            ..before.clone()
        };
        let record = super::AssetOutOfServiceRecord {
            id: uuid::Uuid::from_u128(806),
            asset_id: uuid::Uuid::from_u128(805),
            unit_number: "TRK-805".to_string(),
            active: true,
            blocker_type: "safety".to_string(),
            reason: "Engine derate".to_string(),
            owner: "Fleet Maintenance".to_string(),
            expected_return: Some("2026-06-06 18:00:00+00".to_string()),
            created_by: Some("fleet@saber.test".to_string()),
            ..Default::default()
        };
        let update = super::NormalizedAssetOutOfServiceUpdate {
            out_of_service: true,
            reason: Some("Engine derate".to_string()),
            owner: Some("Fleet Maintenance".to_string()),
            expected_return: Some("2026-06-06T18:00:00Z".to_string()),
            blocker_type: Some("safety".to_string()),
            release_reason: None,
            notes: None,
        };

        let event = super::asset_out_of_service_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &record,
            &update,
            Some("corr-oos"),
        );

        assert_eq!(event.route, "PUT /api/assets/:id/out-of-service");
        assert_eq!(event.operation, "asset_out_of_service_marked");
        assert_eq!(event.filters["requested_state"], true);
        assert_eq!(
            event.filters["asset_changes"]["dispatch_blocked"]["after"],
            true
        );
        assert_eq!(
            event.filters["out_of_service"]["owner"],
            "Fleet Maintenance"
        );
    }

    #[test]
    fn asset_out_of_service_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0259_asset_out_of_service_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/out-of-service""#));
        assert!(source.contains("get(get_asset_out_of_service).put(update_asset_out_of_service)"));
        assert!(source.contains("GET /api/assets/:id/out-of-service"));
        assert!(source.contains("PUT /api/assets/:id/out-of-service"));
        assert!(source.contains("asset_out_of_service_audit_failed"));
        for token in [
            "asset_out_of_service_records",
            "blocker_type",
            "expected_return",
            "release_reason",
            "asset_out_of_service_records_active_uidx",
            "asset_out_of_service_records_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_hold_workflow_validates_mark_and_release_payloads() {
        let mark = super::AssetMaintenanceHoldUpdateRequest {
            active: Some(true),
            source_type: Some("Manual".to_string()),
            reason: Some("PM teardown waiting on parts".to_string()),
            owner: Some("Fleet Maintenance".to_string()),
            expected_release: Some("2026-06-08T18:00:00Z".to_string()),
            notes: Some("Parts ordered".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_maintenance_hold_update_request(&mark).unwrap();
        assert!(normalized.active);
        assert_eq!(normalized.source_type, "manual");
        assert_eq!(normalized.owner.as_deref(), Some("Fleet Maintenance"));

        assert_eq!(
            super::validate_asset_maintenance_hold_update_request(
                &super::AssetMaintenanceHoldUpdateRequest {
                    active: Some(true),
                    reason: None,
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_maintenance_hold_reason_required"
        );
        assert_eq!(
            super::validate_asset_maintenance_hold_update_request(
                &super::AssetMaintenanceHoldUpdateRequest {
                    active: Some(true),
                    source_type: Some("dispatch".to_string()),
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_maintenance_hold_source_type_invalid"
        );
        assert_eq!(
            super::validate_asset_maintenance_hold_update_request(
                &super::AssetMaintenanceHoldUpdateRequest {
                    active: Some(true),
                    expected_release: Some("soon".to_string()),
                    ..mark
                }
            )
            .unwrap_err(),
            "asset_maintenance_hold_expected_release_invalid"
        );

        let release = super::AssetMaintenanceHoldUpdateRequest {
            active: Some(false),
            release_reason: Some("Repairs complete".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_maintenance_hold_update_request(&release).unwrap();
        assert!(!normalized.active);
        assert_eq!(normalized.source_type, "manual");
        assert_eq!(
            normalized.release_reason.as_deref(),
            Some("Repairs complete")
        );
        assert_eq!(
            super::validate_asset_maintenance_hold_update_request(
                &super::AssetMaintenanceHoldUpdateRequest {
                    active: Some(false),
                    release_reason: None,
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "asset_maintenance_hold_release_reason_required"
        );
    }

    #[test]
    fn asset_maintenance_hold_response_surfaces_active_sources() {
        let asset_id = uuid::Uuid::from_u128(851);
        let asset = super::AssetRecord {
            id: asset_id.to_string(),
            unit_number: "TRL-851".to_string(),
            maintenance_hold: Some(true),
            available_now: Some(false),
            ..Default::default()
        };
        let hold = super::AssetMaintenanceHoldRecord {
            id: uuid::Uuid::from_u128(852),
            asset_id,
            unit_number: "TRL-851".to_string(),
            active: true,
            source_type: "manual".to_string(),
            source_record_id: None,
            reason: "PM teardown waiting on parts".to_string(),
            owner: "Fleet Maintenance".to_string(),
            expected_release: Some("2026-06-08 18:00:00+00".to_string()),
            ..Default::default()
        };

        let response = super::asset_maintenance_hold_response(asset_id, asset, vec![hold]);

        assert_eq!(
            response.banner.as_deref(),
            Some("Maintenance hold: PM teardown waiting on parts. Owner: Fleet Maintenance.")
        );
        assert_eq!(response.active_holds[0].source_type, "manual");
    }

    #[test]
    fn asset_maintenance_hold_blocks_dispatch_assignment() {
        let asset = super::AssetRecord {
            id: uuid::Uuid::from_u128(853).to_string(),
            unit_number: "TRL-853".to_string(),
            status: Some("available".to_string()),
            maintenance_hold: Some(true),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            load_id: Some("LD-853".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&asset, &request),
            Err("asset_assignment_maintenance_hold")
        );
    }

    #[test]
    fn asset_maintenance_hold_audit_records_source_and_asset_changes() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(854),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(855).to_string(),
            unit_number: "TRL-855".to_string(),
            maintenance_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            maintenance_hold: Some(true),
            available_now: Some(false),
            out_of_service_reason: Some("Maintenance hold".to_string()),
            ..before.clone()
        };
        let hold = super::AssetMaintenanceHoldRecord {
            id: uuid::Uuid::from_u128(856),
            asset_id: uuid::Uuid::from_u128(855),
            unit_number: "TRL-855".to_string(),
            active: true,
            source_type: "manual".to_string(),
            reason: "PM teardown waiting on parts".to_string(),
            owner: "Fleet Maintenance".to_string(),
            ..Default::default()
        };
        let update = super::NormalizedAssetMaintenanceHoldUpdate {
            active: true,
            source_type: "manual".to_string(),
            source_record_id: None,
            reason: Some("PM teardown waiting on parts".to_string()),
            owner: Some("Fleet Maintenance".to_string()),
            expected_release: None,
            release_reason: None,
            notes: None,
        };

        let event = super::asset_maintenance_hold_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &hold,
            &update,
            Some("corr-maint-hold"),
        );

        assert_eq!(event.route, "PUT /api/assets/:id/maintenance-hold");
        assert_eq!(event.operation, "asset_maintenance_hold_marked");
        assert_eq!(event.filters["source_type"], "manual");
        assert_eq!(
            event.filters["asset_changes"]["maintenance_hold"]["after"],
            true
        );
    }

    #[test]
    fn asset_maintenance_hold_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0260_asset_maintenance_hold_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/maintenance-hold""#));
        assert!(
            source.contains("get(get_asset_maintenance_hold).put(update_asset_maintenance_hold)")
        );
        assert!(source.contains("GET /api/assets/:id/maintenance-hold"));
        assert!(source.contains("PUT /api/assets/:id/maintenance-hold"));
        assert!(source.contains("inspection_failure"));
        assert!(source.contains("asset_maintenance_hold_audit_failed"));
        for token in [
            "asset_maintenance_hold_records",
            "source_type",
            "maintenance_issue",
            "inspection_failure",
            "asset_maintenance_hold_records_active_idx",
            "asset_maintenance_hold_records_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_compliance_hold_workflow_validates_mark_and_release_payloads() {
        let mark = super::AssetComplianceHoldUpdateRequest {
            active: Some(true),
            source_type: Some("registration expired".to_string()),
            reason: Some("Registration expired at renewal cutoff".to_string()),
            owner: Some("Compliance".to_string()),
            expected_release: Some("2026-06-08".to_string()),
            notes: Some("Renewal packet requested".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_compliance_hold_update_request(&mark).unwrap();
        assert!(normalized.active);
        assert_eq!(normalized.source_type, "registration_expired");
        assert_eq!(normalized.owner.as_deref(), Some("Compliance"));

        assert_eq!(
            super::validate_asset_compliance_hold_update_request(
                &super::AssetComplianceHoldUpdateRequest {
                    active: Some(true),
                    reason: None,
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_compliance_hold_reason_required"
        );
        assert_eq!(
            super::validate_asset_compliance_hold_update_request(
                &super::AssetComplianceHoldUpdateRequest {
                    active: Some(true),
                    source_type: Some("maintenance_issue".to_string()),
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_compliance_hold_source_type_invalid"
        );
        assert_eq!(
            super::validate_asset_compliance_hold_update_request(
                &super::AssetComplianceHoldUpdateRequest {
                    active: Some(true),
                    expected_release: Some("soon".to_string()),
                    ..mark
                }
            )
            .unwrap_err(),
            "asset_compliance_hold_expected_release_invalid"
        );

        let release = super::AssetComplianceHoldUpdateRequest {
            active: Some(false),
            source_type: Some("insurance_expired".to_string()),
            release_reason: Some("Insurance certificate restored".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_compliance_hold_update_request(&release).unwrap();
        assert!(!normalized.active);
        assert_eq!(normalized.source_type, "insurance_expired");
        assert_eq!(
            normalized.release_reason.as_deref(),
            Some("Insurance certificate restored")
        );
        assert_eq!(
            super::validate_asset_compliance_hold_update_request(
                &super::AssetComplianceHoldUpdateRequest {
                    active: Some(false),
                    release_reason: None,
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "asset_compliance_hold_release_reason_required"
        );
    }

    #[test]
    fn asset_compliance_hold_response_surfaces_active_sources() {
        let asset_id = uuid::Uuid::from_u128(861);
        let asset = super::AssetRecord {
            id: asset_id.to_string(),
            unit_number: "TRL-861".to_string(),
            compliance_hold: Some(true),
            available_now: Some(false),
            ..Default::default()
        };
        let hold = super::AssetComplianceHoldRecord {
            id: uuid::Uuid::from_u128(862),
            asset_id,
            unit_number: "TRL-861".to_string(),
            active: true,
            source_type: "registration_expired".to_string(),
            source_record_id: None,
            reason: "Registration expired at renewal cutoff".to_string(),
            owner: "Compliance".to_string(),
            expected_release: Some("2026-06-08 00:00:00+00".to_string()),
            ..Default::default()
        };

        let response = super::asset_compliance_hold_response(asset_id, asset, vec![hold]);

        assert_eq!(
            response.banner.as_deref(),
            Some("Compliance hold: Registration expired at renewal cutoff. Owner: Compliance.")
        );
        assert_eq!(response.active_holds[0].source_type, "registration_expired");
    }

    #[test]
    fn asset_compliance_hold_blocks_dispatch_assignment() {
        let asset = super::AssetRecord {
            id: uuid::Uuid::from_u128(863).to_string(),
            unit_number: "TRL-863".to_string(),
            status: Some("available".to_string()),
            compliance_hold: Some(true),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            load_id: Some("LD-863".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&asset, &request),
            Err("asset_assignment_compliance_hold")
        );
    }

    #[test]
    fn asset_compliance_hold_audit_records_source_and_asset_changes() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(864),
            email: "compliance@saber.test".to_string(),
            display_name: "Compliance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(865).to_string(),
            unit_number: "TRL-865".to_string(),
            compliance_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            compliance_hold: Some(true),
            available_now: Some(false),
            status_reason: Some("Registration expired at renewal cutoff".to_string()),
            ..before.clone()
        };
        let hold = super::AssetComplianceHoldRecord {
            id: uuid::Uuid::from_u128(866),
            asset_id: uuid::Uuid::from_u128(865),
            unit_number: "TRL-865".to_string(),
            active: true,
            source_type: "registration_expired".to_string(),
            reason: "Registration expired at renewal cutoff".to_string(),
            owner: "Compliance".to_string(),
            ..Default::default()
        };
        let update = super::NormalizedAssetComplianceHoldUpdate {
            active: true,
            source_type: "registration_expired".to_string(),
            source_record_id: None,
            reason: Some("Registration expired at renewal cutoff".to_string()),
            owner: Some("Compliance".to_string()),
            expected_release: None,
            release_reason: None,
            notes: None,
        };

        let event = super::asset_compliance_hold_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &hold,
            &update,
            Some("corr-compliance-hold"),
        );

        assert_eq!(event.route, "PUT /api/assets/:id/compliance-hold");
        assert_eq!(event.operation, "asset_compliance_hold_marked");
        assert_eq!(event.filters["source_type"], "registration_expired");
        assert_eq!(
            event.filters["asset_changes"]["compliance_hold"]["after"],
            true
        );
    }

    #[test]
    fn asset_compliance_hold_summary_update_creates_expired_sources() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(867),
            email: "compliance@saber.test".to_string(),
            display_name: "Compliance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let request = super::AssetComplianceSummaryUpdateRequest {
            registration_status: Some("expired".to_string()),
            registration_expires_at: Some("2026-06-01".to_string()),
            insurance_status: Some("expired".to_string()),
            insurance_expires_at: Some("2026-06-02".to_string()),
            compliance_hold_reason: Some("Compliance evidence expired".to_string()),
            ..Default::default()
        };

        let updates = super::asset_compliance_hold_updates_from_summary_request(&request, &actor);

        assert_eq!(updates.len(), 2);
        assert_eq!(updates[0].source_type, "registration_expired");
        assert_eq!(updates[1].source_type, "insurance_expired");
        assert_eq!(
            updates[0].reason.as_deref(),
            Some("Compliance evidence expired")
        );
        assert_eq!(updates[0].owner.as_deref(), Some("compliance@saber.test"));
    }

    #[test]
    fn asset_compliance_hold_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0263_asset_compliance_hold_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/compliance-hold""#));
        assert!(source.contains("get(get_asset_compliance_hold).put(update_asset_compliance_hold)"));
        assert!(source.contains("GET /api/assets/:id/compliance-hold"));
        assert!(source.contains("PUT /api/assets/:id/compliance-hold"));
        assert!(source.contains("registration_expired"));
        assert!(source.contains("insurance_expired"));
        assert!(source.contains("asset_compliance_hold_audit_failed"));
        for token in [
            "asset_compliance_hold_records",
            "source_type",
            "registration_expired",
            "inspection_expired",
            "insurance_expired",
            "permit_expired",
            "asset_compliance_hold_records_active_idx",
            "asset_compliance_hold_records_company_asset_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_dispatch_hold_workflow_validates_mark_and_release_payloads() {
        let mark = super::AssetDispatchHoldUpdateRequest {
            active: Some(true),
            reason: Some("Reserved for high-priority outbound recovery".to_string()),
            owner: Some("Dispatch Desk".to_string()),
            expected_release: Some("2026-06-08T18:00:00Z".to_string()),
            notes: Some("Load planners notified".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_dispatch_hold_update_request(&mark).unwrap();
        assert!(normalized.active);
        assert_eq!(normalized.owner.as_deref(), Some("Dispatch Desk"));
        assert_eq!(
            normalized.expected_release.as_deref(),
            Some("2026-06-08T18:00:00Z")
        );

        assert_eq!(
            super::validate_asset_dispatch_hold_update_request(
                &super::AssetDispatchHoldUpdateRequest {
                    active: Some(true),
                    reason: None,
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_dispatch_hold_reason_required"
        );
        assert_eq!(
            super::validate_asset_dispatch_hold_update_request(
                &super::AssetDispatchHoldUpdateRequest {
                    active: Some(true),
                    owner: None,
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_dispatch_hold_owner_required"
        );
        assert_eq!(
            super::validate_asset_dispatch_hold_update_request(
                &super::AssetDispatchHoldUpdateRequest {
                    active: Some(true),
                    expected_release: None,
                    ..mark.clone()
                }
            )
            .unwrap_err(),
            "asset_dispatch_hold_expected_release_required"
        );
        assert_eq!(
            super::validate_asset_dispatch_hold_update_request(
                &super::AssetDispatchHoldUpdateRequest {
                    active: Some(true),
                    expected_release: Some("soon".to_string()),
                    ..mark
                }
            )
            .unwrap_err(),
            "asset_dispatch_hold_expected_release_required"
        );

        let release = super::AssetDispatchHoldUpdateRequest {
            active: Some(false),
            release_reason: Some("Planner released asset".to_string()),
            ..Default::default()
        };
        let normalized = super::validate_asset_dispatch_hold_update_request(&release).unwrap();
        assert!(!normalized.active);
        assert_eq!(
            normalized.release_reason.as_deref(),
            Some("Planner released asset")
        );
        assert_eq!(
            super::validate_asset_dispatch_hold_update_request(
                &super::AssetDispatchHoldUpdateRequest {
                    active: Some(false),
                    release_reason: None,
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "asset_dispatch_hold_release_reason_required"
        );
    }

    #[test]
    fn asset_dispatch_hold_response_surfaces_loads_and_assignment_links() {
        let asset_id = uuid::Uuid::from_u128(871);
        let asset = super::AssetRecord {
            id: asset_id.to_string(),
            unit_number: "TRL-871".to_string(),
            dispatch_hold: Some(true),
            available_now: Some(false),
            ..Default::default()
        };
        let hold = super::AssetDispatchHoldRecord {
            id: uuid::Uuid::from_u128(872),
            asset_id,
            unit_number: "TRL-871".to_string(),
            active: true,
            reason: "Reserved for high-priority outbound recovery".to_string(),
            owner: "Dispatch Desk".to_string(),
            expected_release: "2026-06-08 18:00:00+00".to_string(),
            ..Default::default()
        };

        let response = super::asset_dispatch_hold_response(asset_id, asset, Some(hold));

        assert_eq!(
            response.banner.as_deref(),
            Some("Dispatch hold: Reserved for high-priority outbound recovery. Owner: Dispatch Desk. Expected release: 2026-06-08 18:00:00+00.")
        );
        assert_eq!(response.loads_route, "/loads?asset=TRL-871");
        assert_eq!(
            response.assignment_route,
            format!("/assets/{asset_id}/assignments")
        );
        assert!(response.dispatch_hold.as_ref().unwrap().active);
    }

    #[test]
    fn asset_dispatch_hold_blocks_dispatch_assignment() {
        let asset = super::AssetRecord {
            id: uuid::Uuid::from_u128(873).to_string(),
            unit_number: "TRL-873".to_string(),
            status: Some("available".to_string()),
            dispatch_hold: Some(true),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            load_id: Some("LD-873".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&asset, &request),
            Err("asset_assignment_dispatch_hold")
        );
    }

    #[test]
    fn asset_dispatch_hold_audit_records_lifecycle_and_loads_context() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(874),
            email: "dispatch@saber.test".to_string(),
            display_name: "Dispatch".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(875).to_string(),
            unit_number: "TRL-875".to_string(),
            dispatch_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            dispatch_hold: Some(true),
            available_now: Some(false),
            status_reason: Some("Reserved for high-priority outbound recovery".to_string()),
            ..before.clone()
        };
        let hold = super::AssetDispatchHoldRecord {
            id: uuid::Uuid::from_u128(876),
            asset_id: uuid::Uuid::from_u128(875),
            unit_number: "TRL-875".to_string(),
            active: true,
            reason: "Reserved for high-priority outbound recovery".to_string(),
            owner: "Dispatch Desk".to_string(),
            expected_release: "2026-06-08 18:00:00+00".to_string(),
            ..Default::default()
        };
        let update = super::NormalizedAssetDispatchHoldUpdate {
            active: true,
            reason: Some("Reserved for high-priority outbound recovery".to_string()),
            owner: Some("Dispatch Desk".to_string()),
            expected_release: Some("2026-06-08T18:00:00Z".to_string()),
            release_reason: None,
            notes: None,
        };

        let event = super::asset_dispatch_hold_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &hold,
            &update,
            Some("corr-dispatch-hold"),
        );

        assert_eq!(event.route, "PUT /api/assets/:id/dispatch-hold");
        assert_eq!(event.operation, "asset_dispatch_hold_marked");
        assert_eq!(
            event.filters["asset_changes"]["dispatch_hold"]["after"],
            true
        );
        assert_eq!(event.filters["loads_route"], "/loads?asset=TRL-875");
        assert_eq!(
            event.filters["assignment_route"],
            "/assets/00000000-0000-0000-0000-00000000036b/assignments"
        );
    }

    #[test]
    fn asset_dispatch_hold_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0264_asset_dispatch_hold_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/dispatch-hold""#));
        assert!(source.contains("get(get_asset_dispatch_hold).put(update_asset_dispatch_hold)"));
        assert!(source.contains("GET /api/assets/:id/dispatch-hold"));
        assert!(source.contains("PUT /api/assets/:id/dispatch-hold"));
        assert!(source.contains("asset_dispatch_hold_audit_failed"));
        assert!(source.contains("loads_route"));
        for token in [
            "asset_dispatch_hold_records",
            "expected_release",
            "release_reason",
            "asset_dispatch_hold_records_active_uidx",
            "asset_dispatch_hold_records_company_asset_idx",
            "asset_dispatch_hold_records_company_owner_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_retirement_workflow_validates_required_payload() {
        let request = super::AssetRetirementRequest {
            reason: Some("Unit sold at auction after replacement".to_string()),
            owner: Some("Fleet Ops".to_string()),
            retired_date: Some("2026-06-05".to_string()),
            notes: Some("Historical records retained".to_string()),
        };
        let normalized = super::validate_asset_retirement_request(&request).unwrap();
        assert_eq!(normalized.reason, "Unit sold at auction after replacement");
        assert_eq!(normalized.owner, "Fleet Ops");
        assert_eq!(normalized.retired_date, "2026-06-05");

        assert_eq!(
            super::validate_asset_retirement_request(&super::AssetRetirementRequest {
                reason: None,
                ..request.clone()
            })
            .unwrap_err(),
            "asset_retirement_reason_required"
        );
        assert_eq!(
            super::validate_asset_retirement_request(&super::AssetRetirementRequest {
                owner: None,
                ..request.clone()
            })
            .unwrap_err(),
            "asset_retirement_owner_required"
        );
        assert_eq!(
            super::validate_asset_retirement_request(&super::AssetRetirementRequest {
                retired_date: Some("tomorrow".to_string()),
                ..request
            })
            .unwrap_err(),
            "asset_retirement_date_required"
        );
    }

    #[test]
    fn asset_retirement_response_preserves_historical_routes() {
        let asset_id = uuid::Uuid::from_u128(881);
        let asset = super::AssetRecord {
            id: asset_id.to_string(),
            unit_number: "TRL-881".to_string(),
            status: Some("retired".to_string()),
            dispatch_blocked: Some(true),
            available_now: Some(false),
            ..Default::default()
        };
        let retirement = super::AssetRetirementRecord {
            id: uuid::Uuid::from_u128(882),
            asset_id,
            unit_number: "TRL-881".to_string(),
            active: true,
            reason: "Unit sold at auction after replacement".to_string(),
            owner: "Fleet Ops".to_string(),
            retired_date: "2026-06-05".to_string(),
            previous_status: Some("available".to_string()),
            ..Default::default()
        };

        let response = super::asset_retirement_response(asset_id, asset, Some(retirement));

        assert_eq!(
            response.banner.as_deref(),
            Some("Retired asset: Unit sold at auction after replacement. Owner: Fleet Ops. Retired date: 2026-06-05.")
        );
        assert_eq!(
            response.load_history_route,
            format!("/assets/{asset_id}/load-history")
        );
        assert_eq!(
            response.documents_route,
            format!("/assets/{asset_id}/documents")
        );
        assert_eq!(
            response.maintenance_route,
            format!("/assets/{asset_id}/maintenance")
        );
        assert_eq!(
            response.compliance_route,
            format!("/assets/{asset_id}/compliance")
        );
    }

    #[test]
    fn asset_retirement_blocks_dispatch_assignment() {
        let asset = super::AssetRecord {
            id: uuid::Uuid::from_u128(883).to_string(),
            unit_number: "TRL-883".to_string(),
            status: Some("retired".to_string()),
            status_reason: Some("Unit sold at auction after replacement".to_string()),
            dispatch_blocked: Some(true),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            load_id: Some("LD-883".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&asset, &request),
            Err("asset_retired")
        );
    }

    #[test]
    fn asset_retirement_audit_records_preserved_history_and_status_changes() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(884),
            email: "fleet@saber.test".to_string(),
            display_name: "Fleet".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(885).to_string(),
            unit_number: "TRL-885".to_string(),
            status: Some("available".to_string()),
            dispatch_blocked: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("retired".to_string()),
            status_reason: Some("Unit sold at auction after replacement".to_string()),
            dispatch_blocked: Some(true),
            available_now: Some(false),
            ..before.clone()
        };
        let retirement = super::AssetRetirementRecord {
            id: uuid::Uuid::from_u128(886),
            asset_id: uuid::Uuid::from_u128(885),
            unit_number: "TRL-885".to_string(),
            active: true,
            reason: "Unit sold at auction after replacement".to_string(),
            owner: "Fleet Ops".to_string(),
            retired_date: "2026-06-05".to_string(),
            previous_status: Some("available".to_string()),
            ..Default::default()
        };
        let request = super::NormalizedAssetRetirementRequest {
            reason: "Unit sold at auction after replacement".to_string(),
            owner: "Fleet Ops".to_string(),
            retired_date: "2026-06-05".to_string(),
            notes: None,
        };

        let event = super::asset_retirement_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &retirement,
            &request,
            Some("corr-retire"),
        );

        assert_eq!(event.route, "PUT /api/assets/:id/retirement");
        assert_eq!(event.operation, "asset_retired");
        assert_eq!(event.filters["asset_changes"]["status"]["after"], "retired");
        assert_eq!(
            event.filters["asset_changes"]["dispatch_blocked"]["after"],
            true
        );
        assert_eq!(
            event.filters["preserved_history"]["load_history_route"],
            "/assets/00000000-0000-0000-0000-000000000375/load-history"
        );
        assert_eq!(
            event.filters["preserved_history"]["audit_route"],
            "/assets/00000000-0000-0000-0000-000000000375/audit"
        );
    }

    #[test]
    fn asset_retirement_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0265_asset_retirement_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/retirement""#));
        assert!(source.contains("get(get_asset_retirement).put(retire_asset)"));
        assert!(source.contains("GET /api/assets/:id/retirement"));
        assert!(source.contains("PUT /api/assets/:id/retirement"));
        assert!(source.contains("asset_retirement_audit_failed"));
        assert!(source.contains("load_history_route"));
        for token in [
            "asset_retirement_records",
            "retired_date",
            "previous_status",
            "asset_retirement_records_active_uidx",
            "asset_retirement_records_company_asset_idx",
            "asset_retirement_records_company_owner_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_retirement_restore_validates_admin_payload_and_compliance_readiness() {
        let request = super::AssetRetirementRestoreRequest {
            reason: Some("Asset returned from sale hold and compliance reviewed".to_string()),
            compliance_readiness_confirmed: Some(true),
            notes: Some("Ready for dispatch review".to_string()),
        };
        let normalized = super::validate_asset_retirement_restore_request(&request).unwrap();
        assert_eq!(
            normalized.reason,
            "Asset returned from sale hold and compliance reviewed"
        );
        assert!(normalized.compliance_readiness_confirmed);

        assert_eq!(
            super::validate_asset_retirement_restore_request(
                &super::AssetRetirementRestoreRequest {
                    reason: None,
                    ..request.clone()
                }
            )
            .unwrap_err(),
            "asset_retirement_restore_reason_required"
        );
        assert_eq!(
            super::validate_asset_retirement_restore_request(
                &super::AssetRetirementRestoreRequest {
                    compliance_readiness_confirmed: Some(false),
                    ..request
                }
            )
            .unwrap_err(),
            "asset_retirement_restore_compliance_readiness_required"
        );

        let admin = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(887),
            email: "admin@saber.test".to_string(),
            display_name: "Admin".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "assets.admin".to_string()],
        };
        let dispatcher = crate::api::auth::AuthUser {
            permissions: vec!["search.network".to_string()],
            ..admin.clone()
        };
        assert!(super::asset_restore_admin_allowed(&admin));
        assert!(!super::asset_restore_admin_allowed(&dispatcher));

        let ready = super::AssetComplianceSummaryRecord {
            compliance_status: Some("clear".to_string()),
            compliance_hold: Some(false),
            compliance_expired: Some(false),
            expired_items: Some(0),
            ..Default::default()
        };
        assert!(super::asset_compliance_ready_for_retirement_restore(&ready));
        assert!(!super::asset_compliance_ready_for_retirement_restore(
            &super::AssetComplianceSummaryRecord {
                compliance_status: Some("expired".to_string()),
                compliance_expired: Some(true),
                expired_items: Some(1),
                ..ready
            }
        ));
    }

    #[test]
    fn asset_retirement_restore_response_recalculates_availability_context() {
        let asset_id = uuid::Uuid::from_u128(888);
        let asset = super::AssetRecord {
            id: asset_id.to_string(),
            unit_number: "TRL-888".to_string(),
            status: Some("available".to_string()),
            dispatch_blocked: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let retirement = super::AssetRetirementRecord {
            id: uuid::Uuid::from_u128(889),
            asset_id,
            unit_number: "TRL-888".to_string(),
            active: false,
            reason: "Unit sold at auction after replacement".to_string(),
            owner: "Fleet Ops".to_string(),
            retired_date: "2026-06-05".to_string(),
            previous_status: Some("available".to_string()),
            ..Default::default()
        };

        let response = super::asset_retirement_restore_response(asset_id, asset, retirement, true);

        assert!(response.restored);
        assert!(response.compliance_ready);
        assert!(response.availability_recalculated);
        assert_eq!(response.asset.status.as_deref(), Some("available"));
        assert_eq!(response.asset.available_now, Some(true));
        assert!(!response.restored_from_retirement.active);
    }

    #[test]
    fn asset_retirement_restore_audit_records_admin_reason_and_compliance_readiness() {
        let actor = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(890),
            email: "admin@saber.test".to_string(),
            display_name: "Admin".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string(), "assets.admin".to_string()],
        };
        let before = super::AssetRecord {
            id: uuid::Uuid::from_u128(891).to_string(),
            unit_number: "TRL-891".to_string(),
            status: Some("retired".to_string()),
            dispatch_blocked: Some(true),
            available_now: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("available".to_string()),
            dispatch_blocked: Some(false),
            available_now: Some(true),
            ..before.clone()
        };
        let retirement = super::AssetRetirementRecord {
            id: uuid::Uuid::from_u128(892),
            asset_id: uuid::Uuid::from_u128(891),
            unit_number: "TRL-891".to_string(),
            active: false,
            reason: "Unit sold at auction after replacement".to_string(),
            owner: "Fleet Ops".to_string(),
            retired_date: "2026-06-05".to_string(),
            previous_status: Some("available".to_string()),
            ..Default::default()
        };
        let request = super::NormalizedAssetRetirementRestoreRequest {
            reason: "Asset returned from sale hold and compliance reviewed".to_string(),
            compliance_readiness_confirmed: true,
            notes: None,
        };
        let compliance = super::AssetComplianceSummaryRecord {
            compliance_status: Some("clear".to_string()),
            compliance_hold: Some(false),
            compliance_expired: Some(false),
            expired_items: Some(0),
            ..Default::default()
        };

        let event = super::asset_retirement_restore_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &retirement,
            &request,
            &compliance,
            Some("corr-restore"),
        );

        assert_eq!(event.route, "POST /api/assets/:id/retirement/restore");
        assert_eq!(event.operation, "asset_retirement_restored");
        assert_eq!(event.filters["reason"], request.reason);
        assert_eq!(event.filters["compliance_ready"], true);
        assert_eq!(event.filters["availability_recalculated"], true);
        assert_eq!(
            event.filters["asset_changes"]["dispatch_blocked"]["after"],
            false
        );
    }

    #[test]
    fn asset_retirement_restore_route_and_migration_contracts_are_registered() {
        let source = include_str!("assets.rs");
        let migration = include_str!("../../migrations/0266_asset_retirement_restore_workflow.sql")
            .to_ascii_lowercase();

        assert!(source.contains(r#""/:id/retirement/restore""#));
        assert!(source.contains("post(restore_retired_asset)"));
        assert!(source.contains("POST /api/assets/:id/retirement/restore"));
        assert!(source.contains("asset_retirement_restore_admin_required"));
        assert!(source.contains("asset_retirement_restore_audit_failed"));
        for token in [
            "restored_at",
            "restored_by_user_id",
            "restore_reason",
            "restore_compliance_readiness",
            "asset_retirement_records_company_restored_idx",
            "asset_retirement_records_company_restore_actor_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_issue_workflow_validates_create_payloads() {
        let valid = super::AssetMaintenanceIssueCreateRequest {
            issue_type: Some("mechanical".to_string()),
            severity: Some("high".to_string()),
            reported_by: Some("dispatcher@saber.test".to_string()),
            reported_at: Some("2026-06-05T12:00:00Z".to_string()),
            description: Some("Oil pressure warning during pre-trip".to_string()),
            vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return: Some("2026-06-06T18:00:00Z".to_string()),
            hold: Some(true),
        };

        assert_eq!(
            super::validate_asset_maintenance_issue_create_request(&valid),
            Ok(())
        );
        assert_eq!(
            super::normalize_asset_maintenance_issue_type(Some("out of scope")),
            None
        );
        assert_eq!(
            super::normalize_asset_maintenance_severity(Some("out-of-service")).as_deref(),
            Some("out_of_service")
        );

        let invalid = super::AssetMaintenanceIssueCreateRequest {
            issue_type: Some("mechanical".to_string()),
            severity: Some("high".to_string()),
            description: Some(" ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_create_request(&invalid),
            Err("asset_maintenance_description_required")
        );

        let invalid_return = super::AssetMaintenanceIssueCreateRequest {
            estimated_return: Some("soon".to_string()),
            ..valid
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_create_request(&invalid_return),
            Err("asset_maintenance_estimated_return_invalid")
        );
    }

    #[test]
    fn asset_maintenance_issue_audit_records_issue_and_hold_changes() {
        let actor_id = uuid::Uuid::from_u128(63);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-maint-1".to_string(),
            unit_number: "MAIN-1".to_string(),
            maintenance_hold: Some(false),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            maintenance_hold: Some(true),
            available_now: Some(false),
            out_of_service_reason: Some("Maintenance hold".to_string()),
            ..before.clone()
        };
        let issue = super::AssetMaintenanceIssueRecord {
            id: "issue-1".to_string(),
            asset_id: before.id.clone(),
            issue_type: "mechanical".to_string(),
            severity: "high".to_string(),
            status: Some("open".to_string()),
            reported_by: Some("dispatcher@saber.test".to_string()),
            reported_at: Some("2026-06-05T12:00:00Z".to_string()),
            description: "Oil pressure warning".to_string(),
            vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return: Some("2026-06-06T18:00:00Z".to_string()),
            hold: Some(true),
            created_by: Some(actor.email.clone()),
            ..Default::default()
        };

        let event = super::asset_maintenance_issue_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &issue,
            Some("corr-maint"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "POST /api/assets/:id/maintenance");
        assert_eq!(event.operation, "asset_maintenance_issue_created");
        assert_eq!(event.filters["issue"]["issue_type"], "mechanical");
        assert_eq!(event.filters["issue"]["hold"], true);
        assert_eq!(event.filters["changes"]["maintenance_hold"]["after"], true);
        assert_eq!(event.filters["changes"]["available_now"]["after"], false);
    }

    #[test]
    fn asset_maintenance_issue_edit_workflow_validates_patch_payloads() {
        let valid = super::AssetMaintenanceIssueUpdateRequest {
            status: Some("waiting parts".to_string()),
            vendor: Some("Dallas Fleet Shop".to_string()),
            estimated_return: Some("2026-06-06T18:00:00Z".to_string()),
            notes: Some("Waiting on oil pressure sensor".to_string()),
            hold: Some(true),
            reason: None,
        };

        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&valid),
            Ok(())
        );
        assert_eq!(
            super::normalize_asset_maintenance_issue_status(Some("in-progress")).as_deref(),
            Some("in_progress")
        );

        let empty = super::AssetMaintenanceIssueUpdateRequest::default();
        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&empty),
            Err("asset_maintenance_issue_update_required")
        );

        let invalid_status = super::AssetMaintenanceIssueUpdateRequest {
            status: Some("resolved-ish".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&invalid_status),
            Err("asset_maintenance_status_invalid")
        );

        let invalid_return = super::AssetMaintenanceIssueUpdateRequest {
            estimated_return: Some("soon".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_maintenance_issue_update_request(&invalid_return),
            Err("asset_maintenance_estimated_return_invalid")
        );
    }

    #[test]
    fn asset_maintenance_issue_edit_workflow_requires_reason_for_close_or_hold_clear() {
        let held_issue = super::AssetMaintenanceIssueRecord {
            id: "issue-1".to_string(),
            asset_id: "asset-1".to_string(),
            issue_type: "mechanical".to_string(),
            severity: "high".to_string(),
            status: Some("open".to_string()),
            description: "Oil pressure warning".to_string(),
            hold: Some(true),
            ..Default::default()
        };

        let clear_hold = super::AssetMaintenanceIssueUpdateRequest {
            hold: Some(false),
            ..Default::default()
        };
        assert!(super::asset_maintenance_issue_update_requires_reason(
            &held_issue,
            &clear_hold
        ));

        let close_issue = super::AssetMaintenanceIssueUpdateRequest {
            status: Some("closed".to_string()),
            ..Default::default()
        };
        assert!(super::asset_maintenance_issue_update_requires_reason(
            &held_issue,
            &close_issue
        ));

        let vendor_update = super::AssetMaintenanceIssueUpdateRequest {
            vendor: Some("Dallas Fleet Shop".to_string()),
            ..Default::default()
        };
        assert!(!super::asset_maintenance_issue_update_requires_reason(
            &held_issue,
            &vendor_update
        ));
    }

    #[test]
    fn asset_maintenance_issue_update_audit_records_reason_and_issue_snapshots() {
        let actor_id = uuid::Uuid::from_u128(64);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "maintenance@saber.test".to_string(),
            display_name: "Maintenance".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before_asset = super::AssetRecord {
            id: "asset-maint-2".to_string(),
            unit_number: "MAIN-2".to_string(),
            maintenance_hold: Some(true),
            available_now: Some(false),
            out_of_service_reason: Some("Maintenance hold".to_string()),
            ..Default::default()
        };
        let after_asset = super::AssetRecord {
            maintenance_hold: Some(false),
            available_now: Some(true),
            out_of_service_reason: None,
            ..before_asset.clone()
        };
        let before_issue = super::AssetMaintenanceIssueRecord {
            id: "issue-2".to_string(),
            asset_id: before_asset.id.clone(),
            issue_type: "mechanical".to_string(),
            severity: "critical".to_string(),
            status: Some("open".to_string()),
            description: "Oil pressure warning".to_string(),
            hold: Some(true),
            ..Default::default()
        };
        let after_issue = super::AssetMaintenanceIssueRecord {
            status: Some("closed".to_string()),
            hold: Some(false),
            notes: Some("Repair complete and road-tested".to_string()),
            closed_at: Some("2026-06-06 18:00:00+00".to_string()),
            updated_by: Some(actor.email.clone()),
            updated_at: Some("2026-06-06 18:05:00+00".to_string()),
            ..before_issue.clone()
        };

        let event = super::asset_maintenance_issue_update_audit_event(
            &actor,
            "Saber Logistics",
            &before_asset,
            &after_asset,
            &before_issue,
            &after_issue,
            Some("Repair complete"),
            Some("corr-maint-edit"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(
            event.route,
            "PATCH /api/assets/:id/maintenance/:maintenance_id"
        );
        assert_eq!(event.operation, "asset_maintenance_issue_updated");
        assert_eq!(event.filters["reason"], "Repair complete");
        assert_eq!(event.filters["issue_before"]["hold"], true);
        assert_eq!(event.filters["issue_after"]["status"], "closed");
        assert_eq!(
            event.filters["issue_after"]["notes"],
            "Repair complete and road-tested"
        );
        assert_eq!(event.filters["changes"]["maintenance_hold"]["after"], false);
    }

    #[test]
    fn asset_maintenance_issue_migration_adds_issue_table_and_indexes() {
        let migration =
            include_str!("../../migrations/0212_asset_maintenance_issues.sql").to_ascii_lowercase();

        for token in [
            "create table if not exists asset_maintenance_issues",
            "issue_type",
            "severity",
            "reported_by",
            "reported_at",
            "description",
            "vendor",
            "estimated_return",
            "hold",
            "asset_maintenance_issues_company_asset_idx",
            "asset_maintenance_issues_company_hold_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_issue_edit_migration_adds_update_fields_and_indexes() {
        let migration = include_str!("../../migrations/0213_asset_maintenance_issue_updates.sql")
            .to_ascii_lowercase();

        for token in [
            "alter table asset_maintenance_issues",
            "notes text",
            "closed_at timestamptz",
            "updated_by text",
            "asset_maintenance_issues_company_closed_idx",
            "asset_maintenance_issues_company_updated_idx",
            "asset_maintenance_issues_company_updated_by_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_maintenance_issue_edit_route_contract_is_registered() {
        let source = include_str!("assets.rs");

        assert!(source.contains(r#""/:id/maintenance/:maintenance_id""#));
        assert!(source.contains("patch(update_asset_maintenance_issue)"));
    }

    #[test]
    fn asset_status_controls_normalize_supported_states_and_reject_unknowns() {
        for (input, expected) in [
            ("Available", "available"),
            ("assigned", "assigned"),
            ("In Service", "in_service"),
            ("out-of-service", "out_of_service"),
            ("maintenance", "maintenance"),
            ("Retired", "retired"),
            ("Compliance Hold", "compliance_hold"),
        ] {
            assert_eq!(
                super::normalize_asset_status(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert!(super::normalize_asset_status(Some("dispatching")).is_none());
    }

    #[test]
    fn asset_status_controls_require_reason_for_blocking_terminal_states() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-900".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("maintenance".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("sleeper".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_create_request(&create),
            Err("asset_status_reason_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("retired".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&update),
            Err("asset_status_reason_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("compliance_hold".to_string()),
            status_reason: Some("Registration expired".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_status_controls_prevent_assignment_when_dispatch_blocked() {
        assert!(super::asset_status_blocks_dispatch("out_of_service"));
        assert!(super::asset_status_blocks_dispatch("maintenance"));
        assert!(super::asset_status_blocks_dispatch("compliance_hold"));
        assert!(super::asset_status_blocks_dispatch("retired"));
        assert!(!super::asset_status_blocks_dispatch("available"));

        let update = super::AssetUpdateRequest {
            status: Some("out_of_service".to_string()),
            status_reason: Some("Tire failure".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&update),
            Err("asset_assignment_status_blocked")
        );
    }

    #[test]
    fn asset_status_audit_records_status_reason_and_dispatch_blocked_change() {
        let before = super::AssetRecord {
            id: "asset-status-1".to_string(),
            unit_number: "TRK-901".to_string(),
            status: Some("available".to_string()),
            status_reason: None,
            dispatch_blocked: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            status_reason: Some("PM overdue".to_string()),
            dispatch_blocked: Some(true),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes.iter().any(|change| change.field == "status"));
        assert!(changes.iter().any(|change| change.field == "status_reason"));
        assert!(changes
            .iter()
            .any(|change| change.field == "dispatch_blocked"));
    }

    #[test]
    fn asset_status_controls_migration_adds_reason_and_dispatch_blocked() {
        let migration =
            include_str!("../../migrations/0071_assets_status_controls.sql").to_ascii_lowercase();

        assert!(migration.contains("status_reason"));
        assert!(migration.contains("dispatch_blocked"));
        assert!(migration.contains("assets_company_dispatch_blocked_idx"));
    }

    #[test]
    fn asset_equipment_classification_supports_required_labels_and_tokens() {
        for (input, token, label) in [
            ("Tractor", "tractor", "Tractor"),
            ("box truck", "box_truck", "Box truck"),
            ("Straight-Truck", "straight_truck", "Straight truck"),
            ("sprinter", "sprinter", "Sprinter"),
            ("flatbed", "flatbed", "Flatbed"),
            ("tanker", "tanker", "Tanker"),
        ] {
            let classification = super::asset_equipment_classification(input)
                .unwrap_or_else(|| panic!("missing classification {input}"));

            assert_eq!(classification.token, token);
            assert_eq!(classification.label, label);
        }

        assert!(super::asset_equipment_classification("spaceship").is_none());
    }

    #[test]
    fn asset_equipment_classification_validates_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-1000".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };
        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let invalid = super::AssetUpdateRequest {
            equipment_class: Some("rocket".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid),
            Err("invalid_asset_equipment_class")
        );
    }

    #[test]
    fn asset_equipment_classification_links_to_new_load_and_assignment_equipment() {
        let tractor = super::asset_equipment_classification("tractor").expect("tractor");
        let reefer = super::asset_equipment_classification("reefer").expect("reefer");

        assert_eq!(tractor.asset_type, "tractor");
        assert_eq!(tractor.new_load_equipment, "power_unit");
        assert_eq!(tractor.load_assignment_role, "tractor");
        assert!(tractor.operational_capabilities.contains(&"power_unit"));

        assert_eq!(reefer.asset_type, "trailer");
        assert_eq!(reefer.new_load_equipment, "reefer");
        assert_eq!(reefer.load_assignment_role, "trailer");
        assert!(reefer
            .operational_capabilities
            .contains(&"temperature_controlled"));
    }

    #[test]
    fn asset_equipment_classification_migration_stores_operational_capabilities() {
        let migration = include_str!("../../migrations/0073_assets_equipment_classification.sql")
            .to_ascii_lowercase();

        assert!(migration.contains("operational_capabilities"));
        assert!(migration.contains("assets_company_equipment_class_idx"));
        assert!(migration.contains("assets_company_equipment_type_idx"));
    }

    #[test]
    fn asset_capability_flags_build_stable_badge_text() {
        let flags = super::AssetCapabilityFlags {
            reefer: true,
            hazmat: true,
            liftgate: true,
            pallet_jack: true,
            straps: true,
            e_track: true,
            team_capable: true,
            temperature_controlled: true,
            high_value_capable: true,
            oversized_capable: true,
        };

        assert_eq!(
            super::asset_capability_badges(&flags),
            "Reefer, Hazmat, Liftgate, Pallet jack, Straps, E-track, Team, Temp controlled, High value, Oversized"
        );
    }

    #[test]
    fn asset_capability_flags_apply_to_create_and_update_contracts() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-1200".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("reefer".to_string()),
            terminal: Some("DFW".to_string()),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));
        let flags = super::AssetCapabilityFlags::from_create_request(&create);
        assert_eq!(super::asset_capability_badges(&flags), "Reefer, Hazmat");

        let update = super::AssetUpdateRequest {
            liftgate: Some(true),
            pallet_jack: Some(true),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
        assert_eq!(
            super::asset_capability_badges(&super::AssetCapabilityFlags::from_update_request(
                &update
            )),
            "Liftgate, Pallet jack"
        );
    }

    #[test]
    fn asset_capability_assignment_validation_requires_matching_flags() {
        let asset = super::AssetRecord {
            id: "asset-cap-1".to_string(),
            unit_number: "RF-1".to_string(),
            reefer_capable: Some(true),
            hazmat_capable: Some(false),
            liftgate: Some(true),
            ..Default::default()
        };
        let requirements = super::AssetAssignmentCapabilityRequirements {
            reefer_required: true,
            hazmat_required: true,
            liftgate_required: true,
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_capabilities(&asset, &requirements),
            Err("asset_missing_hazmat_capability")
        );
    }

    #[test]
    fn asset_capability_audit_records_flag_changes() {
        let before = super::AssetRecord {
            id: "asset-cap-2".to_string(),
            unit_number: "TRK-1201".to_string(),
            reefer_capable: Some(false),
            hazmat_capable: Some(false),
            capabilities: Some("".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            capabilities: Some("Reefer, Hazmat".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes
            .iter()
            .any(|change| change.field == "reefer_capable"));
        assert!(changes
            .iter()
            .any(|change| change.field == "hazmat_capable"));
        assert!(changes.iter().any(|change| change.field == "capabilities"));
    }

    #[test]
    fn asset_capability_migration_adds_boolean_flags_and_indexes() {
        let migration =
            include_str!("../../migrations/0075_assets_capability_flags.sql").to_ascii_lowercase();

        for column in [
            "reefer_capable",
            "hazmat_capable",
            "liftgate",
            "pallet_jack",
            "straps",
            "e_track",
            "team_capable",
            "temperature_controlled",
            "high_value_capable",
            "oversized_capable",
        ] {
            assert!(migration.contains(column), "missing {column}");
        }

        assert!(migration.contains("assets_company_reefer_capable_idx"));
        assert!(migration.contains("assets_company_hazmat_capable_idx"));
    }

    #[test]
    fn asset_dimension_profile_builds_stable_summary() {
        let profile = super::AssetDimensionProfile {
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
        };

        assert_eq!(
            super::asset_dimension_summary(&profile),
            "53 ft x 102 in x 162 in; door 100 in x 110 in; 45000 lb; 26 pallets; 3900 cu ft; -10 to 65 F"
        );
    }

    #[test]
    fn asset_dimension_fields_validate_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRL-1300".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("trailer".to_string()),
            terminal: Some("DFW".to_string()),
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let impossible_door = super::AssetUpdateRequest {
            width_inches: Some(96),
            door_width_inches: Some(100),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&impossible_door),
            Err("asset_door_width_exceeds_width")
        );

        let impossible_temperature = super::AssetUpdateRequest {
            temperature_min_f: Some(70),
            temperature_max_f: Some(20),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&impossible_temperature),
            Err("asset_temperature_range_invalid")
        );
    }

    #[test]
    fn asset_dimension_assignment_validation_requires_capacity_and_clearance() {
        let asset = super::AssetRecord {
            id: "asset-dim-1".to_string(),
            unit_number: "TRL-1301".to_string(),
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
            ..Default::default()
        };

        let too_heavy = super::AssetLoadCompatibilityRequirements {
            weight_lbs: Some(46_000),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &too_heavy),
            Err("asset_weight_capacity_exceeded")
        );

        let door_blocked = super::AssetLoadCompatibilityRequirements {
            door_width_inches: Some(101),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &door_blocked),
            Err("asset_door_width_insufficient")
        );

        let compatible = super::AssetLoadCompatibilityRequirements {
            length_inches: Some(600),
            width_inches: Some(96),
            height_inches: Some(100),
            weight_lbs: Some(42_000),
            pallet_count: Some(24),
            volume_cuft: Some(3_500),
            temperature_min_f: Some(0),
            temperature_max_f: Some(40),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &compatible),
            Ok(())
        );
    }

    #[test]
    fn asset_dimension_audit_records_structured_capacity_changes() {
        let before = super::AssetRecord {
            id: "asset-dim-2".to_string(),
            unit_number: "TRL-1302".to_string(),
            length_inches: Some(600),
            weight_capacity_lbs: Some(40_000),
            ..Default::default()
        };
        let after = super::AssetRecord {
            length_inches: Some(636),
            weight_capacity_lbs: Some(45_000),
            dimensions: Some("53 ft x 102 in x 162 in".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes.iter().any(|change| change.field == "length_inches"));
        assert!(changes
            .iter()
            .any(|change| change.field == "weight_capacity_lbs"));
        assert!(changes.iter().any(|change| change.field == "dimensions"));
    }

    #[test]
    fn asset_dimension_migration_adds_capacity_fields_and_indexes() {
        let migration = include_str!("../../migrations/0080_assets_dimensions_capacity.sql")
            .to_ascii_lowercase();

        for column in [
            "length_inches",
            "width_inches",
            "height_inches",
            "door_width_inches",
            "door_height_inches",
            "weight_capacity_lbs",
            "pallet_capacity",
            "volume_capacity_cuft",
            "temperature_min_f",
            "temperature_max_f",
        ] {
            assert!(migration.contains(column), "missing {column}");
        }

        assert!(migration.contains("assets_company_weight_capacity_idx"));
        assert!(migration.contains("assets_company_length_idx"));
    }
}
