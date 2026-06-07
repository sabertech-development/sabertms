use axum::{
    body::{to_bytes, Body},
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, api_error_with_correlation, require_user, AuthUser},
    api::permissions::{
        has_permission, LOCATIONS_ACCESS, LOCATIONS_ADMIN, LOCATIONS_APPOINTMENT,
        LOCATIONS_ARCHIVE, LOCATIONS_CONTACT, LOCATIONS_CREATE, LOCATIONS_EXPORT,
        LOCATIONS_GEOFENCE, LOCATIONS_HOURS, LOCATIONS_MERGE, LOCATIONS_READ,
        LOCATIONS_RESTRICTED_INSTRUCTIONS, LOCATIONS_UPDATE, SEARCH_DOCUMENTS,
    },
    search::audit::{
        correlation_id_from_headers, write_search_audit, SearchAuditEvent, INSERT_SEARCH_AUDIT_SQL,
    },
    state::AppState,
};

fn location_api_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

const LOCATION_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const LOCATION_IDEMPOTENCY_REPLAY_HEADER: &str = "x-sabertms-idempotency-replay";
const LOCATION_IDEMPOTENCY_TTL_HOURS: i32 = 24;
const LOCATION_CSRF_HEADER: &str = "x-sabertms-csrf";
const LOCATION_CSRF_TOKEN: &str = "locations.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LocationValidationErrorSpec {
    code: &'static str,
    message: &'static str,
}

const LOCATION_VALIDATION_ERRORS: &[LocationValidationErrorSpec] = &[
    LocationValidationErrorSpec {
        code: "missing_location_facility_name",
        message: "Location name is required.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_type",
        message: "Choose a supported location type.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_status",
        message: "Choose a supported location status.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_address",
        message: "Enter a complete supported address.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_timezone",
        message: "Choose a supported location timezone.",
    },
    LocationValidationErrorSpec {
        code: "duplicate_location",
        message: "A matching location already exists.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_contact",
        message: "Enter a reachable location contact.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_hours_payload",
        message: "Enter valid location hours.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_appointment_rule_payload",
        message: "Enter valid appointment rules.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_access_rules_payload",
        message: "Enter valid access rules.",
    },
    LocationValidationErrorSpec {
        code: "invalid_location_geofence",
        message: "Enter a valid geofence.",
    },
    LocationValidationErrorSpec {
        code: "location_blocked",
        message: "This location is blocked for operational use.",
    },
    LocationValidationErrorSpec {
        code: "forbidden",
        message: "Location permission is required.",
    },
    LocationValidationErrorSpec {
        code: "location_cross_company_forbidden",
        message: "The requested location is unavailable.",
    },
];

fn location_validation_error_message(code: &str) -> Option<&'static str> {
    LOCATION_VALIDATION_ERRORS
        .iter()
        .find(|error| error.code == code)
        .map(|error| error.message)
}

pub fn location_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(list_locations).post(create_location))
        .route("/export", get(export_locations))
        .route("/import", post(import_locations))
        .route("/import/validate", post(validate_location_import))
        .route("/:id", get(get_location).patch(update_location))
        .route("/:id/address-correction", patch(correct_location_address))
        .route("/:id/geocode", post(update_location_geocode))
        .route("/:id/timezone", post(update_location_timezone))
        .route("/:id/risk-flags", get(get_location_risk_flags))
        .route("/:id/data-quality", get(get_location_data_quality))
        .route(
            "/:id/block",
            get(get_location_block).post(post_location_block),
        )
        .route("/:id/block/restore", post(post_location_block_restore))
        .route(
            "/:id/needs-review",
            get(get_location_needs_review).post(post_location_needs_review),
        )
        .route(
            "/:id/needs-review/complete",
            post(post_location_needs_review_complete),
        )
        .route(
            "/:id/archive",
            get(get_location_archive).post(post_location_archive),
        )
        .route("/:id/archive/restore", post(post_location_archive_restore))
        .route(
            "/:id/tasks",
            get(list_location_tasks).post(create_location_task),
        )
        .route(
            "/:id/duplicate-candidates",
            get(list_location_duplicate_candidates),
        )
        .route(
            "/:id/duplicate-review",
            post(review_location_duplicate_candidate),
        )
        .route("/:id/merge", post(merge_location))
        .route(
            "/:id/customers",
            get(list_location_customers).put(update_location_customers),
        )
        .route(
            "/:id/carriers",
            get(list_location_carriers).put(update_location_carriers),
        )
        .route("/:id/load-history", get(list_location_load_history))
        .route("/:id/open-loads", get(list_location_open_loads))
        .route(
            "/:id/documents",
            get(list_location_documents).put(update_location_documents),
        )
        .route(
            "/:id/instructions",
            get(get_location_instructions).put(update_location_instructions),
        )
        .route(
            "/:id/contacts",
            get(list_location_contacts).post(create_location_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_location_contact))
        .route(
            "/:id/hours",
            get(get_location_hours).put(update_location_hours),
        )
        .route(
            "/:id/calendar",
            get(get_location_calendar).put(update_location_calendar),
        )
        .route(
            "/:id/appointment-rules",
            get(get_location_appointment_rules).put(update_location_appointment_rules),
        )
        .route(
            "/:id/access-rules",
            get(get_location_access_rules).put(update_location_access_rules),
        )
        .route(
            "/:id/geofence",
            get(get_location_geofence).put(update_location_geofence),
        )
        .route(
            "/:id/restricted-instructions",
            get(get_location_restricted_instructions).put(update_location_restricted_instructions),
        )
        .route_layer(middleware::from_fn_with_state(
            state,
            location_idempotency_middleware,
        ))
        .route_layer(middleware::from_fn(location_metrics_middleware))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LocationMetricContract {
    name: &'static str,
    description: &'static str,
    unit: &'static str,
    threshold: &'static str,
    log_target: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocationMetricSample {
    name: &'static str,
    value: i64,
    route: &'static str,
    company_label: String,
    result: &'static str,
    log_target: &'static str,
}

#[derive(Debug, Eq, PartialEq)]
struct LocationMonitoringAlertPolicy {
    signal: &'static str,
    metric: &'static str,
    owner: &'static str,
    severity: &'static str,
    threshold: &'static str,
    response_steps: &'static [&'static str],
    routes: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LocationPerformanceBudget {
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
struct LocationQueryPlanVerification {
    budget_key: &'static str,
    route: &'static str,
    verification: &'static str,
    expected_plan: &'static str,
    required_indexes: &'static [&'static str],
    max_rows_examined: &'static str,
    explain_required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LocationPerformanceReleaseBlocker {
    budget_key: &'static str,
    owner: &'static str,
    condition: &'static str,
    response: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LocationPerformanceBudgetEvidence {
    budget_key: &'static str,
    measured_p95_ms: u16,
    measured_p99_ms: u16,
    query_plan_verified: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LocationBrowserSupportCheck {
    check_key: &'static str,
    surface: &'static str,
    supported_browsers: &'static [&'static str],
    required_evidence: &'static [&'static str],
    route_coverage: &'static [&'static str],
    release_blocker: bool,
}

fn location_metric_contract() -> &'static [LocationMetricContract] {
    &[
        LocationMetricContract {
            name: "location_list_query_latency_ms",
            description: "Location directory list query and handler latency in milliseconds.",
            unit: "milliseconds",
            threshold: "warn at p95 > 750ms for 10 minutes; critical at p95 > 1500ms for 5 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_detail_query_latency_ms",
            description: "Location detail and child read route latency in milliseconds.",
            unit: "milliseconds",
            threshold: "warn at p95 > 900ms for 10 minutes; critical at p95 > 1800ms for 5 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_mutation_failures_total",
            description: "Failed Location create, update, workflow, link, contact, rules, import, merge, and document mutations.",
            unit: "count",
            threshold: "warn at 5 failures in 10 minutes; critical at 15 failures in 10 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_export_rows_total",
            description: "Rows emitted by Location exports.",
            unit: "rows",
            threshold: "warn when a single export returns more than 8000 rows; critical when capped exports repeat 3 times in 30 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_export_failures_total",
            description: "Failed Location export query, CSV generation, idempotency, or audit attempts.",
            unit: "count",
            threshold: "warn at 2 failed exports in 15 minutes; critical at 5 failed exports in 30 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_import_failures_total",
            description: "Failed Location import validation or execution attempts.",
            unit: "count",
            threshold: "warn at 3 failures in 10 minutes; critical at 10 failures in 10 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_geocode_failures_total",
            description: "Failed Location geocode update attempts.",
            unit: "count",
            threshold: "warn at 5 failures in 15 minutes; critical at 15 failures in 15 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_duplicate_detections_total",
            description: "Duplicate Location candidates detected for operator review.",
            unit: "candidates",
            threshold: "warn when count exceeds 25 in 30 minutes; critical when count exceeds 75 in 30 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_blocked_locations_total",
            description: "Location reads showing blocked or archive-blocked operational use.",
            unit: "locations",
            threshold: "warn when count exceeds 10 for 30 minutes; critical when count exceeds 25 for 30 minutes",
            log_target: "saber_tms.locations.metrics",
        },
        LocationMetricContract {
            name: "location_data_quality_issues_total",
            description: "Data-quality issues returned by Location quality checks.",
            unit: "issues",
            threshold: "warn when count exceeds 25 for 30 minutes; critical when count exceeds 75 for 30 minutes",
            log_target: "saber_tms.locations.metrics",
        },
    ]
}

fn location_monitoring_alert_policy() -> &'static [LocationMonitoringAlertPolicy] {
    &[
        LocationMonitoringAlertPolicy {
            signal: "high_error_rate",
            metric: "location_mutation_failures_total",
            owner: "backend owner",
            severity: "critical",
            threshold: "15 failed Location mutations in 10 minutes or Location route 5xx over 2% for 5 minutes",
            response_steps: &[
                "Check create, update, workflow, contact, hours, calendar, appointment, access, geofence, link, document, import, merge, idempotency, CSRF, permission, and audit failures by route and company-safe label.",
                "Confirm database availability, route-level stable errors, recent migrations, and whether idempotent retries are safe before operators repeat mutations.",
                "Open an incident when failures affect dispatch location selection, imports, exports, duplicate merges, blocked-location workflows, or restricted instructions.",
            ],
            routes: &[
                "POST /api/locations",
                "PATCH /api/locations/:id",
                "PATCH /api/locations/:id/address-correction",
                "POST /api/locations/:id/geocode",
                "POST /api/locations/:id/timezone",
                "POST /api/locations/:id/block",
                "POST /api/locations/:id/block/restore",
                "POST /api/locations/:id/needs-review",
                "POST /api/locations/:id/archive",
                "POST /api/locations/:id/tasks",
                "POST /api/locations/:id/duplicate-review",
                "POST /api/locations/:id/merge",
                "PUT /api/locations/:id/customers",
                "PUT /api/locations/:id/carriers",
                "PUT /api/locations/:id/documents",
                "POST /api/locations/:id/contacts",
                "PATCH /api/locations/:id/contacts/:contact_id",
                "PUT /api/locations/:id/hours",
                "PUT /api/locations/:id/calendar",
                "PUT /api/locations/:id/appointment-rules",
                "PUT /api/locations/:id/access-rules",
                "PUT /api/locations/:id/geofence",
                "PUT /api/locations/:id/restricted-instructions",
            ],
        },
        LocationMonitoringAlertPolicy {
            signal: "slow_queries",
            metric: "location_list_query_latency_ms",
            owner: "database owner",
            severity: "high",
            threshold: "list p95 over 750ms for 10 minutes, detail p95 over 900ms for 10 minutes, or either critical threshold for 5 minutes",
            response_steps: &[
                "Review Location list, detail, child-section, export, duplicate-candidate, data-quality, and block latency by route and company-safe label.",
                "Check broad filters, pagination, query plans, missing indexes, database locks, Code Engine CPU, and detail hydration fan-out.",
                "Ask operators to narrow filters, exports, or duplicate review scope while database remediation is in progress.",
            ],
            routes: &[
                "GET /api/locations?q={query}&limit={limit}",
                "GET /api/locations/:id",
                "GET /api/locations/export",
                "GET /api/locations/:id/risk-flags",
                "GET /api/locations/:id/data-quality",
                "GET /api/locations/:id/block",
                "GET /api/locations/:id/duplicate-candidates",
                "GET /api/locations/:id/customers",
                "GET /api/locations/:id/carriers",
                "GET /api/locations/:id/load-history",
                "GET /api/locations/:id/open-loads",
                "GET /api/locations/:id/documents",
                "GET /api/locations/:id/contacts",
                "GET /api/locations/:id/hours",
                "GET /api/locations/:id/calendar",
                "GET /api/locations/:id/appointment-rules",
                "GET /api/locations/:id/access-rules",
                "GET /api/locations/:id/geofence",
                "GET /api/locations/:id/restricted-instructions",
            ],
        },
        LocationMonitoringAlertPolicy {
            signal: "failed_imports",
            metric: "location_import_failures_total",
            owner: "operations owner",
            severity: "high",
            threshold: "3 failed imports in 10 minutes warns; 10 failed imports in 10 minutes is critical",
            response_steps: &[
                "Check import validation errors, duplicate locations, linked customer or carrier ids, address validation, validation token reuse, idempotency conflicts, and import audit writes.",
                "Compare CSV headers, row-level validation evidence, and replay state before asking operators to retry import execution.",
            ],
            routes: &["POST /api/locations/import/validate", "POST /api/locations/import"],
        },
        LocationMonitoringAlertPolicy {
            signal: "failed_exports",
            metric: "location_export_failures_total",
            owner: "operations owner",
            severity: "medium",
            threshold: "2 failed exports in 15 minutes warns; 5 failed exports in 30 minutes is critical",
            response_steps: &[
                "Check export permissions, filters, row volume, CSV generation, redaction policy, browser download behavior, idempotency replay, and export audit writes.",
                "Confirm restricted instructions, contact values, precise coordinates, and credential references stay redacted before advising operators to rerun broad exports.",
            ],
            routes: &["GET /api/locations/export"],
        },
        LocationMonitoringAlertPolicy {
            signal: "geocode_failure_spike",
            metric: "location_geocode_failures_total",
            owner: "integration owner",
            severity: "high",
            threshold: "5 geocode failures in 15 minutes warns; 15 failures in 15 minutes or address-correction backlog impact is critical",
            response_steps: &[
                "Review geocode provider state, address validation errors, manual correction attempts, timezone update failures, and affected load-routing workflows.",
                "Move affected Locations to manual address review before relying on coordinates, geofences, or timezone-derived appointment windows.",
            ],
            routes: &[
                "POST /api/locations/:id/geocode",
                "PATCH /api/locations/:id/address-correction",
                "POST /api/locations/:id/timezone",
                "GET /api/locations/:id/geofence",
                "PUT /api/locations/:id/geofence",
            ],
        },
        LocationMonitoringAlertPolicy {
            signal: "duplicate_spike",
            metric: "location_duplicate_detections_total",
            owner: "data stewardship owner",
            severity: "medium",
            threshold: "25 duplicate candidates in 30 minutes warns; 75 duplicate candidates in 30 minutes is critical",
            response_steps: &[
                "Review duplicate candidates, duplicate-review actions, merge attempts, imports, address normalization, customer and carrier links, and name matching behavior.",
                "Pause bulk merge or import activity when duplicates may come from upstream master-data drift.",
            ],
            routes: &[
                "GET /api/locations/:id/duplicate-candidates",
                "POST /api/locations/:id/duplicate-review",
                "POST /api/locations/:id/merge",
                "POST /api/locations/import",
            ],
        },
        LocationMonitoringAlertPolicy {
            signal: "blocked_location_spike",
            metric: "location_blocked_locations_total",
            owner: "operations owner",
            severity: "high",
            threshold: "10 blocked Location reads for 30 minutes warns; 25 blocked Location reads or active operational use impact is critical",
            response_steps: &[
                "Review block reasons, archive state, restore attempts, active open loads, linked customers and carriers, task ownership, and route selection impacts.",
                "Confirm blocked or archived Locations are not selected for new pickup, delivery, appointment, or geofence workflows until the owner approves remediation.",
            ],
            routes: &[
                "GET /api/locations/:id/block",
                "POST /api/locations/:id/block",
                "POST /api/locations/:id/block/restore",
                "GET /api/locations/:id/archive",
                "POST /api/locations/:id/archive",
                "POST /api/locations/:id/archive/restore",
                "GET /api/locations/:id/open-loads",
                "GET /api/locations/:id/tasks",
            ],
        },
        LocationMonitoringAlertPolicy {
            signal: "cross_company_access_attempts",
            metric: "location_mutation_failures_total",
            owner: "security owner",
            severity: "critical",
            threshold: "5 unexpected not_found, forbidden, missing_company_scope, or cross-company validation failures per Location route in 10 minutes",
            response_steps: &[
                "Check auth session company scope, route permission checks, guessed ids, import linked-record ids, customer/carrier link ids, CSRF headers, and suspicious repeated 403/404 patterns.",
                "Preserve correlation ids and audit evidence, then revoke or rotate access if tenant-boundary probing is suspected.",
            ],
            routes: &[
                "GET /api/locations/:id",
                "PATCH /api/locations/:id",
                "GET /api/locations/:id/customers",
                "PUT /api/locations/:id/customers",
                "GET /api/locations/:id/carriers",
                "PUT /api/locations/:id/carriers",
                "GET /api/locations/:id/documents",
                "PUT /api/locations/:id/documents",
                "POST /api/locations/import",
                "POST /api/locations/:id/merge",
                "POST /api/locations/:id/contacts",
                "PATCH /api/locations/:id/contacts/:contact_id",
            ],
        },
    ]
}

fn location_monitoring_alerts_release_blocker(
    policies: &[LocationMonitoringAlertPolicy],
) -> Option<String> {
    for policy in policies {
        if policy.owner.trim().is_empty() {
            return Some("missing Location alert owner".to_string());
        }
        if policy.severity.trim().is_empty() {
            return Some("missing Location alert severity".to_string());
        }
        if policy.threshold.trim().is_empty() {
            return Some("missing Location alert threshold".to_string());
        }
        if policy.response_steps.is_empty()
            || policy
                .response_steps
                .iter()
                .any(|step| step.trim().is_empty())
        {
            return Some("missing Location alert response steps".to_string());
        }
        if policy.routes.is_empty() {
            return Some("missing Location alert route coverage".to_string());
        }
    }

    None
}

fn location_performance_budgets() -> &'static [LocationPerformanceBudget] {
    &[
        LocationPerformanceBudget {
            budget_key: "list_locations_budget",
            route: "GET /api/locations?q={query}&limit={limit}",
            operation: "location_list",
            surface: "Location directory default page",
            p95_ms: 750,
            p99_ms: 1500,
            expected_record_volume: "100,000 Locations per company with 100-row pages, bounded risk flags, workflow state, and stable updated_at/id pagination",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "detail_location_budget",
            route: "GET /api/locations/:id",
            operation: "location_detail",
            surface: "Location detail and inspector hydration",
            p95_ms: 1000,
            p99_ms: 2000,
            expected_record_volume: "one Location with bounded contacts, hours, calendar, appointment rules, access rules, geofence, linked customers, linked carriers, load history, open loads, documents, risk, data quality, and audit sections",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "filter_locations_budget",
            route: "GET /api/locations?q={query}&type={type}&status={status}&city={city}&state={state}&postal_code={postal_code}&timezone={timezone}&owner={owner}&sort={sort}",
            operation: "location_list",
            surface: "Location filtered list, search predicates, and sorting",
            p95_ms: 850,
            p99_ms: 1700,
            expected_record_volume: "100,000 Locations per company with name, address, city, state, postal code, type, status, timezone, owner, customer, carrier, geocode, and updated-date predicates",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "geofence_hydration_budget",
            route: "GET /api/locations/:id/geofence",
            operation: "location_geofence_detail",
            surface: "Location geofence hydration and updates",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "one Location with one active geofence, bounded geofence event evidence, coordinate permission checks, and audit state",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "load_history_budget",
            route: "GET /api/locations/:id/load-history",
            operation: "location_load_history",
            surface: "Location load history and open-load hydration",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "one Location with at most 10 newest same-company load-history rows and 10 open-load rows",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "export_locations_budget",
            route: "GET /api/locations/export",
            operation: "location_export",
            surface: "Location export",
            p95_ms: 3000,
            p99_ms: 6000,
            expected_record_volume:
                "10,000 approved exported Location rows per request with redaction and audit",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "import_validation_budget",
            route: "POST /api/locations/import/validate",
            operation: "location_import_validate",
            surface: "Location import validation",
            p95_ms: 2500,
            p99_ms: 5000,
            expected_record_volume: "5,000 CSV rows per validation request with duplicate Location, Customer, Carrier, address, timezone, and contact validation",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
        LocationPerformanceBudget {
            budget_key: "location_mutation_budget",
            route: "POST/PATCH/PUT /api/locations*",
            operation: "location_mutation",
            surface: "Location create, update, workflow, merge, link, document, contact, hours, calendar, rules, geofence, import execution, and restricted-instruction mutations",
            p95_ms: 1200,
            p99_ms: 2500,
            expected_record_volume: "single Location mutation with company-scoped target lookup, validation, CSRF, idempotency, duplicate/reference preflight, and route-owned audit writes",
            query_plan_required: true,
            block_release_when_budget_missed: true,
        },
    ]
}

fn location_query_plan_verifications() -> &'static [LocationQueryPlanVerification] {
    &[
        LocationQueryPlanVerification {
            budget_key: "list_locations_budget",
            route: "GET /api/locations?q={query}&limit={limit}",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for default Location list with company scope, cursor pagination, and bounded workflow/risk summaries",
            expected_plan: "company-scoped Location index scan with bounded page size, stable updated_at/id order, and no full tenant scan",
            required_indexes: &[
                "locations_company_updated_idx",
                "locations_company_name_trgm_idx",
                "locations_company_type_idx",
                "locations_company_status_idx",
                "locations_company_city_state_idx",
            ],
            max_rows_examined: "page size plus indexed child summaries, not full company tables",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "detail_location_budget",
            route: "GET /api/locations/:id",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for Location detail and inspector section hydration",
            expected_plan: "Location id plus company point lookup and company-first child indexes for every bounded section",
            required_indexes: &[
                "locations_pkey",
                "contacts_company_location_idx",
                "location_hours_company_location_uidx",
                "location_calendars_company_location_uidx",
                "location_appointment_rules_company_location_uidx",
                "location_access_rules_company_location_uidx",
                "location_document_links_company_location_idx",
            ],
            max_rows_examined: "one Location row plus bounded child sections: contacts 25, load_history 10, open_loads 10, documents 25, audit_summary 10",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "filter_locations_budget",
            route: "GET /api/locations?q={query}&type={type}&status={status}&city={city}&state={state}&postal_code={postal_code}&timezone={timezone}&owner={owner}&sort={sort}",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for every supported Location search, filter, linked customer/carrier, geocode-state, and sort shape",
            expected_plan: "company-scoped filter indexes or selective child indexes before residual filtering and stable sort",
            required_indexes: &[
                "locations_company_name_trgm_idx",
                "locations_company_address_trgm_idx",
                "locations_company_status_idx",
                "locations_company_timezone_idx",
                "location_customer_links_company_customer_idx",
                "location_carrier_links_company_carrier_idx",
            ],
            max_rows_examined: "selective company-scoped rows only, with bounded pagination",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "geofence_hydration_budget",
            route: "GET /api/locations/:id/geofence",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for geofence profile, geofence event evidence, coordinate permission checks, and audit evidence",
            expected_plan: "company and Location point lookup with one active geofence row and bounded newest geofence events",
            required_indexes: &[
                "location_geofences_company_location_uidx",
                "location_geofence_events_company_location_time_idx",
                "locations_pkey",
                "search_audit_log_company_route_created_idx",
            ],
            max_rows_examined: "single Location geofence state plus bounded newest event/audit evidence",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "load_history_budget",
            route: "GET /api/locations/:id/load-history",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for newest same-company load history and open-load hydration by origin/destination Location",
            expected_plan: "company and Location point lookup followed by indexed origin/destination load probes ordered by newest activity",
            required_indexes: &[
                "loads_company_origin_location_updated_idx",
                "loads_company_destination_location_updated_idx",
                "loads_company_status_updated_idx",
                "locations_pkey",
            ],
            max_rows_examined: "10 newest load-history rows plus 10 open-load rows for the selected Location",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "export_locations_budget",
            route: "GET /api/locations/export",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for approved export filters, ordering, redaction joins, and export audit write",
            expected_plan: "company-scoped export query using Location filter and ordering indexes with bounded memory and redaction-safe projection",
            required_indexes: &[
                "locations_company_updated_idx",
                "locations_company_status_idx",
                "locations_company_type_idx",
                "locations_company_city_state_idx",
                "location_customer_links_company_location_idx",
                "location_carrier_links_company_location_idx",
            ],
            max_rows_examined: "approved export row limit with no cross-company scan",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "import_validation_budget",
            route: "POST /api/locations/import/validate",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for duplicate Location, linked Customer, linked Carrier, address, timezone, and contact validation during import",
            expected_plan: "company-scoped duplicate and reference lookups using normalized Location identity and linked-record keys",
            required_indexes: &[
                "locations_company_name_trgm_idx",
                "locations_company_address_trgm_idx",
                "locations_company_city_state_idx",
                "customers_company_name_idx",
                "carriers_company_name_idx",
            ],
            max_rows_examined: "incoming row keys plus indexed duplicate/reference candidates",
            explain_required: true,
        },
        LocationQueryPlanVerification {
            budget_key: "location_mutation_budget",
            route: "POST/PATCH/PUT /api/locations*",
            verification: "EXPLAIN (ANALYZE, BUFFERS) for mutation target lookup, duplicate/reference preflight, idempotency reservation, and audit writes",
            expected_plan: "company-scoped Location point lookup, indexed duplicate/reference probes, idempotency lookup, and append-only audit insert",
            required_indexes: &[
                "locations_pkey",
                "locations_company_name_trgm_idx",
                "location_customer_links_company_location_idx",
                "location_carrier_links_company_location_idx",
                "dashboard_idempotency_keys_unique_key_idx",
                "search_audit_log_company_route_created_idx",
            ],
            max_rows_examined: "single Location target plus indexed duplicate/reference/idempotency/audit probes",
            explain_required: true,
        },
    ]
}

fn location_performance_release_blockers() -> &'static [LocationPerformanceReleaseBlocker] {
    &[
        LocationPerformanceReleaseBlocker {
            budget_key: "list_locations_budget",
            owner: "database owner",
            condition: "list p95_ms or p99_ms exceeds budget, default page scans too many rows, or query-plan verification is missing",
            response: "keep release blocked, inspect Location list query plan, and fix pagination, workflow summaries, or indexes",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "detail_location_budget",
            owner: "backend owner",
            condition: "detail p95_ms or p99_ms exceeds budget or any inspector section bypasses company-scoped bounded lookup",
            response: "keep release blocked, isolate slow detail section, and fix query shape before signoff",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "filter_locations_budget",
            owner: "database owner",
            condition: "filter p95_ms or p99_ms exceeds budget or any filter falls back to unbounded scan",
            response: "keep release blocked, verify selectivity, and add or tune the required index",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "geofence_hydration_budget",
            owner: "backend owner",
            condition: "geofence p95_ms or p99_ms exceeds budget or geofence/event/audit hydration is unbounded",
            response: "keep release blocked, bound geofence inputs and verify geofence, event, and audit query plans",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "load_history_budget",
            owner: "operations owner",
            condition: "load-history p95_ms or p99_ms exceeds budget or open-load/history probes are unbounded",
            response: "keep release blocked, bound load-history inputs and verify origin/destination load indexes",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "export_locations_budget",
            owner: "operations owner",
            condition: "export p95_ms or p99_ms exceeds budget, row volume is unapproved, or export query-plan verification is missing",
            response: "keep release blocked, cap export shape, and verify redaction and audit dependencies",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "import_validation_budget",
            owner: "operations owner",
            condition: "import validation p95_ms or p99_ms exceeds budget or duplicate/reference lookups are unbounded",
            response: "keep release blocked, reduce batch size or fix duplicate/reference lookup plans before production import",
        },
        LocationPerformanceReleaseBlocker {
            budget_key: "location_mutation_budget",
            owner: "backend owner",
            condition: "mutation p95_ms or p99_ms exceeds budget or target lookup, validation, idempotency, or audit preflight is unbounded",
            response: "keep release blocked, bound mutation preflight and verify target, duplicate/reference, idempotency, and audit query plans",
        },
    ]
}

fn location_performance_budget_missed(
    budget: &LocationPerformanceBudget,
    evidence: &LocationPerformanceBudgetEvidence,
) -> bool {
    evidence.budget_key == budget.budget_key
        && budget.block_release_when_budget_missed
        && (evidence.measured_p95_ms > budget.p95_ms
            || evidence.measured_p99_ms > budget.p99_ms
            || (budget.query_plan_required && !evidence.query_plan_verified))
}

fn location_performance_release_blocked(
    budgets: &[LocationPerformanceBudget],
    evidence: &[LocationPerformanceBudgetEvidence],
) -> bool {
    budgets.iter().any(|budget| {
        budget.block_release_when_budget_missed
            && evidence
                .iter()
                .find(|item| item.budget_key == budget.budget_key)
                .map(|item| location_performance_budget_missed(budget, item))
                .unwrap_or(true)
    })
}

fn location_browser_support_checks() -> &'static [LocationBrowserSupportCheck] {
    &[
        LocationBrowserSupportCheck {
            check_key: "table_scrolling",
            surface: "/locations directory table",
            supported_browsers: &[
                "Chrome stable",
                "Edge stable",
                "Firefox ESR",
                "Safari current",
                "iOS Safari current",
                "Android Chrome stable",
            ],
            required_evidence: &[
                "The Location directory table remains inside `.table-wrap` horizontal scrolling with page-level overflow bounded.",
                "Headers, rows, status badges, permission-disabled actions, and selected-row state do not overlap or shift when columns are wide.",
                "Keyboard and pointer scrolling can reach every visible column without losing selected Location context.",
            ],
            route_coverage: &[
                "GET /api/locations?q={query}&limit={limit}",
                "GET /api/locations/:id",
            ],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "inspector_scrolling",
            surface: "/locations inspector and detail sections",
            supported_browsers: &[
                "Chrome stable",
                "Edge stable",
                "Firefox ESR",
                "Safari current",
                "iOS Safari current",
                "Android Chrome stable",
            ],
            required_evidence: &[
                "The Location inspector uses `.preview-panel`, `.inspector-sections`, and `data-scroll-preserve=\"locations-inspector\"` so long detail sections remain reachable.",
                "Profile, contacts, hours, calendar, appointment, access, geofence, customers, carriers, documents, load history, risk, data quality, workflow, and audit values wrap without covering labels or actions.",
                "Refreshing, filtering, and selecting rows preserves inspector scroll and selected Location context where the selected row remains available.",
            ],
            route_coverage: &[
                "GET /api/locations/:id",
                "GET /api/locations/:id/contacts",
                "GET /api/locations/:id/hours",
                "GET /api/locations/:id/calendar",
                "GET /api/locations/:id/appointment-rules",
                "GET /api/locations/:id/access-rules",
                "GET /api/locations/:id/geofence",
                "GET /api/locations/:id/customers",
                "GET /api/locations/:id/carriers",
                "GET /api/locations/:id/documents",
                "GET /api/locations/:id/load-history",
                "GET /api/locations/:id/open-loads",
                "GET /api/locations/:id/risk-flags",
                "GET /api/locations/:id/data-quality",
                "GET /api/locations/:id/block",
                "GET /api/locations/:id/tasks",
                "GET /api/locations/:id/restricted-instructions",
            ],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "forms_modals",
            surface: "Location create, import, edit, workflow, link, contact, hours, rules, geofence, and merge forms",
            supported_browsers: &[
                "Chrome stable",
                "Edge stable",
                "Firefox ESR",
                "Safari current",
                "iOS Safari current",
                "Android Chrome stable",
            ],
            required_evidence: &[
                "Create, import, address correction, geocode, timezone, block, restore, needs-review, archive, task, duplicate review, merge, customer/carrier link, document, instruction, contact, hours, calendar, appointment, access, geofence, and restricted-instruction forms keep labels, errors, confirmation text, and actions visible.",
                "CSRF, idempotency, validation, permission, and correlation error states stay route-safe and do not overlap controls.",
                "Future modal/dialog implementations for these Location workflows must use bounded widths, wrapping content, visible validation summary, and safe disabled states before release.",
            ],
            route_coverage: &[
                "POST /api/locations",
                "POST /api/locations/import",
                "POST /api/locations/import/validate",
                "PATCH /api/locations/:id",
                "PATCH /api/locations/:id/address-correction",
                "POST /api/locations/:id/geocode",
                "POST /api/locations/:id/timezone",
                "POST /api/locations/:id/block",
                "POST /api/locations/:id/block/restore",
                "POST /api/locations/:id/needs-review",
                "POST /api/locations/:id/needs-review/complete",
                "POST /api/locations/:id/archive",
                "POST /api/locations/:id/archive/restore",
                "POST /api/locations/:id/tasks",
                "POST /api/locations/:id/duplicate-review",
                "POST /api/locations/:id/merge",
                "PUT /api/locations/:id/customers",
                "PUT /api/locations/:id/carriers",
                "PUT /api/locations/:id/documents",
                "PUT /api/locations/:id/instructions",
                "POST /api/locations/:id/contacts",
                "PATCH /api/locations/:id/contacts/:contact_id",
                "PUT /api/locations/:id/hours",
                "PUT /api/locations/:id/calendar",
                "PUT /api/locations/:id/appointment-rules",
                "PUT /api/locations/:id/access-rules",
                "PUT /api/locations/:id/geofence",
                "PUT /api/locations/:id/restricted-instructions",
            ],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "filters",
            surface: "/locations filter bars and pagination controls",
            supported_browsers: &[
                "Chrome stable",
                "Edge stable",
                "Firefox ESR",
                "Safari current",
                "iOS Safari current",
                "Android Chrome stable",
            ],
            required_evidence: &[
                "The `.filter-bar` groups for search, type, status, state, region, customer, carrier, appointment, owner, risk, flag filters, sort, rows, and pagination wrap without overlapping.",
                "Refresh, Columns, Previous, Next, clear-filter behavior, and disabled permission states remain reachable and stable on desktop, tablet, and mobile.",
            ],
            route_coverage: &["GET /api/locations?q={query}&limit={limit}"],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "exports",
            surface: "Location export control and download flow",
            supported_browsers: &[
                "Chrome stable",
                "Edge stable",
                "Firefox ESR",
                "Safari current",
                "iOS Safari current",
                "Android Chrome stable",
            ],
            required_evidence: &[
                "Export remains permission-gated by `location_can_export`, redacted, audited, and reachable from header and grid tools without overlapping nearby controls.",
                "Unsupported or mobile download behavior fails closed with no hidden mutation, no raw URL leakage, no cross-company data, and no unredacted contact, coordinate, or restricted-instruction values.",
            ],
            route_coverage: &["GET /api/locations/export"],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "mobile_usability",
            surface: "/locations mobile and tablet layout",
            supported_browsers: &["iOS Safari current", "Android Chrome stable", "Edge stable"],
            required_evidence: &[
                "The feature layout collapses to one column below the tablet breakpoint, table overflow remains inside `.table-wrap`, and inspector content follows normal page flow.",
                "Header actions, tabs, filters, table rows, inspector sections, form controls, and export controls remain readable and tappable without overlapping text.",
            ],
            route_coverage: &[
                "GET /api/locations?q={query}&limit={limit}",
                "GET /api/locations/:id",
                "GET /api/locations/export",
            ],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "overlap_prevention",
            surface: "Location dense table, filters, inspector, forms, modals, and export controls",
            supported_browsers: &[
                "Chrome stable",
                "Edge stable",
                "Firefox ESR",
                "Safari current",
                "iOS Safari current",
                "Android Chrome stable",
            ],
            required_evidence: &[
                "Long names, addresses, appointment instructions, restricted-instruction redaction labels, contact rows, document names, task titles, and audit values wrap or ellipsize inside their parent.",
                "No Location text, badge, link, button, select, input, modal, confirmation, or error state may cover another control at supported desktop, tablet, or mobile widths.",
            ],
            route_coverage: &[
                "GET /api/locations?q={query}&limit={limit}",
                "GET /api/locations/:id",
                "GET /api/locations/:id/restricted-instructions",
                "PUT /api/locations/:id/restricted-instructions",
            ],
            release_blocker: true,
        },
        LocationBrowserSupportCheck {
            check_key: "unsupported_browser_behavior",
            surface: "Unsupported or missing layout feature fallback",
            supported_browsers: &["unsupported browsers"],
            required_evidence: &[
                "The `.location-browser-support-notice` appears only when required layout support such as CSS grid is missing.",
                "Unsupported browsers fail closed: no demo data, cross-company data, stack traces, credentials, restricted instructions, raw provider payloads, executable hidden mutations, or permission bypasses are exposed.",
            ],
            route_coverage: &[
                "GET /api/locations?q={query}&limit={limit}",
                "GET /api/locations/:id",
            ],
            release_blocker: true,
        },
    ]
}

fn location_browser_support_release_blockers(
    checks: &[LocationBrowserSupportCheck],
) -> Option<String> {
    for check in checks {
        if check.release_blocker && check.supported_browsers.is_empty() {
            return Some("missing Location browser matrix".to_string());
        }
        if check.release_blocker
            && (check.required_evidence.is_empty()
                || check
                    .required_evidence
                    .iter()
                    .any(|item| item.trim().is_empty()))
        {
            return Some("missing Location browser evidence".to_string());
        }
        if check.release_blocker && check.route_coverage.is_empty() {
            return Some("missing Location browser route coverage".to_string());
        }
    }

    None
}

async fn location_metrics_middleware(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let route = location_metric_route(&method, &path);
    let started = Instant::now();
    let response = next.run(request).await;
    let status = response.status();

    if let Some(route) = route {
        for sample in location_route_metric_samples(
            route,
            status,
            started.elapsed().as_millis().min(i64::MAX as u128) as i64,
        ) {
            emit_location_metric_sample(&sample);
        }
    }

    response
}

fn location_metric_route(method: &Method, path: &str) -> Option<&'static str> {
    location_idempotency_route(method, path).or_else(|| {
        let path = path.strip_prefix("/api/locations").unwrap_or(path);
        let path = if path.is_empty() { "/" } else { path };
        let segments = path
            .trim_start_matches('/')
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect::<Vec<_>>();

        match (method, segments.as_slice()) {
            (&Method::GET, []) => Some("GET /api/locations?q={query}&limit={limit}"),
            (&Method::GET, [_]) => Some("GET /api/locations/:id"),
            (&Method::GET, [_, "risk-flags"]) => Some("GET /api/locations/:id/risk-flags"),
            (&Method::GET, [_, "data-quality"]) => Some("GET /api/locations/:id/data-quality"),
            (&Method::GET, [_, "block"]) => Some("GET /api/locations/:id/block"),
            (&Method::GET, [_, "needs-review"]) => Some("GET /api/locations/:id/needs-review"),
            (&Method::GET, [_, "archive"]) => Some("GET /api/locations/:id/archive"),
            (&Method::GET, [_, "tasks"]) => Some("GET /api/locations/:id/tasks"),
            (&Method::GET, [_, "duplicate-candidates"]) => {
                Some("GET /api/locations/:id/duplicate-candidates")
            }
            (&Method::GET, [_, "customers"]) => Some("GET /api/locations/:id/customers"),
            (&Method::GET, [_, "carriers"]) => Some("GET /api/locations/:id/carriers"),
            (&Method::GET, [_, "load-history"]) => Some("GET /api/locations/:id/load-history"),
            (&Method::GET, [_, "open-loads"]) => Some("GET /api/locations/:id/open-loads"),
            (&Method::GET, [_, "documents"]) => Some("GET /api/locations/:id/documents"),
            (&Method::GET, [_, "instructions"]) => Some("GET /api/locations/:id/instructions"),
            (&Method::GET, [_, "contacts"]) => Some("GET /api/locations/:id/contacts"),
            (&Method::GET, [_, "hours"]) => Some("GET /api/locations/:id/hours"),
            (&Method::GET, [_, "calendar"]) => Some("GET /api/locations/:id/calendar"),
            (&Method::GET, [_, "appointment-rules"]) => {
                Some("GET /api/locations/:id/appointment-rules")
            }
            (&Method::GET, [_, "access-rules"]) => Some("GET /api/locations/:id/access-rules"),
            (&Method::GET, [_, "geofence"]) => Some("GET /api/locations/:id/geofence"),
            (&Method::GET, [_, "restricted-instructions"]) => {
                Some("GET /api/locations/:id/restricted-instructions")
            }
            _ => None,
        }
    })
}

fn location_route_metric_samples(
    route: &'static str,
    status: StatusCode,
    duration_ms: i64,
) -> Vec<LocationMetricSample> {
    let mut samples = Vec::new();
    let result = if status.is_success() { "ok" } else { "failed" };
    if route == "GET /api/locations?q={query}&limit={limit}" {
        samples.push(location_metric_sample(
            "location_list_query_latency_ms",
            duration_ms,
            route,
            None,
            result,
        ));
    } else if route.starts_with("GET /api/locations") {
        samples.push(location_metric_sample(
            "location_detail_query_latency_ms",
            duration_ms,
            route,
            None,
            result,
        ));
    }
    if !route.starts_with("GET ") && !status.is_success() {
        samples.push(location_metric_sample(
            "location_mutation_failures_total",
            1,
            route,
            None,
            "failed",
        ));
    }
    if route == "POST /api/locations/import" && !status.is_success() {
        samples.push(location_metric_sample(
            "location_import_failures_total",
            1,
            route,
            None,
            "failed",
        ));
    }
    if route == "POST /api/locations/import/validate" && !status.is_success() {
        samples.push(location_metric_sample(
            "location_import_failures_total",
            1,
            route,
            None,
            "failed",
        ));
    }
    if route == "GET /api/locations/export" && !status.is_success() {
        samples.push(location_metric_sample(
            "location_export_failures_total",
            1,
            route,
            None,
            "failed",
        ));
    }
    if route == "POST /api/locations/:id/geocode" && !status.is_success() {
        samples.push(location_metric_sample(
            "location_geocode_failures_total",
            1,
            route,
            None,
            "failed",
        ));
    }
    samples
}

fn location_metric_sample(
    name: &'static str,
    value: i64,
    route: &'static str,
    company_name: Option<&str>,
    result: &'static str,
) -> LocationMetricSample {
    LocationMetricSample {
        name,
        value,
        route,
        company_label: location_company_metric_label(company_name),
        result,
        log_target: "saber_tms.locations.metrics",
    }
}

fn location_company_metric_label(company_name: Option<&str>) -> String {
    let Some(company_name) = company_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return "company:unknown".to_string();
    };
    let mut hasher = Sha256::new();
    hasher.update(company_name.as_bytes());
    format!("company:{}", &hex::encode(hasher.finalize())[..12])
}

fn emit_location_metric_sample(sample: &LocationMetricSample) {
    tracing::info!(
        target: "saber_tms.locations.metrics",
        metric = sample.name,
        value = sample.value,
        route = sample.route,
        company = %sample.company_label,
        result = sample.result,
        log_target = sample.log_target,
    );
}

struct LocationIdempotencyReservation {
    id: Uuid,
    user_id: Uuid,
    company_name: String,
    route: &'static str,
    idempotency_key: String,
    request_hash: String,
}

enum LocationIdempotencyClaim {
    Reserved(LocationIdempotencyReservation),
    Replay(Response),
}

#[derive(Debug, sqlx::FromRow)]
struct LocationIdempotencyStoredResponse {
    request_hash: String,
    response_body: Option<Value>,
    response_text: Option<String>,
    response_content_type: Option<String>,
    response_filename: Option<String>,
    http_status: Option<i32>,
}

async fn location_idempotency_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let Some(route) = location_idempotency_route(request.method(), request.uri().path()) else {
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
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };
    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    if request.method() != Method::GET {
        if let Err(response) = location_require_csrf(&headers) {
            return response;
        }
    }

    let (parts, body) = request.into_parts();
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_idempotency_body_unreadable",
            )
        }
    };
    let request_hash = location_request_hash(
        parts.method.as_str(),
        route,
        parts.uri.path(),
        parts.uri.query(),
        &body_bytes,
    );
    let idempotency = match location_idempotency_claim(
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
        Ok(LocationIdempotencyClaim::Replay(response)) => return response,
        Ok(LocationIdempotencyClaim::Reserved(reservation)) => reservation,
        Err(response) => return response,
    };

    let request = Request::from_parts(parts, Body::from(body_bytes));
    let response = next.run(request).await;
    location_store_idempotent_response(db, &idempotency, response, &headers).await
}

fn location_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(LOCATION_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == LOCATION_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| location_api_error(headers, StatusCode::FORBIDDEN, "location_csrf_required"))
}

fn location_idempotency_route(method: &Method, path: &str) -> Option<&'static str> {
    let path = path.strip_prefix("/api/locations").unwrap_or(path);
    let path = if path.is_empty() { "/" } else { path };
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();

    match (method, segments.as_slice()) {
        (&Method::POST, []) => Some("POST /api/locations"),
        (&Method::GET, ["export"]) => Some("GET /api/locations/export"),
        (&Method::POST, ["import"]) => Some("POST /api/locations/import"),
        (&Method::POST, ["import", "validate"]) => Some("POST /api/locations/import/validate"),
        (&Method::PATCH, [_]) => Some("PATCH /api/locations/:id"),
        (&Method::PATCH, [_, "address-correction"]) => {
            Some("PATCH /api/locations/:id/address-correction")
        }
        (&Method::POST, [_, "geocode"]) => Some("POST /api/locations/:id/geocode"),
        (&Method::POST, [_, "timezone"]) => Some("POST /api/locations/:id/timezone"),
        (&Method::POST, [_, "block"]) => Some("POST /api/locations/:id/block"),
        (&Method::POST, [_, "block", "restore"]) => Some("POST /api/locations/:id/block/restore"),
        (&Method::POST, [_, "needs-review"]) => Some("POST /api/locations/:id/needs-review"),
        (&Method::POST, [_, "needs-review", "complete"]) => {
            Some("POST /api/locations/:id/needs-review/complete")
        }
        (&Method::POST, [_, "archive"]) => Some("POST /api/locations/:id/archive"),
        (&Method::POST, [_, "archive", "restore"]) => {
            Some("POST /api/locations/:id/archive/restore")
        }
        (&Method::POST, [_, "tasks"]) => Some("POST /api/locations/:id/tasks"),
        (&Method::POST, [_, "duplicate-review"]) => {
            Some("POST /api/locations/:id/duplicate-review")
        }
        (&Method::POST, [_, "merge"]) => Some("POST /api/locations/:id/merge"),
        (&Method::PUT, [_, "customers"]) => Some("PUT /api/locations/:id/customers"),
        (&Method::PUT, [_, "carriers"]) => Some("PUT /api/locations/:id/carriers"),
        (&Method::PUT, [_, "documents"]) => Some("PUT /api/locations/:id/documents"),
        (&Method::PUT, [_, "instructions"]) => Some("PUT /api/locations/:id/instructions"),
        (&Method::POST, [_, "contacts"]) => Some("POST /api/locations/:id/contacts"),
        (&Method::PATCH, [_, "contacts", _]) => {
            Some("PATCH /api/locations/:id/contacts/:contact_id")
        }
        (&Method::PUT, [_, "hours"]) => Some("PUT /api/locations/:id/hours"),
        (&Method::PUT, [_, "calendar"]) => Some("PUT /api/locations/:id/calendar"),
        (&Method::PUT, [_, "appointment-rules"]) => {
            Some("PUT /api/locations/:id/appointment-rules")
        }
        (&Method::PUT, [_, "access-rules"]) => Some("PUT /api/locations/:id/access-rules"),
        (&Method::PUT, [_, "geofence"]) => Some("PUT /api/locations/:id/geofence"),
        (&Method::PUT, [_, "restricted-instructions"]) => {
            Some("PUT /api/locations/:id/restricted-instructions")
        }
        _ => None,
    }
}

fn location_idempotency_key(headers: &HeaderMap, body: &[u8]) -> Result<String, Response> {
    let from_header = headers
        .get(LOCATION_IDEMPOTENCY_HEADER)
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
            location_api_error(
                headers,
                StatusCode::BAD_REQUEST,
                "location_idempotency_required",
            )
        })?;

    if !location_idempotency_key_valid(&key) {
        return Err(location_api_error(
            headers,
            StatusCode::BAD_REQUEST,
            "location_idempotency_required",
        ));
    }

    Ok(key)
}

fn location_idempotency_key_valid(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
}

fn location_request_hash(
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

async fn location_idempotency_claim(
    db: &sqlx::PgPool,
    user: &AuthUser,
    company_name: &str,
    headers: &HeaderMap,
    route: &'static str,
    request_hash: &str,
    body: &[u8],
) -> Result<LocationIdempotencyClaim, Response> {
    let key = location_idempotency_key(headers, body)?;

    if let Some(existing) = sqlx::query_as::<_, LocationIdempotencyStoredResponse>(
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
        location_api_error(
            headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_idempotency_failed",
        )
    })? {
        if existing.request_hash != request_hash {
            return Err(location_api_error(
                headers,
                StatusCode::CONFLICT,
                "location_idempotency_conflict",
            ));
        }
        if let Some(response) = location_idempotency_replay_response(existing) {
            return Ok(LocationIdempotencyClaim::Replay(response));
        }
        return Err(location_api_error(
            headers,
            StatusCode::CONFLICT,
            "location_idempotency_in_progress",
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
    .bind(LOCATION_IDEMPOTENCY_TTL_HOURS)
    .execute(db)
    .await
    .map_err(|_| {
        location_api_error(
            headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_idempotency_failed",
        )
    })?;

    if inserted.rows_affected() == 0 {
        return Err(location_api_error(
            headers,
            StatusCode::CONFLICT,
            "location_idempotency_in_progress",
        ));
    }

    Ok(LocationIdempotencyClaim::Reserved(
        LocationIdempotencyReservation {
            id,
            user_id: user.id,
            company_name: company_name.to_string(),
            route,
            idempotency_key: key,
            request_hash: request_hash.to_string(),
        },
    ))
}

fn location_idempotency_replay_response(
    existing: LocationIdempotencyStoredResponse,
) -> Option<Response> {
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
        LOCATION_IDEMPOTENCY_REPLAY_HEADER,
        HeaderValue::from_static("true"),
    );
    Some(response)
}

async fn location_store_idempotent_response(
    db: &sqlx::PgPool,
    reservation: &LocationIdempotencyReservation,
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
        .and_then(location_content_disposition_filename);
    let body_bytes = match to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return location_api_error(
                request_headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_idempotency_store_failed",
            )
        }
    };
    let body_text = String::from_utf8_lossy(&body_bytes).to_string();
    let body_json = if content_type.starts_with("application/json") {
        serde_json::from_slice::<Value>(&body_bytes).ok()
    } else {
        None
    };
    let response_summary = location_idempotency_response_summary(
        status,
        &content_type,
        filename.as_deref(),
        body_json.as_ref(),
        body_bytes.len(),
    );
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
        return location_api_error(
            request_headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_idempotency_store_failed",
        );
    }
    let _ = write_location_idempotency_audit(
        db,
        reservation,
        &response_summary,
        correlation_id_from_headers(request_headers).as_deref(),
    )
    .await;

    Response::from_parts(parts, Body::from(body_bytes))
}

fn location_idempotency_response_summary(
    status: StatusCode,
    content_type: &str,
    filename: Option<&str>,
    body_json: Option<&Value>,
    body_len: usize,
) -> Value {
    let json_shape = body_json.map(location_json_summary_shape);
    json!({
        "http_status": status.as_u16(),
        "content_type": content_type,
        "filename": filename,
        "body_bytes": body_len,
        "json_shape": json_shape,
    })
}

fn location_json_summary_shape(value: &Value) -> Value {
    match value {
        Value::Object(map) => json!({
            "kind": "object",
            "keys": map.keys().take(25).cloned().collect::<Vec<_>>(),
        }),
        Value::Array(values) => json!({
            "kind": "array",
            "len": values.len(),
        }),
        Value::Null => json!({ "kind": "null" }),
        Value::Bool(_) => json!({ "kind": "bool" }),
        Value::Number(_) => json!({ "kind": "number" }),
        Value::String(_) => json!({ "kind": "string" }),
    }
}

async fn write_location_idempotency_audit(
    db: &sqlx::PgPool,
    reservation: &LocationIdempotencyReservation,
    response_summary: &Value,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_idempotency_audit_event(reservation, response_summary, correlation_id),
    )
    .await
}

fn location_idempotency_audit_event(
    reservation: &LocationIdempotencyReservation,
    response_summary: &Value,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(reservation.user_id),
        None,
        "locations",
        json!({
            "company": reservation.company_name,
            "route": reservation.route,
            "operation": "location_idempotency_response_recorded",
            "idempotency_key": reservation.idempotency_key,
            "request_hash": reservation.request_hash,
            "response_summary": response_summary,
            "audit_link": "route mutation audit joins by company, route, actor, correlation_id, and idempotency key",
            "sensitive_values_redacted": true,
        }),
        1,
        0,
    )
    .for_company(Some(&reservation.company_name))
    .with_route(reservation.route)
    .with_operation("location_idempotency_response_recorded")
    .with_record(Some("location_idempotency"), Some(&reservation.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_content_disposition_filename(value: &str) -> Option<String> {
    value
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("filename="))
        .map(|value| value.trim_matches('"').trim().to_string())
        .filter(|value| !value.is_empty())
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationRecord {
    pub id: Uuid,
    pub name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub status: Option<String>,
    pub location_type: Option<String>,
    #[serde(rename = "type")]
    pub type_filter: Option<String>,
    pub state: Option<String>,
    pub region: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub appointment_required: Option<String>,
    pub missing_hours: Option<bool>,
    pub missing_geocode: Option<bool>,
    pub geofence_missing: Option<bool>,
    pub blocked: Option<bool>,
    pub needs_review: Option<bool>,
    pub owner: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationExportQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub location_type: Option<String>,
    pub state: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationTaskListQuery {
    pub limit: Option<i64>,
    pub include_closed: Option<bool>,
}

#[derive(Debug, Clone)]
struct NormalizedLocationListQuery {
    search: Option<String>,
    search_pattern: Option<String>,
    limit: i64,
    cursor: i64,
    sort: String,
    status: Option<String>,
    location_type: Option<String>,
    state: Option<String>,
    region: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    appointment_required: Option<bool>,
    missing_hours: bool,
    missing_geocode: bool,
    geofence_missing: bool,
    blocked: bool,
    needs_review: bool,
    owner: Option<String>,
}

impl NormalizedLocationListQuery {
    fn filters_json(&self) -> serde_json::Value {
        json!({
            "q": self.search,
            "status": self.status,
            "location_type": self.location_type,
            "state": self.state,
            "region": self.region,
            "customer": self.customer,
            "carrier": self.carrier,
            "appointment_required": self.appointment_required,
            "missing_hours": self.missing_hours,
            "missing_geocode": self.missing_geocode,
            "geofence_missing": self.geofence_missing,
            "blocked": self.blocked,
            "needs_review": self.needs_review,
            "owner": self.owner,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct LocationListResponse {
    pub locations: Vec<LocationListRecord>,
    pub next_cursor: Option<i64>,
    pub limit: i64,
    pub cursor: i64,
    pub sort: String,
    pub filters: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationListRecord {
    pub id: Uuid,
    pub name: String,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub timezone: Option<String>,
    pub primary_contact: Option<String>,
    pub linked_customer: Option<String>,
    pub linked_carrier: Option<String>,
    pub appointment_required: Option<bool>,
    pub hours_status: Option<String>,
    pub dock_restrictions: Option<String>,
    pub geofence_status: Option<String>,
    pub last_load: Option<String>,
    pub open_loads: Option<i64>,
    pub risk_flags: Option<String>,
    pub owner: Option<String>,
    pub geocode_state: Option<String>,
    pub open_task_count: Option<i64>,
    pub tasks_route: Option<String>,
    pub can_update: bool,
    pub can_manage_contacts: bool,
    pub can_manage_hours: bool,
    pub can_manage_appointments: bool,
    pub can_manage_access: bool,
    pub can_manage_geofence: bool,
    pub can_export: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCreateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    #[serde(default)]
    pub geocode_lookup: bool,
}

#[derive(Debug, Serialize)]
pub struct LocationCreateResponse {
    pub location: LocationRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationImportValidateRequest {
    pub csv: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocationImportValidationError {
    pub row_number: usize,
    pub field: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct LocationImportValidateResponse {
    pub validation_only: bool,
    pub valid: bool,
    pub validation_token: Option<String>,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub headers: Vec<String>,
    pub errors: Vec<LocationImportValidationError>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationImportRequest {
    pub csv: String,
    pub validation_token: Option<String>,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocationImportResponse {
    pub validation_only: bool,
    pub imported: bool,
    pub replayed: bool,
    pub validation_token: String,
    pub idempotency_key: String,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub created_count: usize,
    pub created_location_ids: Vec<Uuid>,
    pub created_contact_count: usize,
    pub created_hours_count: usize,
    pub created_geofence_count: usize,
    pub errors: Vec<LocationImportValidationError>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationUpdateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub primary_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub dispatch_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub restricted_instructions_reason: Option<String>,
    pub owner: Option<String>,
    pub linked_customer_ids: Option<Vec<Uuid>>,
    pub linked_carrier_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize)]
pub struct LocationUpdateResponse {
    pub location: LocationRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAddressCorrectionRequest {
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAddressCorrectionResponse {
    pub location: LocationRecord,
    pub normalized_address: String,
    pub address_validation_state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct LocationDetailResponse {
    pub location: LocationRecord,
    pub geocode: serde_json::Value,
    pub contacts: Vec<LocationContactRecord>,
    pub hours: Option<LocationHoursRecord>,
    pub hours_setup_blockers: Vec<&'static str>,
    pub calendar: Option<LocationCalendarRecord>,
    pub calendar_setup_blockers: Vec<&'static str>,
    pub appointment_rules: Option<LocationAppointmentRulesRecord>,
    pub appointment_setup_blockers: Vec<&'static str>,
    pub access_rules: Option<LocationAccessRulesRecord>,
    pub access_setup_blockers: Vec<&'static str>,
    pub geofence: Option<LocationGeofenceRecord>,
    pub customers: Vec<LocationCustomerLinkRecord>,
    pub carriers: Vec<LocationCarrierLinkRecord>,
    pub load_history: Vec<LocationLoadHistoryRecord>,
    pub open_loads: Vec<LocationOpenLoadRecord>,
    pub documents: Vec<LocationDocumentRecord>,
    pub risk_summary: LocationRiskFlagsResponse,
    pub data_quality: LocationDataQualityResponse,
    pub audit_summary: LocationAuditSummaryResponse,
    pub permissions: LocationDetailPermissions,
    pub section_limits: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct LocationDetailPermissions {
    pub can_read: bool,
    pub can_update: bool,
    pub can_manage_contacts: bool,
    pub can_manage_hours: bool,
    pub can_manage_calendar: bool,
    pub can_manage_appointments: bool,
    pub can_manage_access: bool,
    pub can_manage_geofence: bool,
    pub can_manage_documents: bool,
    pub can_view_restricted_instructions: bool,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq)]
pub struct LocationAuditSummaryRecord {
    pub id: Uuid,
    pub route: String,
    pub operation: String,
    pub result_type: Option<String>,
    pub record_id: Option<String>,
    pub actor_user_id: Option<Uuid>,
    pub correlation_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationAuditSummaryResponse {
    pub events: Vec<LocationAuditSummaryRecord>,
    pub limit: i64,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationLoadHistoryQuery {
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationLoadHistoryRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub activity_type: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub appointment_start_at: Option<DateTime<Utc>>,
    pub appointment_end_at: Option<DateTime<Utc>>,
    pub arrival_at: Option<DateTime<Utc>>,
    pub departure_at: Option<DateTime<Utc>>,
    pub dwell_minutes: Option<i64>,
    pub detention_state: Option<String>,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationLoadHistoryResponse {
    pub location_id: Uuid,
    pub load_history: Vec<LocationLoadHistoryRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationOpenLoadsQuery {
    pub activity: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationOpenLoadRecord {
    pub load_id: Uuid,
    pub load_number: String,
    pub load_route: String,
    pub tracking_route: String,
    pub activity_type: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub carrier_id: Option<Uuid>,
    pub carrier: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub appointment_state: Option<String>,
    pub appointment_start_at: Option<DateTime<Utc>>,
    pub appointment_end_at: Option<DateTime<Utc>>,
    pub tracking_state: Option<String>,
    pub next_check_call_due_at: Option<DateTime<Utc>>,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationOpenLoadsResponse {
    pub location_id: Uuid,
    pub open_loads: Vec<LocationOpenLoadRecord>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationDocumentRecord {
    pub link_id: Uuid,
    pub location_id: Uuid,
    pub document_id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub location_document_type: String,
    pub status: String,
    pub virus_scan_status: String,
    pub blocked_state: Option<String>,
    pub source: String,
    pub received_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub document_created_at: DateTime<Utc>,
    pub document_updated_at: DateTime<Utc>,
    pub linked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationDocumentsResponse {
    pub location_id: Uuid,
    pub documents: Vec<LocationDocumentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDocumentsUpdateRequest {
    pub documents: Vec<LocationDocumentLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDocumentLinkUpdateItem {
    pub document_id: Uuid,
    pub location_document_type: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDocumentsUpdateResponse {
    pub location_id: Uuid,
    pub documents: Vec<LocationDocumentRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedLocationDocumentLink {
    document_id: Uuid,
    location_document_type: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationCustomerLinkRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub relationship_type: String,
    pub active: bool,
    pub appointment_rules: serde_json::Value,
    pub access_rules: serde_json::Value,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationCustomerLinkResponse {
    pub location_id: Uuid,
    pub customers: Vec<LocationCustomerLinkRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCustomerLinksUpdateRequest {
    pub customers: Vec<LocationCustomerLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCustomerLinkUpdateItem {
    pub customer_id: Uuid,
    pub relationship_type: Option<String>,
    pub active: Option<bool>,
    pub appointment_rules: Option<serde_json::Value>,
    pub access_rules: Option<serde_json::Value>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationCustomerLinksUpdateResponse {
    pub location_id: Uuid,
    pub customers: Vec<LocationCustomerLinkRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedLocationCustomerLink {
    customer_id: Uuid,
    relationship_type: String,
    active: bool,
    appointment_rules: serde_json::Value,
    access_rules: serde_json::Value,
    notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationCarrierLinkRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub carrier_id: Uuid,
    pub carrier_name: String,
    pub relationship_type: String,
    pub active: bool,
    pub terminal_rules: serde_json::Value,
    pub yard_rules: serde_json::Value,
    pub shop_rules: serde_json::Value,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationCarrierLinkResponse {
    pub location_id: Uuid,
    pub carriers: Vec<LocationCarrierLinkRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCarrierLinksUpdateRequest {
    pub carriers: Vec<LocationCarrierLinkUpdateItem>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCarrierLinkUpdateItem {
    pub carrier_id: Uuid,
    pub relationship_type: Option<String>,
    pub active: Option<bool>,
    pub terminal_rules: Option<serde_json::Value>,
    pub yard_rules: Option<serde_json::Value>,
    pub shop_rules: Option<serde_json::Value>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationCarrierLinksUpdateResponse {
    pub location_id: Uuid,
    pub carriers: Vec<LocationCarrierLinkRecord>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct NormalizedLocationCarrierLink {
    carrier_id: Uuid,
    relationship_type: String,
    active: bool,
    terminal_rules: serde_json::Value,
    yard_rules: serde_json::Value,
    shop_rules: serde_json::Value,
    notes: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationGeocodeUpdateRequest {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_confidence: Option<f64>,
    pub geocode_source: Option<String>,
    pub geocoded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeocodeUpdateResponse {
    pub location: LocationRecord,
    pub geocode: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationGeofenceRecord {
    pub location_id: Uuid,
    pub center_latitude: Option<f64>,
    pub center_longitude: Option<f64>,
    pub radius_meters: Option<i32>,
    pub confidence: Option<f64>,
    pub enabled: bool,
    pub source: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeofenceResponse {
    pub geofence: LocationGeofenceRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationGeofenceUpdateRequest {
    pub center_latitude: Option<f64>,
    pub center_longitude: Option<f64>,
    pub radius_meters: Option<i32>,
    pub confidence: Option<f64>,
    pub enabled: Option<bool>,
    pub source: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeofenceUpdateResponse {
    pub geofence: LocationGeofenceRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct NormalizedLocationGeofenceUpdate {
    center_latitude: Option<f64>,
    center_longitude: Option<f64>,
    radius_meters: Option<i32>,
    confidence: Option<f64>,
    enabled: Option<bool>,
    source: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationTimezoneUpdateRequest {
    pub timezone: Option<String>,
    pub timezone_override_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationTimezoneUpdateResponse {
    pub location: LocationRecord,
    pub timezone: Option<String>,
    pub timezone_source: String,
    pub timezone_state: String,
    pub timezone_required: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationHoursRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub standard_business_hours: serde_json::Value,
    pub shipping_hours: serde_json::Value,
    pub receiving_hours: serde_json::Value,
    pub appointment_hours: serde_json::Value,
    pub guard_shack_hours: serde_json::Value,
    pub lunch_windows: serde_json::Value,
    pub weekends: serde_json::Value,
    pub holidays: serde_json::Value,
    pub blackout_dates: serde_json::Value,
    pub temporary_closures: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationHoursRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub standard_business_hours: String,
    pub shipping_hours: String,
    pub receiving_hours: String,
    pub appointment_hours: String,
    pub guard_shack_hours: String,
    pub lunch_windows: String,
    pub weekends: String,
    pub holidays: String,
    pub blackout_dates: String,
    pub temporary_closures: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationHoursResponse {
    pub hours: Option<LocationHoursRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationHoursUpdateRequest {
    pub timezone: Option<String>,
    pub standard_business_hours: Option<serde_json::Value>,
    pub shipping_hours: Option<serde_json::Value>,
    pub receiving_hours: Option<serde_json::Value>,
    pub appointment_hours: Option<serde_json::Value>,
    pub guard_shack_hours: Option<serde_json::Value>,
    pub lunch_windows: Option<serde_json::Value>,
    pub weekends: Option<serde_json::Value>,
    pub holidays: Option<serde_json::Value>,
    pub blackout_dates: Option<serde_json::Value>,
    pub temporary_closures: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct LocationHoursUpdateResponse {
    pub hours: LocationHoursRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationHoursUpdate {
    timezone: Option<String>,
    standard_business_hours: Option<String>,
    shipping_hours: Option<String>,
    receiving_hours: Option<String>,
    appointment_hours: Option<String>,
    guard_shack_hours: Option<String>,
    lunch_windows: Option<String>,
    weekends: Option<String>,
    holidays: Option<String>,
    blackout_dates: Option<String>,
    temporary_closures: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationCalendarRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub holidays: serde_json::Value,
    pub temporary_closures: serde_json::Value,
    pub blackout_dates: serde_json::Value,
    pub special_operating_windows: serde_json::Value,
    pub linked_workflows: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationCalendarRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub timezone: Option<String>,
    pub holidays: String,
    pub temporary_closures: String,
    pub blackout_dates: String,
    pub special_operating_windows: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationCalendarResponse {
    pub calendar: Option<LocationCalendarRecord>,
    pub setup_blockers: Vec<&'static str>,
    pub linked_workflows: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCalendarUpdateRequest {
    pub timezone: Option<String>,
    pub holidays: Option<serde_json::Value>,
    pub temporary_closures: Option<serde_json::Value>,
    pub blackout_dates: Option<serde_json::Value>,
    pub special_operating_windows: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct LocationCalendarUpdateResponse {
    pub calendar: LocationCalendarRecord,
    pub setup_blockers: Vec<&'static str>,
    pub linked_workflows: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationCalendarUpdate {
    timezone: Option<String>,
    holidays: Option<String>,
    temporary_closures: Option<String>,
    blackout_dates: Option<String>,
    special_operating_windows: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocationCalendarRange {
    start: NaiveDate,
    end: NaiveDate,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationAppointmentRulesRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub appointment_required: bool,
    pub fcfs_allowed: bool,
    pub appointment_method: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub reschedule_rules: serde_json::Value,
    pub late_arrival_rules: serde_json::Value,
    pub cutoff_times: serde_json::Value,
    pub check_in_requirements: serde_json::Value,
    pub confirmation_number_required: bool,
    pub appointment_contact_id: Option<Uuid>,
    pub appointment_contact: Option<String>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub credentials_reference_present: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationAppointmentRulesRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub appointment_required: bool,
    pub fcfs_allowed: bool,
    pub appointment_method: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub reschedule_rules: String,
    pub late_arrival_rules: String,
    pub cutoff_times: String,
    pub check_in_requirements: String,
    pub confirmation_number_required: bool,
    pub appointment_contact_id: Option<Uuid>,
    pub appointment_contact: Option<String>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationAppointmentRulesResponse {
    pub appointment_rules: Option<LocationAppointmentRulesRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAppointmentRulesUpdateRequest {
    pub appointment_required: Option<bool>,
    pub fcfs_allowed: Option<bool>,
    pub appointment_method: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub reschedule_rules: Option<serde_json::Value>,
    pub late_arrival_rules: Option<serde_json::Value>,
    pub cutoff_times: Option<serde_json::Value>,
    pub check_in_requirements: Option<serde_json::Value>,
    pub confirmation_number_required: Option<bool>,
    pub appointment_contact_id: Option<Uuid>,
    pub appointment_contact: Option<String>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAppointmentRulesUpdateResponse {
    pub appointment_rules: LocationAppointmentRulesRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationAppointmentRulesUpdate {
    appointment_required: Option<bool>,
    fcfs_allowed: Option<bool>,
    appointment_method: Option<String>,
    scheduling_lead_time_hours: Option<i32>,
    reschedule_rules: Option<String>,
    late_arrival_rules: Option<String>,
    cutoff_times: Option<String>,
    check_in_requirements: Option<String>,
    confirmation_number_required: Option<bool>,
    appointment_contact_id: Option<Uuid>,
    appointment_contact: Option<String>,
    scheduling_portal_url: Option<String>,
    credentials_reference: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationAccessRulesRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub dock_count: Option<i32>,
    pub dock_hours: serde_json::Value,
    pub trailer_drop_allowed: bool,
    pub overnight_parking_allowed: bool,
    pub driver_restroom_available: bool,
    pub lumper_required: bool,
    pub scale_on_site: bool,
    pub pallet_exchange_required: bool,
    pub load_locks_required: bool,
    pub straps_required: bool,
    pub ppe_required: bool,
    pub ppe_requirements: Option<String>,
    pub truck_route_notes: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: bool,
    pub reefer_plugin_instructions: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationAccessRulesRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub dock_count: Option<i32>,
    pub dock_hours: String,
    pub trailer_drop_allowed: bool,
    pub overnight_parking_allowed: bool,
    pub driver_restroom_available: bool,
    pub lumper_required: bool,
    pub scale_on_site: bool,
    pub pallet_exchange_required: bool,
    pub load_locks_required: bool,
    pub straps_required: bool,
    pub ppe_required: bool,
    pub ppe_requirements: Option<String>,
    pub truck_route_notes: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: bool,
    pub reefer_plugin_instructions: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationAccessRulesResponse {
    pub access_rules: Option<LocationAccessRulesRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAccessRulesUpdateRequest {
    pub dock_count: Option<i32>,
    pub dock_hours: Option<serde_json::Value>,
    pub trailer_drop_allowed: Option<bool>,
    pub overnight_parking_allowed: Option<bool>,
    pub driver_restroom_available: Option<bool>,
    pub lumper_required: Option<bool>,
    pub scale_on_site: Option<bool>,
    pub pallet_exchange_required: Option<bool>,
    pub load_locks_required: Option<bool>,
    pub straps_required: Option<bool>,
    pub ppe_required: Option<bool>,
    pub ppe_requirements: Option<String>,
    pub truck_route_notes: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: Option<bool>,
    pub reefer_plugin_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAccessRulesUpdateResponse {
    pub access_rules: LocationAccessRulesRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationAccessRulesUpdate {
    dock_count: Option<i32>,
    dock_hours: Option<String>,
    trailer_drop_allowed: Option<bool>,
    overnight_parking_allowed: Option<bool>,
    driver_restroom_available: Option<bool>,
    lumper_required: Option<bool>,
    scale_on_site: Option<bool>,
    pallet_exchange_required: Option<bool>,
    load_locks_required: Option<bool>,
    straps_required: Option<bool>,
    ppe_required: Option<bool>,
    ppe_requirements: Option<String>,
    truck_route_notes: Option<String>,
    hazmat_restrictions: Option<String>,
    reefer_plugin_available: Option<bool>,
    reefer_plugin_instructions: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationRestrictedInstructionsRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_facility_instructions: Option<String>,
    pub restricted_fields_redacted: bool,
    pub redaction_reason: Option<&'static str>,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationRestrictedInstructionsRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_facility_instructions: Option<String>,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationRestrictedInstructionsResponse {
    pub restricted_instructions: Option<LocationRestrictedInstructionsRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationRestrictedInstructionsUpdateRequest {
    pub gate_code: Option<String>,
    pub security_instructions: Option<String>,
    pub restricted_routing_notes: Option<String>,
    pub sensitive_facility_instructions: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationRestrictedInstructionsUpdateResponse {
    pub restricted_instructions: LocationRestrictedInstructionsRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationRestrictedInstructionsUpdate {
    gate_code: Option<String>,
    security_instructions: Option<String>,
    restricted_routing_notes: Option<String>,
    sensitive_facility_instructions: Option<String>,
    reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationInstructionsRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub internal_dispatch_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub restricted_fields_redacted: bool,
    pub redaction_reason: Option<&'static str>,
    pub link_to_loads: bool,
    pub link_to_new_load: bool,
    pub loads_route: String,
    pub new_load_route: String,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct LocationInstructionsRow {
    pub id: Uuid,
    pub location_id: Uuid,
    pub internal_dispatch_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub link_to_loads: bool,
    pub link_to_new_load: bool,
    pub last_update_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationInstructionsResponse {
    pub instructions: Option<LocationInstructionsRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationInstructionsUpdateRequest {
    pub internal_dispatch_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub link_to_loads: Option<bool>,
    pub link_to_new_load: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationInstructionsUpdateResponse {
    pub instructions: LocationInstructionsRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NormalizedLocationInstructionsUpdate {
    internal_dispatch_instructions: Option<String>,
    driver_facing_instructions: Option<String>,
    restricted_instructions: Option<String>,
    link_to_loads: Option<bool>,
    link_to_new_load: Option<bool>,
    reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LocationRiskFlagRecord {
    pub code: String,
    pub label: String,
    pub severity: String,
    pub source: String,
    pub detail: Option<String>,
    pub route: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LocationRiskFlagsResponse {
    pub location_id: Uuid,
    pub location_name: String,
    pub risk_flags: Vec<LocationRiskFlagRecord>,
    pub risk_score: i64,
    pub detention_risk: Option<String>,
    pub table_route: String,
    pub inspector_route: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LocationRiskFlagInputs {
    missing_geocode: bool,
    invalid_timezone: bool,
    missing_hours: bool,
    appointment_required_without_method: bool,
    no_contact: bool,
    blocked_status: bool,
    duplicate_candidate: bool,
    high_detention: bool,
    missed_appointments: bool,
    low_address_confidence: bool,
    missing_restrictions: bool,
    detention_event_count: i64,
    location_load_count: i64,
    missed_appointment_count: i64,
}

#[derive(Debug, FromRow)]
struct LocationRiskFlagSourceRow {
    location_name: String,
    missing_geocode: bool,
    invalid_timezone: bool,
    missing_hours: bool,
    appointment_required_without_method: bool,
    no_contact: bool,
    blocked_status: bool,
    duplicate_candidate: bool,
    high_detention: bool,
    missed_appointments: bool,
    low_address_confidence: bool,
    missing_restrictions: bool,
    detention_event_count: i64,
    location_load_count: i64,
    missed_appointment_count: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LocationDataQualityIssue {
    pub code: String,
    pub label: String,
    pub severity: String,
    pub owner: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub location_type: Option<String>,
    pub region: Option<String>,
    pub status: Option<String>,
    pub correction_route: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LocationDataQualityResponse {
    pub location_id: Uuid,
    pub location_name: String,
    pub issue_count: usize,
    pub issues: Vec<LocationDataQualityIssue>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq)]
pub struct LocationBlockRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub block_state: String,
    pub reason: String,
    pub owner: String,
    pub effective_date: NaiveDate,
    pub expires_at: Option<NaiveDate>,
    pub restored_at: Option<DateTime<Utc>>,
    pub restore_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationBlockResponse {
    pub location_id: Uuid,
    pub block: Option<LocationBlockRecord>,
    pub blocks_new_operational_use: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationBlockRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub effective_date: Option<String>,
    pub expires_at: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationBlockUpdateResponse {
    pub location_id: Uuid,
    pub block: LocationBlockRecord,
    pub blocks_new_operational_use: bool,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationBlockRestoreRequest {
    pub restore_reason: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationBlockRestoreResponse {
    pub location_id: Uuid,
    pub block: LocationBlockRecord,
    pub restored_status: String,
    pub blocks_new_operational_use: bool,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq)]
pub struct LocationNeedsReviewRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub review_state: String,
    pub source: String,
    pub reason: String,
    pub owner: String,
    pub due_date: Option<NaiveDate>,
    pub next_review_date: Option<NaiveDate>,
    pub completed_at: Option<DateTime<Utc>>,
    pub completion_reason: Option<String>,
    pub task_id: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationNeedsReviewResponse {
    pub location_id: Uuid,
    pub review: Option<LocationNeedsReviewRecord>,
    pub task_route: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationNeedsReviewRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub source: Option<String>,
    pub due_date: Option<String>,
    pub next_review_date: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationNeedsReviewUpdateResponse {
    pub location_id: Uuid,
    pub review: LocationNeedsReviewRecord,
    pub task_route: String,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationNeedsReviewCompleteRequest {
    pub completion_reason: Option<String>,
    pub next_review_date: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationNeedsReviewCompleteResponse {
    pub location_id: Uuid,
    pub review: LocationNeedsReviewRecord,
    pub restored_status: String,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Clone, Debug, Serialize, FromRow, PartialEq)]
pub struct LocationArchiveRecord {
    pub id: Uuid,
    pub location_id: Uuid,
    pub archive_state: String,
    pub reason: String,
    pub owner: String,
    pub archived_at: DateTime<Utc>,
    pub restored_at: Option<DateTime<Utc>>,
    pub restore_reason: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationArchiveResponse {
    pub location_id: Uuid,
    pub archive: Option<LocationArchiveRecord>,
    pub blocks_new_operational_use: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationArchiveRequest {
    pub reason: Option<String>,
    pub owner: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationArchiveUpdateResponse {
    pub location_id: Uuid,
    pub archive: LocationArchiveRecord,
    pub blocks_new_operational_use: bool,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationArchiveRestoreRequest {
    pub restore_reason: Option<String>,
    pub restore_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationArchiveRestoreResponse {
    pub location_id: Uuid,
    pub archive: LocationArchiveRecord,
    pub restored_status: String,
    pub blocks_new_operational_use: bool,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Deserialize)]
pub struct LocationTaskCreateRequest {
    pub title: String,
    pub condition: String,
    pub task_type: Option<String>,
    pub priority: Option<String>,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, FromRow, PartialEq)]
pub struct LocationTaskRecord {
    pub task_id: Uuid,
    pub title: String,
    pub status: String,
    pub task_type: Option<String>,
    pub priority: Option<String>,
    pub queue: Option<String>,
    pub assigned_user_id: Option<Uuid>,
    pub assigned_user_email: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub condition: String,
    pub route: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LocationTaskListResponse {
    pub location_id: Uuid,
    pub tasks: Vec<LocationTaskRecord>,
    pub open_task_count: i64,
    pub task_create_route: String,
}

#[derive(Debug, Serialize)]
pub struct LocationTaskCreateResponse {
    pub location_id: Uuid,
    pub task: LocationTaskRecord,
    pub duplicate_blocked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedLocationBlock {
    reason: String,
    owner: String,
    effective_date: NaiveDate,
    expires_at: Option<NaiveDate>,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedLocationBlockRestore {
    restore_reason: String,
    restore_status: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedLocationNeedsReview {
    reason: String,
    owner: String,
    source: String,
    due_date: Option<NaiveDate>,
    next_review_date: Option<NaiveDate>,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedLocationNeedsReviewComplete {
    completion_reason: String,
    next_review_date: Option<NaiveDate>,
    restore_status: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedLocationArchive {
    reason: String,
    owner: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NormalizedLocationArchiveRestore {
    restore_reason: String,
    restore_status: String,
    notes: Option<String>,
}

#[derive(Clone, Debug, FromRow, PartialEq, Eq)]
struct LocationStatusRecord {
    id: Uuid,
    name: String,
    status: Option<String>,
    status_reason: Option<String>,
    owner: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LocationDataQualityInputs {
    owner: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    location_type: Option<String>,
    region: Option<String>,
    status: Option<String>,
    missing_required_fields: bool,
    invalid_address: bool,
    invalid_timezone: bool,
    missing_geocode: bool,
    missing_hours: bool,
    duplicate_candidate: bool,
    missing_appointment_contact: bool,
    missing_access_rules: bool,
    impossible_coordinates: bool,
}

#[derive(Debug, FromRow)]
struct LocationDataQualitySourceRow {
    location_name: String,
    owner: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    location_type: Option<String>,
    region: Option<String>,
    status: Option<String>,
    missing_required_fields: bool,
    invalid_address: bool,
    invalid_timezone: bool,
    missing_geocode: bool,
    missing_hours: bool,
    duplicate_candidate: bool,
    missing_appointment_contact: bool,
    missing_access_rules: bool,
    impossible_coordinates: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationDuplicateCandidate {
    pub candidate_location_id: Uuid,
    pub duplicate_state: &'static str,
    pub score: i32,
    pub match_reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDuplicateCandidateResponse {
    pub candidates: Vec<LocationDuplicateCandidate>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDuplicateReviewRequest {
    pub candidate_location_id: Option<Uuid>,
    pub action: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDuplicateReviewResponse {
    pub location_id: Uuid,
    pub candidate_location_id: Uuid,
    pub action: String,
    pub merge_performed: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationMergeRequest {
    pub duplicate_location_id: Option<Uuid>,
    pub reason: Option<String>,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationMergeImpactSummary {
    pub affected_loads: i64,
    pub affected_customers: i64,
    pub affected_carriers: i64,
    pub affected_documents: i64,
    pub affected_tasks: i64,
    pub affected_geofence_events: i64,
    pub affected_audit_records: i64,
}

#[derive(Clone, Debug)]
pub struct LocationMergeDecision {
    pub duplicate_location_id: Uuid,
    pub reason: String,
    pub confirm: bool,
}

#[derive(Debug, Serialize)]
pub struct LocationMergeResponse {
    pub retained_location_id: Uuid,
    pub duplicate_location_id: Uuid,
    pub merge_state: &'static str,
    pub irreversible: bool,
    pub impact: LocationMergeImpactSummary,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationContactRecord {
    pub id: Uuid,
    #[sqlx(rename = "entity_id")]
    pub location_id: Option<Uuid>,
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
pub struct LocationContactListResponse {
    pub contacts: Vec<LocationContactRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationContactCreateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub inactive: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LocationContactCreateResponse {
    pub contact: LocationContactRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LocationContactUpdateResponse {
    pub contact: LocationContactRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationGeocodeSummary {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[sqlx(rename = "geocode_confidence")]
    pub confidence: Option<f64>,
    #[sqlx(rename = "geocode_source")]
    pub source: Option<String>,
    pub geocoded_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "geocode_state")]
    pub state: String,
    #[sqlx(rename = "geocode_required")]
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocationGeocodeValidation {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_confidence: Option<f64>,
    pub geocode_source: Option<String>,
    pub geocode_state: &'static str,
    pub geocode_required: bool,
    pub geocoded_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocationTimezoneValidation {
    pub timezone: Option<String>,
    pub timezone_source: &'static str,
    pub timezone_state: &'static str,
    pub timezone_required: bool,
    pub timezone_override_reason: Option<String>,
}

#[derive(Clone, Debug, FromRow)]
pub struct LocationDuplicateProfile {
    pub id: Uuid,
    pub name: String,
    pub normalized_address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[sqlx(default)]
    pub linked_customer_ids: Vec<Uuid>,
    #[sqlx(default)]
    pub linked_carrier_ids: Vec<Uuid>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationAddressValidation {
    pub original_address: String,
    pub normalized_address: String,
    pub normalized_city: String,
    pub normalized_state: String,
    pub normalized_postal_code: String,
    pub normalized_country: String,
    pub validation_state: &'static str,
    pub correction_required: bool,
    pub correction_route: Option<String>,
    pub validation_errors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationFieldChange {
    pub field: &'static str,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Clone, Debug, FromRow, PartialEq)]
pub struct LocationExportRecord {
    pub id: Uuid,
    pub name: String,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub timezone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geofence_radius_meters: Option<i32>,
    pub geofence_enabled: Option<bool>,
    pub primary_contact: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub owner: Option<String>,
    pub restricted_instructions: Option<String>,
    pub credentials_reference: Option<String>,
    pub updated_at: DateTime<Utc>,
}

async fn create_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LocationCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_CREATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_location_create_request(&request) {
        return location_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }
    let address_validation = match validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let facility_name =
        normalize_location_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_location_type(request.location_type.as_deref()).unwrap_or_default();
    let status = normalize_location_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_location_text(request.status_reason.as_deref());
    let city = Some(address_validation.normalized_city.clone());
    let state_value = Some(address_validation.normalized_state.clone());
    let postal_code = Some(address_validation.normalized_postal_code.clone());
    let country = address_validation.normalized_country.clone();

    match location_duplicate_exists(
        db,
        company_name,
        &facility_name,
        city.as_deref().unwrap_or_default(),
        state_value.as_deref().unwrap_or_default(),
        postal_code.as_deref().unwrap_or_default(),
        &country,
    )
    .await
    {
        Ok(true) => {
            return location_api_error(&headers, StatusCode::CONFLICT, "duplicate_location")
        }
        Ok(false) => {}
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_check_failed",
            );
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, LocationRecord>(
        r#"
        insert into locations (
            id,
            company_name,
            name,
            location_type,
            status,
            status_reason,
            address,
            original_address,
            normalized_address,
            address_validation_state,
            address_correction_required,
            address_correction_route,
            address_validation_errors,
            geocode_state,
            geocode_required,
            city,
            state,
            postal_code,
            country
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'missing', true, $14, $15, $16, $17)
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
    .bind(&location_type)
    .bind(&status)
    .bind(&status_reason)
    .bind(&address_validation.original_address)
    .bind(&address_validation.original_address)
    .bind(&address_validation.normalized_address)
    .bind(address_validation.validation_state)
    .bind(address_validation.correction_required)
    .bind(&address_validation.correction_route)
    .bind(&address_validation.validation_errors)
    .bind(&city)
    .bind(&state_value)
    .bind(&postal_code)
    .bind(&country)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(record) => record,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_create_failed",
            )
        }
    };

    if write_location_create_audit(
        db,
        &user,
        company_name,
        &location,
        &request,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationCreateResponse { location }),
    )
        .into_response()
}

async fn validate_location_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LocationImportValidateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_CREATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match validate_location_import_csv(db, company_name, &request.csv).await {
        Ok(response) => Json(response).into_response(),
        Err("location_import_duplicate_lookup_failed") => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_import_duplicate_lookup_failed",
        ),
        Err(error) => location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    }
}

async fn import_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LocationImportRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_CREATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let Some(idempotency_key) = location_import_idempotency_key(&headers, &request) else {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_import_idempotency_key_required",
        );
    };
    if !location_import_idempotency_key_valid(&idempotency_key) {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "invalid_location_import_idempotency_key",
        );
    }

    let Some(validation_token) = request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    else {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_import_validation_token_required",
        );
    };

    let expected_token = location_import_validation_token(&request.csv);
    if validation_token != expected_token {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_import_validation_token_invalid",
        );
    }

    let request_hash = location_import_request_hash(&request.csv, validation_token);
    match fetch_location_import_idempotency_replay(db, company_name, &idempotency_key).await {
        Ok(Some(replay)) if replay.request_hash == request_hash => {
            let mut response = replay.response;
            response.replayed = true;
            return Json(response).into_response();
        }
        Ok(Some(_)) => {
            return location_api_error(
                &headers,
                StatusCode::CONFLICT,
                "location_import_idempotency_conflict",
            )
        }
        Ok(None) => {}
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_import_idempotency_lookup_failed",
            )
        }
    }

    let validation = match validate_location_import_csv(db, company_name, &request.csv).await {
        Ok(response) => response,
        Err("location_import_duplicate_lookup_failed") => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_import_duplicate_lookup_failed",
            )
        }
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if !validation.valid {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_import_validation_failed",
        );
    }

    let rows = match location_import_rows_from_csv(&request.csv) {
        Ok(rows) => rows,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match execute_location_import(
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
        Err(LocationImportExecutionError::Import) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_import_failed",
        ),
        Err(LocationImportExecutionError::Audit) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_import_audit_failed",
        ),
    }
}

async fn export_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LocationExportQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_EXPORT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let records = match fetch_location_export_records(db, company_name, &query).await {
        Ok(records) => records,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_export_query_failed",
            )
        }
    };

    let redacted_fields = location_export_redacted_fields(&user);
    let included_fields = location_export_included_fields();
    if write_location_export_audit(
        db,
        &user,
        company_name,
        records.len(),
        &included_fields,
        &redacted_fields,
        &query,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_export_audit_failed",
        );
    }
    emit_location_metric_sample(&location_metric_sample(
        "location_export_rows_total",
        records.len().min(i64::MAX as usize) as i64,
        "GET /api/locations/export",
        Some(company_name),
        "ok",
    ));

    location_export_csv_response(locations_export_csv(&records, &user))
}

async fn update_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_location_update_request(&request) {
        return location_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }
    if request.restricted_instructions.is_some() && !location_restricted_instructions_allowed(&user)
    {
        return location_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "location_restricted_instructions_forbidden",
        );
    }
    let address_validation = if location_update_has_address_changes(&request) {
        match validate_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        ) {
            Ok(validation) => Some(validation),
            Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
        }
    } else {
        None
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let changes = location_update_changes(&before, &request);
    let final_name = normalize_location_text(request.facility_name.as_deref())
        .unwrap_or_else(|| before.name.clone());
    let final_city = address_validation
        .as_ref()
        .map(|validation| validation.normalized_city.clone())
        .or_else(|| normalize_location_text(request.city.as_deref()))
        .or(before.city.clone());
    let final_state = address_validation
        .as_ref()
        .map(|validation| validation.normalized_state.clone())
        .or_else(|| normalize_location_text(request.state.as_deref()))
        .or(before.state.clone());
    let final_postal_code = address_validation
        .as_ref()
        .map(|validation| validation.normalized_postal_code.clone())
        .or_else(|| normalize_location_text(request.postal_code.as_deref()))
        .or(before.postal_code.clone());
    let final_country = address_validation
        .as_ref()
        .map(|validation| validation.normalized_country.clone())
        .or_else(|| normalize_location_text(request.country.as_deref()))
        .unwrap_or_else(|| before.country.clone());

    match location_update_duplicate_exists(
        db,
        company_name,
        id,
        &final_name,
        final_city.as_deref().unwrap_or_default(),
        final_state.as_deref().unwrap_or_default(),
        final_postal_code.as_deref().unwrap_or_default(),
        &final_country,
    )
    .await
    {
        Ok(true) => {
            return location_api_error(&headers, StatusCode::CONFLICT, "location_update_duplicate")
        }
        Ok(false) => {}
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_check_failed",
            );
        }
    }

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set name = $3,
            city = $4,
            state = $5,
            postal_code = $6,
            country = $7,
            location_type = case when $8 then $9 else location_type end,
            status = case when $10 then $11 else status end,
            status_reason = case when $12 then $13 else status_reason end,
            address = case when $14 then $15 else address end,
            original_address = case when $14 then $16 else original_address end,
            normalized_address = case when $14 then $17 else normalized_address end,
            address_validation_state = case when $14 then $18 else address_validation_state end,
            address_correction_required = case when $14 then $19 else address_correction_required end,
            address_correction_route = case when $14 then $20 else address_correction_route end,
            address_validation_errors = case when $14 then $21 else address_validation_errors end,
            timezone = case when $22 then $23 else timezone end,
            primary_contact = case when $24 then $25 else primary_contact end,
            after_hours_contact = case when $26 then $27 else after_hours_contact end,
            dispatch_instructions = case when $28 then $29 else dispatch_instructions end,
            restricted_instructions = case when $30 then $31 else restricted_instructions end,
            owner = case when $32 then $33 else owner end,
            linked_customer_ids = case when $34 then $35 else linked_customer_ids end,
            linked_carrier_ids = case when $36 then $37 else linked_carrier_ids end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&final_name)
    .bind(&final_city)
    .bind(&final_state)
    .bind(&final_postal_code)
    .bind(&final_country)
    .bind(request.location_type.is_some())
    .bind(normalize_location_type(request.location_type.as_deref()))
    .bind(request.status.is_some())
    .bind(normalize_location_status(request.status.as_deref()))
    .bind(request.status_reason.is_some())
    .bind(normalize_location_text(request.status_reason.as_deref()))
    .bind(request.address.is_some())
    .bind(address_validation.as_ref().map(|validation| validation.original_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.original_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.normalized_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.validation_state))
    .bind(address_validation.as_ref().map(|validation| validation.correction_required))
    .bind(address_validation.as_ref().and_then(|validation| validation.correction_route.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.validation_errors.clone()))
    .bind(request.timezone.is_some())
    .bind(normalize_location_text(request.timezone.as_deref()))
    .bind(request.primary_contact.is_some())
    .bind(normalize_location_text(request.primary_contact.as_deref()))
    .bind(request.after_hours_contact.is_some())
    .bind(normalize_location_text(
        request.after_hours_contact.as_deref(),
    ))
    .bind(request.dispatch_instructions.is_some())
    .bind(normalize_location_text(
        request.dispatch_instructions.as_deref(),
    ))
    .bind(request.restricted_instructions.is_some())
    .bind(normalize_location_text(
        request.restricted_instructions.as_deref(),
    ))
    .bind(request.owner.is_some())
    .bind(normalize_location_text(request.owner.as_deref()))
    .bind(request.linked_customer_ids.is_some())
    .bind(request.linked_customer_ids.clone())
    .bind(request.linked_carrier_ids.is_some())
    .bind(request.linked_carrier_ids.clone())
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_update_failed",
            )
        }
    }) else {
        return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    let restricted_instructions_reason =
        normalize_location_text(request.restricted_instructions_reason.as_deref());
    if write_location_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &changes,
        restricted_instructions_reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_update_audit_failed",
        );
    }

    let changed_fields = changes.iter().map(|change| change.field).collect();
    (
        StatusCode::OK,
        Json(LocationUpdateResponse {
            location: after,
            changed_fields,
        }),
    )
        .into_response()
}

async fn correct_location_address(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAddressCorrectionRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_location_address_correction_request(&request) {
        return location_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    let address_validation = match validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set address = $3,
            original_address = $4,
            normalized_address = $5,
            address_validation_state = $6,
            address_correction_required = $7,
            address_correction_route = $8,
            address_validation_errors = $9,
            city = $10,
            state = $11,
            postal_code = $12,
            country = $13,
            latitude = null,
            longitude = null,
            geocode_confidence = null,
            geocode_source = null,
            geocoded_at = null,
            geocode_state = 'missing',
            geocode_required = true,
            timezone_source = 'address',
            timezone_state = case when timezone is null then 'missing' else 'valid' end,
            timezone_required = timezone is null,
            timezone_override_reason = null,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&address_validation.original_address)
    .bind(&address_validation.original_address)
    .bind(&address_validation.normalized_address)
    .bind(address_validation.validation_state)
    .bind(address_validation.correction_required)
    .bind(&address_validation.correction_route)
    .bind(&address_validation.validation_errors)
    .bind(&address_validation.normalized_city)
    .bind(&address_validation.normalized_state)
    .bind(&address_validation.normalized_postal_code)
    .bind(&address_validation.normalized_country)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_address_correction_failed",
            );
        }
    }) else {
        return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_address_correction_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &address_validation,
        normalize_location_text(request.reason.as_deref()).as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_address_correction_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LocationAddressCorrectionResponse {
            location: after,
            normalized_address: address_validation.normalized_address,
            address_validation_state: address_validation.validation_state,
        }),
    )
        .into_response()
}

async fn update_location_geocode(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationGeocodeUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_GEOFENCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let mut validation = match validate_location_geocode(
        request.latitude,
        request.longitude,
        request.geocode_confidence,
        request.geocode_source.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    validation.geocoded_at = request.geocoded_at.or(validation.geocoded_at);

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set latitude = $3,
            longitude = $4,
            geocode_confidence = $5,
            geocode_source = $6,
            geocoded_at = $7,
            geocode_state = $8,
            geocode_required = $9,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(validation.latitude)
    .bind(validation.longitude)
    .bind(validation.geocode_confidence)
    .bind(&validation.geocode_source)
    .bind(validation.geocoded_at)
    .bind(validation.geocode_state)
    .bind(validation.geocode_required)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geocode_update_failed",
            );
        }
    }) else {
        return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_geocode_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &validation,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geocode_update_audit_failed",
        );
    }

    let geocode = LocationGeocodeSummary {
        latitude: validation.latitude,
        longitude: validation.longitude,
        confidence: validation.geocode_confidence,
        source: validation.geocode_source,
        geocoded_at: validation.geocoded_at,
        state: validation.geocode_state.to_string(),
        required: validation.geocode_required,
    };

    (
        StatusCode::OK,
        Json(LocationGeocodeUpdateResponse {
            location: after,
            geocode: location_geocode_response(&geocode, &user),
        }),
    )
        .into_response()
}

async fn update_location_timezone(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationTimezoneUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };
    let geocode = match fetch_location_geocode_for_company(db, id, company_name).await {
        Ok(summary) => summary,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };
    let derived =
        derive_location_timezone(geocode.latitude, geocode.longitude, before.state.as_deref());
    let validation = match validate_location_timezone(
        request.timezone.as_deref().or_else(|| {
            derived
                .as_ref()
                .and_then(|timezone| timezone.timezone.as_deref())
        }),
        derived
            .as_ref()
            .and_then(|timezone| timezone.timezone.as_deref()),
        request.timezone_override_reason.as_deref(),
    ) {
        Ok(mut validation) => {
            if request.timezone.is_none() {
                if let Some(derived) = derived {
                    validation.timezone_source = derived.timezone_source;
                    validation.timezone_state = derived.timezone_state;
                    validation.timezone_required = derived.timezone_required;
                }
            }
            validation
        }
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set timezone = $3,
            timezone_source = $4,
            timezone_state = $5,
            timezone_required = $6,
            timezone_override_reason = $7,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&validation.timezone)
    .bind(validation.timezone_source)
    .bind(validation.timezone_state)
    .bind(validation.timezone_required)
    .bind(&validation.timezone_override_reason)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_timezone_update_failed",
            );
        }
    }) else {
        return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_timezone_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &validation,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_timezone_update_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LocationTimezoneUpdateResponse {
            location: after,
            timezone: validation.timezone,
            timezone_source: validation.timezone_source.to_string(),
            timezone_state: validation.timezone_state.to_string(),
            timezone_required: validation.timezone_required,
        }),
    )
        .into_response()
}

async fn list_location_duplicate_candidates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let profile = match fetch_location_duplicate_profile(db, id, company_name).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_lookup_failed",
            );
        }
    };

    let candidates = match fetch_location_duplicate_candidates(db, id, company_name).await {
        Ok(candidates) => candidates,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_lookup_failed",
            );
        }
    };
    let mut candidates = candidates
        .iter()
        .filter_map(|candidate| location_duplicate_candidate_match(&profile, candidate))
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| right.score.cmp(&left.score));
    emit_location_metric_sample(&location_metric_sample(
        "location_duplicate_detections_total",
        candidates.len().min(i64::MAX as usize) as i64,
        "GET /api/locations/:id/duplicate-candidates",
        Some(company_name),
        "ok",
    ));

    Json(LocationDuplicateCandidateResponse { candidates }).into_response()
}

async fn review_location_duplicate_candidate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationDuplicateReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_MERGE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let Some(candidate_location_id) = request.candidate_location_id else {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "duplicate_candidate_required",
        );
    };
    if candidate_location_id == id {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "duplicate_candidate_self_reference",
        );
    }
    let Some(action) = normalize_duplicate_review_action(request.action.as_deref()) else {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "invalid_duplicate_review_action",
        );
    };
    let reason = normalize_location_text(request.reason.as_deref());

    let profile = match fetch_location_duplicate_profile(db, id, company_name).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };
    let candidate =
        match fetch_location_duplicate_profile(db, candidate_location_id, company_name).await {
            Ok(Some(profile)) => profile,
            Ok(None) => {
                return location_api_error(
                    &headers,
                    StatusCode::NOT_FOUND,
                    "duplicate_candidate_not_found",
                )
            }
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_query_failed",
                )
            }
        };
    let candidate_match = location_duplicate_candidate_match(&profile, &candidate).unwrap_or(
        LocationDuplicateCandidate {
            candidate_location_id,
            duplicate_state: "reviewed",
            score: 0,
            match_reasons: Vec::new(),
        },
    );

    let inserted = sqlx::query(
        r#"
        insert into location_duplicate_reviews (
            id,
            company_name,
            location_id,
            candidate_location_id,
            action,
            reason,
            score,
            match_reasons,
            reviewed_by,
            reviewed_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(candidate_location_id)
    .bind(action)
    .bind(&reason)
    .bind(candidate_match.score)
    .bind(&candidate_match.match_reasons)
    .bind(&user.email)
    .execute(db)
    .await;

    if inserted.is_err() {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_duplicate_review_failed",
        );
    }

    if write_location_duplicate_review_audit(
        db,
        &user,
        company_name,
        id,
        candidate_location_id,
        action,
        reason.as_deref(),
        &candidate_match,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_duplicate_review_audit_failed",
        );
    }

    Json(LocationDuplicateReviewResponse {
        location_id: id,
        candidate_location_id,
        action: action.to_string(),
        merge_performed: false,
    })
    .into_response()
}

async fn merge_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationMergeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_MERGE) {
        return response;
    }
    if !location_can_merge(&user) {
        return location_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "location_merge_admin_required",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let decision = match validate_location_merge_request(id, &request) {
        Ok(decision) => decision,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let retained = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };
    let duplicate =
        match fetch_location_for_company(db, decision.duplicate_location_id, company_name).await {
            Ok(Some(location)) => location,
            Ok(None) => {
                return location_api_error(
                    &headers,
                    StatusCode::NOT_FOUND,
                    "duplicate_location_not_found",
                )
            }
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_query_failed",
                )
            }
        };

    let impact =
        match fetch_location_merge_impact(db, company_name, id, decision.duplicate_location_id)
            .await
        {
            Ok(impact) => impact,
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_merge_impact_failed",
                );
            }
        };

    if !decision.confirm {
        if write_location_merge_audit(
            db,
            &user,
            company_name,
            &retained,
            &duplicate,
            &decision,
            &impact,
            "location_merge_preview",
            correlation_id_from_headers(&headers).as_deref(),
        )
        .await
        .is_err()
        {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_merge_audit_failed",
            );
        }
        return Json(LocationMergeResponse {
            retained_location_id: id,
            duplicate_location_id: decision.duplicate_location_id,
            merge_state: "preview",
            irreversible: false,
            impact,
        })
        .into_response();
    }

    let inserted = sqlx::query(
        r#"
        insert into location_merges (
            id,
            company_name,
            retained_location_id,
            duplicate_location_id,
            reason,
            impact,
            merged_by,
            merged_at,
            irreversible
        )
        values ($1, $2, $3, $4, $5, $6, $7, now(), true)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(decision.duplicate_location_id)
    .bind(&decision.reason)
    .bind(location_merge_impact_json(&impact))
    .bind(&user.email)
    .execute(db)
    .await;

    if inserted.is_err() {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_merge_commit_failed",
        );
    }

    if write_location_merge_audit(
        db,
        &user,
        company_name,
        &retained,
        &duplicate,
        &decision,
        &impact,
        "location_merge_committed",
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_merge_audit_failed",
        );
    }

    Json(LocationMergeResponse {
        retained_location_id: id,
        duplicate_location_id: decision.duplicate_location_id,
        merge_state: "committed",
        irreversible: true,
        impact,
    })
    .into_response()
}

async fn list_location_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let customers = match fetch_location_customer_links(db, company_name, id).await {
        Ok(customers) => customers,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_query_failed",
            )
        }
    };

    Json(LocationCustomerLinkResponse {
        location_id: id,
        customers,
    })
    .into_response()
}

async fn update_location_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationCustomerLinksUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };
    let links = match validate_location_customer_links_update(&request) {
        Ok(links) => links,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_location_customer_company_scope(db, company_name, &links).await {
        return match error {
            LocationCustomerScopeError::NotFound => location_api_error(
                &headers,
                StatusCode::NOT_FOUND,
                "location_customer_not_found",
            ),
            LocationCustomerScopeError::QueryFailed => location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customer_scope_query_failed",
            ),
        };
    }

    let before = match fetch_location_customer_links(db, company_name, id).await {
        Ok(customers) => customers,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_query_failed",
            )
        }
    };
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "transaction_failed",
            )
        }
    };
    if sqlx::query(
        "delete from location_customer_links where company_name = $1 and location_id = $2",
    )
    .bind(company_name)
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_customers_update_failed",
        );
    }
    for link in &links {
        if sqlx::query(
            r#"
            insert into location_customer_links (
                id, company_name, location_id, customer_id, relationship_type,
                active, appointment_rules, access_rules, notes, created_by, updated_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(id)
        .bind(link.customer_id)
        .bind(&link.relationship_type)
        .bind(link.active)
        .bind(&link.appointment_rules)
        .bind(&link.access_rules)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_update_failed",
            );
        }
    }
    let linked_customer_ids = links
        .iter()
        .map(|link| link.customer_id)
        .collect::<Vec<_>>();
    if sqlx::query(
        r#"
        update locations
        set linked_customer_ids = $3,
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&linked_customer_ids)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_customers_update_failed",
        );
    }
    if tx.commit().await.is_err() {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let after = match fetch_location_customer_links(db, company_name, id).await {
        Ok(customers) => customers,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_customers_query_failed",
            )
        }
    };
    let changes = location_customer_link_changes(&before, &after);
    if write_location_customers_update_audit(
        db,
        &user,
        company_name,
        &location,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_customers_audit_failed",
        );
    }

    Json(LocationCustomerLinksUpdateResponse {
        location_id: id,
        customers: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn list_location_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let carriers = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(carriers) => carriers,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_query_failed",
            )
        }
    };

    Json(LocationCarrierLinkResponse {
        location_id: id,
        carriers,
    })
    .into_response()
}

async fn update_location_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationCarrierLinksUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };
    let links = match validate_location_carrier_links_update(&request) {
        Ok(links) => links,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if let Err(error) = validate_location_carrier_company_scope(db, company_name, &links).await {
        return match error {
            LocationCarrierScopeError::NotFound => location_api_error(
                &headers,
                StatusCode::NOT_FOUND,
                "location_carrier_not_found",
            ),
            LocationCarrierScopeError::QueryFailed => location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carrier_scope_query_failed",
            ),
        };
    }

    let before = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(carriers) => carriers,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_query_failed",
            )
        }
    };
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "transaction_failed",
            )
        }
    };
    if sqlx::query(
        "delete from location_carrier_links where company_name = $1 and location_id = $2",
    )
    .bind(company_name)
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_carriers_update_failed",
        );
    }
    for link in &links {
        if sqlx::query(
            r#"
            insert into location_carrier_links (
                id, company_name, location_id, carrier_id, relationship_type,
                active, terminal_rules, yard_rules, shop_rules, notes, created_by, updated_by
            )
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(id)
        .bind(link.carrier_id)
        .bind(&link.relationship_type)
        .bind(link.active)
        .bind(&link.terminal_rules)
        .bind(&link.yard_rules)
        .bind(&link.shop_rules)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_update_failed",
            );
        }
    }
    let linked_carrier_ids = links.iter().map(|link| link.carrier_id).collect::<Vec<_>>();
    if sqlx::query(
        r#"
        update locations
        set linked_carrier_ids = $3,
            updated_at = now()
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&linked_carrier_ids)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_carriers_update_failed",
        );
    }
    if tx.commit().await.is_err() {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let after = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(carriers) => carriers,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_carriers_query_failed",
            )
        }
    };
    let changes = location_carrier_link_changes(&before, &after);
    if write_location_carriers_update_audit(
        db,
        &user,
        company_name,
        &location,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_carriers_audit_failed",
        );
    }

    Json(LocationCarrierLinksUpdateResponse {
        location_id: id,
        carriers: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn list_location_load_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LocationLoadHistoryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let load_history = match fetch_location_load_history(
        db,
        company_name,
        id,
        location_load_history_limit(query.limit),
    )
    .await
    {
        Ok(load_history) => load_history,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_load_history_query_failed",
            )
        }
    };

    Json(LocationLoadHistoryResponse {
        location_id: id,
        load_history,
    })
    .into_response()
}

async fn list_location_open_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LocationOpenLoadsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let activity = match normalize_location_open_load_activity(query.activity.as_deref()) {
        Ok(activity) => activity,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let open_loads = match fetch_location_open_loads(
        db,
        company_name,
        id,
        activity.as_deref(),
        location_open_loads_limit(query.limit),
    )
    .await
    {
        Ok(open_loads) => open_loads,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_open_loads_query_failed",
            )
        }
    };

    Json(LocationOpenLoadsResponse {
        location_id: id,
        open_loads,
    })
    .into_response()
}

async fn list_location_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }
    if !location_documents_allowed(&user) {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_documents(db, company_name, id).await {
        Ok(documents) => Json(LocationDocumentsResponse {
            location_id: id,
            documents,
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_query_failed",
        ),
    }
}

async fn update_location_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationDocumentsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }
    if !location_documents_allowed(&user) {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let links = match validate_location_documents_update(&request) {
        Ok(links) => links,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    if let Err(error) = validate_location_document_company_scope(db, company_name, &links).await {
        return match error {
            LocationDocumentScopeError::NotFound => location_api_error(
                &headers,
                StatusCode::NOT_FOUND,
                "location_document_not_found",
            ),
            LocationDocumentScopeError::QueryFailed => location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_document_scope_query_failed",
            ),
        };
    }

    let before = match fetch_location_documents(db, company_name, id).await {
        Ok(documents) => documents,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_query_failed",
            )
        }
    };

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "transaction_failed",
            )
        }
    };

    if sqlx::query(
        "delete from location_document_links where company_name = $1 and location_id = $2",
    )
    .bind(company_name)
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_update_failed",
        );
    }

    if sqlx::query(
        r#"
        update document_links
        set removed_at = now(),
            removed_by_user_id = $3,
            remove_reason = 'location_documents_replaced',
            updated_at = now()
        where company_name = $1
          and linked_record_type = 'location'
          and linked_record_id = $2
          and removed_at is null
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_update_failed",
        );
    }

    for link in &links {
        if sqlx::query(
            r#"
            insert into location_document_links (
                id, company_name, location_id, document_id, location_document_type,
                notes, linked_by_user_id
            )
            values ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(id)
        .bind(link.document_id)
        .bind(&link.location_document_type)
        .bind(link.notes.as_deref())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_update_failed",
            );
        }

        if sqlx::query(
            r#"
            insert into document_links (
                id, company_name, document_id, linked_record_type, linked_record_id,
                linked_by_user_id, reason
            )
            values ($1, $2, $3, 'location', $4, $5, $6)
            on conflict (company_name, document_id, linked_record_type, linked_record_id)
            where removed_at is null
            do update set
                reason = excluded.reason,
                updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(link.document_id)
        .bind(id)
        .bind(user.id)
        .bind(&link.location_document_type)
        .execute(&mut *tx)
        .await
        .is_err()
        {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_update_failed",
            );
        }
    }

    if tx.commit().await.is_err() {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    let after = match fetch_location_documents(db, company_name, id).await {
        Ok(documents) => documents,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_documents_query_failed",
            )
        }
    };
    let changes = location_document_link_changes(&before, &after);
    if write_location_documents_update_audit(
        db,
        &user,
        company_name,
        &location,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_documents_audit_failed",
        );
    }

    Json(LocationDocumentsUpdateResponse {
        location_id: id,
        documents: after,
        changed_fields: changes,
    })
    .into_response()
}

async fn list_location_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match sqlx::query_as::<_, LocationContactRecord>(
        r#"
        select id,
               entity_id,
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
          and entity_type = 'location'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(name) asc, id asc
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(LocationContactListResponse { contacts }).into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contacts_query_failed",
        ),
    }
}

async fn create_location_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationContactCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_location_contact_create_request(&request) {
        return location_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let contact_id = Uuid::new_v4();
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    let role = normalize_location_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_location_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| location_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive.unwrap_or(false);
    let do_not_contact = request.do_not_contact.unwrap_or(false);

    let inserted = sqlx::query_as::<_, LocationContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'location', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id,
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
    .bind(normalize_location_text(request.name.as_deref()).unwrap_or_default())
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(active)
    .bind(do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_contact_create_failed",
            );
        }
    };

    if write_location_contact_create_audit(
        db,
        &user,
        company_name,
        id,
        &contact,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_location_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<LocationContactUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_CONTACT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    if let Err(error) = validate_location_contact_update_request(&request) {
        return location_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_location_contact_update_permission(&user, &request) {
        return location_api_error(&headers, StatusCode::FORBIDDEN, error);
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let before = match fetch_location_contact_for_company(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_contact_query_failed",
            )
        }
    };

    let name_changed = request.name.is_some();
    let email_changed = request.email.is_some();
    let phone_changed = request.phone.is_some();
    let role_changed = request.role.is_some();
    let preferred_method_changed = request.preferred_communication_method.is_some();
    let active_changed = request.active.is_some();
    let do_not_contact_changed = request.do_not_contact.is_some();

    let updated = sqlx::query_as::<_, LocationContactRecord>(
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
          and entity_type = 'location'
          and entity_id = $2
          and id = $3
        returning id,
                  entity_id,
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
    .bind(normalize_location_text(request.name.as_deref()))
    .bind(email_changed)
    .bind(normalize_location_contact_email(request.email.as_deref()))
    .bind(phone_changed)
    .bind(normalize_location_contact_phone(request.phone.as_deref()))
    .bind(role_changed)
    .bind(normalize_location_contact_role(request.role.as_deref()))
    .bind(preferred_method_changed)
    .bind(normalize_location_contact_method(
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
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_contact_update_failed",
            )
        }
    }) else {
        return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    let changes = location_contact_record_changes(&before, &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_contact_update_no_changes",
        );
    }

    if write_location_contact_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contact_update_audit_failed",
        );
    }

    let changed_fields = changes
        .into_iter()
        .map(|change| change.field.to_string())
        .collect::<Vec<_>>();

    Json(LocationContactUpdateResponse {
        contact: after,
        changed_fields,
    })
    .into_response()
}

async fn get_location_hours(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_HOURS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_hours_for_company(db, company_name, id).await {
        Ok(Some(row)) => Json(LocationHoursResponse {
            hours: Some(location_hours_record_from_row(row)),
            setup_blockers: Vec::new(),
        })
        .into_response(),
        Ok(None) => Json(LocationHoursResponse {
            hours: None,
            setup_blockers: vec!["missing_location_hours"],
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_hours_query_failed",
        ),
    }
}

async fn update_location_hours(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationHoursUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_HOURS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match validate_location_hours_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let before = match fetch_location_hours_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_hours_record_from_row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_hours_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_hours_project_update(existing, &normalized);
        if location_hours_record_changes(Some(existing), &projected).is_empty() {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_hours_update_no_changes",
            );
        }
    }

    let hours_id = before
        .as_ref()
        .map(|hours| hours.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationHoursRow>(
        r#"
        insert into location_hours (
            id,
            company_name,
            location_id,
            timezone,
            standard_business_hours,
            shipping_hours,
            receiving_hours,
            appointment_hours,
            guard_shack_hours,
            lunch_windows,
            weekends,
            holidays,
            blackout_dates,
            temporary_closures
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
        on conflict (company_name, location_id) do update
        set timezone = coalesce(excluded.timezone, location_hours.timezone),
            standard_business_hours = case when $15 then excluded.standard_business_hours else location_hours.standard_business_hours end,
            shipping_hours = case when $16 then excluded.shipping_hours else location_hours.shipping_hours end,
            receiving_hours = case when $17 then excluded.receiving_hours else location_hours.receiving_hours end,
            appointment_hours = case when $18 then excluded.appointment_hours else location_hours.appointment_hours end,
            guard_shack_hours = case when $19 then excluded.guard_shack_hours else location_hours.guard_shack_hours end,
            lunch_windows = case when $20 then excluded.lunch_windows else location_hours.lunch_windows end,
            weekends = case when $21 then excluded.weekends else location_hours.weekends end,
            holidays = case when $22 then excluded.holidays else location_hours.holidays end,
            blackout_dates = case when $23 then excluded.blackout_dates else location_hours.blackout_dates end,
            temporary_closures = case when $24 then excluded.temporary_closures else location_hours.temporary_closures end,
            updated_at = now()
        returning id,
                  location_id,
                  timezone,
                  standard_business_hours,
                  shipping_hours,
                  receiving_hours,
                  appointment_hours,
                  guard_shack_hours,
                  lunch_windows,
                  weekends,
                  holidays,
                  blackout_dates,
                  temporary_closures,
                  created_at,
                  updated_at
        "#,
    )
    .bind(hours_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.timezone)
    .bind(
        normalized
            .standard_business_hours
            .as_deref()
            .unwrap_or("{}"),
    )
    .bind(normalized.shipping_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.receiving_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.appointment_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.guard_shack_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.lunch_windows.as_deref().unwrap_or("[]"))
    .bind(normalized.weekends.as_deref().unwrap_or("{}"))
    .bind(normalized.holidays.as_deref().unwrap_or("[]"))
    .bind(normalized.blackout_dates.as_deref().unwrap_or("[]"))
    .bind(normalized.temporary_closures.as_deref().unwrap_or("[]"))
    .bind(normalized.standard_business_hours.is_some())
    .bind(normalized.shipping_hours.is_some())
    .bind(normalized.receiving_hours.is_some())
    .bind(normalized.appointment_hours.is_some())
    .bind(normalized.guard_shack_hours.is_some())
    .bind(normalized.lunch_windows.is_some())
    .bind(normalized.weekends.is_some())
    .bind(normalized.holidays.is_some())
    .bind(normalized.blackout_dates.is_some())
    .bind(normalized.temporary_closures.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_hours_record_from_row(row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_hours_update_failed",
            )
        }
    };

    let changes = location_hours_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_hours_update_no_changes",
        );
    }

    if write_location_hours_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_hours_update_audit_failed",
        );
    }

    Json(LocationHoursUpdateResponse {
        hours: after,
        setup_blockers: Vec::new(),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_calendar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_HOURS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_calendar_for_company(db, company_name, id).await {
        Ok(Some(row)) => Json(LocationCalendarResponse {
            calendar: Some(location_calendar_record_from_row(row)),
            setup_blockers: Vec::new(),
            linked_workflows: location_calendar_linked_workflows(),
        })
        .into_response(),
        Ok(None) => Json(LocationCalendarResponse {
            calendar: None,
            setup_blockers: vec!["missing_location_calendar"],
            linked_workflows: location_calendar_linked_workflows(),
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_calendar_query_failed",
        ),
    }
}

async fn update_location_calendar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationCalendarUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_HOURS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match validate_location_calendar_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let before = match fetch_location_calendar_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_calendar_record_from_row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_calendar_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_calendar_project_update(existing, &normalized);
        if location_calendar_record_changes(Some(existing), &projected).is_empty() {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_calendar_update_no_changes",
            );
        }
    }

    let calendar_id = before
        .as_ref()
        .map(|calendar| calendar.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationCalendarRow>(
        r#"
        insert into location_calendars (
            id,
            company_name,
            location_id,
            timezone,
            holidays,
            temporary_closures,
            blackout_dates,
            special_operating_windows
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, location_id) do update
        set timezone = coalesce(excluded.timezone, location_calendars.timezone),
            holidays = case when $9 then excluded.holidays else location_calendars.holidays end,
            temporary_closures = case when $10 then excluded.temporary_closures else location_calendars.temporary_closures end,
            blackout_dates = case when $11 then excluded.blackout_dates else location_calendars.blackout_dates end,
            special_operating_windows = case when $12 then excluded.special_operating_windows else location_calendars.special_operating_windows end,
            updated_at = now()
        returning id,
                  location_id,
                  timezone,
                  holidays,
                  temporary_closures,
                  blackout_dates,
                  special_operating_windows,
                  created_at,
                  updated_at
        "#,
    )
    .bind(calendar_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.timezone)
    .bind(normalized.holidays.as_deref().unwrap_or("[]"))
    .bind(normalized.temporary_closures.as_deref().unwrap_or("[]"))
    .bind(normalized.blackout_dates.as_deref().unwrap_or("[]"))
    .bind(
        normalized
            .special_operating_windows
            .as_deref()
            .unwrap_or("[]"),
    )
    .bind(normalized.holidays.is_some())
    .bind(normalized.temporary_closures.is_some())
    .bind(normalized.blackout_dates.is_some())
    .bind(normalized.special_operating_windows.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_calendar_record_from_row(row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_calendar_update_failed",
            )
        }
    };

    let changes = location_calendar_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_calendar_update_no_changes",
        );
    }

    if write_location_calendar_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_calendar_update_audit_failed",
        );
    }

    Json(LocationCalendarUpdateResponse {
        calendar: after,
        setup_blockers: Vec::new(),
        linked_workflows: location_calendar_linked_workflows(),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_appointment_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_APPOINTMENT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_appointment_rules_for_company(db, company_name, id).await {
        Ok(Some(row)) => {
            let rules = location_appointment_rules_record_from_row(row);
            Json(LocationAppointmentRulesResponse {
                setup_blockers: location_appointment_rule_setup_blockers(Some(&rules)),
                appointment_rules: Some(location_appointment_rules_response_record(&rules, &user)),
            })
            .into_response()
        }
        Ok(None) => Json(LocationAppointmentRulesResponse {
            appointment_rules: None,
            setup_blockers: vec!["missing_location_appointment_rules"],
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_appointment_rules_query_failed",
        ),
    }
}

async fn update_location_appointment_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAppointmentRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_APPOINTMENT) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match validate_location_appointment_rules_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };
    if normalized.credentials_reference.is_some()
        && !location_appointment_credentials_allowed(&user)
    {
        return location_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "location_appointment_credentials_forbidden",
        );
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    if let Some(contact_id) = normalized.appointment_contact_id {
        match fetch_location_contact_for_company(db, company_name, id, contact_id).await {
            Ok(Some(_)) => {}
            Ok(None) => {
                return location_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "linked_appointment_contact_not_found",
                )
            }
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_appointment_contact_lookup_failed",
                )
            }
        }
    }

    let before = match fetch_location_appointment_rules_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_appointment_rules_record_from_row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_appointment_rules_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_appointment_rules_project_update(existing, &normalized);
        if location_appointment_rules_record_changes(Some(existing), &projected).is_empty() {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_appointment_rules_update_no_changes",
            );
        }
    }

    let rule_id = before
        .as_ref()
        .map(|rules| rules.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationAppointmentRulesRow>(
        r#"
        insert into location_appointment_rules (
            id,
            company_name,
            location_id,
            appointment_required,
            fcfs_allowed,
            appointment_method,
            scheduling_lead_time_hours,
            reschedule_rules,
            late_arrival_rules,
            cutoff_times,
            check_in_requirements,
            confirmation_number_required,
            appointment_contact_id,
            appointment_contact,
            scheduling_portal_url,
            credentials_reference
        )
        values ($1, $2, $3, coalesce($4, false), coalesce($5, false), $6, $7, $8, $9, $10, $11, coalesce($12, false), $13, $14, $15, $16)
        on conflict (company_name, location_id) do update
        set appointment_required = case when $17 then excluded.appointment_required else location_appointment_rules.appointment_required end,
            fcfs_allowed = case when $18 then excluded.fcfs_allowed else location_appointment_rules.fcfs_allowed end,
            appointment_method = case when $19 then excluded.appointment_method else location_appointment_rules.appointment_method end,
            scheduling_lead_time_hours = case when $20 then excluded.scheduling_lead_time_hours else location_appointment_rules.scheduling_lead_time_hours end,
            reschedule_rules = case when $21 then excluded.reschedule_rules else location_appointment_rules.reschedule_rules end,
            late_arrival_rules = case when $22 then excluded.late_arrival_rules else location_appointment_rules.late_arrival_rules end,
            cutoff_times = case when $23 then excluded.cutoff_times else location_appointment_rules.cutoff_times end,
            check_in_requirements = case when $24 then excluded.check_in_requirements else location_appointment_rules.check_in_requirements end,
            confirmation_number_required = case when $25 then excluded.confirmation_number_required else location_appointment_rules.confirmation_number_required end,
            appointment_contact_id = case when $26 then excluded.appointment_contact_id else location_appointment_rules.appointment_contact_id end,
            appointment_contact = case when $27 then excluded.appointment_contact else location_appointment_rules.appointment_contact end,
            scheduling_portal_url = case when $28 then excluded.scheduling_portal_url else location_appointment_rules.scheduling_portal_url end,
            credentials_reference = case when $29 then excluded.credentials_reference else location_appointment_rules.credentials_reference end,
            updated_at = now()
        returning id,
                  location_id,
                  appointment_required,
                  fcfs_allowed,
                  appointment_method,
                  scheduling_lead_time_hours,
                  reschedule_rules,
                  late_arrival_rules,
                  cutoff_times,
                  check_in_requirements,
                  confirmation_number_required,
                  appointment_contact_id,
                  appointment_contact,
                  scheduling_portal_url,
                  credentials_reference,
                  created_at,
                  updated_at
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(id)
    .bind(normalized.appointment_required)
    .bind(normalized.fcfs_allowed)
    .bind(&normalized.appointment_method)
    .bind(normalized.scheduling_lead_time_hours)
    .bind(normalized.reschedule_rules.as_deref().unwrap_or("{}"))
    .bind(normalized.late_arrival_rules.as_deref().unwrap_or("{}"))
    .bind(normalized.cutoff_times.as_deref().unwrap_or("{}"))
    .bind(normalized.check_in_requirements.as_deref().unwrap_or("{}"))
    .bind(normalized.confirmation_number_required)
    .bind(normalized.appointment_contact_id)
    .bind(&normalized.appointment_contact)
    .bind(&normalized.scheduling_portal_url)
    .bind(&normalized.credentials_reference)
    .bind(normalized.appointment_required.is_some())
    .bind(normalized.fcfs_allowed.is_some())
    .bind(normalized.appointment_method.is_some())
    .bind(normalized.scheduling_lead_time_hours.is_some())
    .bind(normalized.reschedule_rules.is_some())
    .bind(normalized.late_arrival_rules.is_some())
    .bind(normalized.cutoff_times.is_some())
    .bind(normalized.check_in_requirements.is_some())
    .bind(normalized.confirmation_number_required.is_some())
    .bind(normalized.appointment_contact_id.is_some())
    .bind(normalized.appointment_contact.is_some())
    .bind(normalized.scheduling_portal_url.is_some())
    .bind(normalized.credentials_reference.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_appointment_rules_record_from_row(row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_appointment_rules_update_failed",
            )
        }
    };

    let changes = location_appointment_rules_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_appointment_rules_update_no_changes",
        );
    }

    if write_location_appointment_rules_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_appointment_rules_update_audit_failed",
        );
    }

    Json(LocationAppointmentRulesUpdateResponse {
        setup_blockers: location_appointment_rule_setup_blockers(Some(&after)),
        appointment_rules: location_appointment_rules_response_record(&after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_access_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ACCESS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_access_rules_for_company(db, company_name, id).await {
        Ok(Some(row)) => {
            let rules = location_access_rules_record_from_row(row);
            Json(LocationAccessRulesResponse {
                setup_blockers: location_access_rule_setup_blockers(Some(&rules)),
                access_rules: Some(rules),
            })
            .into_response()
        }
        Ok(None) => Json(LocationAccessRulesResponse {
            access_rules: None,
            setup_blockers: vec!["missing_location_access_rules"],
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_access_rules_query_failed",
        ),
    }
}

async fn update_location_access_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAccessRulesUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ACCESS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match validate_location_access_rules_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let before = match fetch_location_access_rules_for_company(db, company_name, id).await {
        Ok(row) => row.map(location_access_rules_record_from_row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_access_rules_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_access_rules_project_update(existing, &normalized);
        if location_access_rules_record_changes(Some(existing), &projected).is_empty() {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_access_rules_update_no_changes",
            );
        }
    }

    let rule_id = before
        .as_ref()
        .map(|rules| rules.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationAccessRulesRow>(
        r#"
        insert into location_access_rules (
            id,
            company_name,
            location_id,
            dock_count,
            dock_hours,
            trailer_drop_allowed,
            overnight_parking_allowed,
            driver_restroom_available,
            lumper_required,
            scale_on_site,
            pallet_exchange_required,
            load_locks_required,
            straps_required,
            ppe_required,
            ppe_requirements,
            truck_route_notes,
            hazmat_restrictions,
            reefer_plugin_available,
            reefer_plugin_instructions
        )
        values ($1, $2, $3, $4, coalesce($5, '{}'), coalesce($6, false), coalesce($7, false), coalesce($8, false), coalesce($9, false), coalesce($10, false), coalesce($11, false), coalesce($12, false), coalesce($13, false), coalesce($14, false), $15, $16, $17, coalesce($18, false), $19)
        on conflict (company_name, location_id) do update
        set dock_count = case when $20 then excluded.dock_count else location_access_rules.dock_count end,
            dock_hours = case when $21 then excluded.dock_hours else location_access_rules.dock_hours end,
            trailer_drop_allowed = case when $22 then excluded.trailer_drop_allowed else location_access_rules.trailer_drop_allowed end,
            overnight_parking_allowed = case when $23 then excluded.overnight_parking_allowed else location_access_rules.overnight_parking_allowed end,
            driver_restroom_available = case when $24 then excluded.driver_restroom_available else location_access_rules.driver_restroom_available end,
            lumper_required = case when $25 then excluded.lumper_required else location_access_rules.lumper_required end,
            scale_on_site = case when $26 then excluded.scale_on_site else location_access_rules.scale_on_site end,
            pallet_exchange_required = case when $27 then excluded.pallet_exchange_required else location_access_rules.pallet_exchange_required end,
            load_locks_required = case when $28 then excluded.load_locks_required else location_access_rules.load_locks_required end,
            straps_required = case when $29 then excluded.straps_required else location_access_rules.straps_required end,
            ppe_required = case when $30 then excluded.ppe_required else location_access_rules.ppe_required end,
            ppe_requirements = case when $31 then excluded.ppe_requirements else location_access_rules.ppe_requirements end,
            truck_route_notes = case when $32 then excluded.truck_route_notes else location_access_rules.truck_route_notes end,
            hazmat_restrictions = case when $33 then excluded.hazmat_restrictions else location_access_rules.hazmat_restrictions end,
            reefer_plugin_available = case when $34 then excluded.reefer_plugin_available else location_access_rules.reefer_plugin_available end,
            reefer_plugin_instructions = case when $35 then excluded.reefer_plugin_instructions else location_access_rules.reefer_plugin_instructions end,
            updated_at = now()
        returning id,
                  location_id,
                  dock_count,
                  dock_hours,
                  trailer_drop_allowed,
                  overnight_parking_allowed,
                  driver_restroom_available,
                  lumper_required,
                  scale_on_site,
                  pallet_exchange_required,
                  load_locks_required,
                  straps_required,
                  ppe_required,
                  ppe_requirements,
                  truck_route_notes,
                  hazmat_restrictions,
                  reefer_plugin_available,
                  reefer_plugin_instructions,
                  created_at,
                  updated_at
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(id)
    .bind(normalized.dock_count)
    .bind(normalized.dock_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.trailer_drop_allowed)
    .bind(normalized.overnight_parking_allowed)
    .bind(normalized.driver_restroom_available)
    .bind(normalized.lumper_required)
    .bind(normalized.scale_on_site)
    .bind(normalized.pallet_exchange_required)
    .bind(normalized.load_locks_required)
    .bind(normalized.straps_required)
    .bind(normalized.ppe_required)
    .bind(&normalized.ppe_requirements)
    .bind(&normalized.truck_route_notes)
    .bind(&normalized.hazmat_restrictions)
    .bind(normalized.reefer_plugin_available)
    .bind(&normalized.reefer_plugin_instructions)
    .bind(normalized.dock_count.is_some())
    .bind(normalized.dock_hours.is_some())
    .bind(normalized.trailer_drop_allowed.is_some())
    .bind(normalized.overnight_parking_allowed.is_some())
    .bind(normalized.driver_restroom_available.is_some())
    .bind(normalized.lumper_required.is_some())
    .bind(normalized.scale_on_site.is_some())
    .bind(normalized.pallet_exchange_required.is_some())
    .bind(normalized.load_locks_required.is_some())
    .bind(normalized.straps_required.is_some())
    .bind(normalized.ppe_required.is_some())
    .bind(normalized.ppe_requirements.is_some())
    .bind(normalized.truck_route_notes.is_some())
    .bind(normalized.hazmat_restrictions.is_some())
    .bind(normalized.reefer_plugin_available.is_some())
    .bind(normalized.reefer_plugin_instructions.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_access_rules_record_from_row(row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_access_rules_update_failed",
            )
        }
    };

    let changes = location_access_rules_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_access_rules_update_no_changes",
        );
    }

    if write_location_access_rules_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_access_rules_update_audit_failed",
        );
    }

    Json(LocationAccessRulesUpdateResponse {
        setup_blockers: location_access_rule_setup_blockers(Some(&after)),
        access_rules: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_geofence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_GEOFENCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_geofence_for_company(db, company_name, id).await {
        Ok(Some(geofence)) => Json(LocationGeofenceResponse { geofence }).into_response(),
        Ok(None) => location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geofence_query_failed",
        ),
    }
}

async fn update_location_geofence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationGeofenceUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_GEOFENCE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match validate_location_geofence_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_geofence_for_company(db, company_name, id).await {
        Ok(Some(geofence)) => geofence,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geofence_query_failed",
            )
        }
    };

    let projected = location_geofence_project_update(&before, &normalized);
    if let Err(error) = validate_projected_location_geofence(&projected) {
        return location_api_error(&headers, StatusCode::BAD_REQUEST, error);
    }
    if location_geofence_record_changes(&before, &projected).is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_geofence_update_no_changes",
        );
    }

    let updated = sqlx::query_as::<_, LocationGeofenceRecord>(
        r#"
        update locations
        set latitude = case when $3 then $4 else latitude end,
            longitude = case when $5 then $6 else longitude end,
            geofence_radius_meters = case when $7 then $8 else geofence_radius_meters end,
            geofence_confidence = case when $9 then $10 else geofence_confidence end,
            geofence_enabled = case when $11 then $12 else geofence_enabled end,
            geofence_source = case when $13 then $14 else geofence_source end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id as location_id,
                  latitude as center_latitude,
                  longitude as center_longitude,
                  geofence_radius_meters as radius_meters,
                  geofence_confidence as confidence,
                  coalesce(geofence_enabled, false) as enabled,
                  geofence_source as source,
                  updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(normalized.center_latitude.is_some())
    .bind(normalized.center_latitude)
    .bind(normalized.center_longitude.is_some())
    .bind(normalized.center_longitude)
    .bind(normalized.radius_meters.is_some())
    .bind(normalized.radius_meters)
    .bind(normalized.confidence.is_some())
    .bind(normalized.confidence)
    .bind(normalized.enabled.is_some())
    .bind(normalized.enabled)
    .bind(normalized.source.is_some())
    .bind(&normalized.source)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(geofence) => geofence,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geofence_update_failed",
            )
        }
    }) else {
        return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found");
    };

    let changes = location_geofence_record_changes(&before, &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_geofence_update_no_changes",
        );
    }

    if write_location_geofence_update_audit(
        db,
        &user,
        company_name,
        id,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geofence_update_audit_failed",
        );
    }

    Json(LocationGeofenceUpdateResponse {
        geofence: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_restricted_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_RESTRICTED_INSTRUCTIONS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_restricted_instructions_for_company(db, company_name, id).await {
        Ok(Some(row)) => {
            let record = location_restricted_instructions_record_from_row(row);
            Json(LocationRestrictedInstructionsResponse {
                restricted_instructions: Some(location_restricted_instructions_response_record(
                    &record, &user,
                )),
            })
            .into_response()
        }
        Ok(None) => Json(LocationRestrictedInstructionsResponse {
            restricted_instructions: None,
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_restricted_instructions_query_failed",
        ),
    }
}

async fn update_location_restricted_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationRestrictedInstructionsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_RESTRICTED_INSTRUCTIONS) {
        return response;
    }
    if !location_restricted_instructions_allowed(&user) {
        return location_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "location_restricted_instructions_forbidden",
        );
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match validate_location_restricted_instructions_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let before =
        match fetch_location_restricted_instructions_for_company(db, company_name, id).await {
            Ok(row) => row.map(location_restricted_instructions_record_from_row),
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_restricted_instructions_query_failed",
                )
            }
        };

    if let Some(existing) = &before {
        let projected = location_restricted_instructions_project_update(existing, &normalized);
        if location_restricted_instructions_record_changes(Some(existing), &projected).is_empty() {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_restricted_instructions_update_no_changes",
            );
        }
    }

    let rule_id = before
        .as_ref()
        .map(|record| record.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationRestrictedInstructionsRow>(
        r#"
        insert into location_restricted_instructions (
            id,
            company_name,
            location_id,
            gate_code,
            security_instructions,
            restricted_routing_notes,
            sensitive_facility_instructions,
            last_update_reason
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        on conflict (company_name, location_id) do update
        set gate_code = case when $9 then excluded.gate_code else location_restricted_instructions.gate_code end,
            security_instructions = case when $10 then excluded.security_instructions else location_restricted_instructions.security_instructions end,
            restricted_routing_notes = case when $11 then excluded.restricted_routing_notes else location_restricted_instructions.restricted_routing_notes end,
            sensitive_facility_instructions = case when $12 then excluded.sensitive_facility_instructions else location_restricted_instructions.sensitive_facility_instructions end,
            last_update_reason = excluded.last_update_reason,
            updated_at = now()
        returning id,
                  location_id,
                  gate_code,
                  security_instructions,
                  restricted_routing_notes,
                  sensitive_facility_instructions,
                  last_update_reason,
                  created_at,
                  updated_at
        "#,
    )
    .bind(rule_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.gate_code)
    .bind(&normalized.security_instructions)
    .bind(&normalized.restricted_routing_notes)
    .bind(&normalized.sensitive_facility_instructions)
    .bind(&normalized.reason)
    .bind(normalized.gate_code.is_some())
    .bind(normalized.security_instructions.is_some())
    .bind(normalized.restricted_routing_notes.is_some())
    .bind(normalized.sensitive_facility_instructions.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => location_restricted_instructions_record_from_row(row),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_restricted_instructions_update_failed",
            )
        }
    };

    let changes = location_restricted_instructions_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_restricted_instructions_update_no_changes",
        );
    }

    if write_location_restricted_instructions_update_audit(
        db,
        &user,
        company_name,
        id,
        before.as_ref(),
        &after,
        &changes,
        &normalized.reason,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_restricted_instructions_update_audit_failed",
        );
    }

    Json(LocationRestrictedInstructionsUpdateResponse {
        restricted_instructions: location_restricted_instructions_response_record(&after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_RESTRICTED_INSTRUCTIONS) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    match fetch_location_instructions_for_company(db, company_name, id).await {
        Ok(Some(row)) => Json(LocationInstructionsResponse {
            instructions: Some(location_instructions_response_record(&row, &user)),
        })
        .into_response(),
        Ok(None) => Json(LocationInstructionsResponse { instructions: None }).into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_instructions_query_failed",
        ),
    }
}

async fn update_location_instructions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationInstructionsUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_RESTRICTED_INSTRUCTIONS) {
        return response;
    }
    if request.restricted_instructions.is_some() && !location_restricted_instructions_allowed(&user)
    {
        return location_api_error(
            &headers,
            StatusCode::FORBIDDEN,
            "location_restricted_instructions_forbidden",
        );
    }

    let normalized = match validate_location_instructions_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let before = match fetch_location_instructions_for_company(db, company_name, id).await {
        Ok(row) => row,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_instructions_query_failed",
            )
        }
    };

    if let Some(existing) = &before {
        let projected = location_instructions_project_update(existing, &normalized);
        if location_instructions_record_changes(Some(existing), &projected).is_empty() {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_instructions_update_no_changes",
            );
        }
    }

    let instruction_id = before
        .as_ref()
        .map(|record| record.id)
        .unwrap_or_else(Uuid::new_v4);
    let updated = sqlx::query_as::<_, LocationInstructionsRow>(
        r#"
        insert into location_instructions (
            id,
            company_name,
            location_id,
            internal_dispatch_instructions,
            driver_facing_instructions,
            restricted_instructions,
            link_to_loads,
            link_to_new_load,
            last_update_reason,
            updated_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, coalesce($7, true), coalesce($8, true), $9, $10)
        on conflict (company_name, location_id) do update
        set internal_dispatch_instructions = case when $11 then excluded.internal_dispatch_instructions else location_instructions.internal_dispatch_instructions end,
            driver_facing_instructions = case when $12 then excluded.driver_facing_instructions else location_instructions.driver_facing_instructions end,
            restricted_instructions = case when $13 then excluded.restricted_instructions else location_instructions.restricted_instructions end,
            link_to_loads = case when $14 then excluded.link_to_loads else location_instructions.link_to_loads end,
            link_to_new_load = case when $15 then excluded.link_to_new_load else location_instructions.link_to_new_load end,
            last_update_reason = excluded.last_update_reason,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_at = now()
        returning id,
                  location_id,
                  internal_dispatch_instructions,
                  driver_facing_instructions,
                  restricted_instructions,
                  link_to_loads,
                  link_to_new_load,
                  last_update_reason,
                  created_at,
                  updated_at
        "#,
    )
    .bind(instruction_id)
    .bind(company_name)
    .bind(id)
    .bind(&normalized.internal_dispatch_instructions)
    .bind(&normalized.driver_facing_instructions)
    .bind(&normalized.restricted_instructions)
    .bind(normalized.link_to_loads)
    .bind(normalized.link_to_new_load)
    .bind(normalized.reason.as_deref())
    .bind(user.id)
    .bind(normalized.internal_dispatch_instructions.is_some())
    .bind(normalized.driver_facing_instructions.is_some())
    .bind(normalized.restricted_instructions.is_some())
    .bind(normalized.link_to_loads.is_some())
    .bind(normalized.link_to_new_load.is_some())
    .fetch_one(db)
    .await;

    let after = match updated {
        Ok(row) => row,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_instructions_update_failed",
            )
        }
    };
    let changes = location_instructions_record_changes(before.as_ref(), &after);
    if changes.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_instructions_update_no_changes",
        );
    }

    if write_location_instructions_update_audit(
        db,
        &user,
        company_name,
        &location,
        before.as_ref(),
        &after,
        &changes,
        normalized.reason.as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_instructions_audit_failed",
        );
    }

    Json(LocationInstructionsUpdateResponse {
        instructions: location_instructions_response_record(&after, &user),
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn get_location_risk_flags(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_risk_flag_inputs(db, company_name, id).await {
        Ok(Some((location_name, inputs))) => {
            let risk_flags = location_risk_flags_from_inputs(id, &inputs);
            Json(LocationRiskFlagsResponse {
                location_id: id,
                location_name,
                risk_score: location_risk_score(&risk_flags),
                detention_risk: location_detention_risk_label(&inputs),
                table_route: "/locations".to_string(),
                inspector_route: format!("/locations/{id}"),
                risk_flags,
            })
            .into_response()
        }
        Ok(None) => location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_risk_flags_query_failed",
        ),
    }
}

async fn get_location_data_quality(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_data_quality_inputs(db, company_name, id).await {
        Ok(Some((location_name, inputs))) => {
            let issues = location_data_quality_issues_from_inputs(id, &inputs);
            emit_location_metric_sample(&location_metric_sample(
                "location_data_quality_issues_total",
                issues.len().min(i64::MAX as usize) as i64,
                "GET /api/locations/:id/data-quality",
                Some(company_name),
                "ok",
            ));
            Json(LocationDataQualityResponse {
                location_id: id,
                location_name,
                issue_count: issues.len(),
                issues,
            })
            .into_response()
        }
        Ok(None) => location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_data_quality_query_failed",
        ),
    }
}

async fn get_location_block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ARCHIVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    match fetch_location_block(db, company_name, id).await {
        Ok(block) => {
            let blocks_new_operational_use =
                location_blocks_new_operational_use(location.status.as_deref(), block.is_some());
            emit_location_metric_sample(&location_metric_sample(
                "location_blocked_locations_total",
                i64::from(blocks_new_operational_use),
                "GET /api/locations/:id/block",
                Some(company_name),
                "ok",
            ));
            Json(LocationBlockResponse {
                location_id: id,
                blocks_new_operational_use,
                block,
            })
            .into_response()
        }
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_block_query_failed",
        ),
    }
}

async fn post_location_block(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationBlockRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ARCHIVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match validate_location_block_request(&request) {
        Ok(values) => values,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let block = match block_location(db, company_name, id, &values).await {
        Ok(block) => block,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_block_update_failed",
            )
        }
    };

    let after = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    if write_location_block_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &block,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_block_audit_failed",
        );
    }

    Json(LocationBlockUpdateResponse {
        location_id: id,
        block,
        blocks_new_operational_use: location_blocks_new_operational_use(
            after.status.as_deref(),
            true,
        ),
        changed_fields: vec!["status", "status_reason", "owner", "block_state"],
    })
    .into_response()
}

async fn post_location_block_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationBlockRestoreRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ARCHIVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match validate_location_block_restore_request(&request) {
        Ok(values) => values,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let active_block = match fetch_location_block(db, company_name, id).await {
        Ok(Some(block)) => block,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "location_block_not_active",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_block_query_failed",
            )
        }
    };

    let block = match restore_location_block(db, company_name, id, active_block.id, &values).await {
        Ok(block) => block,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_block_restore_failed",
            )
        }
    };

    let after = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    if write_location_block_restore_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &block,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_block_restore_audit_failed",
        );
    }

    let restored_status = after
        .status
        .unwrap_or_else(|| values.restore_status.clone());
    Json(LocationBlockRestoreResponse {
        location_id: id,
        block,
        blocks_new_operational_use: location_blocks_new_operational_use(
            Some(restored_status.as_str()),
            false,
        ),
        restored_status,
        changed_fields: vec!["status", "status_reason", "block_state", "restore_reason"],
    })
    .into_response()
}

async fn get_location_needs_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    match fetch_location_needs_review(db, company_name, id).await {
        Ok(review) => Json(LocationNeedsReviewResponse {
            location_id: location.id,
            review,
            task_route: location_needs_review_task_route(id),
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_needs_review_query_failed",
        ),
    }
}

async fn post_location_needs_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationNeedsReviewRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match validate_location_needs_review_request(&request) {
        Ok(values) => values,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let review = match mark_location_needs_review(db, company_name, id, &values).await {
        Ok(review) => review,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_needs_review_update_failed",
            )
        }
    };

    let after = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let task_route = location_needs_review_task_route(id);
    if write_location_needs_review_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &review,
        &task_route,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_needs_review_audit_failed",
        );
    }

    Json(LocationNeedsReviewUpdateResponse {
        location_id: id,
        review,
        task_route,
        changed_fields: vec!["status", "status_reason", "owner", "review_state"],
    })
    .into_response()
}

async fn post_location_needs_review_complete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationNeedsReviewCompleteRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match validate_location_needs_review_complete_request(&request) {
        Ok(values) => values,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let Some(active_review) = (match fetch_location_needs_review(db, company_name, id).await {
        Ok(review) => review,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_needs_review_query_failed",
            )
        }
    }) else {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_needs_review_not_active",
        );
    };

    let review =
        match complete_location_needs_review(db, company_name, id, active_review.id, &values).await
        {
            Ok(review) => review,
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_needs_review_complete_failed",
                )
            }
        };

    let after = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    if write_location_needs_review_complete_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &review,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_needs_review_complete_audit_failed",
        );
    }

    let restored_status = after
        .status
        .clone()
        .unwrap_or_else(|| values.restore_status.clone());
    Json(LocationNeedsReviewCompleteResponse {
        location_id: id,
        review,
        restored_status,
        changed_fields: vec![
            "status",
            "status_reason",
            "review_state",
            "completion_reason",
            "next_review_date",
        ],
    })
    .into_response()
}

async fn get_location_archive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ARCHIVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    match fetch_location_archive(db, company_name, id).await {
        Ok(archive) => Json(LocationArchiveResponse {
            location_id: id,
            blocks_new_operational_use: location_blocks_new_operational_use(
                location.status.as_deref(),
                archive.is_some(),
            ),
            archive,
        })
        .into_response(),
        Err(_) => location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_archive_query_failed",
        ),
    }
}

async fn post_location_archive(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationArchiveRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ARCHIVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match validate_location_archive_request(&request) {
        Ok(values) => values,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let archive = match archive_location(db, company_name, id, &values).await {
        Ok(archive) => archive,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_archive_update_failed",
            )
        }
    };

    let after = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    if write_location_archive_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &archive,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_archive_audit_failed",
        );
    }

    Json(LocationArchiveUpdateResponse {
        location_id: id,
        archive,
        blocks_new_operational_use: true,
        changed_fields: vec!["status", "status_reason", "owner", "archive_state"],
    })
    .into_response()
}

async fn post_location_archive_restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationArchiveRestoreRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_ARCHIVE) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let values = match validate_location_archive_restore_request(&request) {
        Ok(values) => values,
        Err(error) => return location_api_error(&headers, StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let Some(active_archive) = (match fetch_location_archive(db, company_name, id).await {
        Ok(archive) => archive,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_archive_query_failed",
            )
        }
    }) else {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_archive_not_active",
        );
    };

    let archive =
        match restore_location_archive(db, company_name, id, active_archive.id, &values).await {
            Ok(archive) => archive,
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_archive_restore_failed",
                )
            }
        };

    let after = match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(location)) => location,
        Ok(None) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    if write_location_archive_restore_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &archive,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_archive_restore_audit_failed",
        );
    }

    let restored_status = after
        .status
        .clone()
        .unwrap_or_else(|| values.restore_status.clone());
    Json(LocationArchiveRestoreResponse {
        location_id: id,
        archive,
        restored_status: restored_status.clone(),
        blocks_new_operational_use: location_blocks_new_operational_use(
            Some(restored_status.as_str()),
            false,
        ),
        changed_fields: vec!["status", "status_reason", "archive_state", "restore_reason"],
    })
    .into_response()
}

async fn list_location_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(query): Query<LocationTaskListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let include_closed = query.include_closed.unwrap_or(false);
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let tasks = match fetch_location_tasks(db, company_name, id, limit, include_closed).await {
        Ok(tasks) => tasks,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_tasks_query_failed",
            )
        }
    };
    let open_task_count = match count_open_location_tasks(db, company_name, id).await {
        Ok(count) => count,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_tasks_query_failed",
            )
        }
    };

    Json(LocationTaskListResponse {
        location_id: id,
        tasks,
        open_task_count,
        task_create_route: format!("/api/locations/{id}/tasks"),
    })
    .into_response()
}

async fn create_location_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationTaskCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_UPDATE) {
        return response;
    }
    if !location_task_create_allowed(&user) {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "forbidden");
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    match fetch_location_status_record_for_company(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    }

    let title = request.title.trim();
    if title.is_empty() {
        return location_api_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "location_task_title_required",
        );
    }
    let condition = match location_task_condition_token(&request.condition) {
        Some(condition) => condition,
        None => {
            return location_api_error(
                &headers,
                StatusCode::BAD_REQUEST,
                "invalid_location_task_condition",
            )
        }
    };
    let priority = match request.priority.as_deref() {
        Some(value) => match location_task_priority_token(value) {
            Some(priority) => priority,
            None => {
                return location_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_location_task_priority",
                )
            }
        },
        None => "normal",
    };
    let task_type = match request.task_type.as_deref() {
        Some(value) => match location_task_type_token(value) {
            Some(task_type) => task_type,
            None => {
                return location_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_location_task_type",
                )
            }
        },
        None => "location_follow_up",
    };
    let queue = match request.queue.as_deref() {
        Some(value) => match location_task_queue_token(value) {
            Some(queue) => Some(queue),
            None => {
                return location_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_location_task_queue",
                )
            }
        },
        None => Some("location_operations"),
    };

    if let Some(assigned_user_id) = request.assigned_user_id {
        match location_task_assignee_belongs_to_company(db, company_name, assigned_user_id).await {
            Ok(true) => {}
            Ok(false) => {
                return location_api_error(
                    &headers,
                    StatusCode::BAD_REQUEST,
                    "invalid_location_task_assignee",
                )
            }
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_task_assignee_validation_failed",
                )
            }
        }
    }

    let source_record_ref = location_task_source_record_ref(id, condition);
    match fetch_duplicate_active_location_task(db, company_name, id, &source_record_ref).await {
        Ok(Some(_)) => {
            return location_api_error(
                &headers,
                StatusCode::CONFLICT,
                "duplicate_active_location_task",
            )
        }
        Ok(None) => {}
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_task_duplicate_detection_failed",
            )
        }
    }

    let task = match insert_location_task(
        db,
        company_name,
        id,
        &user,
        title,
        task_type,
        priority,
        queue,
        request.assigned_user_id,
        request.due_at,
        &source_record_ref,
    )
    .await
    {
        Ok(task) => task,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_task_create_failed",
            )
        }
    };

    if write_location_task_create_audit(
        db,
        &user,
        company_name,
        id,
        &task,
        condition,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return location_api_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_task_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationTaskCreateResponse {
            location_id: id,
            task,
            duplicate_blocked: false,
        }),
    )
        .into_response()
}

fn normalize_location_list_query(query: LocationListQuery) -> NormalizedLocationListQuery {
    let search = normalize_location_filter_text(query.q).filter(|value| value.chars().count() >= 2);
    let search_pattern = search.as_deref().map(location_search_pattern);
    let location_type = normalize_location_filter_text(query.location_type)
        .or_else(|| normalize_location_filter_text(query.type_filter));

    NormalizedLocationListQuery {
        search,
        search_pattern,
        limit: normalize_location_list_limit(query.limit),
        cursor: normalize_location_list_cursor(query.cursor),
        sort: normalize_location_list_sort(query.sort),
        status: normalize_location_filter_text(query.status),
        location_type: location_type.map(|value| value.to_ascii_lowercase()),
        state: normalize_location_filter_text(query.state).map(|value| value.to_ascii_lowercase()),
        region: normalize_location_filter_text(query.region)
            .map(|value| value.to_ascii_lowercase()),
        customer: normalize_location_filter_text(query.customer)
            .map(|value| value.to_ascii_lowercase()),
        carrier: normalize_location_filter_text(query.carrier)
            .map(|value| value.to_ascii_lowercase()),
        appointment_required: normalize_location_bool_token(query.appointment_required),
        missing_hours: query.missing_hours.unwrap_or(false),
        missing_geocode: query.missing_geocode.unwrap_or(false),
        geofence_missing: query.geofence_missing.unwrap_or(false),
        blocked: query.blocked.unwrap_or(false),
        needs_review: query.needs_review.unwrap_or(false),
        owner: normalize_location_filter_text(query.owner).map(|value| value.to_ascii_lowercase()),
    }
}

fn normalize_location_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn normalize_location_list_limit(limit: Option<i64>) -> i64 {
    limit.unwrap_or(25).clamp(1, 100)
}

fn normalize_location_list_cursor(cursor: Option<i64>) -> i64 {
    cursor.unwrap_or(0).clamp(0, 10_000)
}

fn normalize_location_bool_token(value: Option<String>) -> Option<bool> {
    match value
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("true" | "1" | "yes" | "required") => Some(true),
        Some("false" | "0" | "no" | "not_required") => Some(false),
        _ => None,
    }
}

fn normalize_location_list_sort(sort: Option<String>) -> String {
    match sort
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(
            "name_asc" | "name_desc" | "type_asc" | "type_desc" | "status_asc" | "status_desc"
            | "city_asc" | "city_desc" | "state_asc" | "state_desc" | "timezone_asc"
            | "timezone_desc" | "last_load_asc" | "last_load_desc" | "open_loads_asc"
            | "open_loads_desc" | "owner_asc" | "owner_desc" | "risk_asc" | "risk_desc"
            | "updated_asc" | "updated_desc",
        ) => sort.unwrap_or_default().trim().to_string(),
        _ => "name_asc".to_string(),
    }
}

fn location_search_pattern(search: &str) -> String {
    format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    )
}

async fn list_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LocationListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = normalize_location_list_query(query);
    let fetch_limit = normalized.limit + 1;
    let can_update = location_has_permission(&user, LOCATIONS_UPDATE);
    let can_manage_contacts = location_has_permission(&user, LOCATIONS_CONTACT);
    let can_manage_hours = location_has_permission(&user, LOCATIONS_HOURS);
    let can_manage_appointments = location_has_permission(&user, LOCATIONS_APPOINTMENT);
    let can_manage_access = location_has_permission(&user, LOCATIONS_ACCESS);
    let can_manage_geofence = location_has_permission(&user, LOCATIONS_GEOFENCE);
    let can_export = location_has_permission(&user, LOCATIONS_EXPORT);

    match sqlx::query_as::<_, LocationListRecord>(
        r#"
        with matched_locations as (
            select locations.*
            from locations
            where company_name = $1
              and (
                  $2::text is null
                  or name ilike $2 escape '\'
                  or coalesce(address, '') ilike $2 escape '\'
                  or coalesce(normalized_address, '') ilike $2 escape '\'
                  or coalesce(city, '') ilike $2 escape '\'
                  or coalesce(state, '') ilike $2 escape '\'
                  or coalesce(postal_code, '') ilike $2 escape '\'
                  or exists (
                      select 1
                      from contacts
                      where contacts.company_name = locations.company_name
                        and contacts.entity_type = 'location'
                        and contacts.entity_id = locations.id
                        and (
                            contacts.name ilike $2 escape '\'
                            or coalesce(contacts.email, '') ilike $2 escape '\'
                            or coalesce(contacts.phone, '') ilike $2 escape '\'
                            or coalesce(contacts.role, '') ilike $2 escape '\'
                        )
                  )
                  or exists (
                      select 1
                      from location_customer_links link
                      join customers
                        on customers.company_name = locations.company_name
                       and customers.id = link.customer_id
                      where link.company_name = locations.company_name
                        and link.location_id = locations.id
                        and customers.name ilike $2 escape '\'
                  )
                  or exists (
                      select 1
                      from location_carrier_links link
                      join carriers
                        on carriers.company_name = locations.company_name
                       and carriers.id = link.carrier_id
                      where link.company_name = locations.company_name
                        and link.location_id = locations.id
                        and carriers.name ilike $2 escape '\'
                  )
              )
              and ($3::text is null or lower(coalesce(locations.location_type, '')) = $3)
              and ($4::text is null or lower(coalesce(locations.status, '')) = $4)
              and ($5::text is null or lower(coalesce(locations.state, '')) = $5)
              and ($6::text is null or lower(coalesce(locations.state, '')) = $6 or lower(coalesce(locations.city, '')) = $6)
              and ($7::text is null or lower(coalesce(locations.owner, '')) = $7)
              and (
                  $8::text is null
                  or exists (
                      select 1
                      from location_customer_links link
                      join customers
                        on customers.company_name = locations.company_name
                       and customers.id = link.customer_id
                      where link.company_name = locations.company_name
                        and link.location_id = locations.id
                        and link.active
                        and (lower(customers.name) = $8 or lower(customers.id::text) = $8)
                  )
                  or exists (
                      select 1
                      from unnest(coalesce(locations.linked_customer_ids, '{}'::uuid[])) linked(customer_id)
                      join customers
                        on customers.company_name = locations.company_name
                       and customers.id = linked.customer_id
                      where lower(customers.name) = $8 or lower(customers.id::text) = $8
                  )
              )
              and (
                  $9::text is null
                  or exists (
                      select 1
                      from location_carrier_links link
                      join carriers
                        on carriers.company_name = locations.company_name
                       and carriers.id = link.carrier_id
                      where link.company_name = locations.company_name
                        and link.location_id = locations.id
                        and link.active
                        and (lower(carriers.name) = $9 or lower(carriers.id::text) = $9)
                  )
                  or exists (
                      select 1
                      from unnest(coalesce(locations.linked_carrier_ids, '{}'::uuid[])) linked(carrier_id)
                      join carriers
                        on carriers.company_name = locations.company_name
                       and carriers.id = linked.carrier_id
                      where lower(carriers.name) = $9 or lower(carriers.id::text) = $9
                  )
              )
              and (
                  $10::bool is null
                  or exists (
                      select 1
                      from location_appointment_rules
                      where location_appointment_rules.company_name = locations.company_name
                        and location_appointment_rules.location_id = locations.id
                        and location_appointment_rules.appointment_required = $10
                  )
                  or ($10 = false and not exists (
                      select 1
                      from location_appointment_rules
                      where location_appointment_rules.company_name = locations.company_name
                        and location_appointment_rules.location_id = locations.id
                  ))
              )
              and (
                  coalesce($11::bool, false) = false
                  or not exists (
                      select 1
                      from location_hours
                      where location_hours.company_name = locations.company_name
                        and location_hours.location_id = locations.id
                  )
              )
              and (
                  coalesce($12::bool, false) = false
                  or (
                      coalesce(locations.geocode_required, true)
                      and (
                          locations.latitude is null
                          or locations.longitude is null
                          or coalesce(locations.geocode_state, 'missing') in ('missing', 'failed', 'invalid')
                      )
                  )
              )
              and (
                  coalesce($13::bool, false) = false
                  or not coalesce(locations.geofence_enabled, false)
                  or locations.geofence_radius_meters is null
              )
              and (
                  coalesce($14::bool, false) = false
                  or lower(coalesce(locations.status, '')) = 'blocked'
                  or exists (
                      select 1
                      from location_block_records
                      where location_block_records.company_name = locations.company_name
                        and location_block_records.location_id = locations.id
                        and location_block_records.active
                  )
              )
              and (
                  coalesce($15::bool, false) = false
                  or lower(coalesce(locations.status, '')) in ('needs_review', 'geocode_review')
                  or exists (
                      select 1
                      from location_review_records
                      where location_review_records.company_name = locations.company_name
                        and location_review_records.location_id = locations.id
                        and location_review_records.active
                        and location_review_records.review_state = 'needs_review'
                  )
              )
        )
        select matched_locations.id,
               matched_locations.name,
               matched_locations.location_type,
               matched_locations.status,
               matched_locations.address,
               matched_locations.city,
               matched_locations.state,
               matched_locations.postal_code,
               matched_locations.country,
               matched_locations.timezone,
               matched_locations.primary_contact,
               customer_link.linked_customer,
               carrier_link.linked_carrier,
               appointment_state.appointment_required,
               case
                   when hours_state.has_hours then 'Configured'
                   else 'Missing'
               end as hours_status,
               access_state.dock_restrictions,
               case
                   when coalesce(matched_locations.geofence_enabled, false) then 'Configured'
                   else 'Missing'
               end as geofence_status,
               load_state.last_load,
               load_state.open_loads,
               nullif(array_to_string(array_remove(array[
                   case when risk_state.missing_geocode then 'Missing geocode' end,
                   case when risk_state.invalid_timezone then 'Invalid timezone' end,
                   case when risk_state.missing_hours then 'Missing hours' end,
                   case when risk_state.appointment_required_without_method then 'Appointment method missing' end,
                   case when risk_state.no_contact then 'No contact' end,
                   case when risk_state.blocked_status then 'Blocked location' end,
                   case when risk_state.duplicate_candidate then 'Possible duplicate' end,
                   case when risk_state.high_detention then 'High detention' end,
                   case when risk_state.missed_appointments then 'Missed appointments' end,
                   case when risk_state.low_address_confidence then 'Low address confidence' end,
                   case when risk_state.missing_restrictions then 'Missing restrictions' end
               ]::text[], null), ', '), '') as risk_flags,
               matched_locations.owner,
               matched_locations.geocode_state,
               task_state.open_task_count,
               '/locations/' || matched_locations.id::text || '/tasks' as tasks_route,
               $19::bool as can_update,
               $20::bool as can_manage_contacts,
               $21::bool as can_manage_hours,
               $22::bool as can_manage_appointments,
               $23::bool as can_manage_access,
               $24::bool as can_manage_geofence,
               $25::bool as can_export,
               matched_locations.updated_at
        from matched_locations
        left join lateral (
            select string_agg(customers.name, ', ' order by lower(customers.name)) as linked_customer
            from unnest(coalesce(matched_locations.linked_customer_ids, '{}'::uuid[])) linked(customer_id)
            join customers
              on customers.company_name = matched_locations.company_name
             and customers.id = linked.customer_id
        ) customer_link on true
        left join lateral (
            select string_agg(carriers.name, ', ' order by lower(carriers.name)) as linked_carrier
            from unnest(coalesce(matched_locations.linked_carrier_ids, '{}'::uuid[])) linked(carrier_id)
            join carriers
              on carriers.company_name = matched_locations.company_name
             and carriers.id = linked.carrier_id
        ) carrier_link on true
        left join lateral (
            select true as has_hours
            from location_hours
            where location_hours.company_name = matched_locations.company_name
              and location_hours.location_id = matched_locations.id
            limit 1
        ) hours_state on true
        left join lateral (
            select appointment_required
            from location_appointment_rules
            where location_appointment_rules.company_name = matched_locations.company_name
              and location_appointment_rules.location_id = matched_locations.id
            limit 1
        ) appointment_state on true
        left join lateral (
            select nullif(trim(coalesce(truck_route_notes, hazmat_restrictions, ppe_requirements, '')), '') as dock_restrictions
            from location_access_rules
            where location_access_rules.company_name = matched_locations.company_name
              and location_access_rules.location_id = matched_locations.id
            limit 1
        ) access_state on true
        left join lateral (
            select max(loads.updated_at)::text as last_load,
                   count(*) filter (
                       where lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')
                   )::bigint as open_loads
            from loads
            where loads.company_name = matched_locations.company_name
              and (loads.origin_location_id = matched_locations.id or loads.destination_location_id = matched_locations.id)
        ) load_state on true
        left join lateral (
            select count(*)::bigint as open_task_count
            from tasks
            where tasks.company_name = matched_locations.company_name
              and tasks.entity_type = 'location'
              and tasks.entity_id = matched_locations.id
              and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        ) task_state on true
        left join lateral (
            with active_contacts as (
                select count(*)::bigint as contact_count
                from contacts
                where company_name = matched_locations.company_name
                  and entity_type = 'location'
                  and entity_id = matched_locations.id
                  and active
                  and not do_not_contact
            ),
            appointment_rules as (
                select appointment_required,
                       nullif(trim(coalesce(appointment_method, '')), '') as appointment_method
                from location_appointment_rules
                where company_name = matched_locations.company_name
                  and location_id = matched_locations.id
                limit 1
            ),
            access_rules as (
                select nullif(trim(coalesce(dock_hours::text, '')), '') as dock_hours,
                       nullif(trim(coalesce(hazmat_restrictions, truck_route_notes, ppe_requirements, '')), '') as restriction_text
                from location_access_rules
                where company_name = matched_locations.company_name
                  and location_id = matched_locations.id
                limit 1
            ),
            duplicate_state as (
                select exists (
                    select 1
                    from locations other
                    where other.company_name = matched_locations.company_name
                      and other.id <> matched_locations.id
                      and (
                          (
                              nullif(trim(coalesce(matched_locations.normalized_address, '')), '') is not null
                              and lower(trim(coalesce(other.normalized_address, ''))) = lower(trim(matched_locations.normalized_address))
                          )
                          or lower(trim(other.name)) = lower(trim(matched_locations.name))
                      )
                ) as duplicate_candidate
            ),
            matched_loads as (
                select loads.id
                from loads
                where loads.company_name = matched_locations.company_name
                  and (loads.origin_location_id = matched_locations.id or loads.destination_location_id = matched_locations.id)
            ),
            load_counts as (
                select count(distinct id)::bigint as location_load_count
                from matched_loads
            ),
            detention_counts as (
                select count(*)::bigint as detention_event_count
                from matched_loads
                join load_detention_events detention
                  on detention.company_name = matched_locations.company_name
                 and detention.load_id = matched_loads.id
                 and detention.detention_state in ('at_risk', 'accruing', 'accruing_billable', 'billable', 'detention_recorded')
                 and detention.created_at >= now() - interval '90 days'
            ),
            missed_appointment_counts as (
                select count(distinct matched_loads.id)::bigint as missed_appointment_count
                from matched_loads
                join load_events
                  on load_events.company_name = matched_locations.company_name
                 and load_events.load_id = matched_loads.id
                 and load_events.created_at >= now() - interval '90 days'
                where lower(load_events.event_type) in ('missed_pickup', 'pickup_missed', 'missed_delivery', 'delivery_missed', 'missed_appointment')
                   or lower(coalesce(load_events.event_data->>'appointment_state', '')) in ('missed', 'missed_pickup', 'missed_delivery')
            ),
            restricted_instruction_state as (
                select exists (
                    select 1
                    from location_restricted_instructions restricted
                    where restricted.company_name = matched_locations.company_name
                      and restricted.location_id = matched_locations.id
                      and (
                          nullif(trim(coalesce(restricted.gate_code, '')), '') is not null
                          or nullif(trim(coalesce(restricted.security_instructions, '')), '') is not null
                          or nullif(trim(coalesce(restricted.restricted_routing_notes, '')), '') is not null
                          or nullif(trim(coalesce(restricted.sensitive_facility_instructions, '')), '') is not null
                      )
                ) as has_restricted_instructions
            )
            select (
                       coalesce(matched_locations.geocode_required, true)
                       and (
                           matched_locations.latitude is null
                           or matched_locations.longitude is null
                           or coalesce(matched_locations.geocode_state, 'missing') in ('missing', 'failed', 'invalid')
                       )
                   ) as missing_geocode,
                   (
                       matched_locations.timezone is null
                       or coalesce(matched_locations.timezone_state, 'missing') in ('missing', 'invalid', 'failed')
                   ) as invalid_timezone,
                   coalesce((select dock_hours from access_rules), '') in ('', '{}', 'null') as missing_hours,
                   (
                       coalesce((select appointment_required from appointment_rules), false)
                       and coalesce((select appointment_method from appointment_rules), '') not in ('phone', 'email', 'portal', 'edi', 'customer_managed', 'facility_managed', 'not_required', 'fcfs')
                   ) as appointment_required_without_method,
                   (
                       nullif(trim(coalesce(matched_locations.primary_contact, '')), '') is null
                       and coalesce((select contact_count from active_contacts), 0) = 0
                   ) as no_contact,
                   lower(coalesce(matched_locations.status, '')) = 'blocked' as blocked_status,
                   coalesce((select duplicate_candidate from duplicate_state), false) as duplicate_candidate,
                   (
                       coalesce((select detention_event_count from detention_counts), 0) >= 5
                       or (
                           coalesce((select location_load_count from load_counts), 0) > 0
                           and coalesce((select detention_event_count from detention_counts), 0)::numeric
                               / greatest((select location_load_count from load_counts), 1)::numeric >= 0.20
                       )
                   ) as high_detention,
                   coalesce((select missed_appointment_count from missed_appointment_counts), 0) > 0 as missed_appointments,
                   (
                       coalesce(matched_locations.address_correction_required, false)
                       or coalesce(matched_locations.address_validation_state, 'missing') not in ('valid', 'corrected')
                       or coalesce(matched_locations.geocode_state, 'missing') = 'low_confidence'
                       or coalesce(matched_locations.geocode_confidence, 1.0) < 0.75
                   ) as low_address_confidence,
                   (
                       coalesce((select restriction_text from access_rules), '') = ''
                       and nullif(trim(coalesce(matched_locations.restricted_instructions, '')), '') is null
                       and not coalesce((select has_restricted_instructions from restricted_instruction_state), false)
                   ) as missing_restrictions
        ) risk_state on true
        order by
            case when $16 = 'name_asc' then lower(matched_locations.name) end asc nulls last,
            case when $16 = 'name_desc' then lower(matched_locations.name) end desc nulls last,
            case when $16 = 'type_asc' then lower(coalesce(matched_locations.location_type, '')) end asc nulls last,
            case when $16 = 'type_desc' then lower(coalesce(matched_locations.location_type, '')) end desc nulls last,
            case when $16 = 'status_asc' then lower(coalesce(matched_locations.status, '')) end asc nulls last,
            case when $16 = 'status_desc' then lower(coalesce(matched_locations.status, '')) end desc nulls last,
            case when $16 = 'city_asc' then lower(coalesce(matched_locations.city, '')) end asc nulls last,
            case when $16 = 'city_desc' then lower(coalesce(matched_locations.city, '')) end desc nulls last,
            case when $16 = 'state_asc' then lower(coalesce(matched_locations.state, '')) end asc nulls last,
            case when $16 = 'state_desc' then lower(coalesce(matched_locations.state, '')) end desc nulls last,
            case when $16 = 'timezone_asc' then lower(coalesce(matched_locations.timezone, '')) end asc nulls last,
            case when $16 = 'timezone_desc' then lower(coalesce(matched_locations.timezone, '')) end desc nulls last,
            case when $16 = 'last_load_asc' then load_state.last_load end asc nulls last,
            case when $16 = 'last_load_desc' then load_state.last_load end desc nulls last,
            case when $16 = 'open_loads_asc' then load_state.open_loads end asc nulls last,
            case when $16 = 'open_loads_desc' then load_state.open_loads end desc nulls last,
            case when $16 = 'owner_asc' then lower(coalesce(matched_locations.owner, '')) end asc nulls last,
            case when $16 = 'owner_desc' then lower(coalesce(matched_locations.owner, '')) end desc nulls last,
            case when $16 = 'risk_asc' then coalesce(nullif(array_to_string(array_remove(array[
                   case when risk_state.missing_geocode then 'Missing geocode' end,
                   case when risk_state.invalid_timezone then 'Invalid timezone' end,
                   case when risk_state.missing_hours then 'Missing hours' end,
                   case when risk_state.appointment_required_without_method then 'Appointment method missing' end,
                   case when risk_state.no_contact then 'No contact' end,
                   case when risk_state.blocked_status then 'Blocked location' end,
                   case when risk_state.duplicate_candidate then 'Possible duplicate' end,
                   case when risk_state.high_detention then 'High detention' end,
                   case when risk_state.missed_appointments then 'Missed appointments' end,
                   case when risk_state.low_address_confidence then 'Low address confidence' end,
                   case when risk_state.missing_restrictions then 'Missing restrictions' end
               ]::text[], null), ', '), ''), '') end asc nulls last,
            case when $16 = 'risk_desc' then coalesce(nullif(array_to_string(array_remove(array[
                   case when risk_state.missing_geocode then 'Missing geocode' end,
                   case when risk_state.invalid_timezone then 'Invalid timezone' end,
                   case when risk_state.missing_hours then 'Missing hours' end,
                   case when risk_state.appointment_required_without_method then 'Appointment method missing' end,
                   case when risk_state.no_contact then 'No contact' end,
                   case when risk_state.blocked_status then 'Blocked location' end,
                   case when risk_state.duplicate_candidate then 'Possible duplicate' end,
                   case when risk_state.high_detention then 'High detention' end,
                   case when risk_state.missed_appointments then 'Missed appointments' end,
                   case when risk_state.low_address_confidence then 'Low address confidence' end,
                   case when risk_state.missing_restrictions then 'Missing restrictions' end
               ]::text[], null), ', '), ''), '') end desc nulls last,
            case when $16 = 'updated_asc' then matched_locations.updated_at end asc nulls last,
            case when $16 = 'updated_desc' then matched_locations.updated_at end desc nulls last,
            lower(matched_locations.name) asc,
            matched_locations.id asc
        offset $17
        limit $18
        "#,
    )
    .bind(company_name)
    .bind(normalized.search_pattern.as_deref())
    .bind(normalized.location_type.as_deref())
    .bind(normalized.status.as_deref())
    .bind(normalized.state.as_deref())
    .bind(normalized.region.as_deref())
    .bind(normalized.owner.as_deref())
    .bind(normalized.customer.as_deref())
    .bind(normalized.carrier.as_deref())
    .bind(normalized.appointment_required)
    .bind(normalized.missing_hours)
    .bind(normalized.missing_geocode)
    .bind(normalized.geofence_missing)
    .bind(normalized.blocked)
    .bind(normalized.needs_review)
    .bind(normalized.sort.as_str())
    .bind(normalized.cursor)
    .bind(fetch_limit)
    .bind(can_update)
    .bind(can_manage_contacts)
    .bind(can_manage_hours)
    .bind(can_manage_appointments)
    .bind(can_manage_access)
    .bind(can_manage_geofence)
    .bind(can_export)
    .fetch_all(db)
    .await
    {
        Ok(mut locations) => {
            let next_cursor = if locations.len() as i64 > normalized.limit {
                locations.truncate(normalized.limit as usize);
                Some((normalized.cursor + normalized.limit).min(10_000))
            } else {
                None
            };
            Json(LocationListResponse {
                locations,
                next_cursor,
                limit: normalized.limit,
                cursor: normalized.cursor,
                sort: normalized.sort.clone(),
                filters: normalized.filters_json(),
            })
            .into_response()
        }
        Err(_) => location_api_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }
}

async fn get_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_location_permission(&user, LOCATIONS_READ) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return location_api_error(&headers, StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return location_api_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let location = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(record)) => record,
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let geocode = match fetch_location_geocode_for_company(db, id, company_name).await {
        Ok(summary) => summary,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_query_failed",
            )
        }
    };

    let can_manage_contacts = location_has_permission(&user, LOCATIONS_CONTACT);
    let can_manage_hours = location_has_permission(&user, LOCATIONS_HOURS);
    let can_manage_appointments = location_has_permission(&user, LOCATIONS_APPOINTMENT);
    let can_manage_access = location_has_permission(&user, LOCATIONS_ACCESS);
    let can_manage_geofence = location_has_permission(&user, LOCATIONS_GEOFENCE);
    let can_manage_documents = location_documents_allowed(&user);
    let can_view_restricted_instructions = location_restricted_instructions_allowed(&user);

    let contacts = if can_manage_contacts {
        match fetch_location_contacts_limited(db, company_name, id, 25).await {
            Ok(contacts) => contacts,
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        Vec::new()
    };

    let hours = if can_manage_hours {
        match fetch_location_hours_for_company(db, company_name, id).await {
            Ok(row) => row.map(location_hours_record_from_row),
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        None
    };
    let hours_setup_blockers = location_hours_setup_blockers(hours.as_ref());

    let calendar = if can_manage_hours {
        match fetch_location_calendar_for_company(db, company_name, id).await {
            Ok(row) => row.map(location_calendar_record_from_row),
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        None
    };
    let calendar_setup_blockers = location_calendar_setup_blockers(calendar.as_ref());

    let appointment_rules = if can_manage_appointments {
        match fetch_location_appointment_rules_for_company(db, company_name, id).await {
            Ok(row) => row
                .map(location_appointment_rules_record_from_row)
                .map(|rules| location_appointment_rules_response_record(&rules, &user)),
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        None
    };
    let appointment_setup_blockers =
        location_appointment_rule_setup_blockers(appointment_rules.as_ref());

    let access_rules = if can_manage_access {
        match fetch_location_access_rules_for_company(db, company_name, id).await {
            Ok(row) => row.map(location_access_rules_record_from_row),
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        None
    };
    let access_setup_blockers = location_access_rule_setup_blockers(access_rules.as_ref());

    let geofence = if can_manage_geofence {
        match fetch_location_geofence_for_company(db, company_name, id).await {
            Ok(geofence) => geofence,
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        None
    };

    let customers = match fetch_location_customer_links(db, company_name, id).await {
        Ok(mut customers) => {
            customers.truncate(100);
            customers
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    let carriers = match fetch_location_carrier_links(db, company_name, id).await {
        Ok(mut carriers) => {
            carriers.truncate(100);
            carriers
        }
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    let load_history = match fetch_location_load_history(db, company_name, id, 10).await {
        Ok(load_history) => load_history,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    let open_loads = match fetch_location_open_loads(db, company_name, id, None, 10).await {
        Ok(open_loads) => open_loads,
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    let documents = if can_manage_documents {
        match fetch_location_documents(db, company_name, id).await {
            Ok(mut documents) => {
                documents.truncate(25);
                documents
            }
            Err(_) => {
                return location_api_error(
                    &headers,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_detail_query_failed",
                )
            }
        }
    } else {
        Vec::new()
    };

    let risk_summary = match fetch_location_risk_flag_inputs(db, company_name, id).await {
        Ok(Some((location_name, inputs))) => {
            let risk_flags = location_risk_flags_from_inputs(id, &inputs);
            LocationRiskFlagsResponse {
                location_id: id,
                location_name,
                risk_score: location_risk_score(&risk_flags),
                detention_risk: location_detention_risk_label(&inputs),
                table_route: "/locations".to_string(),
                inspector_route: format!("/locations/{id}"),
                risk_flags,
            }
        }
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    let data_quality = match fetch_location_data_quality_inputs(db, company_name, id).await {
        Ok(Some((location_name, inputs))) => {
            let issues = location_data_quality_issues_from_inputs(id, &inputs);
            LocationDataQualityResponse {
                location_id: id,
                location_name,
                issue_count: issues.len(),
                issues,
            }
        }
        Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    let audit_summary = match fetch_location_audit_summary(db, company_name, id, 10).await {
        Ok(events) => LocationAuditSummaryResponse { events, limit: 10 },
        Err(_) => {
            return location_api_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_detail_query_failed",
            )
        }
    };

    Json(LocationDetailResponse {
        location,
        geocode: location_geocode_response(&geocode, &user),
        contacts,
        hours,
        hours_setup_blockers,
        calendar,
        calendar_setup_blockers,
        appointment_rules,
        appointment_setup_blockers,
        access_rules,
        access_setup_blockers,
        geofence,
        customers,
        carriers,
        load_history,
        open_loads,
        documents,
        risk_summary,
        data_quality,
        audit_summary,
        permissions: LocationDetailPermissions {
            can_read: true,
            can_update: location_has_permission(&user, LOCATIONS_UPDATE),
            can_manage_contacts,
            can_manage_hours,
            can_manage_calendar: can_manage_hours,
            can_manage_appointments,
            can_manage_access,
            can_manage_geofence,
            can_manage_documents,
            can_view_restricted_instructions,
        },
        section_limits: json!({
            "contacts": 25,
            "customers": 100,
            "carriers": 100,
            "load_history": 10,
            "open_loads": 10,
            "documents": 25,
            "audit_summary": 10,
        }),
    })
    .into_response()
}

async fn fetch_location_for_company(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Option<LocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_location_contacts_limited(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    limit: i64,
) -> Result<Vec<LocationContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationContactRecord>(
        r#"
        select id,
               entity_id,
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
          and entity_type = 'location'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(name), created_at desc, id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(limit.clamp(1, 25))
    .fetch_all(db)
    .await
}

async fn fetch_location_audit_summary(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    limit: i64,
) -> Result<Vec<LocationAuditSummaryRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationAuditSummaryRecord>(
        r#"
        select id,
               route,
               operation,
               result_type,
               record_id,
               user_id as actor_user_id,
               correlation_id,
               created_at
        from search_audit_log
        where company_name = $1
          and scope = 'locations'
          and (
              record_id = $2::text
              or filters->>'location_id' = $2::text
              or filters->>'id' = $2::text
              or filters->>'result_id' = $2::text
          )
        order by created_at desc, id desc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(limit.clamp(1, 10))
    .fetch_all(db)
    .await
}

async fn fetch_location_status_record_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<LocationStatusRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationStatusRecord>(
        r#"
        select id,
               name,
               status,
               status_reason,
               owner
        from locations
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
}

async fn fetch_location_export_records(
    db: &sqlx::PgPool,
    company_name: &str,
    query: &LocationExportQuery,
) -> Result<Vec<LocationExportRecord>, sqlx::Error> {
    let limit = query.limit.unwrap_or(1000).clamp(1, 5000);
    let search = normalize_location_text(query.q.as_deref()).unwrap_or_default();
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let status = normalize_location_status(query.status.as_deref());
    let location_type = normalize_location_type(query.location_type.as_deref());
    let state = query
        .state
        .as_deref()
        .and_then(|value| normalize_location_state(value, "US"))
        .or_else(|| normalize_location_text(query.state.as_deref()));
    let owner = normalize_location_text(query.owner.as_deref());

    sqlx::query_as::<_, LocationExportRecord>(
        r#"
        select locations.id,
               locations.name,
               locations.location_type,
               locations.status,
               locations.status_reason,
               locations.address,
               locations.city,
               locations.state,
               locations.postal_code,
               locations.country,
               locations.timezone,
               locations.latitude,
               locations.longitude,
               locations.geofence_radius_meters,
               locations.geofence_enabled,
               locations.primary_contact,
               contact_state.contact_email,
               contact_state.contact_phone,
               locations.owner,
               coalesce(restricted.restricted_instructions, locations.restricted_instructions) as restricted_instructions,
               appointment.credentials_reference,
               locations.updated_at
        from locations
        left join lateral (
            select contacts.email as contact_email,
                   contacts.phone as contact_phone
            from contacts
            where contacts.company_name = locations.company_name
              and contacts.entity_type = 'location'
              and contacts.entity_id = locations.id
              and contacts.active
            order by contacts.created_at asc, contacts.id asc
            limit 1
        ) contact_state on true
        left join lateral (
            select nullif(
                       trim(concat_ws(
                           ' ',
                           nullif(trim(gate_code), ''),
                           nullif(trim(security_instructions), ''),
                           nullif(trim(restricted_routing_notes), ''),
                           nullif(trim(sensitive_facility_instructions), '')
                       )),
                       ''
                   ) as restricted_instructions
            from location_restricted_instructions
            where location_restricted_instructions.company_name = locations.company_name
              and location_restricted_instructions.location_id = locations.id
            limit 1
        ) restricted on true
        left join lateral (
            select credentials_reference
            from location_appointment_rules
            where location_appointment_rules.company_name = locations.company_name
              and location_appointment_rules.location_id = locations.id
            limit 1
        ) appointment on true
        where locations.company_name = $1
          and (
              $2 = ''
              or locations.name ilike $3 escape '\'
              or coalesce(locations.address, '') ilike $3 escape '\'
              or coalesce(locations.city, '') ilike $3 escape '\'
              or coalesce(locations.state, '') ilike $3 escape '\'
              or coalesce(locations.postal_code, '') ilike $3 escape '\'
          )
          and ($4::text is null or locations.status = $4)
          and ($5::text is null or locations.location_type = $5)
          and ($6::text is null or locations.state = $6)
          and ($7::text is null or locations.owner = $7)
        order by lower(locations.name) asc, locations.id asc
        limit $8
        "#,
    )
    .bind(company_name)
    .bind(&search)
    .bind(&pattern)
    .bind(status.as_deref())
    .bind(location_type.as_deref())
    .bind(state.as_deref())
    .bind(owner.as_deref())
    .bind(limit)
    .fetch_all(db)
    .await
}

fn location_export_included_fields() -> Vec<&'static str> {
    vec![
        "id",
        "name",
        "location_type",
        "status",
        "status_reason",
        "address",
        "city",
        "state",
        "postal_code",
        "country",
        "timezone",
        "latitude",
        "longitude",
        "geofence_radius_meters",
        "geofence_enabled",
        "primary_contact",
        "contact_email",
        "contact_phone",
        "owner",
        "restricted_instructions",
        "credentials_reference",
        "updated_at",
    ]
}

fn locations_export_csv(records: &[LocationExportRecord], user: &AuthUser) -> String {
    let headers = location_export_included_fields();
    let mut csv = headers
        .iter()
        .map(|header| location_export_csv_cell(header))
        .collect::<Vec<_>>()
        .join(",");
    csv.push('\n');

    for record in records {
        let record = redact_location_export_record(record.clone(), user);
        let row = vec![
            record.id.to_string(),
            record.name,
            record.location_type.unwrap_or_default(),
            record.status.unwrap_or_default(),
            record.status_reason.unwrap_or_default(),
            record.address.unwrap_or_default(),
            record.city.unwrap_or_default(),
            record.state.unwrap_or_default(),
            record.postal_code.unwrap_or_default(),
            record.country,
            record.timezone.unwrap_or_default(),
            record
                .latitude
                .map(|value| value.to_string())
                .unwrap_or_default(),
            record
                .longitude
                .map(|value| value.to_string())
                .unwrap_or_default(),
            record
                .geofence_radius_meters
                .map(|value| value.to_string())
                .unwrap_or_default(),
            record
                .geofence_enabled
                .map(|value| value.to_string())
                .unwrap_or_default(),
            record.primary_contact.unwrap_or_default(),
            record.contact_email.unwrap_or_default(),
            record.contact_phone.unwrap_or_default(),
            record.owner.unwrap_or_default(),
            record.restricted_instructions.unwrap_or_default(),
            record.credentials_reference.unwrap_or_default(),
            record.updated_at.to_rfc3339(),
        ];
        csv.push_str(
            &row.iter()
                .map(|value| location_export_csv_cell(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }

    csv
}

fn redact_location_export_record(
    mut record: LocationExportRecord,
    user: &AuthUser,
) -> LocationExportRecord {
    if !location_export_coordinates_allowed(user) {
        if record.latitude.is_some() || record.longitude.is_some() {
            record.latitude = None;
            record.longitude = None;
        }
    }
    if !location_restricted_instructions_allowed(user) {
        record.restricted_instructions = record
            .restricted_instructions
            .map(|_| "[redacted]".to_string());
    }
    if !location_appointment_credentials_allowed(user) {
        record.credentials_reference = record
            .credentials_reference
            .map(|_| "[redacted]".to_string());
    }
    if !location_contact_sensitive_allowed(user) {
        record.contact_email = record.contact_email.map(|_| "[redacted]".to_string());
        record.contact_phone = record.contact_phone.map(|_| "[redacted]".to_string());
    }
    record
}

fn location_export_coordinates_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.coordinates")
        || has_permission(user, "locations.export.sensitive")
        || has_permission(user, LOCATIONS_EXPORT)
        || has_permission(user, "search.admin")
        || has_permission(user, LOCATIONS_ADMIN)
}

fn location_export_redacted_fields(user: &AuthUser) -> Vec<&'static str> {
    let mut fields = Vec::new();
    if !location_export_coordinates_allowed(user) {
        fields.extend(["latitude", "longitude"]);
    }
    if !location_restricted_instructions_allowed(user) {
        fields.push("restricted_instructions");
    }
    if !location_appointment_credentials_allowed(user) {
        fields.push("credentials_reference");
    }
    if !location_contact_sensitive_allowed(user) {
        fields.extend(["contact_email", "contact_phone"]);
    }
    fields
}

fn location_export_csv_cell(value: &str) -> String {
    let mut value = value.replace("\r\n", "\n").replace('\r', "\n");
    if matches!(
        value.as_bytes().first(),
        Some(b'=') | Some(b'+') | Some(b'-') | Some(b'@')
    ) {
        value.insert(0, '\'');
    }
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

fn location_export_csv_response(csv: String) -> Response {
    let mut response = csv.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static(r#"attachment; filename="saber-locations-export.csv""#),
    );
    response
}

fn location_has_permission(user: &AuthUser, permission: &str) -> bool {
    has_permission(user, permission)
        || has_permission(user, LOCATIONS_ADMIN)
        || has_permission(user, "search.admin")
}

fn require_location_permission(user: &AuthUser, permission: &str) -> Result<(), Response> {
    location_has_permission(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

async fn fetch_location_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    limit: i64,
    include_closed: bool,
) -> Result<Vec<LocationTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationTaskRecord>(
        r#"
        select tasks.id as task_id,
               tasks.title,
               tasks.status,
               tasks.task_type,
               tasks.priority,
               tasks.queue,
               tasks.assigned_user_id,
               assigned_user.email as assigned_user_email,
               tasks.due_at,
               case
                   when tasks.source_record_ref like $2::text || ':%'
                       then coalesce(nullif(split_part(tasks.source_record_ref, ':', 2), ''), 'general')
                   else 'general'
               end as condition,
               '/tasks/' || tasks.id::text as route,
               tasks.created_at,
               tasks.updated_at
        from tasks
        left join users assigned_user
          on assigned_user.id = tasks.assigned_user_id
         and assigned_user.company_name = tasks.company_name
        where tasks.company_name = $1
          and tasks.entity_type = 'location'
          and tasks.entity_id = $2
          and (
              $3::bool
              or lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
          )
        order by
          case when lower(coalesce(tasks.status, '')) in ('done', 'closed', 'completed', 'cancelled', 'canceled') then 1 else 0 end asc,
          tasks.due_at asc nulls last,
          tasks.updated_at desc,
          tasks.id asc
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(include_closed)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn count_open_location_tasks(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from tasks
        where company_name = $1
          and entity_type = 'location'
          and entity_id = $2
          and lower(coalesce(status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_one(db)
    .await
}

async fn fetch_duplicate_active_location_task(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    source_record_ref: &str,
) -> Result<Option<LocationTaskRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationTaskRecord>(
        r#"
        select tasks.id as task_id,
               tasks.title,
               tasks.status,
               tasks.task_type,
               tasks.priority,
               tasks.queue,
               tasks.assigned_user_id,
               assigned_user.email as assigned_user_email,
               tasks.due_at,
               coalesce(nullif(split_part(tasks.source_record_ref, ':', 2), ''), 'general') as condition,
               '/tasks/' || tasks.id::text as route,
               tasks.created_at,
               tasks.updated_at
        from tasks
        left join users assigned_user
          on assigned_user.id = tasks.assigned_user_id
         and assigned_user.company_name = tasks.company_name
        where tasks.company_name = $1
          and tasks.entity_type = 'location'
          and tasks.entity_id = $2
          and tasks.source = 'location_inspector'
          and tasks.source_record_ref = $3
          and lower(coalesce(tasks.status, '')) not in ('done', 'closed', 'completed', 'cancelled', 'canceled')
        order by tasks.created_at asc, tasks.id asc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(source_record_ref)
    .fetch_optional(db)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn insert_location_task(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    user: &AuthUser,
    title: &str,
    task_type: &str,
    priority: &str,
    queue: Option<&str>,
    assigned_user_id: Option<Uuid>,
    due_at: Option<DateTime<Utc>>,
    source_record_ref: &str,
) -> Result<LocationTaskRecord, sqlx::Error> {
    sqlx::query_as::<_, LocationTaskRecord>(
        r#"
        with inserted as (
            insert into tasks (
                id, company_name, entity_type, entity_id, title, status, task_type, priority,
                queue, assigned_user_id, due_at, source_record_ref, source, created_by_user_id
            )
            values ($1, $2, 'location', $3, $4, 'open', $5, $6, $7, $8, $9, $10, 'location_inspector', $11)
            returning id, company_name, title, status, task_type, priority, queue, assigned_user_id,
                      due_at, source_record_ref, created_at, updated_at
        )
        select inserted.id as task_id,
               inserted.title,
               inserted.status,
               inserted.task_type,
               inserted.priority,
               inserted.queue,
               inserted.assigned_user_id,
               assigned_user.email as assigned_user_email,
               inserted.due_at,
               coalesce(nullif(split_part(inserted.source_record_ref, ':', 2), ''), 'general') as condition,
               '/tasks/' || inserted.id::text as route,
               inserted.created_at,
               inserted.updated_at
        from inserted
        left join users assigned_user
          on assigned_user.id = inserted.assigned_user_id
         and assigned_user.company_name = inserted.company_name
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(location_id)
    .bind(title)
    .bind(task_type)
    .bind(priority)
    .bind(queue)
    .bind(assigned_user_id)
    .bind(due_at)
    .bind(source_record_ref)
    .bind(user.id)
    .fetch_one(db)
    .await
}

async fn location_task_assignee_belongs_to_company(
    db: &sqlx::PgPool,
    company_name: &str,
    assigned_user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from users
            where id = $1
              and company_name = $2
        )
        "#,
    )
    .bind(assigned_user_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn fetch_location_contact_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<LocationContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationContactRecord>(
        r#"
        select id,
               entity_id,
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
          and entity_type = 'location'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn fetch_location_customer_links(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Vec<LocationCustomerLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationCustomerLinkRecord>(
        r#"
        select link.id,
               link.location_id,
               link.customer_id,
               customers.name as customer_name,
               link.relationship_type,
               link.active,
               link.appointment_rules,
               link.access_rules,
               link.notes,
               link.created_at,
               link.updated_at
        from location_customer_links link
        join customers
          on customers.id = link.customer_id
         and customers.company_name = link.company_name
        where link.company_name = $1 and link.location_id = $2
        order by link.active desc, lower(customers.name), link.customer_id
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_all(db)
    .await
}

async fn fetch_location_carrier_links(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Vec<LocationCarrierLinkRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationCarrierLinkRecord>(
        r#"
        select link.id,
               link.location_id,
               link.carrier_id,
               carriers.name as carrier_name,
               link.relationship_type,
               link.active,
               link.terminal_rules,
               link.yard_rules,
               link.shop_rules,
               link.notes,
               link.created_at,
               link.updated_at
        from location_carrier_links link
        join carriers
          on carriers.id = link.carrier_id
         and carriers.company_name = link.company_name
        where link.company_name = $1 and link.location_id = $2
        order by link.active desc, lower(carriers.name), link.carrier_id
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_all(db)
    .await
}

async fn fetch_location_load_history(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    limit: i64,
) -> Result<Vec<LocationLoadHistoryRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationLoadHistoryRecord>(
        r#"
        with matched_stops as (
            select loads.id as load_id,
                   'pickup'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.origin_location_id = $2

            union all

            select loads.id as load_id,
                   'delivery'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.destination_location_id = $2

            union all

            select loads.id as load_id,
                   lower(geofences.geofence_type) as activity_type,
                   max(load_events.created_at) as activity_updated_at
            from loads
            join load_events
              on load_events.load_id = loads.id
            join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.location_id = $2
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where loads.company_name = $1
              and lower(geofences.geofence_type) in ('pickup', 'delivery', 'yard', 'terminal', 'shop')
            group by loads.id, lower(geofences.geofence_type)
        ),
        ranked_stops as (
            select distinct on (load_id, activity_type)
                   load_id,
                   activity_type,
                   activity_updated_at
            from matched_stops
            order by load_id, activity_type, activity_updated_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               ranked_stops.activity_type,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               appointment_event.appointment_start_at,
               appointment_event.appointment_end_at,
               arrival_event.arrival_at,
               departure_event.departure_at,
               detention_event.dwell_minutes,
               detention_event.detention_state,
               loads.status,
               loads.updated_at
        from ranked_stops
        join loads
          on loads.id = ranked_stops.load_id
         and loads.company_name = $1
        left join customers
          on customers.id = loads.customer_id
         and customers.company_name = loads.company_name
        left join lateral (
            select carrier_identity.carrier_id,
                   coalesce(carriers.name, carrier_identity.carrier_name) as carrier
            from (
                select
                    case
                        when coalesce(load_events.event_data->>'carrier_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                        then (load_events.event_data->>'carrier_id')::uuid
                        else null::uuid
                    end as carrier_id,
                    nullif(coalesce(load_events.event_data->>'carrier', load_events.event_data->>'carrier_name'), '') as carrier_name
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.id = carrier_identity.carrier_id
             and carriers.company_name = loads.company_name
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state,
                   coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) as appointment_start_at,
                   coalesce(load_appointments.confirmed_end_at, load_appointments.requested_end_at) as appointment_end_at
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = ranked_stops.activity_type
              and ranked_stops.activity_type in ('pickup', 'delivery')
            order by
                case load_appointments.state
                    when 'confirmed' then 1
                    when 'changed' then 2
                    when 'requested' then 3
                    else 4
                end,
                coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) desc nulls last,
                load_appointments.updated_at desc
            limit 1
        ) appointment_event on true
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'arrival_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'arrival_at')::timestamptz
                    else load_events.created_at
                end as arrival_at
            from load_events
            left join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where load_events.load_id = loads.id
              and (
                  geofences.location_id = $2
                  or load_events.event_data->>'location_id' = $2::text
              )
              and (
                  load_events.event_data ? 'arrival_at'
                  or coalesce(load_events.event_data->>'geofence_boundary_action', '') = 'enter'
                  or coalesce(load_events.event_data->>'geofence_event_type', '') in ('enter', 'entry', 'arrival_candidate', 'yard_arrival', 'detention_start_candidate')
              )
            order by load_events.created_at desc
            limit 1
        ) arrival_event on true
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'departure_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'occurred_at', load_events.event_data->>'departure_at')::timestamptz
                    else load_events.created_at
                end as departure_at
            from load_events
            left join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where load_events.load_id = loads.id
              and (
                  geofences.location_id = $2
                  or load_events.event_data->>'location_id' = $2::text
              )
              and (
                  load_events.event_data ? 'departure_at'
                  or coalesce(load_events.event_data->>'geofence_boundary_action', '') = 'exit'
                  or coalesce(load_events.event_data->>'geofence_event_type', '') in ('exit', 'departure_candidate', 'yard_departure')
              )
            order by load_events.created_at desc
            limit 1
        ) departure_event on true
        left join lateral (
            select load_detention_events.dwell_minutes,
                   load_detention_events.detention_state
            from load_detention_events
            where load_detention_events.company_name = loads.company_name
              and load_detention_events.load_id = loads.id
              and load_detention_events.stop_type = ranked_stops.activity_type
              and ranked_stops.activity_type in ('pickup', 'delivery')
            order by load_detention_events.updated_at desc
            limit 1
        ) detention_event on true
        order by coalesce(
                     departure_event.departure_at,
                     arrival_event.arrival_at,
                     appointment_event.appointment_start_at,
                     ranked_stops.activity_updated_at,
                     loads.updated_at
                 ) desc,
                 loads.updated_at desc,
                 loads.id
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_location_open_loads(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    activity: Option<&str>,
    limit: i64,
) -> Result<Vec<LocationOpenLoadRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationOpenLoadRecord>(
        r#"
        with matched_stops as (
            select loads.id as load_id,
                   'pickup'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.origin_location_id = $2
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')

            union all

            select loads.id as load_id,
                   'delivery'::text as activity_type,
                   loads.updated_at as activity_updated_at
            from loads
            where loads.company_name = $1
              and loads.destination_location_id = $2
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')

            union all

            select loads.id as load_id,
                   lower(geofences.geofence_type) as activity_type,
                   max(load_events.created_at) as activity_updated_at
            from loads
            join load_events
              on load_events.load_id = loads.id
            join tracking_geofence_configurations geofences
              on geofences.company_name = loads.company_name
             and geofences.location_id = $2
             and geofences.geofence_id::text = load_events.event_data->>'geofence_id'
            where loads.company_name = $1
              and lower(loads.status) not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')
              and lower(geofences.geofence_type) in ('yard', 'terminal')
            group by loads.id, lower(geofences.geofence_type)
        ),
        ranked_stops as (
            select distinct on (load_id, activity_type)
                   load_id,
                   activity_type,
                   activity_updated_at
            from matched_stops
            order by load_id, activity_type, activity_updated_at desc
        )
        select loads.id as load_id,
               loads.load_number,
               '/loads/' || loads.id::text as load_route,
               '/tracking?selected_id=' || loads.id::text as tracking_route,
               ranked_stops.activity_type,
               loads.customer_id,
               customers.name as customer,
               carrier_event.carrier_id,
               carrier_event.carrier,
               appointment_event.appointment_id,
               appointment_event.appointment_state,
               appointment_event.appointment_start_at,
               appointment_event.appointment_end_at,
               tracking_event.tracking_state,
               tracking_event.next_check_call_due_at,
               loads.status,
               loads.updated_at
        from ranked_stops
        join loads
          on loads.id = ranked_stops.load_id
         and loads.company_name = $1
        left join customers
          on customers.id = loads.customer_id
         and customers.company_name = loads.company_name
        left join lateral (
            select carrier_identity.carrier_id,
                   coalesce(carriers.name, carrier_identity.carrier_name) as carrier
            from (
                select
                    case
                        when coalesce(load_events.event_data->>'carrier_id', '') ~* '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$'
                        then (load_events.event_data->>'carrier_id')::uuid
                        else null::uuid
                    end as carrier_id,
                    nullif(coalesce(load_events.event_data->>'carrier', load_events.event_data->>'carrier_name'), '') as carrier_name
                from load_events
                where load_events.load_id = loads.id
                  and (
                      load_events.event_data ? 'carrier_id'
                      or load_events.event_data ? 'carrier'
                      or load_events.event_data ? 'carrier_name'
                  )
                order by load_events.created_at desc
                limit 1
            ) carrier_identity
            left join carriers
              on carriers.id = carrier_identity.carrier_id
             and carriers.company_name = loads.company_name
        ) carrier_event on true
        left join lateral (
            select load_appointments.id as appointment_id,
                   load_appointments.state as appointment_state,
                   coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) as appointment_start_at,
                   coalesce(load_appointments.confirmed_end_at, load_appointments.requested_end_at) as appointment_end_at
            from load_appointments
            where load_appointments.company_name = loads.company_name
              and load_appointments.load_id = loads.id
              and load_appointments.stop_type = ranked_stops.activity_type
              and ranked_stops.activity_type in ('pickup', 'delivery')
            order by
                case load_appointments.state
                    when 'confirmed' then 1
                    when 'changed' then 2
                    when 'requested' then 3
                    else 4
                end,
                coalesce(load_appointments.confirmed_start_at, load_appointments.requested_start_at) asc nulls last,
                load_appointments.updated_at desc
            limit 1
        ) appointment_event on true
        left join lateral (
            select nullif(coalesce(load_events.event_data->>'tracking_state', load_events.event_data->>'status'), '') as tracking_state,
                   case
                       when coalesce(load_events.event_data->>'next_check_call_due_at', '') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                       then (load_events.event_data->>'next_check_call_due_at')::timestamptz
                       else null::timestamptz
                   end as next_check_call_due_at
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'next_check_call_due_at'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        where (
            $3::text is null
            or ranked_stops.activity_type = $3
            or ($3::text = 'appointment' and appointment_event.appointment_id is not null)
        )
        order by coalesce(
                     appointment_event.appointment_start_at,
                     tracking_event.next_check_call_due_at,
                     ranked_stops.activity_updated_at,
                     loads.updated_at
                 ) asc nulls last,
                 loads.updated_at desc,
                 loads.id
        limit $4
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(activity)
    .bind(limit)
    .fetch_all(db)
    .await
}

async fn fetch_location_documents(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Vec<LocationDocumentRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationDocumentRecord>(
        r#"
        select link.id as link_id,
               link.location_id,
               documents.id as document_id,
               documents.file_name,
               documents.document_type,
               link.location_document_type,
               documents.status,
               coalesce(nullif(documents.virus_scan_status, ''), 'pending') as virus_scan_status,
               case
                   when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) in ('failed', 'infected') then 'scan_failed'
                   when lower(coalesce(nullif(documents.virus_scan_status, ''), 'pending')) <> 'clean' then 'scan_pending'
                   when lower(documents.status) in ('rejected', 'deleted', 'purged', 'archived', 'legal_hold') then 'blocked_status'
                   else null::text
               end as blocked_state,
               coalesce(nullif(documents.source, ''), 'upload') as source,
               documents.received_at,
               link.notes,
               documents.created_at as document_created_at,
               documents.updated_at as document_updated_at,
               link.created_at as linked_at
        from location_document_links link
        join documents
          on documents.id = link.document_id
         and documents.company_name = link.company_name
        where link.company_name = $1
          and link.location_id = $2
        order by
            case link.location_document_type
                when 'facility_instructions' then 1
                when 'routing_guide' then 2
                when 'security_procedure' then 3
                when 'dock_map' then 4
                when 'appointment_instructions' then 5
                when 'permit' then 6
                when 'photo' then 7
                else 8
            end,
            documents.updated_at desc,
            documents.id
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_all(db)
    .await
}

async fn fetch_location_hours_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationHoursRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationHoursRow>(
        r#"
        select id,
               location_id,
               timezone,
               standard_business_hours,
               shipping_hours,
               receiving_hours,
               appointment_hours,
               guard_shack_hours,
               lunch_windows,
               weekends,
               holidays,
               blackout_dates,
               temporary_closures,
               created_at,
               updated_at
        from location_hours
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_hours_record_from_row(row: LocationHoursRow) -> LocationHoursRecord {
    LocationHoursRecord {
        id: row.id,
        location_id: row.location_id,
        timezone: row.timezone,
        standard_business_hours: location_hours_json(&row.standard_business_hours, "{}"),
        shipping_hours: location_hours_json(&row.shipping_hours, "{}"),
        receiving_hours: location_hours_json(&row.receiving_hours, "{}"),
        appointment_hours: location_hours_json(&row.appointment_hours, "{}"),
        guard_shack_hours: location_hours_json(&row.guard_shack_hours, "{}"),
        lunch_windows: location_hours_json(&row.lunch_windows, "[]"),
        weekends: location_hours_json(&row.weekends, "{}"),
        holidays: location_hours_json(&row.holidays, "[]"),
        blackout_dates: location_hours_json(&row.blackout_dates, "[]"),
        temporary_closures: location_hours_json(&row.temporary_closures, "[]"),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_hours_setup_blockers(hours: Option<&LocationHoursRecord>) -> Vec<&'static str> {
    let Some(hours) = hours else {
        return vec!["missing_location_hours"];
    };
    let mut blockers = Vec::new();
    if hours.timezone.is_none() {
        blockers.push("missing_location_hours_timezone");
    }
    if hours.standard_business_hours == json!({}) && hours.shipping_hours == json!({}) {
        blockers.push("missing_location_operating_hours");
    }
    blockers
}

fn location_hours_project_update(
    before: &LocationHoursRecord,
    update: &NormalizedLocationHoursUpdate,
) -> LocationHoursRecord {
    let mut projected = before.clone();
    if update.timezone.is_some() {
        projected.timezone = update.timezone.clone();
    }
    if let Some(value) = update.standard_business_hours.as_deref() {
        projected.standard_business_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.shipping_hours.as_deref() {
        projected.shipping_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.receiving_hours.as_deref() {
        projected.receiving_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.appointment_hours.as_deref() {
        projected.appointment_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.guard_shack_hours.as_deref() {
        projected.guard_shack_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.lunch_windows.as_deref() {
        projected.lunch_windows = location_hours_json(value, "[]");
    }
    if let Some(value) = update.weekends.as_deref() {
        projected.weekends = location_hours_json(value, "{}");
    }
    if let Some(value) = update.holidays.as_deref() {
        projected.holidays = location_hours_json(value, "[]");
    }
    if let Some(value) = update.blackout_dates.as_deref() {
        projected.blackout_dates = location_hours_json(value, "[]");
    }
    if let Some(value) = update.temporary_closures.as_deref() {
        projected.temporary_closures = location_hours_json(value, "[]");
    }
    projected
}

fn location_hours_json(value: &str, default_value: &str) -> serde_json::Value {
    serde_json::from_str(value)
        .or_else(|_| serde_json::from_str(default_value))
        .unwrap_or(serde_json::Value::Null)
}

async fn fetch_location_calendar_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationCalendarRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationCalendarRow>(
        r#"
        select id,
               location_id,
               timezone,
               holidays,
               temporary_closures,
               blackout_dates,
               special_operating_windows,
               created_at,
               updated_at
        from location_calendars
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_calendar_record_from_row(row: LocationCalendarRow) -> LocationCalendarRecord {
    LocationCalendarRecord {
        id: row.id,
        location_id: row.location_id,
        timezone: row.timezone,
        holidays: location_hours_json(&row.holidays, "[]"),
        temporary_closures: location_hours_json(&row.temporary_closures, "[]"),
        blackout_dates: location_hours_json(&row.blackout_dates, "[]"),
        special_operating_windows: location_hours_json(&row.special_operating_windows, "[]"),
        linked_workflows: location_calendar_linked_workflows()
            .into_iter()
            .map(str::to_string)
            .collect(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_calendar_project_update(
    before: &LocationCalendarRecord,
    update: &NormalizedLocationCalendarUpdate,
) -> LocationCalendarRecord {
    let mut projected = before.clone();
    if update.timezone.is_some() {
        projected.timezone = update.timezone.clone();
    }
    if let Some(value) = update.holidays.as_deref() {
        projected.holidays = location_hours_json(value, "[]");
    }
    if let Some(value) = update.temporary_closures.as_deref() {
        projected.temporary_closures = location_hours_json(value, "[]");
    }
    if let Some(value) = update.blackout_dates.as_deref() {
        projected.blackout_dates = location_hours_json(value, "[]");
    }
    if let Some(value) = update.special_operating_windows.as_deref() {
        projected.special_operating_windows = location_hours_json(value, "[]");
    }
    projected
}

fn location_calendar_linked_workflows() -> Vec<&'static str> {
    vec!["appointments", "detention", "tracking", "tasks"]
}

fn location_calendar_setup_blockers(
    calendar: Option<&LocationCalendarRecord>,
) -> Vec<&'static str> {
    let Some(calendar) = calendar else {
        return vec!["missing_location_calendar"];
    };
    let mut blockers = Vec::new();
    if calendar.timezone.is_none() {
        blockers.push("missing_location_calendar_timezone");
    }
    blockers
}

async fn fetch_location_appointment_rules_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationAppointmentRulesRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationAppointmentRulesRow>(
        r#"
        select id,
               location_id,
               appointment_required,
               fcfs_allowed,
               appointment_method,
               scheduling_lead_time_hours,
               reschedule_rules,
               late_arrival_rules,
               cutoff_times,
               check_in_requirements,
               confirmation_number_required,
               appointment_contact_id,
               appointment_contact,
               scheduling_portal_url,
               credentials_reference,
               created_at,
               updated_at
        from location_appointment_rules
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_appointment_rules_record_from_row(
    row: LocationAppointmentRulesRow,
) -> LocationAppointmentRulesRecord {
    LocationAppointmentRulesRecord {
        id: row.id,
        location_id: row.location_id,
        appointment_required: row.appointment_required,
        fcfs_allowed: row.fcfs_allowed,
        appointment_method: row.appointment_method,
        scheduling_lead_time_hours: row.scheduling_lead_time_hours,
        reschedule_rules: location_hours_json(&row.reschedule_rules, "{}"),
        late_arrival_rules: location_hours_json(&row.late_arrival_rules, "{}"),
        cutoff_times: location_hours_json(&row.cutoff_times, "{}"),
        check_in_requirements: location_hours_json(&row.check_in_requirements, "{}"),
        confirmation_number_required: row.confirmation_number_required,
        appointment_contact_id: row.appointment_contact_id,
        appointment_contact: row.appointment_contact,
        scheduling_portal_url: row.scheduling_portal_url,
        credentials_reference_present: row.credentials_reference.is_some(),
        credentials_reference: row.credentials_reference,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_appointment_rules_project_update(
    before: &LocationAppointmentRulesRecord,
    update: &NormalizedLocationAppointmentRulesUpdate,
) -> LocationAppointmentRulesRecord {
    let mut projected = before.clone();
    if let Some(value) = update.appointment_required {
        projected.appointment_required = value;
    }
    if let Some(value) = update.fcfs_allowed {
        projected.fcfs_allowed = value;
    }
    if update.appointment_method.is_some() {
        projected.appointment_method = update.appointment_method.clone();
    }
    if let Some(value) = update.scheduling_lead_time_hours {
        projected.scheduling_lead_time_hours = Some(value);
    }
    if let Some(value) = update.reschedule_rules.as_deref() {
        projected.reschedule_rules = location_hours_json(value, "{}");
    }
    if let Some(value) = update.late_arrival_rules.as_deref() {
        projected.late_arrival_rules = location_hours_json(value, "{}");
    }
    if let Some(value) = update.cutoff_times.as_deref() {
        projected.cutoff_times = location_hours_json(value, "{}");
    }
    if let Some(value) = update.check_in_requirements.as_deref() {
        projected.check_in_requirements = location_hours_json(value, "{}");
    }
    if let Some(value) = update.confirmation_number_required {
        projected.confirmation_number_required = value;
    }
    if update.appointment_contact_id.is_some() {
        projected.appointment_contact_id = update.appointment_contact_id;
    }
    if update.appointment_contact.is_some() {
        projected.appointment_contact = update.appointment_contact.clone();
    }
    if update.scheduling_portal_url.is_some() {
        projected.scheduling_portal_url = update.scheduling_portal_url.clone();
    }
    if update.credentials_reference.is_some() {
        projected.credentials_reference = update.credentials_reference.clone();
        projected.credentials_reference_present = projected.credentials_reference.is_some();
    }
    projected
}

fn location_appointment_rules_response_record(
    rules: &LocationAppointmentRulesRecord,
    user: &AuthUser,
) -> LocationAppointmentRulesRecord {
    let mut response = rules.clone();
    response.credentials_reference_present = response.credentials_reference.is_some();
    if !location_appointment_credentials_allowed(user) {
        response.credentials_reference = None;
    }
    response
}

fn location_appointment_rule_setup_blockers(
    rules: Option<&LocationAppointmentRulesRecord>,
) -> Vec<&'static str> {
    let Some(rules) = rules else {
        return vec!["missing_location_appointment_rules"];
    };
    if !rules.appointment_required {
        return Vec::new();
    }
    let mut blockers = Vec::new();
    if rules.appointment_method.is_none() {
        blockers.push("missing_location_appointment_method");
    }
    if rules.scheduling_lead_time_hours.is_none() {
        blockers.push("missing_location_appointment_lead_time");
    }
    if rules.appointment_contact_id.is_none() && rules.appointment_contact.is_none() {
        blockers.push("missing_location_appointment_contact");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.scheduling_portal_url.is_none()
    {
        blockers.push("missing_location_scheduling_portal_url");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.credentials_reference.is_none()
    {
        blockers.push("missing_location_credentials_reference");
    }
    blockers
}

async fn fetch_location_access_rules_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationAccessRulesRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationAccessRulesRow>(
        r#"
        select id,
               location_id,
               dock_count,
               dock_hours,
               trailer_drop_allowed,
               overnight_parking_allowed,
               driver_restroom_available,
               lumper_required,
               scale_on_site,
               pallet_exchange_required,
               load_locks_required,
               straps_required,
               ppe_required,
               ppe_requirements,
               truck_route_notes,
               hazmat_restrictions,
               reefer_plugin_available,
               reefer_plugin_instructions,
               created_at,
               updated_at
        from location_access_rules
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_access_rules_record_from_row(row: LocationAccessRulesRow) -> LocationAccessRulesRecord {
    LocationAccessRulesRecord {
        id: row.id,
        location_id: row.location_id,
        dock_count: row.dock_count,
        dock_hours: location_hours_json(&row.dock_hours, "{}"),
        trailer_drop_allowed: row.trailer_drop_allowed,
        overnight_parking_allowed: row.overnight_parking_allowed,
        driver_restroom_available: row.driver_restroom_available,
        lumper_required: row.lumper_required,
        scale_on_site: row.scale_on_site,
        pallet_exchange_required: row.pallet_exchange_required,
        load_locks_required: row.load_locks_required,
        straps_required: row.straps_required,
        ppe_required: row.ppe_required,
        ppe_requirements: row.ppe_requirements,
        truck_route_notes: row.truck_route_notes,
        hazmat_restrictions: row.hazmat_restrictions,
        reefer_plugin_available: row.reefer_plugin_available,
        reefer_plugin_instructions: row.reefer_plugin_instructions,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_access_rules_project_update(
    before: &LocationAccessRulesRecord,
    update: &NormalizedLocationAccessRulesUpdate,
) -> LocationAccessRulesRecord {
    let mut projected = before.clone();
    if let Some(value) = update.dock_count {
        projected.dock_count = Some(value);
    }
    if let Some(value) = update.dock_hours.as_deref() {
        projected.dock_hours = location_hours_json(value, "{}");
    }
    if let Some(value) = update.trailer_drop_allowed {
        projected.trailer_drop_allowed = value;
    }
    if let Some(value) = update.overnight_parking_allowed {
        projected.overnight_parking_allowed = value;
    }
    if let Some(value) = update.driver_restroom_available {
        projected.driver_restroom_available = value;
    }
    if let Some(value) = update.lumper_required {
        projected.lumper_required = value;
    }
    if let Some(value) = update.scale_on_site {
        projected.scale_on_site = value;
    }
    if let Some(value) = update.pallet_exchange_required {
        projected.pallet_exchange_required = value;
    }
    if let Some(value) = update.load_locks_required {
        projected.load_locks_required = value;
    }
    if let Some(value) = update.straps_required {
        projected.straps_required = value;
    }
    if let Some(value) = update.ppe_required {
        projected.ppe_required = value;
    }
    if update.ppe_requirements.is_some() {
        projected.ppe_requirements = update.ppe_requirements.clone();
    }
    if update.truck_route_notes.is_some() {
        projected.truck_route_notes = update.truck_route_notes.clone();
    }
    if update.hazmat_restrictions.is_some() {
        projected.hazmat_restrictions = update.hazmat_restrictions.clone();
    }
    if let Some(value) = update.reefer_plugin_available {
        projected.reefer_plugin_available = value;
    }
    if update.reefer_plugin_instructions.is_some() {
        projected.reefer_plugin_instructions = update.reefer_plugin_instructions.clone();
    }
    projected
}

fn location_access_rule_setup_blockers(
    rules: Option<&LocationAccessRulesRecord>,
) -> Vec<&'static str> {
    let Some(rules) = rules else {
        return vec!["missing_location_access_rules"];
    };
    let mut blockers = Vec::new();
    if rules.dock_count.is_none() {
        blockers.push("missing_location_dock_count");
    }
    if rules.ppe_required && rules.ppe_requirements.is_none() {
        blockers.push("missing_location_ppe_requirements");
    }
    if rules.reefer_plugin_available && rules.reefer_plugin_instructions.is_none() {
        blockers.push("missing_location_reefer_plugin_instructions");
    }
    blockers
}

async fn fetch_location_restricted_instructions_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationRestrictedInstructionsRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationRestrictedInstructionsRow>(
        r#"
        select id,
               location_id,
               gate_code,
               security_instructions,
               restricted_routing_notes,
               sensitive_facility_instructions,
               last_update_reason,
               created_at,
               updated_at
        from location_restricted_instructions
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn fetch_location_instructions_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationInstructionsRow>, sqlx::Error> {
    sqlx::query_as::<_, LocationInstructionsRow>(
        r#"
        select id,
               location_id,
               internal_dispatch_instructions,
               driver_facing_instructions,
               restricted_instructions,
               link_to_loads,
               link_to_new_load,
               last_update_reason,
               created_at,
               updated_at
        from location_instructions
        where company_name = $1 and location_id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_restricted_instructions_record_from_row(
    row: LocationRestrictedInstructionsRow,
) -> LocationRestrictedInstructionsRecord {
    LocationRestrictedInstructionsRecord {
        id: row.id,
        location_id: row.location_id,
        gate_code: row.gate_code,
        security_instructions: row.security_instructions,
        restricted_routing_notes: row.restricted_routing_notes,
        sensitive_facility_instructions: row.sensitive_facility_instructions,
        restricted_fields_redacted: false,
        redaction_reason: None,
        last_update_reason: row.last_update_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_instructions_response_record(
    row: &LocationInstructionsRow,
    user: &AuthUser,
) -> LocationInstructionsRecord {
    let restricted_allowed = location_restricted_instructions_allowed(user);
    LocationInstructionsRecord {
        id: row.id,
        location_id: row.location_id,
        internal_dispatch_instructions: row.internal_dispatch_instructions.clone(),
        driver_facing_instructions: row.driver_facing_instructions.clone(),
        restricted_instructions: if restricted_allowed {
            row.restricted_instructions.clone()
        } else {
            row.restricted_instructions
                .as_ref()
                .map(|_| "[restricted]".to_string())
        },
        restricted_fields_redacted: !restricted_allowed && row.restricted_instructions.is_some(),
        redaction_reason: (!restricted_allowed && row.restricted_instructions.is_some())
            .then_some("location_restricted_instructions_permission_required"),
        link_to_loads: row.link_to_loads,
        link_to_new_load: row.link_to_new_load,
        loads_route: format!("/loads?location_id={}", row.location_id),
        new_load_route: format!("/loads/new?location_id={}", row.location_id),
        last_update_reason: row.last_update_reason.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn location_instructions_project_update(
    existing: &LocationInstructionsRow,
    update: &NormalizedLocationInstructionsUpdate,
) -> LocationInstructionsRow {
    let mut projected = existing.clone();
    if update.internal_dispatch_instructions.is_some() {
        projected.internal_dispatch_instructions = update.internal_dispatch_instructions.clone();
    }
    if update.driver_facing_instructions.is_some() {
        projected.driver_facing_instructions = update.driver_facing_instructions.clone();
    }
    if update.restricted_instructions.is_some() {
        projected.restricted_instructions = update.restricted_instructions.clone();
    }
    if let Some(value) = update.link_to_loads {
        projected.link_to_loads = value;
    }
    if let Some(value) = update.link_to_new_load {
        projected.link_to_new_load = value;
    }
    if update.reason.is_some() {
        projected.last_update_reason = update.reason.clone();
    }
    projected
}

fn location_restricted_instructions_response_record(
    record: &LocationRestrictedInstructionsRecord,
    user: &AuthUser,
) -> LocationRestrictedInstructionsRecord {
    let mut response = record.clone();
    if !location_restricted_instructions_allowed(user) {
        response.gate_code = record
            .gate_code
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.security_instructions = record
            .security_instructions
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.restricted_routing_notes = record
            .restricted_routing_notes
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.sensitive_facility_instructions = record
            .sensitive_facility_instructions
            .as_ref()
            .map(|_| "[restricted]".to_string());
        response.restricted_fields_redacted = true;
        response.redaction_reason = Some("location_restricted_instructions_permission_required");
    }
    response
}

fn location_restricted_instructions_project_update(
    before: &LocationRestrictedInstructionsRecord,
    update: &NormalizedLocationRestrictedInstructionsUpdate,
) -> LocationRestrictedInstructionsRecord {
    let mut projected = before.clone();
    if update.gate_code.is_some() {
        projected.gate_code = update.gate_code.clone();
    }
    if update.security_instructions.is_some() {
        projected.security_instructions = update.security_instructions.clone();
    }
    if update.restricted_routing_notes.is_some() {
        projected.restricted_routing_notes = update.restricted_routing_notes.clone();
    }
    if update.sensitive_facility_instructions.is_some() {
        projected.sensitive_facility_instructions = update.sensitive_facility_instructions.clone();
    }
    projected.last_update_reason = Some(update.reason.clone());
    projected
}

async fn fetch_location_geofence_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationGeofenceRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationGeofenceRecord>(
        r#"
        select id as location_id,
               latitude as center_latitude,
               longitude as center_longitude,
               geofence_radius_meters as radius_meters,
               geofence_confidence as confidence,
               coalesce(geofence_enabled, false) as enabled,
               geofence_source as source,
               updated_at
        from locations
        where company_name = $1 and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

fn location_geofence_project_update(
    before: &LocationGeofenceRecord,
    update: &NormalizedLocationGeofenceUpdate,
) -> LocationGeofenceRecord {
    let mut projected = before.clone();
    if update.center_latitude.is_some() {
        projected.center_latitude = update.center_latitude;
    }
    if update.center_longitude.is_some() {
        projected.center_longitude = update.center_longitude;
    }
    if update.radius_meters.is_some() {
        projected.radius_meters = update.radius_meters;
    }
    if update.confidence.is_some() {
        projected.confidence = update.confidence;
    }
    if let Some(enabled) = update.enabled {
        projected.enabled = enabled;
    }
    if update.source.is_some() {
        projected.source = update.source.clone();
    }
    projected
}

async fn fetch_location_geocode_for_company(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<LocationGeocodeSummary, sqlx::Error> {
    let summary = sqlx::query_as::<_, LocationGeocodeSummary>(
        r#"
        select latitude,
               longitude,
               geocode_confidence,
               geocode_source,
               geocoded_at,
               coalesce(geocode_state, 'missing') as geocode_state,
               coalesce(geocode_required, true) as geocode_required
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    Ok(summary.unwrap_or_else(missing_location_geocode_summary))
}

async fn fetch_location_risk_flag_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<(String, LocationRiskFlagInputs)>, sqlx::Error> {
    let row = sqlx::query_as::<_, LocationRiskFlagSourceRow>(
        r#"
        with selected_location as (
            select *
            from locations
            where company_name = $1
              and id = $2
        ),
        active_contacts as (
            select count(*)::bigint as contact_count
            from contacts
            where company_name = $1
              and entity_type = 'location'
              and entity_id = $2
              and active
              and not do_not_contact
        ),
        appointment_rules as (
            select appointment_required,
                   nullif(trim(coalesce(appointment_method, '')), '') as appointment_method
            from location_appointment_rules
            where company_name = $1
              and location_id = $2
            limit 1
        ),
        access_rules as (
            select nullif(trim(coalesce(dock_hours::text, '')), '') as dock_hours,
                   nullif(trim(coalesce(hazmat_restrictions, truck_route_notes, ppe_requirements, '')), '') as restriction_text
            from location_access_rules
            where company_name = $1
              and location_id = $2
            limit 1
        ),
        duplicate_state as (
            select exists (
                select 1
                from selected_location selected
                join locations other
                  on other.company_name = $1
                 and other.id <> selected.id
                where (
                    nullif(trim(coalesce(selected.normalized_address, '')), '') is not null
                    and lower(trim(coalesce(other.normalized_address, ''))) = lower(trim(selected.normalized_address))
                )
                or lower(trim(other.name)) = lower(trim(selected.name))
            ) as duplicate_candidate
        ),
        matched_loads as (
            select loads.id
            from loads
            where loads.company_name = $1
              and (loads.origin_location_id = $2 or loads.destination_location_id = $2)
        ),
        load_counts as (
            select count(distinct id)::bigint as location_load_count
            from matched_loads
        ),
        detention_counts as (
            select count(*)::bigint as detention_event_count
            from matched_loads
            join load_detention_events detention
              on detention.company_name = $1
             and detention.load_id = matched_loads.id
             and detention.detention_state in ('at_risk', 'accruing', 'accruing_billable', 'billable', 'detention_recorded')
             and detention.created_at >= now() - interval '90 days'
        ),
        missed_appointment_counts as (
            select count(distinct matched_loads.id)::bigint as missed_appointment_count
            from matched_loads
            join load_events
              on load_events.company_name = $1
             and load_events.load_id = matched_loads.id
             and load_events.created_at >= now() - interval '90 days'
            where lower(load_events.event_type) in ('missed_pickup', 'pickup_missed', 'missed_delivery', 'delivery_missed', 'missed_appointment')
               or lower(coalesce(load_events.event_data->>'appointment_state', '')) in ('missed', 'missed_pickup', 'missed_delivery')
        ),
        restricted_instruction_state as (
            select exists (
                select 1
                from location_restricted_instructions restricted
                where restricted.company_name = $1
                  and restricted.location_id = $2
                  and (
                      nullif(trim(coalesce(restricted.gate_code, '')), '') is not null
                      or nullif(trim(coalesce(restricted.security_instructions, '')), '') is not null
                      or nullif(trim(coalesce(restricted.restricted_routing_notes, '')), '') is not null
                      or nullif(trim(coalesce(restricted.sensitive_facility_instructions, '')), '') is not null
                  )
            ) as has_restricted_instructions
        )
        select selected.name as location_name,
               (
                   coalesce(selected.geocode_required, true)
                   and (
                       selected.latitude is null
                       or selected.longitude is null
                       or coalesce(selected.geocode_state, 'missing') in ('missing', 'failed', 'invalid')
                   )
               ) as missing_geocode,
               (
                   selected.timezone is null
                   or coalesce(selected.timezone_state, 'missing') in ('missing', 'invalid', 'failed')
               ) as invalid_timezone,
               coalesce((select dock_hours from access_rules), '') in ('', '{}', 'null') as missing_hours,
               (
                   coalesce((select appointment_required from appointment_rules), false)
                   and coalesce((select appointment_method from appointment_rules), '') not in ('phone', 'email', 'portal', 'edi', 'customer_managed', 'facility_managed', 'not_required', 'fcfs')
               ) as appointment_required_without_method,
               (
                   nullif(trim(coalesce(selected.primary_contact, '')), '') is null
                   and coalesce((select contact_count from active_contacts), 0) = 0
               ) as no_contact,
               lower(coalesce(selected.status, '')) = 'blocked' as blocked_status,
               coalesce((select duplicate_candidate from duplicate_state), false) as duplicate_candidate,
               (
                   coalesce((select detention_event_count from detention_counts), 0) >= 5
                   or (
                       coalesce((select location_load_count from load_counts), 0) > 0
                       and coalesce((select detention_event_count from detention_counts), 0)::numeric
                           / greatest((select location_load_count from load_counts), 1)::numeric >= 0.20
                   )
               ) as high_detention,
               coalesce((select missed_appointment_count from missed_appointment_counts), 0) > 0 as missed_appointments,
               (
                   coalesce(selected.address_correction_required, false)
                   or coalesce(selected.address_validation_state, 'missing') not in ('valid', 'corrected')
                   or coalesce(selected.geocode_state, 'missing') = 'low_confidence'
                   or coalesce(selected.geocode_confidence, 1.0) < 0.75
               ) as low_address_confidence,
               (
                   coalesce((select restriction_text from access_rules), '') = ''
                   and nullif(trim(coalesce(selected.restricted_instructions, '')), '') is null
                   and not coalesce((select has_restricted_instructions from restricted_instruction_state), false)
               ) as missing_restrictions,
               coalesce((select detention_event_count from detention_counts), 0)::bigint as detention_event_count,
               coalesce((select location_load_count from load_counts), 0)::bigint as location_load_count,
               coalesce((select missed_appointment_count from missed_appointment_counts), 0)::bigint as missed_appointment_count
        from selected_location selected
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|row| {
        (
            row.location_name,
            LocationRiskFlagInputs {
                missing_geocode: row.missing_geocode,
                invalid_timezone: row.invalid_timezone,
                missing_hours: row.missing_hours,
                appointment_required_without_method: row.appointment_required_without_method,
                no_contact: row.no_contact,
                blocked_status: row.blocked_status,
                duplicate_candidate: row.duplicate_candidate,
                high_detention: row.high_detention,
                missed_appointments: row.missed_appointments,
                low_address_confidence: row.low_address_confidence,
                missing_restrictions: row.missing_restrictions,
                detention_event_count: row.detention_event_count,
                location_load_count: row.location_load_count,
                missed_appointment_count: row.missed_appointment_count,
            },
        )
    }))
}

async fn fetch_location_data_quality_inputs(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<(String, LocationDataQualityInputs)>, sqlx::Error> {
    let row = sqlx::query_as::<_, LocationDataQualitySourceRow>(
        r#"
        with selected_location as (
            select *
            from locations
            where company_name = $1
              and id = $2
        ),
        customer_names as (
            select string_agg(customers.name, ', ' order by lower(customers.name)) as customer
            from selected_location selected
            join unnest(coalesce(selected.linked_customer_ids, '{}'::uuid[])) linked(customer_id) on true
            join customers
              on customers.company_name = selected.company_name
             and customers.id = linked.customer_id
        ),
        carrier_names as (
            select string_agg(carriers.name, ', ' order by lower(carriers.name)) as carrier
            from selected_location selected
            join unnest(coalesce(selected.linked_carrier_ids, '{}'::uuid[])) linked(carrier_id) on true
            join carriers
              on carriers.company_name = selected.company_name
             and carriers.id = linked.carrier_id
        ),
        active_contacts as (
            select count(*)::bigint as contact_count
            from contacts
            where company_name = $1
              and entity_type = 'location'
              and entity_id = $2
              and active
              and not do_not_contact
        ),
        hours_state as (
            select exists (
                select 1
                from location_hours
                where company_name = $1
                  and location_id = $2
            ) as has_hours
        ),
        appointment_rules as (
            select appointment_required,
                   appointment_contact_id,
                   nullif(trim(coalesce(appointment_contact, '')), '') as appointment_contact,
                   nullif(trim(coalesce(appointment_method, '')), '') as appointment_method
            from location_appointment_rules
            where company_name = $1
              and location_id = $2
            limit 1
        ),
        access_rules as (
            select exists (
                select 1
                from location_access_rules
                where company_name = $1
                  and location_id = $2
            ) as has_access_rules,
            (
                select nullif(trim(coalesce(dock_hours::text, '')), '')
                from location_access_rules
                where company_name = $1
                  and location_id = $2
                limit 1
            ) as dock_hours
        ),
        duplicate_state as (
            select exists (
                select 1
                from selected_location selected
                join locations other
                  on other.company_name = selected.company_name
                 and other.id <> selected.id
                where (
                    nullif(trim(coalesce(selected.normalized_address, '')), '') is not null
                    and lower(trim(coalesce(other.normalized_address, ''))) = lower(trim(selected.normalized_address))
                )
                or lower(trim(other.name)) = lower(trim(selected.name))
            ) as duplicate_candidate
        )
        select selected.name as location_name,
               nullif(trim(coalesce(selected.owner, '')), '') as owner,
               (select customer from customer_names) as customer,
               (select carrier from carrier_names) as carrier,
               nullif(trim(coalesce(selected.location_type, '')), '') as location_type,
               nullif(trim(concat_ws(', ', nullif(selected.city, ''), nullif(selected.state, ''))), '') as region,
               nullif(trim(coalesce(selected.status, '')), '') as status,
               (
                   nullif(trim(coalesce(selected.name, '')), '') is null
                   or nullif(trim(coalesce(selected.location_type, '')), '') is null
                   or nullif(trim(coalesce(selected.status, '')), '') is null
                   or nullif(trim(coalesce(selected.address, '')), '') is null
                   or nullif(trim(coalesce(selected.city, '')), '') is null
                   or nullif(trim(coalesce(selected.state, '')), '') is null
                   or nullif(trim(coalesce(selected.postal_code, '')), '') is null
                   or nullif(trim(coalesce(selected.country, '')), '') is null
               ) as missing_required_fields,
               (
                   coalesce(selected.address_correction_required, false)
                   or coalesce(selected.address_validation_state, 'missing') not in ('valid', 'corrected')
               ) as invalid_address,
               (
                   selected.timezone is null
                   or coalesce(selected.timezone_state, 'missing') in ('missing', 'invalid', 'failed')
               ) as invalid_timezone,
               (
                   coalesce(selected.geocode_required, true)
                   and (
                       selected.latitude is null
                       or selected.longitude is null
                       or coalesce(selected.geocode_state, 'missing') in ('missing', 'failed', 'invalid')
                   )
               ) as missing_geocode,
               (
                   not coalesce((select has_hours from hours_state), false)
                   or coalesce((select dock_hours from access_rules), '') in ('', '{}', 'null')
               ) as missing_hours,
               coalesce((select duplicate_candidate from duplicate_state), false) as duplicate_candidate,
               (
                   coalesce((select appointment_required from appointment_rules), false)
                   and (select appointment_contact_id from appointment_rules) is null
                   and coalesce((select appointment_contact from appointment_rules), '') = ''
                   and coalesce((select contact_count from active_contacts), 0) = 0
               ) as missing_appointment_contact,
               not coalesce((select has_access_rules from access_rules), false) as missing_access_rules,
               (
                   selected.latitude is not null
                   and selected.longitude is not null
                   and (
                       selected.latitude < -90.0
                       or selected.latitude > 90.0
                       or selected.longitude < -180.0
                       or selected.longitude > 180.0
                   )
               ) as impossible_coordinates
        from selected_location selected
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|row| {
        (
            row.location_name,
            LocationDataQualityInputs {
                owner: row.owner,
                customer: row.customer,
                carrier: row.carrier,
                location_type: row.location_type,
                region: row.region,
                status: row.status,
                missing_required_fields: row.missing_required_fields,
                invalid_address: row.invalid_address,
                invalid_timezone: row.invalid_timezone,
                missing_geocode: row.missing_geocode,
                missing_hours: row.missing_hours,
                duplicate_candidate: row.duplicate_candidate,
                missing_appointment_contact: row.missing_appointment_contact,
                missing_access_rules: row.missing_access_rules,
                impossible_coordinates: row.impossible_coordinates,
            },
        )
    }))
}

async fn fetch_location_block(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationBlockRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationBlockRecord>(
        r#"
        select id,
               location_id,
               block_state,
               reason,
               owner,
               effective_date,
               expires_at,
               restored_at,
               restore_reason,
               notes,
               created_at,
               updated_at
        from location_block_records
        where company_name = $1
          and location_id = $2
          and active
          and block_state = 'active'
          and effective_date <= current_date
          and (expires_at is null or expires_at >= current_date)
        order by effective_date desc, created_at desc, id asc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn block_location(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    values: &NormalizedLocationBlock,
) -> Result<LocationBlockRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        update location_block_records
        set active = false,
            block_state = 'superseded',
            updated_at = now()
        where company_name = $1
          and location_id = $2
          and active
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .execute(&mut *tx)
    .await?;

    let block = sqlx::query_as::<_, LocationBlockRecord>(
        r#"
        insert into location_block_records (
            id, company_name, location_id, block_state, reason, owner,
            effective_date, expires_at, active, notes, created_at, updated_at
        )
        values ($1, $2, $3, 'active', $4, $5, $6, $7, true, $8, now(), now())
        returning id,
                  location_id,
                  block_state,
                  reason,
                  owner,
                  effective_date,
                  expires_at,
                  restored_at,
                  restore_reason,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(location_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .bind(values.effective_date)
    .bind(values.expires_at)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update locations
        set status = 'blocked',
            status_reason = $3,
            owner = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(block)
}

async fn restore_location_block(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    block_id: Uuid,
    values: &NormalizedLocationBlockRestore,
) -> Result<LocationBlockRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    let block = sqlx::query_as::<_, LocationBlockRecord>(
        r#"
        update location_block_records
        set active = false,
            block_state = 'restored',
            restored_at = now(),
            restore_reason = $4,
            notes = coalesce($5, notes),
            updated_at = now()
        where company_name = $1
          and location_id = $2
          and id = $3
          and active
          and block_state = 'active'
        returning id,
                  location_id,
                  block_state,
                  reason,
                  owner,
                  effective_date,
                  expires_at,
                  restored_at,
                  restore_reason,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(block_id)
    .bind(&values.restore_reason)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update locations
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(&values.restore_status)
    .bind(&values.restore_reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(block)
}

async fn fetch_location_needs_review(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationNeedsReviewRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationNeedsReviewRecord>(
        r#"
        select id,
               location_id,
               review_state,
               source,
               reason,
               owner,
               due_date,
               next_review_date,
               completed_at,
               completion_reason,
               task_id,
               notes,
               created_at,
               updated_at
        from location_review_records
        where company_name = $1
          and location_id = $2
          and active
          and review_state = 'needs_review'
        order by created_at desc, id asc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn mark_location_needs_review(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    values: &NormalizedLocationNeedsReview,
) -> Result<LocationNeedsReviewRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        update location_review_records
        set active = false,
            review_state = 'superseded',
            updated_at = now()
        where company_name = $1
          and location_id = $2
          and active
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .execute(&mut *tx)
    .await?;

    let review = sqlx::query_as::<_, LocationNeedsReviewRecord>(
        r#"
        insert into location_review_records (
            id, company_name, location_id, review_state, source, reason, owner,
            due_date, next_review_date, task_id, notes, active
        )
        values ($1, $2, $3, 'needs_review', $4, $5, $6, $7, $8, null, $9, true)
        returning id,
                  location_id,
                  review_state,
                  source,
                  reason,
                  owner,
                  due_date,
                  next_review_date,
                  completed_at,
                  completion_reason,
                  task_id,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(location_id)
    .bind(&values.source)
    .bind(&values.reason)
    .bind(&values.owner)
    .bind(values.due_date)
    .bind(values.next_review_date)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update locations
        set status = 'needs_review',
            status_reason = $3,
            owner = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(review)
}

async fn complete_location_needs_review(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    review_id: Uuid,
    values: &NormalizedLocationNeedsReviewComplete,
) -> Result<LocationNeedsReviewRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    let review = sqlx::query_as::<_, LocationNeedsReviewRecord>(
        r#"
        update location_review_records
        set active = false,
            review_state = 'completed',
            completed_at = now(),
            completion_reason = $4,
            next_review_date = coalesce($5, next_review_date),
            notes = coalesce($6, notes),
            updated_at = now()
        where company_name = $1
          and location_id = $2
          and id = $3
          and active
          and review_state = 'needs_review'
        returning id,
                  location_id,
                  review_state,
                  source,
                  reason,
                  owner,
                  due_date,
                  next_review_date,
                  completed_at,
                  completion_reason,
                  task_id,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(review_id)
    .bind(&values.completion_reason)
    .bind(values.next_review_date)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update locations
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(&values.restore_status)
    .bind(&values.completion_reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(review)
}

fn location_needs_review_task_route(location_id: Uuid) -> String {
    format!("/tasks?related_type=location&related={location_id}&condition=needs_review")
}

async fn fetch_location_archive(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<Option<LocationArchiveRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationArchiveRecord>(
        r#"
        select id,
               location_id,
               archive_state,
               reason,
               owner,
               archived_at,
               restored_at,
               restore_reason,
               restore_status,
               notes,
               created_at,
               updated_at
        from location_archive_records
        where company_name = $1
          and location_id = $2
          and active
          and archive_state = 'active'
        order by archived_at desc, created_at desc, id asc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn archive_location(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    values: &NormalizedLocationArchive,
) -> Result<LocationArchiveRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    sqlx::query(
        r#"
        update location_archive_records
        set active = false,
            archive_state = 'superseded',
            updated_at = now()
        where company_name = $1
          and location_id = $2
          and active
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .execute(&mut *tx)
    .await?;

    let archive = sqlx::query_as::<_, LocationArchiveRecord>(
        r#"
        insert into location_archive_records (
            id, company_name, location_id, archive_state, reason, owner,
            archived_at, notes, active
        )
        values ($1, $2, $3, 'active', $4, $5, now(), $6, true)
        returning id,
                  location_id,
                  archive_state,
                  reason,
                  owner,
                  archived_at,
                  restored_at,
                  restore_reason,
                  restore_status,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(location_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update locations
        set status = 'archived',
            status_reason = $3,
            owner = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(&values.reason)
    .bind(&values.owner)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(archive)
}

async fn restore_location_archive(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    archive_id: Uuid,
    values: &NormalizedLocationArchiveRestore,
) -> Result<LocationArchiveRecord, sqlx::Error> {
    let mut tx = db.begin().await?;

    let archive = sqlx::query_as::<_, LocationArchiveRecord>(
        r#"
        update location_archive_records
        set active = false,
            archive_state = 'restored',
            restored_at = now(),
            restore_reason = $4,
            restore_status = $5,
            notes = coalesce($6, notes),
            updated_at = now()
        where company_name = $1
          and location_id = $2
          and id = $3
          and active
          and archive_state = 'active'
        returning id,
                  location_id,
                  archive_state,
                  reason,
                  owner,
                  archived_at,
                  restored_at,
                  restore_reason,
                  restore_status,
                  notes,
                  created_at,
                  updated_at
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(archive_id)
    .bind(&values.restore_reason)
    .bind(&values.restore_status)
    .bind(&values.notes)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update locations
        set status = $3,
            status_reason = $4,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(&values.restore_status)
    .bind(&values.restore_reason)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(archive)
}

const LOCATION_IMPORT_MAX_ROWS: usize = 1000;
const LOCATION_IMPORT_REQUIRED_HEADERS: &[&str] = &[
    "facility_name",
    "location_type",
    "status",
    "address",
    "city",
    "state",
    "postal_code",
    "country",
];
const LOCATION_IMPORT_ALLOWED_HEADERS: &[&str] = &[
    "facility_name",
    "location_type",
    "status",
    "status_reason",
    "address",
    "city",
    "state",
    "postal_code",
    "country",
    "timezone",
    "geocode_lookup",
    "primary_contact",
    "contact_name",
    "contact_email",
    "contact_phone",
    "contact_role",
    "preferred_communication_method",
    "do_not_contact",
    "owner",
    "hours_timezone",
    "standard_business_hours",
    "shipping_hours",
    "receiving_hours",
    "appointment_hours",
    "guard_shack_hours",
    "appointment_required",
    "appointment_method",
    "geofence_enabled",
    "geofence_latitude",
    "geofence_longitude",
    "geofence_radius_meters",
    "geofence_confidence",
    "geofence_source",
];

async fn validate_location_import_csv(
    db: &sqlx::PgPool,
    company_name: &str,
    csv: &str,
) -> Result<LocationImportValidateResponse, &'static str> {
    let rows = parse_location_import_csv(csv)?;
    if rows.is_empty() {
        return Err("location_import_csv_required");
    }
    if rows.len() == 1 {
        return Err("location_import_rows_required");
    }
    if rows.len() - 1 > LOCATION_IMPORT_MAX_ROWS {
        return Err("location_import_row_limit_exceeded");
    }

    let headers = rows[0]
        .iter()
        .map(|header| location_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = location_import_header_map(&headers);
    let mut errors = validate_location_import_headers(&headers, &header_map);
    let mut identities = Vec::new();

    for (index, row) in rows.iter().enumerate().skip(1) {
        let row_number = index + 1;
        if row.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        validate_location_import_row(row_number, row, &header_map, &mut identities, &mut errors);
    }

    let existing_keys = location_import_existing_identity_keys(db, company_name, &identities)
        .await
        .map_err(|_| "location_import_duplicate_lookup_failed")?;
    for identity in &identities {
        if existing_keys.contains(&identity.identity_key) {
            errors.push(location_import_error(
                identity.row_number,
                "facility_name",
                "duplicate_location",
            ));
        }
    }

    let rejected_count = location_import_rejected_rows(&errors);
    let data_rows = rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .count();
    let accepted_count = data_rows.saturating_sub(rejected_count);
    let valid = errors.is_empty();

    Ok(LocationImportValidateResponse {
        validation_only: true,
        valid,
        validation_token: valid.then(|| location_import_validation_token(csv)),
        accepted_count,
        rejected_count,
        created_count: 0,
        headers,
        errors,
    })
}

fn validate_location_import_headers(
    headers: &[String],
    header_map: &HashMap<String, usize>,
) -> Vec<LocationImportValidationError> {
    let mut errors = Vec::new();
    for required in LOCATION_IMPORT_REQUIRED_HEADERS {
        if !header_map.contains_key(*required) {
            errors.push(location_import_error(
                1,
                required,
                "location_import_missing_required_column",
            ));
        }
    }
    for header in headers {
        if header.is_empty() {
            errors.push(location_import_error(
                1,
                "header",
                "location_import_blank_column",
            ));
        } else if !LOCATION_IMPORT_ALLOWED_HEADERS.contains(&header.as_str()) {
            errors.push(location_import_error(
                1,
                header,
                "location_import_unknown_column",
            ));
        }
    }
    errors
}

fn validate_location_import_row(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    identities: &mut Vec<LocationImportIdentity>,
    errors: &mut Vec<LocationImportValidationError>,
) {
    let request = location_import_create_request(row, header_map);
    if let Err(error) = validate_location_create_request(&request) {
        errors.push(location_import_error(
            row_number,
            location_import_error_field(error),
            error,
        ));
    }
    if let Some(timezone) = location_import_cell(row, header_map, "timezone") {
        if let Err(error) = validate_location_timezone(Some(&timezone), None, None) {
            errors.push(location_import_error(row_number, "timezone", error));
        }
    }
    validate_location_import_contact(row_number, row, header_map, errors);
    validate_location_import_hours(row_number, row, header_map, errors);
    validate_location_import_appointment(row_number, row, header_map, errors);
    validate_location_import_geofence(row_number, row, header_map, errors);

    if let Ok(address) = validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        if let Some(name) = normalize_location_text(request.facility_name.as_deref()) {
            let identity_key = location_import_identity_key(
                &name,
                &address.normalized_city,
                &address.normalized_state,
                &address.normalized_postal_code,
                &address.normalized_country,
            );
            if identities
                .iter()
                .any(|existing| existing.identity_key == identity_key)
            {
                errors.push(location_import_error(
                    row_number,
                    "facility_name",
                    "duplicate_import_location",
                ));
            }
            identities.push(LocationImportIdentity {
                row_number,
                identity_key,
                normalized_name: name.trim().to_ascii_lowercase(),
            });
        }
    }
}

fn validate_location_import_contact(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    errors: &mut Vec<LocationImportValidationError>,
) {
    let has_contact_fields = [
        "contact_name",
        "contact_email",
        "contact_phone",
        "contact_role",
        "preferred_communication_method",
        "do_not_contact",
    ]
    .iter()
    .any(|field| location_import_cell(row, header_map, field).is_some());
    if !has_contact_fields {
        return;
    }

    let do_not_contact = match location_import_bool_cell(row, header_map, "do_not_contact") {
        Ok(value) => value,
        Err(error) => {
            errors.push(location_import_error(row_number, "do_not_contact", error));
            None
        }
    };
    let request = LocationContactCreateRequest {
        name: location_import_cell(row, header_map, "contact_name")
            .or_else(|| location_import_cell(row, header_map, "primary_contact"))
            .or_else(|| Some("Imported contact".to_string())),
        email: location_import_cell(row, header_map, "contact_email"),
        phone: location_import_cell(row, header_map, "contact_phone"),
        role: location_import_cell(row, header_map, "contact_role")
            .or_else(|| Some("shipping".to_string())),
        preferred_communication_method: location_import_cell(
            row,
            header_map,
            "preferred_communication_method",
        ),
        inactive: Some(false),
        do_not_contact,
    };
    if let Err(error) = validate_location_contact_create_request(&request) {
        errors.push(location_import_error(
            row_number,
            location_import_error_field(error),
            error,
        ));
    }
}

fn validate_location_import_hours(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    errors: &mut Vec<LocationImportValidationError>,
) {
    let fields = [
        "hours_timezone",
        "standard_business_hours",
        "shipping_hours",
        "receiving_hours",
        "appointment_hours",
        "guard_shack_hours",
    ];
    if !fields
        .iter()
        .any(|field| location_import_cell(row, header_map, field).is_some())
    {
        return;
    }
    let request = LocationHoursUpdateRequest {
        timezone: location_import_cell(row, header_map, "hours_timezone")
            .or_else(|| location_import_cell(row, header_map, "timezone")),
        standard_business_hours: match location_import_json_cell(
            row,
            header_map,
            "standard_business_hours",
        ) {
            Ok(value) => value,
            Err(error) => {
                errors.push(location_import_error(
                    row_number,
                    "standard_business_hours",
                    error,
                ));
                None
            }
        },
        shipping_hours: match location_import_json_cell(row, header_map, "shipping_hours") {
            Ok(value) => value,
            Err(error) => {
                errors.push(location_import_error(row_number, "shipping_hours", error));
                None
            }
        },
        receiving_hours: match location_import_json_cell(row, header_map, "receiving_hours") {
            Ok(value) => value,
            Err(error) => {
                errors.push(location_import_error(row_number, "receiving_hours", error));
                None
            }
        },
        appointment_hours: match location_import_json_cell(row, header_map, "appointment_hours") {
            Ok(value) => value,
            Err(error) => {
                errors.push(location_import_error(
                    row_number,
                    "appointment_hours",
                    error,
                ));
                None
            }
        },
        guard_shack_hours: match location_import_json_cell(row, header_map, "guard_shack_hours") {
            Ok(value) => value,
            Err(error) => {
                errors.push(location_import_error(
                    row_number,
                    "guard_shack_hours",
                    error,
                ));
                None
            }
        },
        lunch_windows: None,
        weekends: None,
        holidays: None,
        blackout_dates: None,
        temporary_closures: None,
    };
    if let Err(error) = validate_location_hours_update_request(&request) {
        errors.push(location_import_error(
            row_number,
            location_import_error_field(error),
            error,
        ));
    }
}

fn validate_location_import_appointment(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    errors: &mut Vec<LocationImportValidationError>,
) {
    if let Err(error) = location_import_bool_cell(row, header_map, "appointment_required") {
        errors.push(location_import_error(
            row_number,
            "appointment_required",
            error,
        ));
    }
    if let Some(method) = location_import_cell(row, header_map, "appointment_method") {
        if let Err(error) = normalize_location_appointment_method(Some(&method)) {
            errors.push(location_import_error(
                row_number,
                "appointment_method",
                error,
            ));
        }
    }
}

fn validate_location_import_geofence(
    row_number: usize,
    row: &[String],
    header_map: &HashMap<String, usize>,
    errors: &mut Vec<LocationImportValidationError>,
) {
    let fields = [
        "geofence_enabled",
        "geofence_latitude",
        "geofence_longitude",
        "geofence_radius_meters",
        "geofence_confidence",
        "geofence_source",
    ];
    if !fields
        .iter()
        .any(|field| location_import_cell(row, header_map, field).is_some())
    {
        return;
    }

    let enabled = match location_import_bool_cell(row, header_map, "geofence_enabled") {
        Ok(value) => value,
        Err(error) => {
            errors.push(location_import_error(row_number, "geofence_enabled", error));
            None
        }
    };
    let center_latitude = match location_import_f64_cell(row, header_map, "geofence_latitude") {
        Ok(value) => value,
        Err(error) => {
            errors.push(location_import_error(
                row_number,
                "geofence_latitude",
                error,
            ));
            None
        }
    };
    let center_longitude = match location_import_f64_cell(row, header_map, "geofence_longitude") {
        Ok(value) => value,
        Err(error) => {
            errors.push(location_import_error(
                row_number,
                "geofence_longitude",
                error,
            ));
            None
        }
    };
    let radius_meters = match location_import_i32_cell(row, header_map, "geofence_radius_meters") {
        Ok(value) => value,
        Err(error) => {
            errors.push(location_import_error(
                row_number,
                "geofence_radius_meters",
                error,
            ));
            None
        }
    };
    let mut has_geofence_range_error = false;
    if center_latitude.is_some_and(|latitude| !(-90.0..=90.0).contains(&latitude)) {
        has_geofence_range_error = true;
        errors.push(location_import_error(
            row_number,
            "geofence_latitude",
            "invalid_location_geofence_latitude",
        ));
    }
    if center_longitude.is_some_and(|longitude| !(-180.0..=180.0).contains(&longitude)) {
        has_geofence_range_error = true;
        errors.push(location_import_error(
            row_number,
            "geofence_longitude",
            "invalid_location_geofence_longitude",
        ));
    }
    if radius_meters.is_some_and(|radius| !(50..=10000).contains(&radius)) {
        has_geofence_range_error = true;
        errors.push(location_import_error(
            row_number,
            "geofence_radius_meters",
            "invalid_location_geofence_radius",
        ));
    }
    if has_geofence_range_error {
        return;
    }

    let request = LocationGeofenceUpdateRequest {
        center_latitude,
        center_longitude,
        radius_meters,
        confidence: match location_import_f64_cell(row, header_map, "geofence_confidence") {
            Ok(value) => value,
            Err(error) => {
                errors.push(location_import_error(
                    row_number,
                    "geofence_confidence",
                    error,
                ));
                None
            }
        },
        enabled,
        source: location_import_cell(row, header_map, "geofence_source")
            .or_else(|| Some("import".to_string())),
    };
    let normalized = match validate_location_geofence_update_request(&request) {
        Ok(normalized) => normalized,
        Err(error) => {
            errors.push(location_import_error(
                row_number,
                location_import_error_field(error),
                error,
            ));
            return;
        }
    };
    let projected = LocationGeofenceRecord {
        location_id: Uuid::nil(),
        center_latitude: normalized.center_latitude,
        center_longitude: normalized.center_longitude,
        radius_meters: normalized.radius_meters,
        confidence: normalized.confidence,
        enabled: normalized.enabled.unwrap_or(false),
        source: normalized.source,
        updated_at: Utc::now(),
    };
    if let Err(error) = validate_projected_location_geofence(&projected) {
        errors.push(location_import_error(
            row_number,
            location_import_error_field(error),
            error,
        ));
    }
}

fn location_import_create_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> LocationCreateRequest {
    LocationCreateRequest {
        facility_name: location_import_cell(row, header_map, "facility_name"),
        location_type: location_import_cell(row, header_map, "location_type"),
        status: location_import_cell(row, header_map, "status"),
        status_reason: location_import_cell(row, header_map, "status_reason"),
        address: location_import_cell(row, header_map, "address"),
        city: location_import_cell(row, header_map, "city"),
        state: location_import_cell(row, header_map, "state"),
        postal_code: location_import_cell(row, header_map, "postal_code"),
        country: location_import_cell(row, header_map, "country"),
        timezone: location_import_cell(row, header_map, "timezone"),
        geocode_lookup: location_import_bool_cell(row, header_map, "geocode_lookup")
            .ok()
            .flatten()
            .unwrap_or(false),
    }
}

fn parse_location_import_csv(csv: &str) -> Result<Vec<Vec<String>>, &'static str> {
    if csv.trim().is_empty() {
        return Err("location_import_csv_required");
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
        return Err("location_import_csv_quote_unclosed");
    }
    row.push(cell.trim_end_matches('\r').trim().to_string());
    if row.iter().any(|cell| !cell.is_empty()) {
        rows.push(row);
    }
    Ok(rows)
}

fn location_import_header_map(headers: &[String]) -> HashMap<String, usize> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| (header.clone(), index))
        .collect()
}

fn location_import_header_token(value: &str) -> String {
    let token = value
        .trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    match token.as_str() {
        "name" | "facility" => "facility_name".to_string(),
        "type" => "location_type".to_string(),
        "zip" | "zipcode" | "zip_code" => "postal_code".to_string(),
        "contact_method" => "preferred_communication_method".to_string(),
        "latitude" => "geofence_latitude".to_string(),
        "longitude" => "geofence_longitude".to_string(),
        "radius_meters" => "geofence_radius_meters".to_string(),
        _ => token,
    }
}

fn location_import_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Option<String> {
    header_map
        .get(field)
        .and_then(|index| row.get(*index))
        .and_then(|value| normalize_location_text(Some(value)))
}

fn location_import_bool_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Result<Option<bool>, &'static str> {
    let Some(value) = location_import_cell(row, header_map, field) else {
        return Ok(None);
    };
    match normalize_location_token(Some(&value)).as_deref() {
        Some("true" | "yes" | "y" | "1") => Ok(Some(true)),
        Some("false" | "no" | "n" | "0") => Ok(Some(false)),
        _ => Err("invalid_location_import_boolean"),
    }
}

fn location_import_json_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Result<Option<serde_json::Value>, &'static str> {
    let Some(value) = location_import_cell(row, header_map, field) else {
        return Ok(None);
    };
    serde_json::from_str::<serde_json::Value>(&value)
        .map(Some)
        .map_err(|_| "invalid_location_hours_payload")
}

fn location_import_f64_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Result<Option<f64>, &'static str> {
    let Some(value) = location_import_cell(row, header_map, field) else {
        return Ok(None);
    };
    value
        .parse::<f64>()
        .map(Some)
        .map_err(|_| "invalid_location_import_number")
}

fn location_import_i32_cell(
    row: &[String],
    header_map: &HashMap<String, usize>,
    field: &str,
) -> Result<Option<i32>, &'static str> {
    let Some(value) = location_import_cell(row, header_map, field) else {
        return Ok(None);
    };
    value
        .parse::<i32>()
        .map(Some)
        .map_err(|_| "invalid_location_import_number")
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocationImportIdentity {
    row_number: usize,
    identity_key: String,
    normalized_name: String,
}

async fn location_import_existing_identity_keys(
    db: &sqlx::PgPool,
    company_name: &str,
    identities: &[LocationImportIdentity],
) -> Result<HashSet<String>, sqlx::Error> {
    if identities.is_empty() {
        return Ok(HashSet::new());
    }
    let names = identities
        .iter()
        .map(|identity| identity.normalized_name.clone())
        .collect::<Vec<_>>();
    let rows = sqlx::query_scalar::<_, String>(
        r#"
        select lower(trim(name)) || '|' ||
               lower(trim(coalesce(city, ''))) || '|' ||
               lower(trim(coalesce(state, ''))) || '|' ||
               lower(trim(coalesce(postal_code, ''))) || '|' ||
               lower(trim(country)) as identity_key
        from locations
        where company_name = $1
          and lower(trim(name)) = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&names)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().collect())
}

fn location_import_identity_key(
    name: &str,
    city: &str,
    state: &str,
    postal_code: &str,
    country: &str,
) -> String {
    [
        name.trim().to_ascii_lowercase(),
        city.trim().to_ascii_lowercase(),
        state.trim().to_ascii_lowercase(),
        postal_code.trim().to_ascii_lowercase(),
        country.trim().to_ascii_lowercase(),
    ]
    .join("|")
}

fn location_import_validation_token(csv: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"location-import-validation-v1:");
    hasher.update(csv.as_bytes());
    hex::encode(hasher.finalize())
}

#[derive(Debug)]
struct LocationImportRow {
    request: LocationCreateRequest,
    contact: Option<LocationContactCreateRequest>,
    hours: Option<LocationHoursUpdateRequest>,
    geofence: Option<LocationGeofenceUpdateRequest>,
}

#[derive(Clone, Debug)]
struct LocationImportReplay {
    request_hash: String,
    response: LocationImportResponse,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationImportExecutionError {
    Import,
    Audit,
}

fn location_import_rows_from_csv(csv: &str) -> Result<Vec<LocationImportRow>, &'static str> {
    let rows = parse_location_import_csv(csv)?;
    if rows.len() < 2 {
        return Err("location_import_rows_required");
    }
    let headers = rows[0]
        .iter()
        .map(|header| location_import_header_token(header))
        .collect::<Vec<_>>();
    let header_map = location_import_header_map(&headers);
    Ok(rows
        .iter()
        .skip(1)
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .map(|row| LocationImportRow {
            request: location_import_create_request(row, &header_map),
            contact: location_import_contact_request(row, &header_map),
            hours: location_import_hours_request(row, &header_map),
            geofence: location_import_geofence_request(row, &header_map),
        })
        .collect())
}

fn location_import_contact_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> Option<LocationContactCreateRequest> {
    let has_contact_fields = [
        "contact_name",
        "contact_email",
        "contact_phone",
        "contact_role",
        "preferred_communication_method",
        "do_not_contact",
    ]
    .iter()
    .any(|field| location_import_cell(row, header_map, field).is_some());
    has_contact_fields.then(|| LocationContactCreateRequest {
        name: location_import_cell(row, header_map, "contact_name")
            .or_else(|| location_import_cell(row, header_map, "primary_contact"))
            .or_else(|| Some("Imported contact".to_string())),
        email: location_import_cell(row, header_map, "contact_email"),
        phone: location_import_cell(row, header_map, "contact_phone"),
        role: location_import_cell(row, header_map, "contact_role")
            .or_else(|| Some("shipping".to_string())),
        preferred_communication_method: location_import_cell(
            row,
            header_map,
            "preferred_communication_method",
        ),
        inactive: Some(false),
        do_not_contact: location_import_bool_cell(row, header_map, "do_not_contact")
            .ok()
            .flatten(),
    })
}

fn location_import_hours_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> Option<LocationHoursUpdateRequest> {
    let fields = [
        "hours_timezone",
        "standard_business_hours",
        "shipping_hours",
        "receiving_hours",
        "appointment_hours",
        "guard_shack_hours",
    ];
    fields
        .iter()
        .any(|field| location_import_cell(row, header_map, field).is_some())
        .then(|| LocationHoursUpdateRequest {
            timezone: location_import_cell(row, header_map, "hours_timezone")
                .or_else(|| location_import_cell(row, header_map, "timezone")),
            standard_business_hours: location_import_json_cell(
                row,
                header_map,
                "standard_business_hours",
            )
            .ok()
            .flatten(),
            shipping_hours: location_import_json_cell(row, header_map, "shipping_hours")
                .ok()
                .flatten(),
            receiving_hours: location_import_json_cell(row, header_map, "receiving_hours")
                .ok()
                .flatten(),
            appointment_hours: location_import_json_cell(row, header_map, "appointment_hours")
                .ok()
                .flatten(),
            guard_shack_hours: location_import_json_cell(row, header_map, "guard_shack_hours")
                .ok()
                .flatten(),
            lunch_windows: None,
            weekends: None,
            holidays: None,
            blackout_dates: None,
            temporary_closures: None,
        })
}

fn location_import_geofence_request(
    row: &[String],
    header_map: &HashMap<String, usize>,
) -> Option<LocationGeofenceUpdateRequest> {
    let fields = [
        "geofence_enabled",
        "geofence_latitude",
        "geofence_longitude",
        "geofence_radius_meters",
        "geofence_confidence",
        "geofence_source",
    ];
    fields
        .iter()
        .any(|field| location_import_cell(row, header_map, field).is_some())
        .then(|| LocationGeofenceUpdateRequest {
            center_latitude: location_import_f64_cell(row, header_map, "geofence_latitude")
                .ok()
                .flatten(),
            center_longitude: location_import_f64_cell(row, header_map, "geofence_longitude")
                .ok()
                .flatten(),
            radius_meters: location_import_i32_cell(row, header_map, "geofence_radius_meters")
                .ok()
                .flatten(),
            confidence: location_import_f64_cell(row, header_map, "geofence_confidence")
                .ok()
                .flatten(),
            enabled: location_import_bool_cell(row, header_map, "geofence_enabled")
                .ok()
                .flatten(),
            source: location_import_cell(row, header_map, "geofence_source")
                .or_else(|| Some("import".to_string())),
        })
}

async fn execute_location_import(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    rows: Vec<LocationImportRow>,
    validation: &LocationImportValidateResponse,
    validation_token: &str,
    idempotency_key: &str,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> Result<LocationImportResponse, LocationImportExecutionError> {
    let mut tx = db
        .begin()
        .await
        .map_err(|_| LocationImportExecutionError::Import)?;
    let mut created_location_ids = Vec::new();
    let mut created_contact_count = 0usize;
    let mut created_hours_count = 0usize;
    let mut created_geofence_count = 0usize;

    for row in rows {
        validate_location_create_request(&row.request)
            .map_err(|_| LocationImportExecutionError::Import)?;
        let address = validate_location_address(
            row.request.address.as_deref(),
            row.request.city.as_deref(),
            row.request.state.as_deref(),
            row.request.postal_code.as_deref(),
            row.request.country.as_deref(),
        )
        .map_err(|_| LocationImportExecutionError::Import)?;
        let timezone = validate_location_timezone(row.request.timezone.as_deref(), None, None)
            .map_err(|_| LocationImportExecutionError::Import)?;
        let location_id = insert_location_import_location(
            &mut tx,
            company_name,
            &row.request,
            &address,
            &timezone,
        )
        .await
        .map_err(|_| LocationImportExecutionError::Import)?;
        if let Some(contact) = row.contact {
            insert_location_import_contact(&mut tx, company_name, location_id, &contact)
                .await
                .map_err(|_| LocationImportExecutionError::Import)?;
            created_contact_count += 1;
        }
        if let Some(hours) = row.hours {
            let normalized = validate_location_hours_update_request(&hours)
                .map_err(|_| LocationImportExecutionError::Import)?;
            insert_location_import_hours(&mut tx, company_name, location_id, &normalized)
                .await
                .map_err(|_| LocationImportExecutionError::Import)?;
            created_hours_count += 1;
        }
        if let Some(geofence) = row.geofence {
            let normalized = validate_location_geofence_update_request(&geofence)
                .map_err(|_| LocationImportExecutionError::Import)?;
            update_location_import_geofence(&mut tx, company_name, location_id, &normalized)
                .await
                .map_err(|_| LocationImportExecutionError::Import)?;
            created_geofence_count += 1;
        }
        created_location_ids.push(location_id);
    }

    let response = LocationImportResponse {
        validation_only: false,
        imported: true,
        replayed: false,
        validation_token: validation_token.to_string(),
        idempotency_key: idempotency_key.to_string(),
        accepted_count: validation.accepted_count,
        rejected_count: 0,
        created_count: created_location_ids.len(),
        created_location_ids,
        created_contact_count,
        created_hours_count,
        created_geofence_count,
        errors: Vec::new(),
    };
    let event =
        location_import_audit_event(actor, company_name, &response, request_hash, correlation_id);
    write_location_import_audit_in_transaction(&mut tx, event)
        .await
        .map_err(|_| LocationImportExecutionError::Audit)?;
    tx.commit()
        .await
        .map_err(|_| LocationImportExecutionError::Import)?;

    Ok(response)
}

async fn insert_location_import_location(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    request: &LocationCreateRequest,
    address: &LocationAddressValidation,
    timezone: &LocationTimezoneValidation,
) -> Result<Uuid, sqlx::Error> {
    let location_id = Uuid::new_v4();
    let facility_name =
        normalize_location_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_location_type(request.location_type.as_deref()).unwrap_or_default();
    let status = normalize_location_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_location_text(request.status_reason.as_deref());

    sqlx::query(
        r#"
        insert into locations (
            id, company_name, name, location_type, status, status_reason,
            address, original_address, normalized_address, address_validation_state,
            address_correction_required, address_correction_route, address_validation_errors,
            geocode_state, geocode_required, city, state, postal_code, country,
            timezone, timezone_source, timezone_state, timezone_required
        )
        values (
            $1, $2, $3, $4, $5, $6,
            $7, $8, $9, $10,
            $11, $12, $13,
            'missing', true, $14, $15, $16, $17,
            $18, $19, $20, $21
        )
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
    .bind(&location_type)
    .bind(&status)
    .bind(&status_reason)
    .bind(&address.original_address)
    .bind(&address.original_address)
    .bind(&address.normalized_address)
    .bind(address.validation_state)
    .bind(address.correction_required)
    .bind(&address.correction_route)
    .bind(&address.validation_errors)
    .bind(&address.normalized_city)
    .bind(&address.normalized_state)
    .bind(&address.normalized_postal_code)
    .bind(&address.normalized_country)
    .bind(&timezone.timezone)
    .bind(timezone.timezone_source)
    .bind(timezone.timezone_state)
    .bind(timezone.timezone_required)
    .execute(&mut **tx)
    .await?;

    Ok(location_id)
}

async fn insert_location_import_contact(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    location_id: Uuid,
    request: &LocationContactCreateRequest,
) -> Result<(), sqlx::Error> {
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    let role = normalize_location_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_location_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| location_contact_default_method(email.as_deref(), phone.as_deref()));
    sqlx::query(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'location', $3, $4, $5, $6, $7, $8, true, $9)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(location_id)
    .bind(normalize_location_text(request.name.as_deref()).unwrap_or_default())
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(request.do_not_contact.unwrap_or(false))
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn insert_location_import_hours(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    location_id: Uuid,
    normalized: &NormalizedLocationHoursUpdate,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into location_hours (
            id, company_name, location_id, timezone, standard_business_hours,
            shipping_hours, receiving_hours, appointment_hours, guard_shack_hours,
            lunch_windows, weekends, holidays, blackout_dates, temporary_closures
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, '[]', '{}', '[]', '[]', '[]')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(location_id)
    .bind(&normalized.timezone)
    .bind(
        normalized
            .standard_business_hours
            .as_deref()
            .unwrap_or("{}"),
    )
    .bind(normalized.shipping_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.receiving_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.appointment_hours.as_deref().unwrap_or("{}"))
    .bind(normalized.guard_shack_hours.as_deref().unwrap_or("{}"))
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn update_location_import_geofence(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    location_id: Uuid,
    normalized: &NormalizedLocationGeofenceUpdate,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update locations
        set latitude = $3,
            longitude = $4,
            geofence_radius_meters = $5,
            geofence_confidence = $6,
            geofence_enabled = coalesce($7, false),
            geofence_source = $8,
            updated_at = now()
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(normalized.center_latitude)
    .bind(normalized.center_longitude)
    .bind(normalized.radius_meters)
    .bind(normalized.confidence)
    .bind(normalized.enabled)
    .bind(&normalized.source)
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

fn location_import_idempotency_key(
    headers: &HeaderMap,
    request: &LocationImportRequest,
) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .or(request.idempotency_key.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn location_import_idempotency_key_valid(value: &str) -> bool {
    (8..=128).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
}

async fn fetch_location_import_idempotency_replay(
    db: &sqlx::PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<Option<LocationImportReplay>, sqlx::Error> {
    let filters = sqlx::query_scalar::<_, Value>(
        r#"
        select filters
        from search_audit_log
        where company_name = $1
          and scope = 'locations'
          and operation = 'location_import'
          and filters->>'idempotency_key' = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await?;

    Ok(filters.and_then(location_import_replay_from_audit_filters))
}

fn location_import_replay_from_audit_filters(filters: Value) -> Option<LocationImportReplay> {
    let request_hash = filters.get("request_hash")?.as_str()?.to_string();
    let response = filters.get("response")?.clone();
    let response = serde_json::from_value::<LocationImportResponse>(response).ok()?;
    Some(LocationImportReplay {
        request_hash,
        response,
    })
}

fn location_import_request_hash(csv: &str, validation_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"location-import-request-v1:");
    hasher.update(validation_token.as_bytes());
    hasher.update(b":");
    hasher.update(csv.as_bytes());
    hex::encode(hasher.finalize())
}

fn location_import_audit_event(
    actor: &AuthUser,
    company_name: &str,
    response: &LocationImportResponse,
    request_hash: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "operation": "location_import",
            "validation_token": response.validation_token,
            "idempotency_key": response.idempotency_key,
            "request_hash": request_hash,
            "accepted_count": response.accepted_count,
            "rejected_count": response.rejected_count,
            "created_count": response.created_count,
            "created_location_ids": response.created_location_ids,
            "created_contact_count": response.created_contact_count,
            "created_hours_count": response.created_hours_count,
            "created_geofence_count": response.created_geofence_count,
            "response": response,
            "changed_fields": ["location_import"],
        }),
        response.created_count,
        1,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/import")
    .with_operation("location_import")
    .with_record(Some("location_import"), None)
    .with_correlation_id(correlation_id)
}

async fn write_location_import_audit_in_transaction(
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

fn location_import_error(
    row_number: usize,
    field: &str,
    code: &str,
) -> LocationImportValidationError {
    LocationImportValidationError {
        row_number,
        field: field.to_string(),
        code: code.to_string(),
    }
}

fn location_import_error_field(code: &str) -> &'static str {
    match code {
        "missing_location_facility_name" | "duplicate_location" => "facility_name",
        "missing_location_type" | "invalid_location_type" => "location_type",
        "missing_location_status"
        | "invalid_location_status"
        | "location_status_reason_required" => "status",
        "missing_location_address"
        | "invalid_location_country"
        | "invalid_location_state"
        | "invalid_location_postal_code"
        | "location_address_incomplete" => "address",
        "missing_location_city" => "city",
        "missing_location_state" => "state",
        "missing_location_postal_code" => "postal_code",
        "missing_location_country" => "country",
        "missing_location_timezone_or_geocode"
        | "missing_location_timezone"
        | "invalid_location_timezone"
        | "invalid_location_hours_timezone" => "timezone",
        "invalid_location_contact_email" => "contact_email",
        "invalid_location_contact_phone" | "location_contact_channel_required" => "contact_phone",
        "invalid_location_contact_role" | "location_contact_role_required" => "contact_role",
        "invalid_location_contact_method" => "preferred_communication_method",
        "invalid_location_geofence_latitude" => "geofence_latitude",
        "invalid_location_geofence_longitude" => "geofence_longitude",
        "invalid_location_geofence_radius" | "location_geofence_radius_required" => {
            "geofence_radius_meters"
        }
        "invalid_location_geofence_confidence" => "geofence_confidence",
        "missing_location_geofence_source" | "location_geofence_source_required" => {
            "geofence_source"
        }
        "location_geofence_coordinates_required" => "geofence_latitude",
        error if error.starts_with("invalid_location_hours") => "standard_business_hours",
        _ => "row",
    }
}

fn location_import_rejected_rows(errors: &[LocationImportValidationError]) -> usize {
    let mut rows = HashSet::new();
    for error in errors {
        if error.row_number > 1 {
            rows.insert(error.row_number);
        }
    }
    rows.len()
}

fn location_task_create_allowed(user: &AuthUser) -> bool {
    has_permission(user, "tasks.create")
        || has_permission(user, "tasks.admin")
        || has_permission(user, "locations.tasks")
        || location_has_permission(user, LOCATIONS_UPDATE)
}

fn location_task_condition_token(value: &str) -> Option<&'static str> {
    match location_task_token(value).as_str() {
        "needs_review" | "review" => Some("needs_review"),
        "data_quality" | "data_quality_issue" => Some("data_quality"),
        "duplicate_candidate" | "duplicate" => Some("duplicate_candidate"),
        "documents" | "missing_documents" | "document_requirements" => Some("documents"),
        "hours" | "dock_hours" | "missing_hours" => Some("hours"),
        "appointment" | "appointment_rules" => Some("appointment_rules"),
        "access_rules" | "facility_access" | "restrictions" => Some("access_rules"),
        "geofence" | "geofence_review" => Some("geofence"),
        "blocked" | "block" => Some("blocked"),
        "archive" | "archived" => Some("archive"),
        "address" | "address_correction" | "low_address_confidence" => Some("address"),
        "geocode" | "missing_geocode" => Some("geocode"),
        "contacts" | "contact" | "missing_contact" => Some("contacts"),
        "general" | "follow_up" => Some("general"),
        _ => None,
    }
}

fn location_task_type_token(value: &str) -> Option<&'static str> {
    match location_task_token(value).as_str() {
        "location_follow_up" | "follow_up" | "call" => Some("location_follow_up"),
        "document_request" | "documents" => Some("document_request"),
        "data_quality_review" | "data_quality" | "review" => Some("data_quality_review"),
        "duplicate_review" | "duplicate" => Some("duplicate_review"),
        "exception_resolution" | "blocked" | "archive" => Some("exception_resolution"),
        _ => None,
    }
}

fn location_task_priority_token(value: &str) -> Option<&'static str> {
    match location_task_token(value).as_str() {
        "low" => Some("low"),
        "normal" | "medium" => Some("normal"),
        "high" => Some("high"),
        "urgent" => Some("urgent"),
        _ => None,
    }
}

fn location_task_queue_token(value: &str) -> Option<&'static str> {
    match location_task_token(value).as_str() {
        "location_operations" | "location_ops" | "locations" => Some("location_operations"),
        "documents" | "location_documents" => Some("location_documents"),
        "data_quality" | "quality" => Some("data_quality"),
        "tracking" | "tracking_ops" => Some("tracking_ops"),
        "billing" | "accounting" => Some("billing"),
        _ => None,
    }
}

fn location_task_source_record_ref(location_id: Uuid, condition: &str) -> String {
    format!("{location_id}:{condition}")
}

fn location_task_token(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace("follow-up", "follow_up")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

async fn fetch_location_duplicate_profile(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Option<LocationDuplicateProfile>, sqlx::Error> {
    sqlx::query_as::<_, LocationDuplicateProfile>(
        r#"
        select id,
               name,
               normalized_address,
               latitude,
               longitude,
               coalesce(linked_customer_ids, '{}'::uuid[]) as linked_customer_ids,
               coalesce(linked_carrier_ids, '{}'::uuid[]) as linked_carrier_ids
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_location_duplicate_candidates(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Vec<LocationDuplicateProfile>, sqlx::Error> {
    sqlx::query_as::<_, LocationDuplicateProfile>(
        r#"
        select id,
               name,
               normalized_address,
               latitude,
               longitude,
               coalesce(linked_customer_ids, '{}'::uuid[]) as linked_customer_ids,
               coalesce(linked_carrier_ids, '{}'::uuid[]) as linked_carrier_ids
        from locations
        where company_name = $1 and id <> $2
        order by updated_at desc, id asc
        limit 50
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
}

fn validate_location_create_request(request: &LocationCreateRequest) -> Result<(), &'static str> {
    if normalize_location_text(request.facility_name.as_deref()).is_none() {
        return Err("missing_location_facility_name");
    }
    if normalize_location_text(request.location_type.as_deref()).is_none() {
        return Err("missing_location_type");
    }
    if normalize_location_type(request.location_type.as_deref()).is_none() {
        return Err("invalid_location_type");
    }
    if normalize_location_text(request.status.as_deref()).is_none() {
        return Err("missing_location_status");
    }
    let Some(status) = normalize_location_status(request.status.as_deref()) else {
        return Err("invalid_location_status");
    };
    if location_status_requires_reason(&status)
        && normalize_location_text(request.status_reason.as_deref()).is_none()
    {
        return Err("location_status_reason_required");
    }
    if normalize_location_text(request.address.as_deref()).is_none() {
        return Err("missing_location_address");
    }
    if normalize_location_text(request.city.as_deref()).is_none() {
        return Err("missing_location_city");
    }
    if normalize_location_text(request.state.as_deref()).is_none() {
        return Err("missing_location_state");
    }
    if normalize_location_text(request.postal_code.as_deref()).is_none() {
        return Err("missing_location_postal_code");
    }
    if normalize_location_text(request.country.as_deref()).is_none() {
        return Err("missing_location_country");
    }
    validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )?;
    if normalize_location_text(request.timezone.as_deref()).is_none() && !request.geocode_lookup {
        return Err("missing_location_timezone_or_geocode");
    }

    Ok(())
}

fn validate_location_update_request(request: &LocationUpdateRequest) -> Result<(), &'static str> {
    if !location_update_has_changes(request) {
        return Err("location_update_no_changes");
    }

    for (field, value, error) in [
        (
            "facility_name",
            request.facility_name.as_deref(),
            "missing_location_facility_name",
        ),
        (
            "location_type",
            request.location_type.as_deref(),
            "missing_location_type",
        ),
        (
            "status",
            request.status.as_deref(),
            "missing_location_status",
        ),
        (
            "status_reason",
            request.status_reason.as_deref(),
            "missing_location_status_reason",
        ),
        (
            "address",
            request.address.as_deref(),
            "missing_location_address",
        ),
        ("city", request.city.as_deref(), "missing_location_city"),
        ("state", request.state.as_deref(), "missing_location_state"),
        (
            "postal_code",
            request.postal_code.as_deref(),
            "missing_location_postal_code",
        ),
        (
            "country",
            request.country.as_deref(),
            "missing_location_country",
        ),
        (
            "timezone",
            request.timezone.as_deref(),
            "missing_location_timezone",
        ),
        (
            "primary_contact",
            request.primary_contact.as_deref(),
            "missing_location_primary_contact",
        ),
        (
            "after_hours_contact",
            request.after_hours_contact.as_deref(),
            "missing_location_after_hours_contact",
        ),
        (
            "dispatch_instructions",
            request.dispatch_instructions.as_deref(),
            "missing_location_dispatch_instructions",
        ),
        (
            "restricted_instructions",
            request.restricted_instructions.as_deref(),
            "missing_location_restricted_instructions",
        ),
        ("owner", request.owner.as_deref(), "missing_location_owner"),
    ] {
        if request.location_text_field_is_supplied(field)
            && normalize_location_text(value).is_none()
        {
            return Err(error);
        }
    }
    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_location_status(Some(status)) else {
            return Err("invalid_location_status");
        };
        if location_status_requires_reason(&status)
            && normalize_location_text(request.status_reason.as_deref()).is_none()
        {
            return Err("location_status_reason_required");
        }
    }
    if request.restricted_instructions.is_some()
        && normalize_location_text(request.restricted_instructions_reason.as_deref()).is_none()
    {
        return Err("location_restricted_instructions_reason_required");
    }
    if request
        .location_type
        .as_deref()
        .is_some_and(|value| normalize_location_type(Some(value)).is_none())
    {
        return Err("invalid_location_type");
    }
    if location_update_has_address_changes(request) {
        for (field, supplied, error) in [
            (
                "address",
                request.address.is_some(),
                "missing_location_address",
            ),
            ("city", request.city.is_some(), "missing_location_city"),
            ("state", request.state.is_some(), "missing_location_state"),
            (
                "postal_code",
                request.postal_code.is_some(),
                "missing_location_postal_code",
            ),
            (
                "country",
                request.country.is_some(),
                "missing_location_country",
            ),
        ] {
            if !supplied {
                let _ = field;
                return Err(error);
            }
        }
        validate_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        )?;
    }

    Ok(())
}

fn validate_location_address_correction_request(
    request: &LocationAddressCorrectionRequest,
) -> Result<(), &'static str> {
    if normalize_location_text(request.reason.as_deref()).is_none() {
        return Err("location_address_correction_reason_required");
    }
    validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )?;

    Ok(())
}

fn validate_location_block_request(
    request: &LocationBlockRequest,
) -> Result<NormalizedLocationBlock, &'static str> {
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_block_reason_required");
    };
    let Some(owner) = normalize_location_text(request.owner.as_deref()) else {
        return Err("location_block_owner_required");
    };
    let effective_date = match request.effective_date.as_deref() {
        Some(value) => parse_location_block_date(value, "location_block_effective_date_invalid")?,
        None => Utc::now().date_naive(),
    };
    let expires_at = request
        .expires_at
        .as_deref()
        .map(|value| parse_location_block_date(value, "location_block_expiration_invalid"))
        .transpose()?;
    if expires_at.is_some_and(|expiration| expiration < effective_date) {
        return Err("location_block_expiration_invalid");
    }

    Ok(NormalizedLocationBlock {
        reason,
        owner,
        effective_date,
        expires_at,
        notes: normalize_location_text(request.notes.as_deref()),
    })
}

fn validate_location_block_restore_request(
    request: &LocationBlockRestoreRequest,
) -> Result<NormalizedLocationBlockRestore, &'static str> {
    let Some(restore_reason) = normalize_location_text(request.restore_reason.as_deref()) else {
        return Err("location_block_restore_reason_required");
    };
    let restore_status =
        normalize_location_status(request.restore_status.as_deref().or(Some("active")))
            .filter(|status| {
                matches!(
                    status.as_str(),
                    "active" | "inactive" | "needs_review" | "geocode_review"
                )
            })
            .ok_or("location_block_restore_status_invalid")?;

    Ok(NormalizedLocationBlockRestore {
        restore_reason,
        restore_status,
        notes: normalize_location_text(request.notes.as_deref()),
    })
}

fn parse_location_block_date(value: &str, error: &'static str) -> Result<NaiveDate, &'static str> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").map_err(|_| error)
}

fn location_blocks_new_operational_use(status: Option<&str>, has_active_block: bool) -> bool {
    has_active_block
        || status
            .map(|value| value.trim().to_ascii_lowercase())
            .is_some_and(|status| matches!(status.as_str(), "blocked" | "archived"))
}

fn normalize_location_review_source(value: Option<&str>) -> Option<String> {
    let normalized = normalize_location_token(value)?;
    match normalized.as_str() {
        "data_quality" | "operator" | "stale_review" | "geocode_review" => Some(normalized),
        _ => None,
    }
}

fn parse_location_review_date(
    value: Option<&str>,
    error: &'static str,
) -> Result<Option<NaiveDate>, &'static str> {
    match normalize_location_text(value) {
        Some(value) => NaiveDate::parse_from_str(&value, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| error),
        None => Ok(None),
    }
}

fn validate_location_needs_review_request(
    request: &LocationNeedsReviewRequest,
) -> Result<NormalizedLocationNeedsReview, &'static str> {
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_needs_review_reason_required");
    };
    let Some(owner) = normalize_location_text(request.owner.as_deref()) else {
        return Err("location_needs_review_owner_required");
    };
    let source = normalize_location_review_source(request.source.as_deref())
        .ok_or("location_needs_review_source_invalid")?;
    let due_date = parse_location_review_date(
        request.due_date.as_deref(),
        "location_needs_review_due_date_invalid",
    )?;
    let next_review_date = parse_location_review_date(
        request.next_review_date.as_deref(),
        "location_needs_review_next_date_invalid",
    )?;

    Ok(NormalizedLocationNeedsReview {
        reason,
        owner,
        source,
        due_date,
        next_review_date,
        notes: normalize_location_text(request.notes.as_deref()),
    })
}

fn validate_location_needs_review_complete_request(
    request: &LocationNeedsReviewCompleteRequest,
) -> Result<NormalizedLocationNeedsReviewComplete, &'static str> {
    let Some(completion_reason) = normalize_location_text(request.completion_reason.as_deref())
    else {
        return Err("location_needs_review_completion_reason_required");
    };
    let next_review_date = parse_location_review_date(
        request.next_review_date.as_deref(),
        "location_needs_review_next_date_invalid",
    )?;
    let restore_status =
        normalize_location_status(request.restore_status.as_deref().or(Some("active")))
            .filter(|status| matches!(status.as_str(), "active" | "inactive" | "geocode_review"))
            .ok_or("location_needs_review_restore_status_invalid")?;

    Ok(NormalizedLocationNeedsReviewComplete {
        completion_reason,
        next_review_date,
        restore_status,
        notes: normalize_location_text(request.notes.as_deref()),
    })
}

fn validate_location_archive_request(
    request: &LocationArchiveRequest,
) -> Result<NormalizedLocationArchive, &'static str> {
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_archive_reason_required");
    };
    let Some(owner) = normalize_location_text(request.owner.as_deref()) else {
        return Err("location_archive_owner_required");
    };

    Ok(NormalizedLocationArchive {
        reason,
        owner,
        notes: normalize_location_text(request.notes.as_deref()),
    })
}

fn validate_location_archive_restore_request(
    request: &LocationArchiveRestoreRequest,
) -> Result<NormalizedLocationArchiveRestore, &'static str> {
    let Some(restore_reason) = normalize_location_text(request.restore_reason.as_deref()) else {
        return Err("location_archive_restore_reason_required");
    };
    let restore_status =
        normalize_location_status(request.restore_status.as_deref().or(Some("active")))
            .filter(|status| {
                matches!(
                    status.as_str(),
                    "active" | "inactive" | "needs_review" | "geocode_review"
                )
            })
            .ok_or("location_archive_restore_status_invalid")?;

    Ok(NormalizedLocationArchiveRestore {
        restore_reason,
        restore_status,
        notes: normalize_location_text(request.notes.as_deref()),
    })
}

fn validate_location_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> Result<LocationAddressValidation, &'static str> {
    let Some(original_address) = normalize_location_text(address) else {
        return Err("missing_location_address");
    };
    let Some(city) = normalize_location_text(city) else {
        return Err("missing_location_city");
    };
    let Some(state) = normalize_location_text(state) else {
        return Err("missing_location_state");
    };
    let Some(postal_code) = normalize_location_text(postal_code) else {
        return Err("missing_location_postal_code");
    };
    let Some(country) = normalize_location_text(country) else {
        return Err("missing_location_country");
    };

    let Some(normalized_country) = normalize_location_country(&country) else {
        return Err("invalid_location_country");
    };
    let Some(normalized_state) = normalize_location_state(&state, &normalized_country) else {
        return Err("invalid_location_state");
    };
    let Some(normalized_postal_code) =
        normalize_location_postal_code(&postal_code, &normalized_country)
    else {
        return Err("invalid_location_postal_code");
    };
    let normalized_street = collapse_location_whitespace(&original_address);
    let normalized_city = normalize_location_city(&city);

    if normalized_street.len() < 3 || normalized_city.len() < 2 {
        return Err("location_address_incomplete");
    }

    Ok(LocationAddressValidation {
        original_address,
        normalized_address: format!(
            "{normalized_street}, {normalized_city}, {normalized_state} {normalized_postal_code}, {normalized_country}"
        ),
        normalized_city,
        normalized_state,
        normalized_postal_code,
        normalized_country,
        validation_state: "valid",
        correction_required: false,
        correction_route: None,
        validation_errors: Vec::new(),
    })
}

fn normalize_location_country(country: &str) -> Option<String> {
    let token = collapse_location_whitespace(country).to_ascii_lowercase();
    match token.as_str() {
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

fn normalize_location_state(state: &str, country: &str) -> Option<String> {
    let token = collapse_location_whitespace(state);
    if matches!(country, "US" | "CA") {
        if token.len() == 2
            && token
                .chars()
                .all(|character| character.is_ascii_alphabetic())
        {
            return Some(token.to_ascii_uppercase());
        }
        return None;
    }

    if token.len() >= 2
        && token.len() <= 64
        && token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-'))
    {
        return Some(token);
    }

    None
}

fn normalize_location_postal_code(postal_code: &str, country: &str) -> Option<String> {
    let token = collapse_location_whitespace(postal_code).to_ascii_uppercase();
    if country == "US" {
        let parts = token.split('-').collect::<Vec<_>>();
        return match parts.as_slice() {
            [zip] if zip.len() == 5 && zip.chars().all(|character| character.is_ascii_digit()) => {
                Some(token)
            }
            [zip, plus_four]
                if zip.len() == 5
                    && plus_four.len() == 4
                    && zip.chars().all(|character| character.is_ascii_digit())
                    && plus_four
                        .chars()
                        .all(|character| character.is_ascii_digit()) =>
            {
                Some(token)
            }
            _ => None,
        };
    }

    if (3..=12).contains(&token.len())
        && token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-'))
    {
        return Some(token);
    }

    None
}

fn normalize_location_city(city: &str) -> String {
    collapse_location_whitespace(city)
        .split(' ')
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => {
                    format!(
                        "{}{}",
                        first.to_ascii_uppercase(),
                        characters.as_str().to_ascii_lowercase()
                    )
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn collapse_location_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn location_update_has_address_changes(request: &LocationUpdateRequest) -> bool {
    request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
}

fn validate_location_geofence_update_request(
    request: &LocationGeofenceUpdateRequest,
) -> Result<NormalizedLocationGeofenceUpdate, &'static str> {
    if request.center_latitude.is_none()
        && request.center_longitude.is_none()
        && request.radius_meters.is_none()
        && request.confidence.is_none()
        && request.enabled.is_none()
        && request.source.is_none()
    {
        return Err("missing_location_geofence_update_fields");
    }

    let mut normalized = NormalizedLocationGeofenceUpdate::default();
    if let Some(latitude) = request.center_latitude {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err("invalid_location_geofence_latitude");
        }
        normalized.center_latitude = Some(latitude);
    }
    if let Some(longitude) = request.center_longitude {
        if !(-180.0..=180.0).contains(&longitude) {
            return Err("invalid_location_geofence_longitude");
        }
        normalized.center_longitude = Some(longitude);
    }
    if let Some(radius) = request.radius_meters {
        if !(50..=10000).contains(&radius) {
            return Err("invalid_location_geofence_radius");
        }
        normalized.radius_meters = Some(radius);
    }
    if let Some(confidence) = request.confidence {
        if !(0.0..=1.0).contains(&confidence) {
            return Err("invalid_location_geofence_confidence");
        }
        normalized.confidence = Some(confidence);
    }
    if let Some(source) = normalize_location_text(request.source.as_deref()) {
        normalized.source = Some(source);
    } else if request.source.is_some() {
        return Err("missing_location_geofence_source");
    }
    normalized.enabled = request.enabled;

    Ok(normalized)
}

fn validate_projected_location_geofence(
    geofence: &LocationGeofenceRecord,
) -> Result<(), &'static str> {
    if !geofence.enabled {
        return Ok(());
    }
    if geofence.center_latitude.is_none() || geofence.center_longitude.is_none() {
        return Err("location_geofence_coordinates_required");
    }
    if geofence.radius_meters.is_none() {
        return Err("location_geofence_radius_required");
    }
    if geofence.source.is_none() {
        return Err("location_geofence_source_required");
    }

    Ok(())
}

fn validate_location_geocode(
    latitude: Option<f64>,
    longitude: Option<f64>,
    confidence: Option<f64>,
    source: Option<&str>,
) -> Result<LocationGeocodeValidation, &'static str> {
    if latitude.is_none() && longitude.is_none() && confidence.is_none() {
        return Ok(LocationGeocodeValidation {
            latitude: None,
            longitude: None,
            geocode_confidence: None,
            geocode_source: normalize_location_text(source),
            geocode_state: "missing",
            geocode_required: true,
            geocoded_at: None,
        });
    }

    let Some(latitude) = latitude else {
        return Err("missing_location_latitude");
    };
    if !(-90.0..=90.0).contains(&latitude) {
        return Err("invalid_location_latitude");
    }

    let Some(longitude) = longitude else {
        return Err("missing_location_longitude");
    };
    if !(-180.0..=180.0).contains(&longitude) {
        return Err("invalid_location_longitude");
    }

    let Some(confidence) = confidence else {
        return Err("missing_location_geocode_confidence");
    };
    if !(0.0..=1.0).contains(&confidence) {
        return Err("invalid_location_geocode_confidence");
    }

    let Some(source) = normalize_location_text(source) else {
        return Err("missing_location_geocode_source");
    };

    let (geocode_state, geocode_required) = if confidence < 0.75 {
        ("low_confidence", true)
    } else {
        ("valid", false)
    };

    Ok(LocationGeocodeValidation {
        latitude: Some(latitude),
        longitude: Some(longitude),
        geocode_confidence: Some(confidence),
        geocode_source: Some(source),
        geocode_state,
        geocode_required,
        geocoded_at: Some(Utc::now()),
    })
}

fn missing_location_geocode_summary() -> LocationGeocodeSummary {
    LocationGeocodeSummary {
        latitude: None,
        longitude: None,
        confidence: None,
        source: None,
        geocoded_at: None,
        state: "missing".to_string(),
        required: true,
    }
}

fn location_can_view_precise_coordinates(user: &AuthUser) -> bool {
    has_permission(user, "locations.coordinates")
        || location_has_permission(user, LOCATIONS_GEOFENCE)
}

fn location_geocode_response(
    geocode: &LocationGeocodeSummary,
    user: &AuthUser,
) -> serde_json::Value {
    let can_view_coordinates = location_can_view_precise_coordinates(user);
    json!({
        "latitude": can_view_coordinates.then_some(geocode.latitude).flatten(),
        "longitude": can_view_coordinates.then_some(geocode.longitude).flatten(),
        "coordinates_restricted": geocode.latitude.is_some() && geocode.longitude.is_some() && !can_view_coordinates,
        "confidence": geocode.confidence,
        "source": geocode.source,
        "geocoded_at": geocode.geocoded_at,
        "state": geocode.state,
        "required": geocode.required,
    })
}

fn location_risk_flags_from_inputs(
    location_id: Uuid,
    inputs: &LocationRiskFlagInputs,
) -> Vec<LocationRiskFlagRecord> {
    let mut flags = Vec::new();
    let mut push_flag = |code: &str,
                         label: &str,
                         severity: &str,
                         source: &str,
                         detail: Option<String>,
                         route: Option<String>| {
        flags.push(LocationRiskFlagRecord {
            code: code.to_string(),
            label: label.to_string(),
            severity: severity.to_string(),
            source: source.to_string(),
            detail,
            route,
        });
    };

    if inputs.missing_geocode {
        push_flag(
            "missing_geocode",
            "Missing geocode",
            "high",
            "locations",
            Some("Latitude or longitude is missing while geocode is still required.".to_string()),
            Some(format!("/locations/{location_id}/geocode")),
        );
    }
    if inputs.invalid_timezone {
        push_flag(
            "invalid_timezone",
            "Invalid timezone",
            "high",
            "locations",
            Some(
                "Timezone is missing or marked invalid for appointment and dispatch planning."
                    .to_string(),
            ),
            Some(format!("/locations/{location_id}/timezone")),
        );
    }
    if inputs.missing_hours {
        push_flag(
            "missing_hours",
            "Missing hours",
            "medium",
            "location_access_rules",
            Some("Dock or access hours are not configured.".to_string()),
            Some(format!("/locations/{location_id}/access-rules")),
        );
    }
    if inputs.appointment_required_without_method {
        push_flag(
            "appointment_required_without_method",
            "Appointment method missing",
            "high",
            "location_appointment_rules",
            Some("Appointments are required but no scheduling method is configured.".to_string()),
            Some(format!("/locations/{location_id}/appointment-rules")),
        );
    }
    if inputs.no_contact {
        push_flag(
            "no_contact",
            "No contact",
            "high",
            "contacts",
            Some("No active reachable location contact is on file.".to_string()),
            Some(format!("/locations/{location_id}/contacts")),
        );
    }
    if inputs.blocked_status {
        push_flag(
            "blocked_status",
            "Blocked location",
            "critical",
            "locations",
            Some("Status blocks new operational use until the location is restored.".to_string()),
            Some(format!("/locations/{location_id}")),
        );
    }
    if inputs.duplicate_candidate {
        push_flag(
            "duplicate_candidate",
            "Possible duplicate",
            "medium",
            "locations",
            Some(
                "Another same-company location has matching name or normalized address evidence."
                    .to_string(),
            ),
            Some(format!("/locations/{location_id}/duplicate-candidates")),
        );
    }
    if inputs.high_detention {
        push_flag(
            "high_detention",
            "High detention",
            "high",
            "load_detention_events",
            Some(format!(
                "{} detention events across {} location loads.",
                inputs.detention_event_count, inputs.location_load_count
            )),
            Some(format!("/loads?location_id={location_id}&issue=detention")),
        );
    }
    if inputs.missed_appointments {
        push_flag(
            "missed_appointments",
            "Missed appointments",
            "high",
            "load_events",
            Some(format!(
                "{} missed appointments across {} location loads.",
                inputs.missed_appointment_count, inputs.location_load_count
            )),
            Some(format!(
                "/tasks?related_type=location&related={location_id}&condition=missed_appointment"
            )),
        );
    }
    if inputs.low_address_confidence {
        push_flag(
            "low_address_confidence",
            "Low address confidence",
            "medium",
            "locations",
            Some("Address validation or geocode confidence requires operator review.".to_string()),
            Some(format!("/locations/{location_id}")),
        );
    }
    if inputs.missing_restrictions {
        push_flag(
            "missing_restrictions",
            "Missing restrictions",
            "medium",
            "location_restricted_instructions",
            Some(
                "No access restriction or restricted instruction evidence is configured."
                    .to_string(),
            ),
            Some(format!("/locations/{location_id}/restricted-instructions")),
        );
    }

    flags
}

fn location_risk_score(flags: &[LocationRiskFlagRecord]) -> i64 {
    flags
        .iter()
        .map(|flag| match flag.severity.as_str() {
            "critical" => 10,
            "high" => 6,
            "medium" => 3,
            _ => 1,
        })
        .sum()
}

fn location_detention_risk_label(inputs: &LocationRiskFlagInputs) -> Option<String> {
    if inputs.detention_event_count <= 0 {
        return None;
    }
    let rate = if inputs.location_load_count > 0 {
        inputs.detention_event_count as f64 / inputs.location_load_count as f64
    } else {
        0.0
    };
    if inputs.detention_event_count >= 5 || rate >= 0.20 {
        Some("High".to_string())
    } else if inputs.detention_event_count >= 2 || rate >= 0.10 {
        Some("Medium".to_string())
    } else {
        Some("Low".to_string())
    }
}

fn location_data_quality_issues_from_inputs(
    location_id: Uuid,
    inputs: &LocationDataQualityInputs,
) -> Vec<LocationDataQualityIssue> {
    let mut issues = Vec::new();
    let mut push_issue = |code: &str,
                          label: &str,
                          severity: &str,
                          correction_route: String,
                          detail: Option<String>| {
        issues.push(LocationDataQualityIssue {
            code: code.to_string(),
            label: label.to_string(),
            severity: severity.to_string(),
            owner: inputs.owner.clone(),
            customer: inputs.customer.clone(),
            carrier: inputs.carrier.clone(),
            location_type: inputs.location_type.clone(),
            region: inputs.region.clone(),
            status: inputs.status.clone(),
            correction_route,
            detail,
        });
    };

    if inputs.missing_required_fields {
        push_issue(
            "missing_required_fields",
            "Missing required fields",
            "high",
            format!("/locations/{location_id}"),
            Some("One or more required profile or address fields are blank.".to_string()),
        );
    }
    if inputs.invalid_address {
        push_issue(
            "invalid_address",
            "Invalid address",
            "high",
            format!("/locations/{location_id}/address-correction"),
            Some("Address validation requires correction before operational use.".to_string()),
        );
    }
    if inputs.invalid_timezone {
        push_issue(
            "invalid_timezone",
            "Invalid timezone",
            "high",
            format!("/locations/{location_id}/timezone"),
            Some(
                "Timezone is missing or invalid for appointment and dispatch planning.".to_string(),
            ),
        );
    }
    if inputs.missing_geocode {
        push_issue(
            "missing_geocode",
            "Missing geocode",
            "high",
            format!("/locations/{location_id}/geocode"),
            Some("Required latitude or longitude evidence is missing.".to_string()),
        );
    }
    if inputs.missing_hours {
        push_issue(
            "missing_hours",
            "Missing hours",
            "medium",
            format!("/locations/{location_id}/hours"),
            Some("Location hours or dock hours are not configured.".to_string()),
        );
    }
    if inputs.duplicate_candidate {
        push_issue(
            "duplicate_candidate",
            "Possible duplicate location",
            "medium",
            format!("/locations/{location_id}/duplicate-candidates"),
            Some(
                "Another same-company location has matching name or address evidence.".to_string(),
            ),
        );
    }
    if inputs.missing_appointment_contact {
        push_issue(
            "missing_appointment_contact",
            "Missing appointment contact",
            "high",
            format!("/locations/{location_id}/appointment-rules"),
            Some("Appointments are required but no appointment contact is configured.".to_string()),
        );
    }
    if inputs.missing_access_rules {
        push_issue(
            "missing_access_rules",
            "Missing access rules",
            "medium",
            format!("/locations/{location_id}/access-rules"),
            Some("Access rules are not configured for dock and driver planning.".to_string()),
        );
    }
    if inputs.impossible_coordinates {
        push_issue(
            "impossible_coordinates",
            "Impossible coordinates",
            "critical",
            format!("/locations/{location_id}/geocode"),
            Some("Latitude or longitude is outside valid world coordinate bounds.".to_string()),
        );
    }

    issues
}

fn validate_location_timezone(
    timezone: Option<&str>,
    derived_timezone: Option<&str>,
    override_reason: Option<&str>,
) -> Result<LocationTimezoneValidation, &'static str> {
    let Some(timezone) = normalize_location_text(timezone) else {
        return Ok(LocationTimezoneValidation {
            timezone: None,
            timezone_source: "missing",
            timezone_state: "missing",
            timezone_required: true,
            timezone_override_reason: None,
        });
    };
    if !location_timezone_is_supported(&timezone) {
        return Err("invalid_location_timezone");
    }

    let derived_timezone = normalize_location_text(derived_timezone);
    let override_reason = normalize_location_text(override_reason);
    let is_override = derived_timezone
        .as_deref()
        .is_some_and(|derived| derived != timezone);
    if is_override && override_reason.is_none() {
        return Err("location_timezone_override_reason_required");
    }

    Ok(LocationTimezoneValidation {
        timezone: Some(timezone),
        timezone_source: if is_override { "manual" } else { "derived" },
        timezone_state: if is_override {
            "manual_override"
        } else {
            "valid"
        },
        timezone_required: false,
        timezone_override_reason: override_reason,
    })
}

fn derive_location_timezone(
    latitude: Option<f64>,
    longitude: Option<f64>,
    state: Option<&str>,
) -> Option<LocationTimezoneValidation> {
    if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
        let timezone =
            if (-107.0..=-102.0).contains(&longitude) && (25.0..=37.0).contains(&latitude) {
                Some("America/Denver")
            } else if (-105.0..=-82.0).contains(&longitude) && (25.0..=50.0).contains(&latitude) {
                Some("America/Chicago")
            } else if (-82.0..=-66.0).contains(&longitude) && (24.0..=48.0).contains(&latitude) {
                Some("America/New_York")
            } else if (-125.0..=-114.0).contains(&longitude) && (32.0..=49.0).contains(&latitude) {
                Some("America/Los_Angeles")
            } else {
                None
            };
        if let Some(timezone) = timezone {
            return Some(LocationTimezoneValidation {
                timezone: Some(timezone.to_string()),
                timezone_source: "geocode",
                timezone_state: "valid",
                timezone_required: false,
                timezone_override_reason: None,
            });
        }
    }

    let timezone = match normalize_location_text(state).as_deref() {
        Some(
            "TX" | "OK" | "KS" | "NE" | "IA" | "MO" | "IL" | "WI" | "MN" | "LA" | "AR" | "MS"
            | "AL",
        ) => Some("America/Chicago"),
        Some(
            "NY" | "NJ" | "PA" | "MA" | "CT" | "RI" | "ME" | "VT" | "NH" | "FL" | "GA" | "SC"
            | "NC" | "VA" | "MD" | "DE" | "OH" | "MI" | "IN" | "KY" | "TN",
        ) => Some("America/New_York"),
        Some("CO" | "WY" | "MT" | "NM" | "UT" | "AZ" | "ID") => Some("America/Denver"),
        Some("CA" | "OR" | "WA" | "NV") => Some("America/Los_Angeles"),
        _ => None,
    }?;

    Some(LocationTimezoneValidation {
        timezone: Some(timezone.to_string()),
        timezone_source: "address",
        timezone_state: "valid",
        timezone_required: false,
        timezone_override_reason: None,
    })
}

fn location_timezone_is_supported(timezone: &str) -> bool {
    matches!(
        timezone,
        "America/Chicago" | "America/New_York" | "America/Denver" | "America/Los_Angeles"
    )
}

fn validate_location_hours_update_request(
    request: &LocationHoursUpdateRequest,
) -> Result<NormalizedLocationHoursUpdate, &'static str> {
    let mut normalized = NormalizedLocationHoursUpdate::default();
    if let Some(timezone) = normalize_location_text(request.timezone.as_deref()) {
        if !location_timezone_is_supported(&timezone) {
            return Err("invalid_location_hours_timezone");
        }
        normalized.timezone = Some(timezone);
    } else if request.timezone.is_some() {
        return Err("invalid_location_hours_timezone");
    }

    normalized.standard_business_hours = normalize_location_hours_value(
        "standard_business_hours",
        request.standard_business_hours.as_ref(),
    )?;
    normalized.shipping_hours =
        normalize_location_hours_value("shipping_hours", request.shipping_hours.as_ref())?;
    normalized.receiving_hours =
        normalize_location_hours_value("receiving_hours", request.receiving_hours.as_ref())?;
    normalized.appointment_hours =
        normalize_location_hours_value("appointment_hours", request.appointment_hours.as_ref())?;
    normalized.guard_shack_hours =
        normalize_location_hours_value("guard_shack_hours", request.guard_shack_hours.as_ref())?;
    normalized.lunch_windows =
        normalize_location_hours_value("lunch_windows", request.lunch_windows.as_ref())?;
    normalized.weekends = normalize_location_hours_value("weekends", request.weekends.as_ref())?;
    normalized.holidays = normalize_location_hours_value("holidays", request.holidays.as_ref())?;
    normalized.blackout_dates =
        normalize_location_hours_value("blackout_dates", request.blackout_dates.as_ref())?;
    normalized.temporary_closures =
        normalize_location_hours_value("temporary_closures", request.temporary_closures.as_ref())?;

    let has_update = normalized.timezone.is_some()
        || normalized.standard_business_hours.is_some()
        || normalized.shipping_hours.is_some()
        || normalized.receiving_hours.is_some()
        || normalized.appointment_hours.is_some()
        || normalized.guard_shack_hours.is_some()
        || normalized.lunch_windows.is_some()
        || normalized.weekends.is_some()
        || normalized.holidays.is_some()
        || normalized.blackout_dates.is_some()
        || normalized.temporary_closures.is_some();
    if !has_update {
        return Err("missing_location_hours_update_fields");
    }

    Ok(normalized)
}

fn validate_location_calendar_update_request(
    request: &LocationCalendarUpdateRequest,
) -> Result<NormalizedLocationCalendarUpdate, &'static str> {
    let mut normalized = NormalizedLocationCalendarUpdate::default();
    if let Some(timezone) = normalize_location_text(request.timezone.as_deref()) {
        if !location_timezone_is_supported(&timezone) {
            return Err("invalid_location_calendar_timezone");
        }
        normalized.timezone = Some(timezone);
    } else if request.timezone.is_some() {
        return Err("invalid_location_calendar_timezone");
    }

    normalized.holidays = normalize_location_calendar_value("holidays", request.holidays.as_ref())?;
    normalized.temporary_closures = normalize_location_calendar_value(
        "temporary_closures",
        request.temporary_closures.as_ref(),
    )?;
    normalized.blackout_dates =
        normalize_location_calendar_value("blackout_dates", request.blackout_dates.as_ref())?;
    normalized.special_operating_windows = normalize_location_calendar_value(
        "special_operating_windows",
        request.special_operating_windows.as_ref(),
    )?;

    let has_update = normalized.timezone.is_some()
        || normalized.holidays.is_some()
        || normalized.temporary_closures.is_some()
        || normalized.blackout_dates.is_some()
        || normalized.special_operating_windows.is_some();
    if !has_update {
        return Err("missing_location_calendar_update_fields");
    }

    let mut ranges = Vec::new();
    collect_location_calendar_ranges("holidays", request.holidays.as_ref(), &mut ranges)?;
    collect_location_calendar_ranges(
        "temporary_closures",
        request.temporary_closures.as_ref(),
        &mut ranges,
    )?;
    collect_location_calendar_ranges(
        "blackout_dates",
        request.blackout_dates.as_ref(),
        &mut ranges,
    )?;
    collect_location_calendar_ranges(
        "special_operating_windows",
        request.special_operating_windows.as_ref(),
        &mut ranges,
    )?;
    validate_location_calendar_no_overlaps(&ranges)?;

    Ok(normalized)
}

fn validate_location_appointment_rules_update_request(
    request: &LocationAppointmentRulesUpdateRequest,
) -> Result<NormalizedLocationAppointmentRulesUpdate, &'static str> {
    let appointment_method =
        normalize_location_appointment_method(request.appointment_method.as_deref())?;
    let scheduling_portal_url =
        normalize_location_scheduling_portal_url(request.scheduling_portal_url.as_deref())?;
    let credentials_reference =
        normalize_location_credentials_reference(request.credentials_reference.as_deref())?;
    let appointment_contact =
        normalize_location_appointment_contact(request.appointment_contact.as_deref())?;
    let reschedule_rules = normalize_location_appointment_rules_value(
        "reschedule_rules",
        request.reschedule_rules.as_ref(),
    )?;
    let late_arrival_rules = normalize_location_appointment_rules_value(
        "late_arrival_rules",
        request.late_arrival_rules.as_ref(),
    )?;
    let cutoff_times =
        normalize_location_appointment_rules_value("cutoff_times", request.cutoff_times.as_ref())?;
    let check_in_requirements = normalize_location_appointment_rules_value(
        "check_in_requirements",
        request.check_in_requirements.as_ref(),
    )?;

    if let Some(lead_time) = request.scheduling_lead_time_hours {
        if !(0..=720).contains(&lead_time) {
            return Err("invalid_location_appointment_lead_time");
        }
    }

    let normalized = NormalizedLocationAppointmentRulesUpdate {
        appointment_required: request.appointment_required,
        fcfs_allowed: request.fcfs_allowed,
        appointment_method,
        scheduling_lead_time_hours: request.scheduling_lead_time_hours,
        reschedule_rules,
        late_arrival_rules,
        cutoff_times,
        check_in_requirements,
        confirmation_number_required: request.confirmation_number_required,
        appointment_contact_id: request.appointment_contact_id,
        appointment_contact,
        scheduling_portal_url,
        credentials_reference,
    };

    let has_update = normalized.appointment_required.is_some()
        || normalized.fcfs_allowed.is_some()
        || normalized.appointment_method.is_some()
        || normalized.scheduling_lead_time_hours.is_some()
        || normalized.reschedule_rules.is_some()
        || normalized.late_arrival_rules.is_some()
        || normalized.cutoff_times.is_some()
        || normalized.check_in_requirements.is_some()
        || normalized.confirmation_number_required.is_some()
        || normalized.appointment_contact_id.is_some()
        || normalized.appointment_contact.is_some()
        || normalized.scheduling_portal_url.is_some()
        || normalized.credentials_reference.is_some();
    if !has_update {
        return Err("missing_location_appointment_rules_update_fields");
    }

    Ok(normalized)
}

fn validate_location_access_rules_update_request(
    request: &LocationAccessRulesUpdateRequest,
) -> Result<NormalizedLocationAccessRulesUpdate, &'static str> {
    if let Some(dock_count) = request.dock_count {
        if !(0..=999).contains(&dock_count) {
            return Err("invalid_location_access_dock_count");
        }
    }

    let dock_hours =
        normalize_location_access_rules_value("dock_hours", request.dock_hours.as_ref())?;
    let ppe_requirements = normalize_location_text(request.ppe_requirements.as_deref());
    let truck_route_notes = normalize_location_text(request.truck_route_notes.as_deref());
    let hazmat_restrictions = normalize_location_text(request.hazmat_restrictions.as_deref());
    let reefer_plugin_instructions =
        normalize_location_text(request.reefer_plugin_instructions.as_deref());

    let normalized = NormalizedLocationAccessRulesUpdate {
        dock_count: request.dock_count,
        dock_hours,
        trailer_drop_allowed: request.trailer_drop_allowed,
        overnight_parking_allowed: request.overnight_parking_allowed,
        driver_restroom_available: request.driver_restroom_available,
        lumper_required: request.lumper_required,
        scale_on_site: request.scale_on_site,
        pallet_exchange_required: request.pallet_exchange_required,
        load_locks_required: request.load_locks_required,
        straps_required: request.straps_required,
        ppe_required: request.ppe_required,
        ppe_requirements,
        truck_route_notes,
        hazmat_restrictions,
        reefer_plugin_available: request.reefer_plugin_available,
        reefer_plugin_instructions,
    };

    let has_update = normalized.dock_count.is_some()
        || normalized.dock_hours.is_some()
        || normalized.trailer_drop_allowed.is_some()
        || normalized.overnight_parking_allowed.is_some()
        || normalized.driver_restroom_available.is_some()
        || normalized.lumper_required.is_some()
        || normalized.scale_on_site.is_some()
        || normalized.pallet_exchange_required.is_some()
        || normalized.load_locks_required.is_some()
        || normalized.straps_required.is_some()
        || normalized.ppe_required.is_some()
        || normalized.ppe_requirements.is_some()
        || normalized.truck_route_notes.is_some()
        || normalized.hazmat_restrictions.is_some()
        || normalized.reefer_plugin_available.is_some()
        || normalized.reefer_plugin_instructions.is_some();
    if !has_update {
        return Err("missing_location_access_rules_update_fields");
    }

    Ok(normalized)
}

fn validate_location_restricted_instructions_update_request(
    request: &LocationRestrictedInstructionsUpdateRequest,
) -> Result<NormalizedLocationRestrictedInstructionsUpdate, &'static str> {
    let gate_code = normalize_location_text(request.gate_code.as_deref());
    let security_instructions = normalize_location_text(request.security_instructions.as_deref());
    let restricted_routing_notes =
        normalize_location_text(request.restricted_routing_notes.as_deref());
    let sensitive_facility_instructions =
        normalize_location_text(request.sensitive_facility_instructions.as_deref());
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_restricted_instructions_reason_required");
    };

    let normalized = NormalizedLocationRestrictedInstructionsUpdate {
        gate_code,
        security_instructions,
        restricted_routing_notes,
        sensitive_facility_instructions,
        reason,
    };

    for (supplied, normalized_value, error) in [
        (
            request.gate_code.is_some(),
            normalized.gate_code.as_deref(),
            "missing_location_gate_code",
        ),
        (
            request.security_instructions.is_some(),
            normalized.security_instructions.as_deref(),
            "missing_location_security_instructions",
        ),
        (
            request.restricted_routing_notes.is_some(),
            normalized.restricted_routing_notes.as_deref(),
            "missing_location_restricted_routing_notes",
        ),
        (
            request.sensitive_facility_instructions.is_some(),
            normalized.sensitive_facility_instructions.as_deref(),
            "missing_location_sensitive_facility_instructions",
        ),
    ] {
        if supplied && normalized_value.is_none() {
            return Err(error);
        }
    }

    let has_update = normalized.gate_code.is_some()
        || normalized.security_instructions.is_some()
        || normalized.restricted_routing_notes.is_some()
        || normalized.sensitive_facility_instructions.is_some();
    if !has_update {
        return Err("missing_location_restricted_instructions_update_fields");
    }

    Ok(normalized)
}

fn validate_location_instructions_update_request(
    request: &LocationInstructionsUpdateRequest,
) -> Result<NormalizedLocationInstructionsUpdate, &'static str> {
    let internal_dispatch_instructions =
        normalize_location_text(request.internal_dispatch_instructions.as_deref());
    let driver_facing_instructions =
        normalize_location_text(request.driver_facing_instructions.as_deref());
    let restricted_instructions =
        normalize_location_text(request.restricted_instructions.as_deref());
    let reason = normalize_location_text(request.reason.as_deref());

    for (supplied, normalized_value, error) in [
        (
            request.internal_dispatch_instructions.is_some(),
            internal_dispatch_instructions.as_deref(),
            "missing_location_internal_dispatch_instructions",
        ),
        (
            request.driver_facing_instructions.is_some(),
            driver_facing_instructions.as_deref(),
            "missing_location_driver_facing_instructions",
        ),
        (
            request.restricted_instructions.is_some(),
            restricted_instructions.as_deref(),
            "missing_location_restricted_instructions",
        ),
    ] {
        if supplied && normalized_value.is_none() {
            return Err(error);
        }
    }
    if request.restricted_instructions.is_some() && reason.is_none() {
        return Err("location_restricted_instructions_reason_required");
    }

    let normalized = NormalizedLocationInstructionsUpdate {
        internal_dispatch_instructions,
        driver_facing_instructions,
        restricted_instructions,
        link_to_loads: request.link_to_loads,
        link_to_new_load: request.link_to_new_load,
        reason,
    };
    let has_update = normalized.internal_dispatch_instructions.is_some()
        || normalized.driver_facing_instructions.is_some()
        || normalized.restricted_instructions.is_some()
        || normalized.link_to_loads.is_some()
        || normalized.link_to_new_load.is_some();
    if !has_update {
        return Err("missing_location_instructions_update_fields");
    }

    Ok(normalized)
}

fn normalize_location_access_rules_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_object() && !value.is_array() {
        return Err("invalid_location_access_rules_payload");
    }
    validate_location_hours_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn normalize_location_appointment_method(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    match normalize_location_token(Some(raw)).as_deref() {
        Some(
            "phone" | "email" | "portal" | "edi" | "customer_managed" | "facility_managed"
            | "not_required" | "fcfs",
        ) => Ok(normalize_location_token(Some(raw))),
        _ => Err("invalid_location_appointment_method"),
    }
}

fn normalize_location_scheduling_portal_url(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let Some(url) = normalize_location_text(Some(raw)) else {
        return Err("invalid_location_scheduling_portal_url");
    };
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(Some(url))
    } else {
        Err("invalid_location_scheduling_portal_url")
    }
}

fn normalize_location_credentials_reference(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let Some(reference) = normalize_location_text(Some(raw)) else {
        return Err("invalid_location_credentials_reference");
    };
    let lower = reference.to_ascii_lowercase();
    let blocked = [
        "password=",
        "passwd=",
        "token=",
        "api_key=",
        "apikey=",
        "client_secret=",
        "username:",
        "login:",
    ];
    if blocked.iter().any(|needle| lower.contains(needle))
        || reference.chars().any(char::is_whitespace)
    {
        return Err("invalid_location_credentials_reference");
    }
    Ok(Some(reference))
}

fn normalize_location_appointment_contact(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(raw) = value else {
        return Ok(None);
    };
    normalize_location_text(Some(raw))
        .map(Some)
        .ok_or("missing_location_appointment_contact")
}

fn normalize_location_appointment_rules_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_object() && !value.is_array() {
        return Err("invalid_location_appointment_rule_payload");
    }
    validate_location_hours_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn normalize_location_calendar_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_array() {
        return Err("invalid_location_calendar_payload");
    }
    validate_location_calendar_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn validate_location_calendar_value(
    field: &'static str,
    value: &serde_json::Value,
) -> Result<(), &'static str> {
    let Some(items) = value.as_array() else {
        return Err("invalid_location_calendar_payload");
    };
    for item in items {
        let Some(map) = item.as_object() else {
            return Err("invalid_location_calendar_payload");
        };
        match field {
            "holidays" => {
                location_calendar_date_from_value(map.get("date"))?;
            }
            "temporary_closures" | "blackout_dates" => {
                location_calendar_entry_range(map)?;
            }
            "special_operating_windows" => {
                location_calendar_entry_range(map)?;
                validate_location_calendar_special_window_times(map)?;
            }
            _ => return Err("invalid_location_calendar_payload"),
        }
    }
    Ok(())
}

fn validate_location_calendar_special_window_times(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), &'static str> {
    let pairs = [
        (map.get("start_time"), map.get("end_time")),
        (map.get("open_time"), map.get("close_time")),
        (map.get("start"), map.get("end")),
        (map.get("open"), map.get("close")),
    ];
    let mut has_pair = false;
    for (start, end) in pairs {
        if start.is_some() || end.is_some() {
            has_pair = true;
        }
        validate_location_hours_time_pair(start, end)?;
    }
    if has_pair {
        Ok(())
    } else {
        Err("invalid_location_calendar_operating_window")
    }
}

fn collect_location_calendar_ranges(
    source: &'static str,
    value: Option<&serde_json::Value>,
    ranges: &mut Vec<LocationCalendarRange>,
) -> Result<(), &'static str> {
    let Some(value) = value else {
        return Ok(());
    };
    let Some(items) = value.as_array() else {
        return Err("invalid_location_calendar_payload");
    };
    for item in items {
        let Some(map) = item.as_object() else {
            return Err("invalid_location_calendar_payload");
        };
        let (start, end) = if source == "holidays" {
            let date = location_calendar_date_from_value(map.get("date"))?;
            (date, date)
        } else {
            location_calendar_entry_range(map)?
        };
        ranges.push(LocationCalendarRange { start, end });
    }
    Ok(())
}

fn validate_location_calendar_no_overlaps(
    ranges: &[LocationCalendarRange],
) -> Result<(), &'static str> {
    for (index, current) in ranges.iter().enumerate() {
        for candidate in ranges.iter().skip(index + 1) {
            if current.start <= candidate.end && candidate.start <= current.end {
                return Err("location_calendar_entries_overlap");
            }
        }
    }
    Ok(())
}

fn location_calendar_entry_range(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<(NaiveDate, NaiveDate), &'static str> {
    let start = map
        .get("start_date")
        .or_else(|| map.get("date"))
        .ok_or("invalid_location_calendar_date")?;
    let start = location_calendar_date_from_value(Some(start))?;
    let end = match map.get("end_date") {
        Some(value) => location_calendar_date_from_value(Some(value))?,
        None => start,
    };
    if start > end {
        return Err("invalid_location_calendar_date_range");
    }
    Ok((start, end))
}

fn location_calendar_date_from_value(
    value: Option<&serde_json::Value>,
) -> Result<NaiveDate, &'static str> {
    let Some(value) = value else {
        return Err("invalid_location_calendar_date");
    };
    let Some(date) = value.as_str() else {
        return Err("invalid_location_calendar_date");
    };
    NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| "invalid_location_calendar_date")
}

fn normalize_location_hours_value(
    field: &'static str,
    value: Option<&serde_json::Value>,
) -> Result<Option<String>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_object() && !value.is_array() {
        return Err("invalid_location_hours_payload");
    }
    validate_location_hours_value(field, value)?;
    Ok(Some(value.to_string()))
}

fn validate_location_hours_value(
    _field: &'static str,
    value: &serde_json::Value,
) -> Result<(), &'static str> {
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                validate_location_hours_value(_field, item)?;
            }
        }
        serde_json::Value::Object(map) => {
            validate_location_hours_day(map.get("day").or_else(|| map.get("day_of_week")))?;
            validate_location_hours_date_pair(map.get("start_date"), map.get("end_date"))?;
            validate_location_hours_time_pair(map.get("start_time"), map.get("end_time"))?;
            validate_location_hours_time_pair(map.get("open_time"), map.get("close_time"))?;
            validate_location_hours_time_pair(map.get("start"), map.get("end"))?;
            validate_location_hours_time_pair(map.get("open"), map.get("close"))?;
            for nested in map.values() {
                if nested.is_object() || nested.is_array() {
                    validate_location_hours_value(_field, nested)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_location_hours_day(value: Option<&serde_json::Value>) -> Result<(), &'static str> {
    let Some(value) = value else {
        return Ok(());
    };
    let Some(day) = value.as_str() else {
        return Err("invalid_location_hours_day");
    };
    match normalize_location_token(Some(day)).as_deref() {
        Some(
            "monday" | "mon" | "tuesday" | "tue" | "wednesday" | "wed" | "thursday" | "thu"
            | "friday" | "fri" | "saturday" | "sat" | "sunday" | "sun",
        ) => Ok(()),
        _ => Err("invalid_location_hours_day"),
    }
}

fn validate_location_hours_date_pair(
    start: Option<&serde_json::Value>,
    end: Option<&serde_json::Value>,
) -> Result<(), &'static str> {
    let start = location_hours_date_string(start)?;
    let end = location_hours_date_string(end)?;
    if let (Some(start), Some(end)) = (start, end) {
        if start > end {
            return Err("invalid_location_hours_date_range");
        }
    }
    Ok(())
}

fn location_hours_date_string(
    value: Option<&serde_json::Value>,
) -> Result<Option<&str>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(date) = value.as_str() else {
        return Err("invalid_location_hours_date");
    };
    let bytes = date.as_bytes();
    let valid = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    if valid {
        Ok(Some(date))
    } else {
        Err("invalid_location_hours_date")
    }
}

fn validate_location_hours_time_pair(
    start: Option<&serde_json::Value>,
    end: Option<&serde_json::Value>,
) -> Result<(), &'static str> {
    let start = location_hours_time_minutes(start)?;
    let end = location_hours_time_minutes(end)?;
    if let (Some(start), Some(end)) = (start, end) {
        if start >= end {
            return Err("invalid_location_hours_window");
        }
    }
    Ok(())
}

fn location_hours_time_minutes(
    value: Option<&serde_json::Value>,
) -> Result<Option<u16>, &'static str> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some(time) = value.as_str() else {
        return Err("invalid_location_hours_time");
    };
    let Some((hour, minute)) = time.split_once(':') else {
        return Err("invalid_location_hours_time");
    };
    if hour.len() != 2 || minute.len() != 2 {
        return Err("invalid_location_hours_time");
    }
    let Ok(hour) = hour.parse::<u16>() else {
        return Err("invalid_location_hours_time");
    };
    let Ok(minute) = minute.parse::<u16>() else {
        return Err("invalid_location_hours_time");
    };
    if hour > 23 || minute > 59 {
        return Err("invalid_location_hours_time");
    }
    Ok(Some(hour * 60 + minute))
}

fn location_duplicate_candidate_match(
    profile: &LocationDuplicateProfile,
    candidate: &LocationDuplicateProfile,
) -> Option<LocationDuplicateCandidate> {
    if profile.id == candidate.id {
        return None;
    }

    let mut score = 0;
    let mut match_reasons = Vec::new();

    if profile
        .normalized_address
        .as_deref()
        .zip(candidate.normalized_address.as_deref())
        .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
    {
        score += 40;
        match_reasons.push("normalized_address".to_string());
    }

    if normalize_duplicate_token(&profile.name) == normalize_duplicate_token(&candidate.name) {
        score += 20;
        match_reasons.push("facility_name".to_string());
    }

    if location_coordinates_match(profile, candidate) {
        score += 20;
        match_reasons.push("coordinates".to_string());
    }

    if location_uuid_lists_overlap(&profile.linked_customer_ids, &candidate.linked_customer_ids) {
        score += 10;
        match_reasons.push("linked_customer".to_string());
    }

    if location_uuid_lists_overlap(&profile.linked_carrier_ids, &candidate.linked_carrier_ids) {
        score += 10;
        match_reasons.push("linked_carrier".to_string());
    }

    (score >= 40).then_some(LocationDuplicateCandidate {
        candidate_location_id: candidate.id,
        duplicate_state: "candidate",
        score,
        match_reasons,
    })
}

fn normalize_duplicate_token(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn location_coordinates_match(
    profile: &LocationDuplicateProfile,
    candidate: &LocationDuplicateProfile,
) -> bool {
    let (Some(left_latitude), Some(left_longitude), Some(right_latitude), Some(right_longitude)) = (
        profile.latitude,
        profile.longitude,
        candidate.latitude,
        candidate.longitude,
    ) else {
        return false;
    };
    (left_latitude - right_latitude).abs() <= 0.001
        && (left_longitude - right_longitude).abs() <= 0.001
}

fn location_uuid_lists_overlap(left: &[Uuid], right: &[Uuid]) -> bool {
    left.iter().any(|id| right.contains(id))
}

fn normalize_duplicate_review_action(action: Option<&str>) -> Option<&'static str> {
    match normalize_location_token(action)?.as_str() {
        "reviewed" | "notduplicate" | "not_duplicate" => Some("reviewed"),
        "ignored" | "ignore" => Some("ignored"),
        "mergeready" | "merge_ready" => Some("merge_ready"),
        _ => None,
    }
}

fn validate_location_merge_request(
    retained_location_id: Uuid,
    request: &LocationMergeRequest,
) -> Result<LocationMergeDecision, &'static str> {
    let Some(duplicate_location_id) = request.duplicate_location_id else {
        return Err("location_merge_duplicate_required");
    };
    if duplicate_location_id == retained_location_id {
        return Err("location_merge_self_reference");
    }
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_merge_reason_required");
    };

    Ok(LocationMergeDecision {
        duplicate_location_id,
        reason,
        confirm: request.confirm,
    })
}

fn validate_location_contact_create_request(
    request: &LocationContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_location_text(request.name.as_deref()).is_none() {
        return Err("location_contact_name_required");
    }
    if normalize_location_text(request.role.as_deref()).is_none() {
        return Err("location_contact_role_required");
    }
    if normalize_location_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_location_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|value| normalize_location_contact_method(Some(value)).is_none())
    {
        return Err("invalid_location_contact_method");
    }
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    if request
        .email
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_some() && email.is_none())
    {
        return Err("invalid_location_contact_email");
    }
    if request
        .phone
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_some() && phone.is_none())
    {
        return Err("invalid_location_contact_phone");
    }
    if !request.do_not_contact.unwrap_or(false) && email.is_none() && phone.is_none() {
        return Err("location_contact_channel_required");
    }

    Ok(())
}

fn validate_location_contact_update_request(
    request: &LocationContactUpdateRequest,
) -> Result<(), &'static str> {
    let has_changes = request.name.is_some()
        || request.email.is_some()
        || request.phone.is_some()
        || request.role.is_some()
        || request.preferred_communication_method.is_some()
        || request.active.is_some()
        || request.do_not_contact.is_some();
    if !has_changes {
        return Err("location_contact_update_no_changes");
    }
    if request
        .name
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_none())
    {
        return Err("location_contact_name_required");
    }
    if request
        .role
        .as_deref()
        .is_some_and(|value| normalize_location_contact_role(Some(value)).is_none())
    {
        return Err("invalid_location_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|value| normalize_location_contact_method(Some(value)).is_none())
    {
        return Err("invalid_location_contact_method");
    }
    if request.email.as_deref().is_some_and(|value| {
        normalize_location_text(Some(value)).is_some()
            && normalize_location_contact_email(Some(value)).is_none()
    }) {
        return Err("invalid_location_contact_email");
    }
    if request.phone.as_deref().is_some_and(|value| {
        normalize_location_text(Some(value)).is_some()
            && normalize_location_contact_phone(Some(value)).is_none()
    }) {
        return Err("invalid_location_contact_phone");
    }
    if request.email.is_some()
        && request.phone.is_some()
        && normalize_location_contact_email(request.email.as_deref()).is_none()
        && normalize_location_contact_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact.unwrap_or(false)
    {
        return Err("location_contact_channel_required");
    }

    Ok(())
}

fn validate_location_contact_update_permission(
    user: &AuthUser,
    request: &LocationContactUpdateRequest,
) -> Result<(), &'static str> {
    if (request.email.is_some() || request.phone.is_some())
        && !location_contact_sensitive_allowed(user)
    {
        return Err("location_contact_sensitive_forbidden");
    }

    Ok(())
}

fn location_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.contacts.sensitive")
        || location_has_permission(user, LOCATIONS_CONTACT)
}

fn location_appointment_credentials_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.appointment.credentials")
        || location_has_permission(user, LOCATIONS_APPOINTMENT)
}

fn location_restricted_instructions_allowed(user: &AuthUser) -> bool {
    has_permission(user, "locations.instructions")
        || location_has_permission(user, LOCATIONS_RESTRICTED_INSTRUCTIONS)
}

fn normalize_location_contact_role(value: Option<&str>) -> Option<String> {
    match normalize_location_token(value)?.as_str() {
        "shipping" => Some("shipping".to_string()),
        "receiving" => Some("receiving".to_string()),
        "appointmentdesk" | "appointment_desk" => Some("appointment_desk".to_string()),
        "guardshack" | "guard_shack" => Some("guard_shack".to_string()),
        "docksupervisor" | "dock_supervisor" => Some("dock_supervisor".to_string()),
        "afterhours" | "after_hours" => Some("after_hours".to_string()),
        "billingadmin" | "billing_admin" => Some("billing_admin".to_string()),
        "escalation" => Some("escalation".to_string()),
        _ => None,
    }
}

fn normalize_location_contact_method(value: Option<&str>) -> Option<String> {
    match normalize_location_token(value)?.as_str() {
        "email" => Some("email".to_string()),
        "phone" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        "none" => Some("none".to_string()),
        _ => None,
    }
}

fn normalize_location_contact_email(value: Option<&str>) -> Option<String> {
    let email = normalize_location_text(value)?.to_ascii_lowercase();
    (email.contains('@') && email.contains('.') && !email.contains(' ')).then_some(email)
}

fn normalize_location_contact_phone(value: Option<&str>) -> Option<String> {
    let phone = normalize_location_text(value)?;
    let digits = phone
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect::<String>();
    (digits.len() >= 7).then_some(phone)
}

fn location_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        None
    }
}

fn location_can_merge(user: &AuthUser) -> bool {
    location_has_permission(user, LOCATIONS_MERGE)
}

async fn fetch_location_merge_impact(
    db: &sqlx::PgPool,
    company_name: &str,
    retained_location_id: Uuid,
    duplicate_location_id: Uuid,
) -> Result<LocationMergeImpactSummary, sqlx::Error> {
    let affected_loads = count_location_references(
        db,
        "loads",
        "company_name = $1 and (origin_location_id = $2 or destination_location_id = $2)",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_customers = count_location_array_references(
        db,
        "customers",
        "company_name = $1 and $2 = any(coalesce(linked_location_ids, '{}'::uuid[]))",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_carriers = count_location_array_references(
        db,
        "carriers",
        "company_name = $1 and $2 = any(coalesce(linked_location_ids, '{}'::uuid[]))",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_documents = count_location_references(
        db,
        "documents",
        "company_name = $1 and entity_type = 'location' and entity_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_tasks = count_location_references(
        db,
        "tasks",
        "company_name = $1 and related_type = 'location' and related_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_geofence_events = count_location_references(
        db,
        "location_geofence_events",
        "company_name = $1 and location_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_audit_records = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)
        from search_audit_log
        where company_name = $1
          and (
              record_id = $2
              or record_id = $3
          )
        "#,
    )
    .bind(company_name)
    .bind(duplicate_location_id.to_string())
    .bind(retained_location_id.to_string())
    .fetch_one(db)
    .await
    .unwrap_or(0);

    Ok(LocationMergeImpactSummary {
        affected_loads,
        affected_customers,
        affected_carriers,
        affected_documents,
        affected_tasks,
        affected_geofence_events,
        affected_audit_records,
    })
}

async fn count_location_references(
    db: &sqlx::PgPool,
    table: &str,
    predicate: &str,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    let sql = format!("select count(*) from {table} where {predicate}");
    sqlx::query_scalar::<_, i64>(&sql)
        .bind(company_name)
        .bind(location_id)
        .fetch_one(db)
        .await
        .or(Ok(0))
}

async fn count_location_array_references(
    db: &sqlx::PgPool,
    table: &str,
    predicate: &str,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    count_location_references(db, table, predicate, company_name, location_id).await
}

fn location_merge_impact_json(impact: &LocationMergeImpactSummary) -> serde_json::Value {
    json!({
        "affected_loads": impact.affected_loads,
        "affected_customers": impact.affected_customers,
        "affected_carriers": impact.affected_carriers,
        "affected_documents": impact.affected_documents,
        "affected_tasks": impact.affected_tasks,
        "affected_geofence_events": impact.affected_geofence_events,
        "affected_audit_records": impact.affected_audit_records,
    })
}

fn location_update_has_changes(request: &LocationUpdateRequest) -> bool {
    request.facility_name.is_some()
        || request.location_type.is_some()
        || request.status.is_some()
        || request.status_reason.is_some()
        || request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
        || request.timezone.is_some()
        || request.primary_contact.is_some()
        || request.after_hours_contact.is_some()
        || request.dispatch_instructions.is_some()
        || request.restricted_instructions.is_some()
        || request.owner.is_some()
        || request.linked_customer_ids.is_some()
        || request.linked_carrier_ids.is_some()
}

impl LocationUpdateRequest {
    fn location_text_field_is_supplied(&self, field: &str) -> bool {
        match field {
            "facility_name" => self.facility_name.is_some(),
            "location_type" => self.location_type.is_some(),
            "status" => self.status.is_some(),
            "status_reason" => self.status_reason.is_some(),
            "address" => self.address.is_some(),
            "city" => self.city.is_some(),
            "state" => self.state.is_some(),
            "postal_code" => self.postal_code.is_some(),
            "country" => self.country.is_some(),
            "timezone" => self.timezone.is_some(),
            "primary_contact" => self.primary_contact.is_some(),
            "after_hours_contact" => self.after_hours_contact.is_some(),
            "dispatch_instructions" => self.dispatch_instructions.is_some(),
            "restricted_instructions" => self.restricted_instructions.is_some(),
            "owner" => self.owner.is_some(),
            _ => false,
        }
    }
}

async fn location_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    facility_name: &str,
    city: &str,
    state_value: &str,
    postal_code: &str,
    country: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
              and lower(trim(coalesce(city, ''))) = lower(trim($3))
              and lower(trim(coalesce(state, ''))) = lower(trim($4))
              and lower(trim(coalesce(postal_code, ''))) = lower(trim($5))
              and lower(trim(country)) = lower(trim($6))
        )
        "#,
    )
    .bind(company_name)
    .bind(facility_name)
    .bind(city)
    .bind(state_value)
    .bind(postal_code)
    .bind(country)
    .fetch_one(db)
    .await
}

async fn location_update_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    facility_name: &str,
    city: &str,
    state_value: &str,
    postal_code: &str,
    country: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and id <> $2
              and lower(trim(name)) = lower(trim($3))
              and lower(trim(coalesce(city, ''))) = lower(trim($4))
              and lower(trim(coalesce(state, ''))) = lower(trim($5))
              and lower(trim(coalesce(postal_code, ''))) = lower(trim($6))
              and lower(trim(country)) = lower(trim($7))
        )
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(facility_name)
    .bind(city)
    .bind(state_value)
    .bind(postal_code)
    .bind(country)
    .fetch_one(db)
    .await
}

async fn write_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    request: &LocationCreateRequest,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_create_audit_event(actor, company_name, location, request, correlation_id),
    )
    .await
}

async fn write_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    changes: &[LocationFieldChange],
    restricted_instructions_reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_update_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            restricted_instructions_reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_block_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    block: &LocationBlockRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_block_audit_event(actor, company_name, before, after, block, correlation_id),
    )
    .await
}

async fn write_location_block_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    block: &LocationBlockRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_block_restore_audit_event(
            actor,
            company_name,
            before,
            after,
            block,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_needs_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    review: &LocationNeedsReviewRecord,
    task_route: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_needs_review_audit_event(
            actor,
            company_name,
            before,
            after,
            review,
            task_route,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_needs_review_complete_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    review: &LocationNeedsReviewRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_needs_review_complete_audit_event(
            actor,
            company_name,
            before,
            after,
            review,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_archive_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    archive: &LocationArchiveRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_archive_audit_event(actor, company_name, before, after, archive, correlation_id),
    )
    .await
}

async fn write_location_archive_restore_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    archive: &LocationArchiveRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_archive_restore_audit_event(
            actor,
            company_name,
            before,
            after,
            archive,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_task_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    task: &LocationTaskRecord,
    condition: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(actor.id),
            None,
            "locations",
            json!({
                "actor_email": actor.email,
                "company": company_name,
                "location_id": location_id,
                "task_id": task.task_id,
                "title": task.title,
                "condition": condition,
                "task_type": task.task_type,
                "priority": task.priority,
                "queue": task.queue,
                "assigned_user_id": task.assigned_user_id,
                "due_at": task.due_at,
                "duplicate_rule": "active location_inspector task per location condition"
            }),
            1,
            0,
        )
        .for_company(Some(company_name))
        .with_route("POST /api/locations/:id/tasks")
        .with_operation("location_task_create")
        .with_record(Some("task"), Some(&task.task_id.to_string()))
        .with_correlation_id(correlation_id),
    )
    .await
}

async fn write_location_export_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    result_count: usize,
    included_fields: &[&'static str],
    redacted_fields: &[&'static str],
    query: &LocationExportQuery,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_export_audit_event(
            actor,
            company_name,
            result_count,
            included_fields,
            redacted_fields,
            query,
            correlation_id,
        ),
    )
    .await
}

fn location_export_audit_event(
    actor: &AuthUser,
    company_name: &str,
    result_count: usize,
    included_fields: &[&'static str],
    redacted_fields: &[&'static str],
    query: &LocationExportQuery,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let mut event = SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "route": "GET /api/locations/export",
            "operation": "location_export",
            "actor_email": actor.email,
            "company": company_name,
            "result_count": result_count,
            "included_fields": included_fields,
            "redacted_fields": redacted_fields,
            "active_filters": location_export_active_filter_values(query),
        }),
        result_count,
        0,
    )
    .for_company(Some(company_name))
    .with_route("GET /api/locations/export")
    .with_operation("location_export")
    .with_record(Some("location_export"), None)
    .with_correlation_id(correlation_id);
    if let serde_json::Value::Object(filters) = &mut event.filters {
        filters.insert("redacted_fields".to_string(), json!(redacted_fields));
    }
    event
}

fn location_export_active_filter_values(query: &LocationExportQuery) -> Vec<&'static str> {
    let mut filters = Vec::new();
    if normalize_location_text(query.q.as_deref()).is_some() {
        filters.push("q");
    }
    if query.limit.is_some() {
        filters.push("limit");
    }
    if normalize_location_status(query.status.as_deref()).is_some() {
        filters.push("status");
    }
    if normalize_location_type(query.location_type.as_deref()).is_some() {
        filters.push("location_type");
    }
    if normalize_location_text(query.state.as_deref()).is_some() {
        filters.push("state");
    }
    if normalize_location_text(query.owner.as_deref()).is_some() {
        filters.push("owner");
    }
    filters
}

async fn write_location_address_correction_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    validation: &LocationAddressValidation,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_address_correction_audit_event(
            actor,
            company_name,
            before,
            after,
            validation,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_geocode_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    geocode: &LocationGeocodeValidation,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_geocode_update_audit_event(
            actor,
            company_name,
            before,
            after,
            geocode,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_timezone_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    timezone: &LocationTimezoneValidation,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_timezone_update_audit_event(
            actor,
            company_name,
            before,
            after,
            timezone,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    candidate_location_id: Uuid,
    action: &str,
    reason: Option<&str>,
    candidate: &LocationDuplicateCandidate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_duplicate_review_audit_event(
            actor,
            company_name,
            location_id,
            candidate_location_id,
            action,
            reason,
            candidate,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_merge_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    retained: &LocationRecord,
    duplicate: &LocationRecord,
    decision: &LocationMergeDecision,
    impact: &LocationMergeImpactSummary,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_merge_audit_event(
            actor,
            company_name,
            retained,
            duplicate,
            decision,
            impact,
            operation,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    contact: &LocationContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_contact_create_audit_event(
            actor,
            company_name,
            location_id,
            contact,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationContactRecord,
    after: &LocationContactRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_contact_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_customers_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCustomerLinkRecord],
    after: &[LocationCustomerLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_customers_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_carriers_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCarrierLinkRecord],
    after: &[LocationCarrierLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_carriers_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_documents_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationDocumentRecord],
    after: &[LocationDocumentRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_documents_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_hours_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationHoursRecord>,
    after: &LocationHoursRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_hours_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_calendar_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationCalendarRecord>,
    after: &LocationCalendarRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_calendar_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_appointment_rules_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAppointmentRulesRecord>,
    after: &LocationAppointmentRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_appointment_rules_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_access_rules_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAccessRulesRecord>,
    after: &LocationAccessRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_access_rules_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_restricted_instructions_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationRestrictedInstructionsRecord>,
    after: &LocationRestrictedInstructionsRecord,
    changes: &[LocationFieldChange],
    reason: &str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_restricted_instructions_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_instructions_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: Option<&LocationInstructionsRow>,
    after: &LocationInstructionsRow,
    changes: &[LocationFieldChange],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_instructions_update_audit_event(
            actor,
            company_name,
            location,
            before,
            after,
            changes,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_geofence_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationGeofenceRecord,
    after: &LocationGeofenceRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_geofence_update_audit_event(
            actor,
            company_name,
            location_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    request: &LocationCreateRequest,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations",
            "operation": "location_create",
            "after": location_create_audit_snapshot(location, request),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations")
    .with_operation("location_create")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_create_audit_snapshot(
    location: &LocationRecord,
    request: &LocationCreateRequest,
) -> serde_json::Value {
    let address_validation = validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )
    .ok();
    json!({
        "id": location.id,
        "facility_name": location.name,
        "location_type": normalize_location_type(request.location_type.as_deref()),
        "location_type_label": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.label),
        "appointment_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.appointment_profile),
        "access_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.access_profile),
        "geofence_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.geofence_profile),
        "load_workflow": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.load_workflow),
        "status": normalize_location_text(request.status.as_deref()),
        "status_reason": normalize_location_text(request.status_reason.as_deref()),
        "address": normalize_location_text(request.address.as_deref()),
        "original_address": address_validation
            .as_ref()
            .map(|validation| validation.original_address.clone()),
        "normalized_address": address_validation
            .as_ref()
            .map(|validation| validation.normalized_address.clone()),
        "address_validation_state": address_validation
            .as_ref()
            .map(|validation| validation.validation_state),
        "address_correction_required": address_validation
            .as_ref()
            .map(|validation| validation.correction_required),
        "address_correction_route": address_validation
            .as_ref()
            .and_then(|validation| validation.correction_route.clone()),
        "address_validation_errors": address_validation
            .as_ref()
            .map(|validation| validation.validation_errors.clone()),
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "timezone": normalize_location_text(request.timezone.as_deref()),
        "geocode_lookup": request.geocode_lookup,
    })
}

fn location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    changes: &[LocationFieldChange],
    restricted_instructions_reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id",
            "operation": "location_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
            "restricted_instructions_reason": restricted_instructions_reason,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id")
    .with_operation("location_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_block_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    block: &LocationBlockRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/block",
            "operation": "location_block",
            "location_id": block.location_id,
            "before": location_status_audit_snapshot(before),
            "after": location_status_audit_snapshot(after),
            "block_id": block.id,
            "block_state": block.block_state,
            "owner": block.owner,
            "effective_date": block.effective_date,
            "expires_at": block.expires_at,
            "reason_present": !block.reason.trim().is_empty(),
            "notes_present": block.notes.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "blocks_new_operational_use": location_blocks_new_operational_use(
                after.status.as_deref(),
                true,
            ),
            "changed_fields": ["status", "status_reason", "owner", "block_state"],
        }),
        1,
        4,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/block")
    .with_operation("location_block")
    .with_record(Some("location_block"), Some(&block.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_block_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    block: &LocationBlockRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/block/restore",
            "operation": "location_block_restore",
            "location_id": block.location_id,
            "before": location_status_audit_snapshot(before),
            "after": location_status_audit_snapshot(after),
            "block_id": block.id,
            "block_state": block.block_state,
            "owner": block.owner,
            "restored_at": block.restored_at,
            "restore_reason_present": block
                .restore_reason
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty()),
            "notes_present": block.notes.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "blocks_new_operational_use": location_blocks_new_operational_use(
                after.status.as_deref(),
                false,
            ),
            "changed_fields": ["status", "status_reason", "block_state", "restore_reason"],
        }),
        1,
        4,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/block/restore")
    .with_operation("location_block_restore")
    .with_record(Some("location_block"), Some(&block.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_needs_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    review: &LocationNeedsReviewRecord,
    task_route: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/needs-review",
            "operation": "location_needs_review",
            "location_id": review.location_id,
            "before": location_status_audit_snapshot(before),
            "after": location_status_audit_snapshot(after),
            "review_id": review.id,
            "review_state": review.review_state,
            "source": review.source,
            "owner": review.owner,
            "due_date": review.due_date,
            "next_review_date": review.next_review_date,
            "task_id": review.task_id,
            "task_route": task_route,
            "reason_present": !review.reason.trim().is_empty(),
            "notes_present": review.notes.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "changed_fields": ["status", "status_reason", "owner", "review_state"],
        }),
        1,
        4,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/needs-review")
    .with_operation("location_needs_review")
    .with_record(Some("location_review"), Some(&review.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_needs_review_complete_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    review: &LocationNeedsReviewRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/needs-review/complete",
            "operation": "location_needs_review_complete",
            "location_id": review.location_id,
            "before": location_status_audit_snapshot(before),
            "after": location_status_audit_snapshot(after),
            "review_id": review.id,
            "review_state": review.review_state,
            "source": review.source,
            "owner": review.owner,
            "completed_at": review.completed_at,
            "next_review_date": review.next_review_date,
            "completion_reason_present": review
                .completion_reason
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty()),
            "notes_present": review.notes.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "changed_fields": ["status", "status_reason", "review_state", "completion_reason", "next_review_date"],
        }),
        1,
        5,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/needs-review/complete")
    .with_operation("location_needs_review_complete")
    .with_record(Some("location_review"), Some(&review.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_archive_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    archive: &LocationArchiveRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/archive",
            "operation": "location_archive",
            "location_id": archive.location_id,
            "before": location_status_audit_snapshot(before),
            "after": location_status_audit_snapshot(after),
            "archive_id": archive.id,
            "archive_state": archive.archive_state,
            "owner": archive.owner,
            "archived_at": archive.archived_at,
            "historical_loads_preserved": true,
            "blocks_new_operational_use": location_blocks_new_operational_use(after.status.as_deref(), true),
            "reason_present": !archive.reason.trim().is_empty(),
            "notes_present": archive.notes.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "changed_fields": ["status", "status_reason", "owner", "archive_state"],
        }),
        1,
        4,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/archive")
    .with_operation("location_archive")
    .with_record(Some("location_archive"), Some(&archive.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_archive_restore_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationStatusRecord,
    after: &LocationStatusRecord,
    archive: &LocationArchiveRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/archive/restore",
            "operation": "location_archive_restore",
            "location_id": archive.location_id,
            "before": location_status_audit_snapshot(before),
            "after": location_status_audit_snapshot(after),
            "archive_id": archive.id,
            "archive_state": archive.archive_state,
            "restored_at": archive.restored_at,
            "restore_status": archive.restore_status,
            "historical_loads_preserved": true,
            "blocks_new_operational_use": location_blocks_new_operational_use(after.status.as_deref(), false),
            "reason_present": !archive.reason.trim().is_empty(),
            "restore_reason_present": archive.restore_reason.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "notes_present": archive.notes.as_deref().is_some_and(|value| !value.trim().is_empty()),
            "changed_fields": ["status", "status_reason", "archive_state", "restore_reason"],
        }),
        1,
        4,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/archive/restore")
    .with_operation("location_archive_restore")
    .with_record(Some("location_archive"), Some(&archive.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_status_audit_snapshot(record: &LocationStatusRecord) -> serde_json::Value {
    json!({
        "id": record.id,
        "name": record.name,
        "status": record.status,
        "status_reason_present": record
            .status_reason
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty()),
        "owner": record.owner,
    })
}

fn location_address_correction_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    validation: &LocationAddressValidation,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id/address-correction",
            "operation": "location_address_correction",
            "reason": reason,
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "address": {
                "original_address": validation.original_address,
                "normalized_address": validation.normalized_address,
                "address_validation_state": validation.validation_state,
                "address_correction_required": validation.correction_required,
                "address_correction_route": validation.correction_route,
                "address_validation_errors": validation.validation_errors,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id/address-correction")
    .with_operation("location_address_correction")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_geocode_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    geocode: &LocationGeocodeValidation,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/geocode",
            "operation": "location_geocode_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "geocode": {
                "latitude": geocode.latitude,
                "longitude": geocode.longitude,
                "geocode_confidence": geocode.geocode_confidence,
                "geocode_source": geocode.geocode_source,
                "geocoded_at": geocode.geocoded_at,
                "geocode_state": geocode.geocode_state,
                "geocode_required": geocode.geocode_required,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/geocode")
    .with_operation("location_geocode_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_timezone_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    timezone: &LocationTimezoneValidation,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/timezone",
            "operation": "location_timezone_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "timezone": {
                "timezone": timezone.timezone,
                "timezone_source": timezone.timezone_source,
                "timezone_state": timezone.timezone_state,
                "timezone_required": timezone.timezone_required,
                "timezone_override_reason": timezone.timezone_override_reason,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/timezone")
    .with_operation("location_timezone_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    candidate_location_id: Uuid,
    action: &str,
    reason: Option<&str>,
    candidate: &LocationDuplicateCandidate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/duplicate-review",
            "operation": "location_duplicate_review",
            "location_id": location_id,
            "candidate_location_id": candidate_location_id,
            "duplicate_review_action": action,
            "reason": reason,
            "score": candidate.score,
            "match_reasons": candidate.match_reasons,
            "merge_performed": false,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/duplicate-review")
    .with_operation("location_duplicate_review")
    .with_record(Some("location"), Some(&location_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_merge_audit_event(
    actor: &AuthUser,
    company_name: &str,
    retained: &LocationRecord,
    duplicate: &LocationRecord,
    decision: &LocationMergeDecision,
    impact: &LocationMergeImpactSummary,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/merge",
            "operation": operation,
            "retained_location": location_record_audit_snapshot(retained),
            "duplicate_location": location_record_audit_snapshot(duplicate),
            "duplicate_location_id": decision.duplicate_location_id,
            "reason": decision.reason,
            "confirmed": decision.confirm,
            "irreversible": decision.confirm,
            "impact": location_merge_impact_json(impact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/merge")
    .with_operation(operation)
    .with_record(Some("location"), Some(&retained.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    contact: &LocationContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/contacts",
            "operation": "location_contact_create",
            "location_id": location_id,
            "contact_id": contact.id,
            "after": location_contact_audit_snapshot(contact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/contacts")
    .with_operation("location_contact_create")
    .with_record(Some("location_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationContactRecord,
    after: &LocationContactRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id/contacts/:contact_id",
            "operation": "location_contact_update",
            "location_id": location_id,
            "contact_id": after.id,
            "before": location_contact_audit_snapshot(before),
            "after": location_contact_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_contact_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id/contacts/:contact_id")
    .with_operation("location_contact_update")
    .with_record(Some("location_contact"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_hours_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationHoursRecord>,
    after: &LocationHoursRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/hours",
            "operation": "location_hours_update",
            "location_id": location_id,
            "hours_id": after.id,
            "before": before.map(location_hours_audit_snapshot),
            "after": location_hours_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/hours")
    .with_operation("location_hours_update")
    .with_record(Some("location_hours"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_calendar_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationCalendarRecord>,
    after: &LocationCalendarRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/calendar",
            "operation": "location_calendar_update",
            "location_id": location_id,
            "calendar_id": after.id,
            "linked_workflows": location_calendar_linked_workflows(),
            "before": before.map(location_calendar_audit_snapshot),
            "after": location_calendar_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/calendar")
    .with_operation("location_calendar_update")
    .with_record(Some("location_calendar"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_appointment_rules_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAppointmentRulesRecord>,
    after: &LocationAppointmentRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let mut change_map = location_change_audit_map(changes);
    if let serde_json::Value::Object(values) = &mut change_map {
        if let Some(credentials_change) = values.get_mut("credentials_reference") {
            *credentials_change = json!({
                "before": before
                    .and_then(|rules| rules.credentials_reference.as_ref())
                    .map(|_| "present"),
                "after": after.credentials_reference.as_ref().map(|_| "present"),
            });
        }
        let before_credentials_present = before
            .and_then(|rules| rules.credentials_reference.as_ref())
            .is_some();
        let after_credentials_present = after.credentials_reference.is_some();
        if before_credentials_present != after_credentials_present {
            values.insert(
                "credentials_reference_presence".to_string(),
                json!({
                    "before": before_credentials_present.then_some("present"),
                    "after": after_credentials_present.then_some("present"),
                }),
            );
        }
    }
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/appointment-rules",
            "operation": "location_appointment_rules_update",
            "location_id": location_id,
            "appointment_rules_id": after.id,
            "setup_blockers": location_appointment_rule_setup_blockers(Some(after)),
            "before": before.map(location_appointment_rules_audit_snapshot),
            "after": location_appointment_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": change_map,
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/appointment-rules")
    .with_operation("location_appointment_rules_update")
    .with_record(
        Some("location_appointment_rules"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn location_access_rules_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationAccessRulesRecord>,
    after: &LocationAccessRulesRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/access-rules",
            "operation": "location_access_rules_update",
            "location_id": location_id,
            "access_rules_id": after.id,
            "setup_blockers": location_access_rule_setup_blockers(Some(after)),
            "before": before.map(location_access_rules_audit_snapshot),
            "after": location_access_rules_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/access-rules")
    .with_operation("location_access_rules_update")
    .with_record(Some("location_access_rules"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_geofence_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: &LocationGeofenceRecord,
    after: &LocationGeofenceRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/geofence",
            "operation": "location_geofence_update",
            "location_id": location_id,
            "before": location_geofence_audit_snapshot(before),
            "after": location_geofence_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/geofence")
    .with_operation("location_geofence_update")
    .with_record(Some("location_geofence"), Some(&location_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_restricted_instructions_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    before: Option<&LocationRestrictedInstructionsRecord>,
    after: &LocationRestrictedInstructionsRecord,
    changes: &[LocationFieldChange],
    reason: &str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/restricted-instructions",
            "operation": "location_restricted_instructions_update",
            "location_id": location_id,
            "restricted_instructions_id": after.id,
            "reason": reason,
            "before": before.map(location_restricted_instructions_audit_snapshot),
            "after": location_restricted_instructions_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_restricted_instructions_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/restricted-instructions")
    .with_operation("location_restricted_instructions_update")
    .with_record(
        Some("location_restricted_instructions"),
        Some(&after.id.to_string()),
    )
    .with_correlation_id(correlation_id)
}

fn location_instructions_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: Option<&LocationInstructionsRow>,
    after: &LocationInstructionsRow,
    changes: &[LocationFieldChange],
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/instructions",
            "operation": "location_instructions_update",
            "location_id": location.id,
            "location_name": location.name,
            "instructions_id": after.id,
            "reason": reason,
            "before": before.map(location_instructions_audit_snapshot),
            "after": location_instructions_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_instructions_change_audit_map(changes),
        }),
        1,
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/instructions")
    .with_operation("location_instructions_update")
    .with_record(Some("location_instructions"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_audit_snapshot(contact: &LocationContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "location_id": contact.location_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

fn location_contact_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        let redacted = matches!(change.field, "email" | "phone");
        values.insert(
            change.field.to_string(),
            json!({
                "before": if redacted { Some("[redacted]".to_string()) } else { change.before.clone() },
                "after": if redacted { Some("[redacted]".to_string()) } else { change.after.clone() },
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_customers_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCustomerLinkRecord],
    after: &[LocationCustomerLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/customers",
            "operation": "location_customers_update",
            "location_id": location.id,
            "location_name": location.name,
            "before": location_customer_link_audit_snapshot(before),
            "after": location_customer_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/customers")
    .with_operation("location_customers_update")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_customer_link_audit_snapshot(
    links: &[LocationCustomerLinkRecord],
) -> serde_json::Value {
    json!(
        links
            .iter()
            .map(|link| {
                json!({
                    "customer_id": link.customer_id,
                    "customer_name": link.customer_name,
                    "relationship_type": link.relationship_type,
                    "active": link.active,
                    "appointment_rules_present": link.appointment_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "access_rules_present": link.access_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "notes_present": link.notes.is_some(),
                })
            })
            .collect::<Vec<_>>()
    )
}

fn location_carriers_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationCarrierLinkRecord],
    after: &[LocationCarrierLinkRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/carriers",
            "operation": "location_carriers_update",
            "location_id": location.id,
            "location_name": location.name,
            "before": location_carrier_link_audit_snapshot(before),
            "after": location_carrier_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/carriers")
    .with_operation("location_carriers_update")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_carrier_link_audit_snapshot(links: &[LocationCarrierLinkRecord]) -> serde_json::Value {
    json!(
        links
            .iter()
            .map(|link| {
                json!({
                    "carrier_id": link.carrier_id,
                    "carrier_name": link.carrier_name,
                    "relationship_type": link.relationship_type,
                    "active": link.active,
                    "terminal_rules_present": link.terminal_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "yard_rules_present": link.yard_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "shop_rules_present": link.shop_rules.as_object().is_some_and(|value| !value.is_empty()),
                    "notes_present": link.notes.is_some(),
                })
            })
            .collect::<Vec<_>>()
    )
}

fn location_documents_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    before: &[LocationDocumentRecord],
    after: &[LocationDocumentRecord],
    changes: &[&'static str],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PUT /api/locations/:id/documents",
            "operation": "location_documents_update",
            "location_id": location.id,
            "location_name": location.name,
            "before": location_document_link_audit_snapshot(before),
            "after": location_document_link_audit_snapshot(after),
            "changed_fields": changes,
        }),
        after.len(),
        changes.len() as u128,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/locations/:id/documents")
    .with_operation("location_documents_update")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_document_link_audit_snapshot(links: &[LocationDocumentRecord]) -> serde_json::Value {
    json!(links
        .iter()
        .map(|link| {
            json!({
                "document_id": link.document_id,
                "document_type": link.document_type,
                "location_document_type": link.location_document_type,
                "status": link.status,
                "virus_scan_status": link.virus_scan_status,
                "blocked_state": link.blocked_state,
                "notes_present": link.notes.is_some(),
            })
        })
        .collect::<Vec<_>>())
}

fn location_hours_audit_snapshot(hours: &LocationHoursRecord) -> serde_json::Value {
    json!({
        "id": hours.id,
        "location_id": hours.location_id,
        "timezone": hours.timezone,
        "standard_business_hours": hours.standard_business_hours,
        "shipping_hours": hours.shipping_hours,
        "receiving_hours": hours.receiving_hours,
        "appointment_hours": hours.appointment_hours,
        "guard_shack_hours": hours.guard_shack_hours,
        "lunch_windows": hours.lunch_windows,
        "weekends": hours.weekends,
        "holidays": hours.holidays,
        "blackout_dates": hours.blackout_dates,
        "temporary_closures": hours.temporary_closures,
    })
}

fn location_calendar_audit_snapshot(calendar: &LocationCalendarRecord) -> serde_json::Value {
    json!({
        "id": calendar.id,
        "location_id": calendar.location_id,
        "timezone": calendar.timezone,
        "holidays": calendar.holidays,
        "temporary_closures": calendar.temporary_closures,
        "blackout_dates": calendar.blackout_dates,
        "special_operating_windows": calendar.special_operating_windows,
        "linked_workflows": calendar.linked_workflows,
    })
}

fn location_appointment_rules_audit_snapshot(
    rules: &LocationAppointmentRulesRecord,
) -> serde_json::Value {
    json!({
        "id": rules.id,
        "location_id": rules.location_id,
        "appointment_required": rules.appointment_required,
        "fcfs_allowed": rules.fcfs_allowed,
        "appointment_method": rules.appointment_method,
        "scheduling_lead_time_hours": rules.scheduling_lead_time_hours,
        "reschedule_rules": rules.reschedule_rules,
        "late_arrival_rules": rules.late_arrival_rules,
        "cutoff_times": rules.cutoff_times,
        "check_in_requirements": rules.check_in_requirements,
        "confirmation_number_required": rules.confirmation_number_required,
        "appointment_contact_id": rules.appointment_contact_id,
        "appointment_contact": rules.appointment_contact,
        "scheduling_portal_url": rules.scheduling_portal_url,
        "credentials_reference_present": rules.credentials_reference.is_some(),
    })
}

fn location_access_rules_audit_snapshot(rules: &LocationAccessRulesRecord) -> serde_json::Value {
    json!({
        "id": rules.id,
        "location_id": rules.location_id,
        "dock_count": rules.dock_count,
        "dock_hours": rules.dock_hours,
        "trailer_drop_allowed": rules.trailer_drop_allowed,
        "overnight_parking_allowed": rules.overnight_parking_allowed,
        "driver_restroom_available": rules.driver_restroom_available,
        "lumper_required": rules.lumper_required,
        "scale_on_site": rules.scale_on_site,
        "pallet_exchange_required": rules.pallet_exchange_required,
        "load_locks_required": rules.load_locks_required,
        "straps_required": rules.straps_required,
        "ppe_required": rules.ppe_required,
        "ppe_requirements_present": rules.ppe_requirements.is_some(),
        "truck_route_notes_present": rules.truck_route_notes.is_some(),
        "hazmat_restrictions_present": rules.hazmat_restrictions.is_some(),
        "reefer_plugin_available": rules.reefer_plugin_available,
        "reefer_plugin_instructions_present": rules.reefer_plugin_instructions.is_some(),
    })
}

fn location_geofence_audit_snapshot(geofence: &LocationGeofenceRecord) -> serde_json::Value {
    json!({
        "location_id": geofence.location_id,
        "center_latitude": geofence.center_latitude,
        "center_longitude": geofence.center_longitude,
        "radius_meters": geofence.radius_meters,
        "confidence": geofence.confidence,
        "enabled": geofence.enabled,
        "source": geofence.source,
    })
}

fn location_restricted_instructions_audit_snapshot(
    record: &LocationRestrictedInstructionsRecord,
) -> serde_json::Value {
    json!({
        "id": record.id,
        "location_id": record.location_id,
        "gate_code_present": record.gate_code.is_some(),
        "security_instructions_present": record.security_instructions.is_some(),
        "restricted_routing_notes_present": record.restricted_routing_notes.is_some(),
        "sensitive_facility_instructions_present": record.sensitive_facility_instructions.is_some(),
        "last_update_reason": record.last_update_reason,
    })
}

fn location_restricted_instructions_change_audit_map(
    changes: &[LocationFieldChange],
) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        values.insert(
            change.field.to_string(),
            json!({
                "before": change.before.as_ref().map(|_| "[redacted]"),
                "after": change.after.as_ref().map(|_| "[redacted]"),
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_record_audit_snapshot(location: &LocationRecord) -> serde_json::Value {
    json!({
        "id": location.id,
        "facility_name": location.name,
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
    })
}

fn location_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        let restricted = change.field == "restricted_instructions";
        let before = if restricted && change.before.is_some() {
            Some("[redacted]".to_string())
        } else {
            change.before.clone()
        };
        let after = if restricted && change.after.is_some() {
            Some("[redacted]".to_string())
        } else {
            change.after.clone()
        };
        values.insert(
            change.field.to_string(),
            json!({
                "before": before,
                "after": after,
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_instructions_audit_snapshot(row: &LocationInstructionsRow) -> serde_json::Value {
    json!({
        "id": row.id,
        "location_id": row.location_id,
        "internal_dispatch_instructions_present": row.internal_dispatch_instructions.is_some(),
        "driver_facing_instructions_present": row.driver_facing_instructions.is_some(),
        "restricted_instructions_present": row.restricted_instructions.is_some(),
        "link_to_loads": row.link_to_loads,
        "link_to_new_load": row.link_to_new_load,
        "last_update_reason_present": row.last_update_reason.is_some(),
    })
}

fn location_instructions_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        let redacted = matches!(
            change.field,
            "internal_dispatch_instructions"
                | "driver_facing_instructions"
                | "restricted_instructions"
        );
        values.insert(
            change.field.to_string(),
            json!({
                "before": if redacted { change.before.as_ref().map(|_| "[redacted]".to_string()) } else { change.before.clone() },
                "after": if redacted { change.after.as_ref().map(|_| "[redacted]".to_string()) } else { change.after.clone() },
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_hours_record_changes(
    before: Option<&LocationHoursRecord>,
    after: &LocationHoursRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "timezone",
        before.and_then(|hours| hours.timezone.clone()),
        after.timezone.clone(),
    );
    push_location_json_change(
        &mut changes,
        "standard_business_hours",
        before.map(|hours| &hours.standard_business_hours),
        &after.standard_business_hours,
    );
    push_location_json_change(
        &mut changes,
        "shipping_hours",
        before.map(|hours| &hours.shipping_hours),
        &after.shipping_hours,
    );
    push_location_json_change(
        &mut changes,
        "receiving_hours",
        before.map(|hours| &hours.receiving_hours),
        &after.receiving_hours,
    );
    push_location_json_change(
        &mut changes,
        "appointment_hours",
        before.map(|hours| &hours.appointment_hours),
        &after.appointment_hours,
    );
    push_location_json_change(
        &mut changes,
        "guard_shack_hours",
        before.map(|hours| &hours.guard_shack_hours),
        &after.guard_shack_hours,
    );
    push_location_json_change(
        &mut changes,
        "lunch_windows",
        before.map(|hours| &hours.lunch_windows),
        &after.lunch_windows,
    );
    push_location_json_change(
        &mut changes,
        "weekends",
        before.map(|hours| &hours.weekends),
        &after.weekends,
    );
    push_location_json_change(
        &mut changes,
        "holidays",
        before.map(|hours| &hours.holidays),
        &after.holidays,
    );
    push_location_json_change(
        &mut changes,
        "blackout_dates",
        before.map(|hours| &hours.blackout_dates),
        &after.blackout_dates,
    );
    push_location_json_change(
        &mut changes,
        "temporary_closures",
        before.map(|hours| &hours.temporary_closures),
        &after.temporary_closures,
    );
    changes
}

fn location_calendar_record_changes(
    before: Option<&LocationCalendarRecord>,
    after: &LocationCalendarRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "timezone",
        before.and_then(|calendar| calendar.timezone.clone()),
        after.timezone.clone(),
    );
    push_location_json_change(
        &mut changes,
        "holidays",
        before.map(|calendar| &calendar.holidays),
        &after.holidays,
    );
    push_location_json_change(
        &mut changes,
        "temporary_closures",
        before.map(|calendar| &calendar.temporary_closures),
        &after.temporary_closures,
    );
    push_location_json_change(
        &mut changes,
        "blackout_dates",
        before.map(|calendar| &calendar.blackout_dates),
        &after.blackout_dates,
    );
    push_location_json_change(
        &mut changes,
        "special_operating_windows",
        before.map(|calendar| &calendar.special_operating_windows),
        &after.special_operating_windows,
    );
    changes
}

fn location_appointment_rules_record_changes(
    before: Option<&LocationAppointmentRulesRecord>,
    after: &LocationAppointmentRulesRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "appointment_required",
        before.map(|rules| rules.appointment_required.to_string()),
        Some(after.appointment_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "fcfs_allowed",
        before.map(|rules| rules.fcfs_allowed.to_string()),
        Some(after.fcfs_allowed.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "appointment_method",
        before.and_then(|rules| rules.appointment_method.clone()),
        after.appointment_method.clone(),
    );
    push_location_record_change(
        &mut changes,
        "scheduling_lead_time_hours",
        before.and_then(|rules| {
            rules
                .scheduling_lead_time_hours
                .map(|lead_time| lead_time.to_string())
        }),
        after
            .scheduling_lead_time_hours
            .map(|lead_time| lead_time.to_string()),
    );
    push_location_json_change(
        &mut changes,
        "reschedule_rules",
        before.map(|rules| &rules.reschedule_rules),
        &after.reschedule_rules,
    );
    push_location_json_change(
        &mut changes,
        "late_arrival_rules",
        before.map(|rules| &rules.late_arrival_rules),
        &after.late_arrival_rules,
    );
    push_location_json_change(
        &mut changes,
        "cutoff_times",
        before.map(|rules| &rules.cutoff_times),
        &after.cutoff_times,
    );
    push_location_json_change(
        &mut changes,
        "check_in_requirements",
        before.map(|rules| &rules.check_in_requirements),
        &after.check_in_requirements,
    );
    push_location_record_change(
        &mut changes,
        "confirmation_number_required",
        before.map(|rules| rules.confirmation_number_required.to_string()),
        Some(after.confirmation_number_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "appointment_contact_id",
        before.and_then(|rules| rules.appointment_contact_id.map(|id| id.to_string())),
        after.appointment_contact_id.map(|id| id.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "appointment_contact",
        before.and_then(|rules| rules.appointment_contact.clone()),
        after.appointment_contact.clone(),
    );
    push_location_record_change(
        &mut changes,
        "scheduling_portal_url",
        before.and_then(|rules| rules.scheduling_portal_url.clone()),
        after.scheduling_portal_url.clone(),
    );
    push_location_record_change(
        &mut changes,
        "credentials_reference",
        before.and_then(|rules| {
            rules
                .credentials_reference
                .as_ref()
                .map(|_| "present".to_string())
        }),
        after
            .credentials_reference
            .as_ref()
            .map(|_| "present".to_string()),
    );
    changes
}

fn location_access_rules_record_changes(
    before: Option<&LocationAccessRulesRecord>,
    after: &LocationAccessRulesRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "dock_count",
        before.and_then(|rules| rules.dock_count.map(|value| value.to_string())),
        after.dock_count.map(|value| value.to_string()),
    );
    push_location_json_change(
        &mut changes,
        "dock_hours",
        before.map(|rules| &rules.dock_hours),
        &after.dock_hours,
    );
    push_location_record_change(
        &mut changes,
        "trailer_drop_allowed",
        before.map(|rules| rules.trailer_drop_allowed.to_string()),
        Some(after.trailer_drop_allowed.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "overnight_parking_allowed",
        before.map(|rules| rules.overnight_parking_allowed.to_string()),
        Some(after.overnight_parking_allowed.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "driver_restroom_available",
        before.map(|rules| rules.driver_restroom_available.to_string()),
        Some(after.driver_restroom_available.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "lumper_required",
        before.map(|rules| rules.lumper_required.to_string()),
        Some(after.lumper_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "scale_on_site",
        before.map(|rules| rules.scale_on_site.to_string()),
        Some(after.scale_on_site.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "pallet_exchange_required",
        before.map(|rules| rules.pallet_exchange_required.to_string()),
        Some(after.pallet_exchange_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "load_locks_required",
        before.map(|rules| rules.load_locks_required.to_string()),
        Some(after.load_locks_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "straps_required",
        before.map(|rules| rules.straps_required.to_string()),
        Some(after.straps_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "ppe_required",
        before.map(|rules| rules.ppe_required.to_string()),
        Some(after.ppe_required.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "ppe_requirements",
        before.and_then(|rules| rules.ppe_requirements.clone()),
        after.ppe_requirements.clone(),
    );
    push_location_record_change(
        &mut changes,
        "truck_route_notes",
        before.and_then(|rules| rules.truck_route_notes.clone()),
        after.truck_route_notes.clone(),
    );
    push_location_record_change(
        &mut changes,
        "hazmat_restrictions",
        before.and_then(|rules| rules.hazmat_restrictions.clone()),
        after.hazmat_restrictions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "reefer_plugin_available",
        before.map(|rules| rules.reefer_plugin_available.to_string()),
        Some(after.reefer_plugin_available.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "reefer_plugin_instructions",
        before.and_then(|rules| rules.reefer_plugin_instructions.clone()),
        after.reefer_plugin_instructions.clone(),
    );
    changes
}

fn location_geofence_record_changes(
    before: &LocationGeofenceRecord,
    after: &LocationGeofenceRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "center_latitude",
        before.center_latitude.map(|value| value.to_string()),
        after.center_latitude.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "center_longitude",
        before.center_longitude.map(|value| value.to_string()),
        after.center_longitude.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "radius_meters",
        before.radius_meters.map(|value| value.to_string()),
        after.radius_meters.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "confidence",
        before.confidence.map(|value| value.to_string()),
        after.confidence.map(|value| value.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "enabled",
        Some(before.enabled.to_string()),
        Some(after.enabled.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "source",
        before.source.clone(),
        after.source.clone(),
    );
    changes
}

fn location_restricted_instructions_record_changes(
    before: Option<&LocationRestrictedInstructionsRecord>,
    after: &LocationRestrictedInstructionsRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "gate_code",
        before.and_then(|record| record.gate_code.clone()),
        after.gate_code.clone(),
    );
    push_location_record_change(
        &mut changes,
        "security_instructions",
        before.and_then(|record| record.security_instructions.clone()),
        after.security_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "restricted_routing_notes",
        before.and_then(|record| record.restricted_routing_notes.clone()),
        after.restricted_routing_notes.clone(),
    );
    push_location_record_change(
        &mut changes,
        "sensitive_facility_instructions",
        before.and_then(|record| record.sensitive_facility_instructions.clone()),
        after.sensitive_facility_instructions.clone(),
    );
    changes
}

fn location_instructions_record_changes(
    before: Option<&LocationInstructionsRow>,
    after: &LocationInstructionsRow,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "internal_dispatch_instructions",
        before.and_then(|record| record.internal_dispatch_instructions.clone()),
        after.internal_dispatch_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "driver_facing_instructions",
        before.and_then(|record| record.driver_facing_instructions.clone()),
        after.driver_facing_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "restricted_instructions",
        before.and_then(|record| record.restricted_instructions.clone()),
        after.restricted_instructions.clone(),
    );
    push_location_record_change(
        &mut changes,
        "link_to_loads",
        before.map(|record| record.link_to_loads.to_string()),
        Some(after.link_to_loads.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "link_to_new_load",
        before.map(|record| record.link_to_new_load.to_string()),
        Some(after.link_to_new_load.to_string()),
    );
    changes
}

fn push_location_json_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<&serde_json::Value>,
    after: &serde_json::Value,
) {
    if before != Some(after) {
        changes.push(LocationFieldChange {
            field,
            before: before.map(serde_json::Value::to_string),
            after: Some(after.to_string()),
        });
    }
}

fn location_contact_record_changes(
    before: &LocationContactRecord,
    after: &LocationContactRecord,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_record_change(
        &mut changes,
        "name",
        Some(before.name.clone()),
        Some(after.name.clone()),
    );
    push_location_record_change(
        &mut changes,
        "email",
        before.email.clone(),
        after.email.clone(),
    );
    push_location_record_change(
        &mut changes,
        "phone",
        before.phone.clone(),
        after.phone.clone(),
    );
    push_location_record_change(
        &mut changes,
        "role",
        before.role.clone(),
        after.role.clone(),
    );
    push_location_record_change(
        &mut changes,
        "preferred_communication_method",
        before.preferred_communication_method.clone(),
        after.preferred_communication_method.clone(),
    );
    push_location_record_change(
        &mut changes,
        "active",
        Some(before.active.to_string()),
        Some(after.active.to_string()),
    );
    push_location_record_change(
        &mut changes,
        "do_not_contact",
        Some(before.do_not_contact.to_string()),
        Some(after.do_not_contact.to_string()),
    );
    changes
}

fn push_location_record_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if before != after {
        changes.push(LocationFieldChange {
            field,
            before,
            after,
        });
    }
}

fn location_update_changes(
    before: &LocationRecord,
    request: &LocationUpdateRequest,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_change(
        &mut changes,
        "facility_name",
        Some(before.name.clone()),
        normalize_location_text(request.facility_name.as_deref()),
    );
    push_location_change(
        &mut changes,
        "location_type",
        None,
        normalize_location_type(request.location_type.as_deref()),
    );
    push_location_change(
        &mut changes,
        "status",
        None,
        normalize_location_status(request.status.as_deref()),
    );
    push_location_change(
        &mut changes,
        "status_reason",
        None,
        normalize_location_text(request.status_reason.as_deref()),
    );
    push_location_change(
        &mut changes,
        "address",
        None,
        normalize_location_text(request.address.as_deref()),
    );
    push_location_change(
        &mut changes,
        "city",
        before.city.clone(),
        normalize_location_text(request.city.as_deref()),
    );
    push_location_change(
        &mut changes,
        "state",
        before.state.clone(),
        normalize_location_text(request.state.as_deref()),
    );
    push_location_change(
        &mut changes,
        "postal_code",
        before.postal_code.clone(),
        normalize_location_text(request.postal_code.as_deref()),
    );
    push_location_change(
        &mut changes,
        "country",
        Some(before.country.clone()),
        normalize_location_text(request.country.as_deref()),
    );
    push_location_change(
        &mut changes,
        "timezone",
        None,
        normalize_location_text(request.timezone.as_deref()),
    );
    push_location_change(
        &mut changes,
        "primary_contact",
        None,
        normalize_location_text(request.primary_contact.as_deref()),
    );
    push_location_change(
        &mut changes,
        "after_hours_contact",
        None,
        normalize_location_text(request.after_hours_contact.as_deref()),
    );
    push_location_change(
        &mut changes,
        "dispatch_instructions",
        None,
        normalize_location_text(request.dispatch_instructions.as_deref()),
    );
    push_location_change(
        &mut changes,
        "restricted_instructions",
        None,
        normalize_location_text(request.restricted_instructions.as_deref()),
    );
    push_location_change(
        &mut changes,
        "owner",
        None,
        normalize_location_text(request.owner.as_deref()),
    );
    push_location_change(
        &mut changes,
        "linked_customer_ids",
        None,
        request.linked_customer_ids.as_ref().map(location_uuid_list),
    );
    push_location_change(
        &mut changes,
        "linked_carrier_ids",
        None,
        request.linked_carrier_ids.as_ref().map(location_uuid_list),
    );
    changes
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationCustomerScopeError {
    NotFound,
    QueryFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationCarrierScopeError {
    NotFound,
    QueryFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocationDocumentScopeError {
    NotFound,
    QueryFailed,
}

fn validate_location_customer_links_update(
    request: &LocationCustomerLinksUpdateRequest,
) -> Result<Vec<NormalizedLocationCustomerLink>, &'static str> {
    if request.customers.len() > 100 {
        return Err("location_customer_link_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut links = Vec::with_capacity(request.customers.len());
    for item in &request.customers {
        if item.customer_id == Uuid::nil() {
            return Err("invalid_location_customer_id");
        }
        if !seen.insert(item.customer_id) {
            return Err("duplicate_location_customer_link");
        }
        let relationship_type =
            validate_location_customer_relationship(item.relationship_type.as_deref())?;
        let appointment_rules = validate_location_customer_rules(
            item.appointment_rules.as_ref(),
            "invalid_location_customer_appointment_rules",
        )?;
        let access_rules = validate_location_customer_rules(
            item.access_rules.as_ref(),
            "invalid_location_customer_access_rules",
        )?;
        let notes = normalize_location_text(item.notes.as_deref());
        links.push(NormalizedLocationCustomerLink {
            customer_id: item.customer_id,
            relationship_type,
            active: item.active.unwrap_or(true),
            appointment_rules,
            access_rules,
            notes,
        });
    }
    Ok(links)
}

fn validate_location_customer_relationship(value: Option<&str>) -> Result<String, &'static str> {
    let relationship = normalize_location_token(value).unwrap_or_else(|| "facility".to_string());
    match relationship.as_str() {
        "facility" | "shipper" | "receiver" | "bill_to" | "consignee" | "third_party"
        | "preferred" | "restricted" => Ok(relationship),
        _ => Err("invalid_location_customer_relationship"),
    }
}

fn validate_location_customer_rules(
    value: Option<&serde_json::Value>,
    code: &'static str,
) -> Result<serde_json::Value, &'static str> {
    let Some(value) = value else {
        return Ok(json!({}));
    };
    if !value.is_object() {
        return Err(code);
    }
    Ok(value.clone())
}

async fn validate_location_customer_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedLocationCustomerLink],
) -> Result<(), LocationCustomerScopeError> {
    if links.is_empty() {
        return Ok(());
    }
    let customer_ids = links
        .iter()
        .map(|link| link.customer_id)
        .collect::<Vec<_>>();
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from customers
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&customer_ids)
    .fetch_one(db)
    .await
    .map_err(|_| LocationCustomerScopeError::QueryFailed)?;
    if count == customer_ids.len() as i64 {
        Ok(())
    } else {
        Err(LocationCustomerScopeError::NotFound)
    }
}

fn location_customer_link_changes(
    before: &[LocationCustomerLinkRecord],
    after: &[LocationCustomerLinkRecord],
) -> Vec<&'static str> {
    if location_customer_link_audit_snapshot(before) == location_customer_link_audit_snapshot(after)
    {
        Vec::new()
    } else {
        vec!["linked_customers"]
    }
}

fn validate_location_carrier_links_update(
    request: &LocationCarrierLinksUpdateRequest,
) -> Result<Vec<NormalizedLocationCarrierLink>, &'static str> {
    if request.carriers.len() > 100 {
        return Err("location_carrier_link_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut links = Vec::with_capacity(request.carriers.len());
    for item in &request.carriers {
        if item.carrier_id == Uuid::nil() {
            return Err("invalid_location_carrier_id");
        }
        if !seen.insert(item.carrier_id) {
            return Err("duplicate_location_carrier_link");
        }
        let relationship_type =
            validate_location_carrier_relationship(item.relationship_type.as_deref())?;
        let terminal_rules = validate_location_carrier_rules(
            item.terminal_rules.as_ref(),
            "invalid_location_carrier_terminal_rules",
        )?;
        let yard_rules = validate_location_carrier_rules(
            item.yard_rules.as_ref(),
            "invalid_location_carrier_yard_rules",
        )?;
        let shop_rules = validate_location_carrier_rules(
            item.shop_rules.as_ref(),
            "invalid_location_carrier_shop_rules",
        )?;
        let notes = normalize_location_text(item.notes.as_deref());
        links.push(NormalizedLocationCarrierLink {
            carrier_id: item.carrier_id,
            relationship_type,
            active: item.active.unwrap_or(true),
            terminal_rules,
            yard_rules,
            shop_rules,
            notes,
        });
    }
    Ok(links)
}

fn validate_location_carrier_relationship(value: Option<&str>) -> Result<String, &'static str> {
    let relationship = normalize_location_token(value).unwrap_or_else(|| "terminal".to_string());
    match relationship.as_str() {
        "terminal" | "yard" | "shop" | "home_terminal" | "maintenance_shop" | "drop_yard"
        | "preferred" | "restricted" | "facility" => Ok(relationship),
        _ => Err("invalid_location_carrier_relationship"),
    }
}

fn validate_location_carrier_rules(
    value: Option<&serde_json::Value>,
    code: &'static str,
) -> Result<serde_json::Value, &'static str> {
    let Some(value) = value else {
        return Ok(json!({}));
    };
    if !value.is_object() {
        return Err(code);
    }
    Ok(value.clone())
}

async fn validate_location_carrier_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedLocationCarrierLink],
) -> Result<(), LocationCarrierScopeError> {
    if links.is_empty() {
        return Ok(());
    }
    let carrier_ids = links.iter().map(|link| link.carrier_id).collect::<Vec<_>>();
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from carriers
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&carrier_ids)
    .fetch_one(db)
    .await
    .map_err(|_| LocationCarrierScopeError::QueryFailed)?;
    if count == carrier_ids.len() as i64 {
        Ok(())
    } else {
        Err(LocationCarrierScopeError::NotFound)
    }
}

fn location_carrier_link_changes(
    before: &[LocationCarrierLinkRecord],
    after: &[LocationCarrierLinkRecord],
) -> Vec<&'static str> {
    if location_carrier_link_audit_snapshot(before) == location_carrier_link_audit_snapshot(after) {
        Vec::new()
    } else {
        vec!["linked_carriers"]
    }
}

fn validate_location_documents_update(
    request: &LocationDocumentsUpdateRequest,
) -> Result<Vec<NormalizedLocationDocumentLink>, &'static str> {
    if request.documents.len() > 100 {
        return Err("location_document_link_limit_exceeded");
    }
    let mut seen = HashSet::new();
    let mut links = Vec::with_capacity(request.documents.len());
    for item in &request.documents {
        if item.document_id == Uuid::nil() {
            return Err("invalid_location_document_id");
        }
        if !seen.insert(item.document_id) {
            return Err("duplicate_location_document_link");
        }
        let location_document_type =
            validate_location_document_type(item.location_document_type.as_deref())?;
        links.push(NormalizedLocationDocumentLink {
            document_id: item.document_id,
            location_document_type,
            notes: normalize_location_text(item.notes.as_deref()),
        });
    }
    Ok(links)
}

fn validate_location_document_type(value: Option<&str>) -> Result<String, &'static str> {
    let document_type =
        normalize_location_token(value).unwrap_or_else(|| "facility_instructions".to_string());
    match document_type.as_str() {
        "facility_instructions"
        | "routing_guide"
        | "security_procedure"
        | "dock_map"
        | "appointment_instructions"
        | "photo"
        | "permit"
        | "custom" => Ok(document_type),
        _ => Err("invalid_location_document_type"),
    }
}

async fn validate_location_document_company_scope(
    db: &sqlx::PgPool,
    company_name: &str,
    links: &[NormalizedLocationDocumentLink],
) -> Result<(), LocationDocumentScopeError> {
    if links.is_empty() {
        return Ok(());
    }
    let document_ids = links
        .iter()
        .map(|link| link.document_id)
        .collect::<Vec<_>>();
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from documents
        where company_name = $1 and id = any($2)
        "#,
    )
    .bind(company_name)
    .bind(&document_ids)
    .fetch_one(db)
    .await
    .map_err(|_| LocationDocumentScopeError::QueryFailed)?;
    if count == document_ids.len() as i64 {
        Ok(())
    } else {
        Err(LocationDocumentScopeError::NotFound)
    }
}

fn location_document_link_changes(
    before: &[LocationDocumentRecord],
    after: &[LocationDocumentRecord],
) -> Vec<&'static str> {
    if location_document_link_audit_snapshot(before) == location_document_link_audit_snapshot(after)
    {
        Vec::new()
    } else {
        vec!["linked_documents"]
    }
}

fn location_documents_allowed(user: &AuthUser) -> bool {
    has_permission(user, SEARCH_DOCUMENTS)
        || has_permission(user, "documents.view")
        || has_permission(user, "documents.link")
        || has_permission(user, "documents.admin")
        || has_permission(user, "locations.documents")
        || location_has_permission(user, LOCATIONS_UPDATE)
}

fn location_load_history_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if value > 0 => value.min(100),
        _ => 25,
    }
}

fn location_open_loads_limit(limit: Option<i64>) -> i64 {
    match limit {
        Some(value) if value > 0 => value.min(100),
        _ => 25,
    }
}

fn normalize_location_open_load_activity(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(activity) = normalize_location_token(value) else {
        return Ok(None);
    };
    match activity.as_str() {
        "all" => Ok(None),
        "pickup" | "delivery" | "yard" | "terminal" | "appointment" => Ok(Some(activity)),
        _ => Err("invalid_location_open_load_activity"),
    }
}

fn push_location_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if after.is_some() {
        changes.push(LocationFieldChange {
            field,
            before,
            after,
        });
    }
}

fn location_uuid_list(values: &Vec<Uuid>) -> String {
    values
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocationTypeClassification {
    pub token: &'static str,
    pub label: &'static str,
    pub appointment_profile: &'static str,
    pub access_profile: &'static str,
    pub geofence_profile: &'static str,
    pub load_workflow: &'static str,
}

fn normalize_location_type(value: Option<&str>) -> Option<String> {
    location_type_classification(value?).map(|classification| classification.token.to_string())
}

fn location_type_label(value: &str) -> &'static str {
    location_type_classification(value)
        .map(|classification| classification.label)
        .unwrap_or("Unknown")
}

fn location_type_classification(value: &str) -> Option<LocationTypeClassification> {
    let token = normalize_location_token(Some(value))?;
    match token.as_str() {
        "shipper" => Some(LocationTypeClassification {
            token: "shipper",
            label: "Shipper",
            appointment_profile: "pickup",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "origin",
        }),
        "receiver" => Some(LocationTypeClassification {
            token: "receiver",
            label: "Receiver",
            appointment_profile: "delivery",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "destination",
        }),
        "yard" => Some(LocationTypeClassification {
            token: "yard",
            label: "Yard",
            appointment_profile: "yard_slot",
            access_profile: "yard_check_in",
            geofence_profile: "yard_boundary",
            load_workflow: "yard_move",
        }),
        "terminal" => Some(LocationTypeClassification {
            token: "terminal",
            label: "Terminal",
            appointment_profile: "terminal_slot",
            access_profile: "terminal_check_in",
            geofence_profile: "terminal_boundary",
            load_workflow: "terminal",
        }),
        "port" => Some(LocationTypeClassification {
            token: "port",
            label: "Port",
            appointment_profile: "gate_appointment",
            access_profile: "credentialed_gate",
            geofence_profile: "port_boundary",
            load_workflow: "drayage",
        }),
        "rail_ramp" | "railramp" => Some(LocationTypeClassification {
            token: "rail_ramp",
            label: "Rail ramp",
            appointment_profile: "rail_cutoff",
            access_profile: "credentialed_gate",
            geofence_profile: "ramp_boundary",
            load_workflow: "intermodal",
        }),
        "warehouse" => Some(LocationTypeClassification {
            token: "warehouse",
            label: "Warehouse",
            appointment_profile: "dock_appointment",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "warehouse",
        }),
        "cross_dock" | "crossdock" => Some(LocationTypeClassification {
            token: "cross_dock",
            label: "Cross-dock",
            appointment_profile: "dock_appointment",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "cross_dock",
        }),
        "shop" => Some(LocationTypeClassification {
            token: "shop",
            label: "Shop",
            appointment_profile: "service",
            access_profile: "shop_check_in",
            geofence_profile: "service_boundary",
            load_workflow: "maintenance",
        }),
        "customer_facility" | "customerfacility" => Some(LocationTypeClassification {
            token: "customer_facility",
            label: "Customer facility",
            appointment_profile: "customer_rules",
            access_profile: "customer_access",
            geofence_profile: "customer_boundary",
            load_workflow: "customer",
        }),
        "carrier_facility" | "carrierfacility" => Some(LocationTypeClassification {
            token: "carrier_facility",
            label: "Carrier facility",
            appointment_profile: "carrier_rules",
            access_profile: "carrier_access",
            geofence_profile: "carrier_boundary",
            load_workflow: "carrier",
        }),
        "other" => Some(LocationTypeClassification {
            token: "other",
            label: "Other",
            appointment_profile: "manual",
            access_profile: "manual",
            geofence_profile: "manual",
            load_workflow: "manual",
        }),
        _ => None,
    }
}

fn normalize_location_token(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    let value = value.trim_matches('_').to_string();
    (!value.is_empty()).then_some(value)
}

fn normalize_location_status(value: Option<&str>) -> Option<String> {
    let token = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();

    match token.as_str() {
        "active" => Some("active".to_string()),
        "inactive" => Some("inactive".to_string()),
        "blocked" => Some("blocked".to_string()),
        "needs_review" | "needsreview" => Some("needs_review".to_string()),
        "archived" => Some("archived".to_string()),
        "geocode_review" | "geocodereview" => Some("geocode_review".to_string()),
        _ => None,
    }
}

fn location_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "needs_review" | "archived")
}

fn normalize_location_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

#[cfg(test)]
mod tests {
    use crate::api::permissions::SEARCH_NETWORK;
    use crate::{
        config::{AppConfig, DEFAULT_LOADBOARD_BASE_URL},
        loadboard::client::LoadboardClient,
        middleware::rate_limit::RateLimiter,
    };

    use super::*;
    use chrono::TimeZone;
    use std::{net::SocketAddr, time::Duration};
    use uuid::Uuid;

    fn test_state() -> AppState {
        AppState {
            config: AppConfig {
                bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
                database_url: None,
                database_schema: None,
                run_migrations: false,
                cookie_secure: false,
                loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
                public_base_url: None,
                database_secret_ref: None,
                session_secret_ref: None,
                stloads_secret_ref: None,
                stloads_provider_enabled: true,
                operations_freeze_mode: false,
                google_maps_api_key: None,
                code_engine_app_name: None,
                code_engine_project: None,
                code_engine_region: None,
                sabertech_admin_password: None,
                dev_admin_password: None,
            },
            db: None,
            search_rate_limiter: RateLimiter::new(120, Duration::from_secs(60)),
            loadboard_client: LoadboardClient::new(DEFAULT_LOADBOARD_BASE_URL, None),
        }
    }

    #[test]
    fn location_monitoring_metrics_contract_defines_required_thresholds_and_log_target() {
        let docs = include_str!("../../../apiroutes.md");
        let contract = location_metric_contract();
        let metric_names = contract
            .iter()
            .map(|metric| metric.name)
            .collect::<Vec<_>>();

        for expected in [
            "location_list_query_latency_ms",
            "location_detail_query_latency_ms",
            "location_mutation_failures_total",
            "location_export_rows_total",
            "location_export_failures_total",
            "location_import_failures_total",
            "location_geocode_failures_total",
            "location_duplicate_detections_total",
            "location_blocked_locations_total",
            "location_data_quality_issues_total",
        ] {
            assert!(
                metric_names.contains(&expected),
                "missing Location monitoring metric {expected}"
            );
            assert!(
                docs.contains(expected),
                "missing Location monitoring metric documentation {expected}"
            );
        }

        assert_eq!(contract.len(), 10);
        for metric in contract {
            assert!(!metric.description.trim().is_empty());
            assert!(!metric.unit.trim().is_empty());
            assert!(metric.threshold.contains("warn"));
            assert!(metric.threshold.contains("critical"));
            assert_eq!(metric.log_target, "saber_tms.locations.metrics");
        }

        for expected in [
            "Location monitoring metrics",
            "saber_tms.locations.metrics",
            "company:{sha256-prefix}",
            "GET /api/locations?q={query}&limit={limit}",
            "GET /api/locations/export",
            "POST /api/locations/import",
            "POST /api/locations/import/validate",
            "POST /api/locations/:id/geocode",
            "GET /api/locations/:id/duplicate-candidates",
            "GET /api/locations/:id/block",
            "GET /api/locations/:id/data-quality",
        ] {
            assert!(
                docs.contains(expected),
                "missing Location monitoring route/log documentation {expected}"
            );
        }
    }

    #[test]
    fn location_monitoring_samples_cover_latency_failures_counts_and_safe_company_labels() {
        let list_samples = location_route_metric_samples(
            "GET /api/locations?q={query}&limit={limit}",
            StatusCode::OK,
            42,
        );
        assert!(list_samples.iter().any(|sample| {
            sample.name == "location_list_query_latency_ms"
                && sample.value == 42
                && sample.route == "GET /api/locations?q={query}&limit={limit}"
                && sample.result == "ok"
        }));

        let detail_samples =
            location_route_metric_samples("GET /api/locations/:id", StatusCode::OK, 91);
        assert!(detail_samples.iter().any(|sample| {
            sample.name == "location_detail_query_latency_ms"
                && sample.value == 91
                && sample.route == "GET /api/locations/:id"
        }));

        let mutation_samples =
            location_route_metric_samples("PATCH /api/locations/:id", StatusCode::BAD_REQUEST, 7);
        assert!(mutation_samples.iter().any(|sample| {
            sample.name == "location_mutation_failures_total"
                && sample.value == 1
                && sample.result == "failed"
        }));

        for route in [
            "POST /api/locations/import",
            "POST /api/locations/import/validate",
        ] {
            let samples = location_route_metric_samples(route, StatusCode::BAD_REQUEST, 5);
            assert!(samples.iter().any(|sample| {
                sample.name == "location_import_failures_total" && sample.value == 1
            }));
        }

        let export_failure_samples =
            location_route_metric_samples("GET /api/locations/export", StatusCode::BAD_GATEWAY, 5);
        assert!(export_failure_samples.iter().any(|sample| {
            sample.name == "location_export_failures_total"
                && sample.value == 1
                && sample.result == "failed"
        }));

        let geocode_samples = location_route_metric_samples(
            "POST /api/locations/:id/geocode",
            StatusCode::INTERNAL_SERVER_ERROR,
            5,
        );
        assert!(geocode_samples.iter().any(|sample| {
            sample.name == "location_geocode_failures_total" && sample.value == 1
        }));

        let export_sample = location_metric_sample(
            "location_export_rows_total",
            10,
            "GET /api/locations/export",
            Some("Saber Logistics"),
            "ok",
        );
        assert_eq!(export_sample.log_target, "saber_tms.locations.metrics");
        assert_eq!(export_sample.route, "GET /api/locations/export");
        assert!(export_sample.company_label.starts_with("company:"));
        assert!(!export_sample.company_label.contains("Saber"));
        assert_eq!(location_company_metric_label(None), "company:unknown");
    }

    #[test]
    fn location_monitoring_count_metrics_are_emitted_from_count_aware_handlers() {
        let source = include_str!("locations.rs");

        for expected in [
            "async fn export_locations",
            "async fn list_location_duplicate_candidates",
            "async fn get_location_data_quality",
            "async fn get_location_block",
            "\"location_export_rows_total\"",
            "\"location_export_failures_total\"",
            "\"location_duplicate_detections_total\"",
            "\"location_data_quality_issues_total\"",
            "\"location_blocked_locations_total\"",
            "records.len().min(i64::MAX as usize) as i64",
            "candidates.len().min(i64::MAX as usize) as i64",
            "issues.len().min(i64::MAX as usize) as i64",
            "i64::from(blocks_new_operational_use)",
            "Some(company_name)",
        ] {
            assert!(
                source.contains(expected),
                "missing Location monitoring count emission contract {expected}"
            );
        }
    }

    #[test]
    fn location_monitoring_alerts_have_owners_severity_routes_response_steps_and_blockers() {
        let source = include_str!("locations.rs");
        let production = source
            .split("#[cfg(test)]")
            .next()
            .expect("production source before tests");
        let route_docs = include_str!("../../../apiroutes.md");

        let policies = super::location_monitoring_alert_policy();
        let signals = policies
            .iter()
            .map(|policy| policy.signal)
            .collect::<Vec<_>>();
        for required in [
            "high_error_rate",
            "slow_queries",
            "failed_imports",
            "failed_exports",
            "geocode_failure_spike",
            "duplicate_spike",
            "blocked_location_spike",
            "cross_company_access_attempts",
        ] {
            assert!(
                signals.contains(&required),
                "missing Location monitoring alert {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Location monitoring alert docs for {required}"
            );
        }

        let metric_names = super::location_metric_contract()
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
                    "missing Location alert route docs {route}"
                );
            }
        }

        for expected in [
            "struct LocationMonitoringAlertPolicy",
            "fn location_monitoring_alert_policy()",
            "fn location_monitoring_alerts_release_blocker",
            "missing Location alert owner",
            "Location monitoring alerts",
            "Release is blocked",
            "owner",
            "severity",
            "response steps",
            "location_export_failures_total",
        ] {
            assert!(
                production.contains(expected) || route_docs.contains(expected),
                "missing Location alert contract {expected}"
            );
        }

        assert_eq!(
            super::location_monitoring_alerts_release_blocker(policies),
            None
        );
        let missing_owner = [super::LocationMonitoringAlertPolicy {
            signal: "missing_owner",
            metric: "location_mutation_failures_total",
            owner: "",
            severity: "critical",
            threshold: "any missing owner blocks release",
            response_steps: &["Assign an owner.", "Re-run alert policy validation."],
            routes: &["POST /api/locations"],
        }];
        assert_eq!(
            super::location_monitoring_alerts_release_blocker(&missing_owner).as_deref(),
            Some("missing Location alert owner")
        );
    }

    #[test]
    fn location_performance_budgets_cover_latency_volume_query_plans_and_release_blockers() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let budgets = super::location_performance_budgets();
        let budget_keys = budgets
            .iter()
            .map(|budget| budget.budget_key)
            .collect::<Vec<_>>();

        for required in [
            "list_locations_budget",
            "detail_location_budget",
            "filter_locations_budget",
            "geofence_hydration_budget",
            "load_history_budget",
            "export_locations_budget",
            "import_validation_budget",
            "location_mutation_budget",
        ] {
            assert!(
                budget_keys.contains(&required),
                "missing Location performance budget {required}"
            );
            assert!(
                source.contains(required),
                "missing Location performance source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Location performance route doc token {required}"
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

        let query_plans = super::location_query_plan_verifications();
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

        let blockers = super::location_performance_release_blockers();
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
            .map(|budget| super::LocationPerformanceBudgetEvidence {
                budget_key: budget.budget_key,
                measured_p95_ms: budget.p95_ms,
                measured_p99_ms: budget.p99_ms,
                query_plan_verified: true,
            })
            .collect::<Vec<_>>();
        assert!(
            !super::location_performance_release_blocked(budgets, &passing_evidence),
            "Location performance budgets within limits must not block release"
        );

        let mut failing_evidence = passing_evidence;
        failing_evidence[0].measured_p95_ms = budgets[0].p95_ms + 1;
        assert!(
            super::location_performance_release_blocked(budgets, &failing_evidence),
            "Location performance p95 misses must block release"
        );

        let missing_query_plan = [super::LocationPerformanceBudgetEvidence {
            budget_key: budgets[0].budget_key,
            measured_p95_ms: budgets[0].p95_ms,
            measured_p99_ms: budgets[0].p99_ms,
            query_plan_verified: false,
        }];
        assert!(
            super::location_performance_release_blocked(&[budgets[0]], &missing_query_plan),
            "missing Location query-plan verification must block release"
        );

        for required in [
            "Location performance budgets",
            "p95",
            "p99",
            "expected record volume",
            "query-plan verification",
            "Block release",
            "GET /api/locations?q={query}&limit={limit}",
            "GET /api/locations/:id",
            "GET /api/locations/:id/geofence",
            "GET /api/locations/:id/load-history",
            "GET /api/locations/export",
            "POST /api/locations/import/validate",
            "POST/PATCH/PUT /api/locations*",
        ] {
            assert!(
                route_docs.contains(required),
                "missing Location performance docs contract {required}"
            );
        }
    }

    #[test]
    fn location_browser_support_checks_cover_layout_mobile_exports_and_unsupported_fallback() {
        let source = include_str!("locations.rs");
        let frontend = include_str!("../../../frontend/src/pages/locations.rs");
        let styles = include_str!("../../../frontend/styles.css");
        let route_docs = include_str!("../../../apiroutes.md");
        let checks = super::location_browser_support_checks();
        let check_keys = checks
            .iter()
            .map(|check| check.check_key)
            .collect::<Vec<_>>();

        for required in [
            "table_scrolling",
            "inspector_scrolling",
            "forms_modals",
            "filters",
            "exports",
            "mobile_usability",
            "overlap_prevention",
            "unsupported_browser_behavior",
        ] {
            assert!(
                check_keys.contains(&required),
                "missing Location browser support check {required}"
            );
            assert!(
                source.contains(required),
                "missing Location browser support source token {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing Location browser support route doc token {required}"
            );
        }

        for check in checks {
            assert!(
                !check.supported_browsers.is_empty(),
                "missing supported browser matrix for {}",
                check.check_key
            );
            assert!(
                check.required_evidence.len() >= 2,
                "missing browser evidence for {}",
                check.check_key
            );
            assert!(
                !check.route_coverage.is_empty(),
                "missing browser route coverage for {}",
                check.check_key
            );
            assert!(
                check.release_blocker,
                "browser support misses must block release for {}",
                check.check_key
            );
            for route in check.route_coverage {
                assert!(
                    route_docs.contains(route),
                    "missing Location browser route docs {route}"
                );
            }
        }

        for expected in [
            "class=\"table-wrap\"",
            "class=\"filter-bar\"",
            "class=\"preview-panel\"",
            "class=\"inspector-sections\"",
            "data-scroll-preserve=\"locations-inspector\"",
            "location_can_export",
            "location-browser-support-notice",
        ] {
            assert!(
                frontend.contains(expected),
                "missing Location browser frontend contract {expected}"
            );
        }

        for expected in [
            ".location-browser-support-notice",
            "@supports not (display: grid)",
            "display: block",
            "overlap_prevention",
            "unsupported_browser_behavior",
            "location_browser_support_release_blockers",
            "missing Location browser matrix",
            "missing Location browser evidence",
            "missing Location browser route coverage",
            "Location browser support checks",
            "Chrome stable",
            "Edge stable",
            "Firefox ESR",
            "Safari current",
            "iOS Safari current",
            "Android Chrome stable",
            "mobile_usability",
            "overlap_prevention",
            "unsupported browser",
            "no demo data",
        ] {
            assert!(
                source.contains(expected)
                    || styles.contains(expected)
                    || route_docs.contains(expected),
                "missing Location browser support contract {expected}"
            );
        }

        assert_eq!(
            super::location_browser_support_release_blockers(checks),
            None
        );
        let missing_matrix = [super::LocationBrowserSupportCheck {
            check_key: "missing_matrix",
            surface: "test",
            supported_browsers: &[],
            required_evidence: &["Evidence one.", "Evidence two."],
            route_coverage: &["GET /api/locations?q={query}&limit={limit}"],
            release_blocker: true,
        }];
        assert_eq!(
            super::location_browser_support_release_blockers(&missing_matrix).as_deref(),
            Some("missing Location browser matrix")
        );
    }

    #[test]
    fn location_detail_response_preserves_address_fields() {
        let record = LocationRecord {
            id: Uuid::from_u128(3),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.city.as_deref(), Some("Dallas"));
        assert_eq!(record.country, "US");
    }

    #[test]
    fn location_detail_route_hydrates_bounded_permissioned_sections() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "pub struct LocationDetailResponse",
            "contacts: Vec<LocationContactRecord>",
            "hours: Option<LocationHoursRecord>",
            "calendar: Option<LocationCalendarRecord>",
            "appointment_rules: Option<LocationAppointmentRulesRecord>",
            "access_rules: Option<LocationAccessRulesRecord>",
            "geofence: Option<LocationGeofenceRecord>",
            "customers: Vec<LocationCustomerLinkRecord>",
            "carriers: Vec<LocationCarrierLinkRecord>",
            "load_history: Vec<LocationLoadHistoryRecord>",
            "open_loads: Vec<LocationOpenLoadRecord>",
            "documents: Vec<LocationDocumentRecord>",
            "risk_summary: LocationRiskFlagsResponse",
            "data_quality: LocationDataQualityResponse",
            "audit_summary: LocationAuditSummaryResponse",
            "permissions: LocationDetailPermissions",
            "section_limits: serde_json::Value",
        ] {
            assert!(
                source.contains(expected),
                "missing Location detail response section {expected}"
            );
        }

        for expected in [
            "fetch_location_for_company(db, id, company_name)",
            "Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, \"not_found\")",
            "fetch_location_contacts_limited(db, company_name, id, 25)",
            "fetch_location_load_history(db, company_name, id, 10)",
            "fetch_location_open_loads(db, company_name, id, None, 10)",
            "documents.truncate(25)",
            "fetch_location_audit_summary(db, company_name, id, 10)",
            "location_detail_query_failed",
            "location_has_permission(&user, LOCATIONS_CONTACT)",
            "location_has_permission(&user, LOCATIONS_HOURS)",
            "location_has_permission(&user, LOCATIONS_APPOINTMENT)",
            "location_has_permission(&user, LOCATIONS_ACCESS)",
            "location_has_permission(&user, LOCATIONS_GEOFENCE)",
            "location_documents_allowed(&user)",
            "location_restricted_instructions_allowed(&user)",
        ] {
            assert!(
                source.contains(expected),
                "missing Location detail route behavior {expected}"
            );
        }

        for expected in [
            "GET /api/locations/:id",
            "Hydrates profile, contacts, hours, calendar, appointment rules, access rules, geofence, linked customers, linked carriers, load history, open loads, documents, risk summary, data quality, and audit summary",
            "contacts 25",
            "load_history 10",
            "open_loads 10",
            "documents 25",
            "audit_summary 10",
            "missing, guessed, and cross-company ids return `not_found`",
            "location_detail_query_failed",
            "51",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Location detail route doc {expected}"
            );
        }
    }

    #[test]
    fn location_error_handling_is_stable_redacted_and_correlated() {
        let source = include_str!("locations.rs");
        let production_source = source
            .split("#[cfg(test)]")
            .next()
            .expect("locations source has production section");
        let docs = include_str!("../../../apiroutes.md");

        // Contract token: location_api_error(&headers, StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured")
        for expected in [
            "fn location_api_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response",
            "api_error_with_correlation",
            "correlation_id_from_headers(headers).as_deref()",
            "location_api_error(&headers, StatusCode::FORBIDDEN, \"missing_company_scope\")",
            "location_api_error(&headers, StatusCode::SERVICE_UNAVAILABLE, \"database_unconfigured\")",
            "location_api_error(&headers, StatusCode::NOT_FOUND, \"not_found\")",
            "location_detail_query_failed",
            "location_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing Location error handling contract {expected}"
            );
        }

        let forbidden_values = [
            ["debug", "_backtrace"].concat(),
            ["std::", "backtrace"].concat(),
            ["DATABASE", "_URL"].concat(),
            ["password", "_hash"].concat(),
            ["secret", "_key"].concat(),
            ["bearer", " token"].concat(),
        ];
        for forbidden in forbidden_values {
            assert!(
                !production_source
                    .to_ascii_lowercase()
                    .contains(&forbidden.to_ascii_lowercase()),
                "Location errors must not expose {forbidden}"
            );
        }

        for expected in [
            "Location error handling",
            "stable machine error codes",
            "correlation_id",
            "No stack traces",
        ] {
            assert!(
                docs.contains(expected),
                "missing Location error handling docs {expected}"
            );
        }
    }

    #[test]
    fn location_validation_error_catalog_is_stable_and_operator_safe() {
        let docs = include_str!("../../../apiroutes.md");
        let required = [
            (
                "missing_location_facility_name",
                "Location name is required.",
            ),
            ("invalid_location_type", "Choose a supported location type."),
            (
                "invalid_location_status",
                "Choose a supported location status.",
            ),
            (
                "invalid_location_address",
                "Enter a complete supported address.",
            ),
            (
                "invalid_location_timezone",
                "Choose a supported location timezone.",
            ),
            ("duplicate_location", "A matching location already exists."),
            (
                "invalid_location_contact",
                "Enter a reachable location contact.",
            ),
            (
                "invalid_location_hours_payload",
                "Enter valid location hours.",
            ),
            (
                "invalid_location_appointment_rule_payload",
                "Enter valid appointment rules.",
            ),
            (
                "invalid_location_access_rules_payload",
                "Enter valid access rules.",
            ),
            ("invalid_location_geofence", "Enter a valid geofence."),
            (
                "location_blocked",
                "This location is blocked for operational use.",
            ),
            ("forbidden", "Location permission is required."),
            (
                "location_cross_company_forbidden",
                "The requested location is unavailable.",
            ),
        ];

        for (code, message) in required {
            assert_eq!(
                super::location_validation_error_message(code),
                Some(message)
            );
            assert!(
                docs.contains(code),
                "missing Location validation error doc {code}"
            );
        }
        assert_eq!(super::location_validation_error_message("sql_failed"), None);
    }

    #[test]
    fn location_validation_errors_cover_required_route_inputs() {
        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 1".to_string()),
            location_type: Some("warehouse".to_string()),
            status: Some("active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        create.facility_name = Some(" ".to_string());
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "missing_location_facility_name"
        );
        create.facility_name = Some("Dock 1".to_string());
        create.location_type = Some("moon_base".to_string());
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "invalid_location_type"
        );
        create.location_type = Some("warehouse".to_string());
        create.status = Some("paused".to_string());
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "invalid_location_status"
        );
        create.status = Some("active".to_string());
        create.state = Some("Texas".to_string());
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "invalid_location_state"
        );

        assert_eq!(
            validate_location_timezone(Some("Mars/Base"), None, None).unwrap_err(),
            "invalid_location_timezone"
        );

        let contact = LocationContactCreateRequest {
            name: Some("Dock".to_string()),
            role: Some("shipping".to_string()),
            email: Some("not-email".to_string()),
            phone: None,
            preferred_communication_method: None,
            inactive: None,
            do_not_contact: None,
        };
        assert_eq!(
            validate_location_contact_create_request(&contact).unwrap_err(),
            "invalid_location_contact_email"
        );

        let hours = LocationHoursUpdateRequest {
            standard_business_hours: Some(json!([{ "day": "funday" }])),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&hours).unwrap_err(),
            "invalid_location_hours_day"
        );

        let appointment = LocationAppointmentRulesUpdateRequest {
            appointment_method: Some("portal_v2".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&appointment).unwrap_err(),
            "invalid_location_appointment_method"
        );

        let access = LocationAccessRulesUpdateRequest {
            dock_count: Some(1000),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&access).unwrap_err(),
            "invalid_location_access_dock_count"
        );

        let geofence = LocationGeofenceUpdateRequest {
            center_latitude: Some(91.0),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&geofence).unwrap_err(),
            "invalid_location_geofence_latitude"
        );

        assert!(location_blocks_new_operational_use(Some("blocked"), false));
    }

    #[test]
    fn location_idempotency_guards_retryable_actions_and_replays_responses() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "const LOCATION_IDEMPOTENCY_HEADER: &str = \"idempotency-key\"",
            "const LOCATION_IDEMPOTENCY_REPLAY_HEADER: &str = \"x-sabertms-idempotency-replay\"",
            "location_idempotency_middleware",
            "location_idempotency_route",
            "location_idempotency_claim",
            "location_store_idempotent_response",
            "dashboard_idempotency_keys",
            "request_hash",
            "response_body",
            "response_text",
            "response_content_type",
            "response_filename",
            "http_status",
            "completed_at = now()",
            "location_idempotency_required",
            "location_idempotency_conflict",
            "location_idempotency_in_progress",
            "location_idempotency_failed",
            "location_idempotency_store_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing Location idempotency source contract {expected}"
            );
        }

        let covered_routes = [
            (Method::POST, "/api/locations", "POST /api/locations"),
            (
                Method::GET,
                "/api/locations/export",
                "GET /api/locations/export",
            ),
            (
                Method::POST,
                "/api/locations/import",
                "POST /api/locations/import",
            ),
            (
                Method::POST,
                "/api/locations/import/validate",
                "POST /api/locations/import/validate",
            ),
            (
                Method::PATCH,
                "/api/locations/00000000-0000-0000-0000-000000000001",
                "PATCH /api/locations/:id",
            ),
            (
                Method::PATCH,
                "/api/locations/00000000-0000-0000-0000-000000000001/address-correction",
                "PATCH /api/locations/:id/address-correction",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/geocode",
                "POST /api/locations/:id/geocode",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/timezone",
                "POST /api/locations/:id/timezone",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/block",
                "POST /api/locations/:id/block",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/block/restore",
                "POST /api/locations/:id/block/restore",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/needs-review",
                "POST /api/locations/:id/needs-review",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/needs-review/complete",
                "POST /api/locations/:id/needs-review/complete",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/archive",
                "POST /api/locations/:id/archive",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/archive/restore",
                "POST /api/locations/:id/archive/restore",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/tasks",
                "POST /api/locations/:id/tasks",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/duplicate-review",
                "POST /api/locations/:id/duplicate-review",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/merge",
                "POST /api/locations/:id/merge",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/customers",
                "PUT /api/locations/:id/customers",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/carriers",
                "PUT /api/locations/:id/carriers",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/documents",
                "PUT /api/locations/:id/documents",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/instructions",
                "PUT /api/locations/:id/instructions",
            ),
            (
                Method::POST,
                "/api/locations/00000000-0000-0000-0000-000000000001/contacts",
                "POST /api/locations/:id/contacts",
            ),
            (
                Method::PATCH,
                "/api/locations/00000000-0000-0000-0000-000000000001/contacts/00000000-0000-0000-0000-000000000002",
                "PATCH /api/locations/:id/contacts/:contact_id",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/hours",
                "PUT /api/locations/:id/hours",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/calendar",
                "PUT /api/locations/:id/calendar",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/appointment-rules",
                "PUT /api/locations/:id/appointment-rules",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/access-rules",
                "PUT /api/locations/:id/access-rules",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/geofence",
                "PUT /api/locations/:id/geofence",
            ),
            (
                Method::PUT,
                "/api/locations/00000000-0000-0000-0000-000000000001/restricted-instructions",
                "PUT /api/locations/:id/restricted-instructions",
            ),
        ];

        for (method, path, route) in covered_routes {
            assert_eq!(
                super::location_idempotency_route(&method, path),
                Some(route)
            );
            assert!(
                route_docs.contains(route),
                "missing documented Location route {route}"
            );
        }

        assert_eq!(
            super::location_idempotency_route(&Method::GET, "/api/locations"),
            None
        );
        assert_eq!(
            super::location_idempotency_route(
                &Method::GET,
                "/api/locations/00000000-0000-0000-0000-000000000001"
            ),
            None
        );

        let mut headers = HeaderMap::new();
        headers.insert("idempotency-key", "location-key-123".parse().unwrap());
        assert_eq!(
            super::location_idempotency_key(&headers, b"{}").unwrap(),
            "location-key-123"
        );
        assert_eq!(
            super::location_idempotency_key(
                &HeaderMap::new(),
                br#"{"idempotency_key":"location-body-123"}"#
            )
            .unwrap(),
            "location-body-123"
        );
        assert!(super::location_idempotency_key_valid("location-key-123"));
        assert!(!super::location_idempotency_key_valid("short"));
        assert!(!super::location_idempotency_key_valid("location key"));
        assert_eq!(
            super::location_request_hash(
                "POST",
                "POST /api/locations",
                "/api/locations",
                None,
                br#"{"name":"A"}"#
            ),
            super::location_request_hash(
                "POST",
                "POST /api/locations",
                "/api/locations",
                None,
                br#"{"name":"A"}"#
            )
        );
        assert_ne!(
            super::location_request_hash(
                "POST",
                "POST /api/locations",
                "/api/locations",
                None,
                br#"{"name":"A"}"#
            ),
            super::location_request_hash(
                "POST",
                "POST /api/locations",
                "/api/locations",
                None,
                br#"{"name":"B"}"#
            )
        );

        for expected in [
            "Location idempotency",
            "`dashboard_idempotency_keys`",
            "`idempotency-key`",
            "`x-sabertms-idempotency-replay`",
            "`location_idempotency_required`",
            "`location_idempotency_conflict`",
            "`location_idempotency_in_progress`",
            "`location_idempotency_failed`",
            "`location_idempotency_store_failed`",
            "prevents duplicate creates, updates, contacts, hours, calendar, appointment, access, geofence, link, document, block, archive, restore, import, merge, export, workflow, task, address, geocode, timezone, and instruction side effects",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Location idempotency docs {expected}"
            );
        }
    }

    #[test]
    fn location_csrf_protects_mutations_before_idempotency() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "const LOCATION_CSRF_HEADER: &str = \"x-sabertms-csrf\"",
            "const LOCATION_CSRF_TOKEN: &str = \"locations.v1\"",
            "fn location_require_csrf(headers: &HeaderMap) -> Result<(), Response>",
            "location_csrf_required",
            "if request.method() != Method::GET",
            "location_require_csrf(&headers)",
            "location_idempotency_claim(",
        ] {
            assert!(
                source.contains(expected),
                "missing Location CSRF source contract {expected}"
            );
        }

        let middleware = source
            .split("async fn location_idempotency_middleware")
            .nth(1)
            .expect("Location idempotency middleware exists")
            .split("fn location_require_csrf")
            .next()
            .expect("Location CSRF helper follows middleware");
        let csrf_index = middleware
            .find("location_require_csrf(&headers)")
            .expect("CSRF check exists in middleware");
        let body_index = middleware.find("to_bytes(body").expect("body read exists");
        let idempotency_index = middleware
            .find("location_idempotency_claim(")
            .expect("idempotency reservation exists");
        assert!(csrf_index < body_index);
        assert!(csrf_index < idempotency_index);

        let mut valid_headers = HeaderMap::new();
        valid_headers.insert("x-sabertms-csrf", "locations.v1".parse().unwrap());
        assert!(super::location_require_csrf(&valid_headers).is_ok());
        assert!(super::location_require_csrf(&HeaderMap::new()).is_err());

        let mut invalid_headers = HeaderMap::new();
        invalid_headers.insert("x-sabertms-csrf", "wrong".parse().unwrap());
        assert!(super::location_require_csrf(&invalid_headers).is_err());

        assert_eq!(
            super::location_idempotency_route(&Method::GET, "/api/locations/export"),
            Some("GET /api/locations/export")
        );

        for expected in [
            "Location CSRF protection",
            "`x-sabertms-csrf: locations.v1`",
            "`location_csrf_required`",
            "CSRF runs before Location idempotency reservation",
            "Frontend Location mutation requests must send both `.header(\"x-sabertms-csrf\", \"locations.v1\")` and `.header(\"idempotency-key\", key)`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Location CSRF docs {expected}"
            );
        }
    }

    #[test]
    fn location_routes_mount_detail_endpoint() {
        let source = include_str!("locations.rs");
        assert!(source.contains(".route(\"/\", get(list_locations).post(create_location))"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("name ilike"));
        assert!(source.contains("coalesce(address, '') ilike"));
        assert!(source.contains("city ilike"));
        assert!(source.contains("offset $17"));
        assert!(source.contains("limit $18"));
        assert!(source.contains("next_cursor"));
        let _routes = location_routes(test_state());
    }

    #[test]
    fn location_list_route_normalizes_filters_sort_and_pagination_contract() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        let normalized = normalize_location_list_query(LocationListQuery {
            q: Some(" dallas_100% ".to_string()),
            limit: Some(999),
            cursor: Some(-50),
            sort: Some("updated_desc".to_string()),
            status: Some(" Active ".to_string()),
            location_type: None,
            type_filter: Some(" Warehouse ".to_string()),
            state: Some(" TX ".to_string()),
            region: Some(" North ".to_string()),
            customer: Some(" Acme ".to_string()),
            carrier: Some(" Saber Carrier ".to_string()),
            appointment_required: Some("required".to_string()),
            missing_hours: Some(true),
            missing_geocode: Some(true),
            geofence_missing: Some(true),
            blocked: Some(true),
            needs_review: Some(true),
            owner: Some(" Ops ".to_string()),
        });

        assert_eq!(normalized.search.as_deref(), Some("dallas_100%"));
        assert_eq!(
            normalized.search_pattern.as_deref(),
            Some("%dallas\\_100\\%%")
        );
        assert_eq!(normalized.limit, 100);
        assert_eq!(normalized.cursor, 0);
        assert_eq!(normalized.sort, "updated_desc");
        assert_eq!(normalized.status.as_deref(), Some("Active"));
        assert_eq!(normalized.location_type.as_deref(), Some("warehouse"));
        assert_eq!(normalized.state.as_deref(), Some("tx"));
        assert_eq!(normalized.customer.as_deref(), Some("acme"));
        assert_eq!(normalized.carrier.as_deref(), Some("saber carrier"));
        assert_eq!(normalized.appointment_required, Some(true));
        assert!(normalized.missing_hours);
        assert!(normalized.missing_geocode);
        assert!(normalized.geofence_missing);
        assert!(normalized.blocked);
        assert!(normalized.needs_review);
        assert_eq!(normalized.owner.as_deref(), Some("ops"));

        let fallback = normalize_location_list_query(LocationListQuery {
            q: Some("x".to_string()),
            sort: Some("DROP TABLE locations".to_string()),
            limit: Some(0),
            cursor: Some(50_000),
            appointment_required: Some("not_required".to_string()),
            ..Default::default()
        });
        assert_eq!(fallback.search, None);
        assert_eq!(fallback.search_pattern, None);
        assert_eq!(fallback.sort, "name_asc");
        assert_eq!(fallback.limit, 1);
        assert_eq!(fallback.cursor, 10_000);
        assert_eq!(fallback.appointment_required, Some(false));

        for expected in [
            "struct LocationListQuery",
            "cursor: Option<i64>",
            "sort: Option<String>",
            "status: Option<String>",
            "location_type: Option<String>",
            "appointment_required: Option<String>",
            "missing_hours: Option<bool>",
            "next_cursor: Option<i64>",
            "filters: serde_json::Value",
            "can_update",
            "can_manage_contacts",
            "can_manage_hours",
            "can_manage_appointments",
            "can_manage_access",
            "can_manage_geofence",
            "can_export",
            "location_query_failed",
            "offset $17",
            "limit $18",
        ] {
            assert!(
                source.contains(expected),
                "missing Location list route contract {expected}"
            );
        }

        for expected in [
            "GET /api/locations",
            "stable response envelope",
            "next_cursor",
            "filters",
            "permission-aware fields",
            "locations.read",
            "bounded `limit` and `cursor`",
            "No STLoads route",
            "51",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Location list route doc {expected}"
            );
        }
    }

    #[test]
    fn location_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/\", get(list_locations).post(create_location))"));
        assert!(source.contains("struct LocationCreateRequest"));
        assert!(source.contains("missing_location_facility_name"));
        assert!(source.contains("missing_location_type"));
        assert!(source.contains("missing_location_status"));
        assert!(source.contains("missing_location_address"));
        assert!(source.contains("missing_location_city"));
        assert!(source.contains("missing_location_state"));
        assert!(source.contains("missing_location_postal_code"));
        assert!(source.contains("missing_location_country"));
        assert!(source.contains("missing_location_timezone_or_geocode"));
        assert!(source.contains("duplicate_location"));
        assert!(source.contains("write_location_create_audit"));
    }

    #[test]
    fn location_create_validation_requires_core_fields_and_timezone_or_geocode() {
        let request = LocationCreateRequest {
            facility_name: Some("  ".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        assert_eq!(
            validate_location_create_request(&request).unwrap_err(),
            "missing_location_facility_name"
        );

        let mut request = request;
        request.facility_name = Some("Dock 9".to_string());
        request.timezone = Some(" ".to_string());
        request.geocode_lookup = false;

        assert_eq!(
            validate_location_create_request(&request).unwrap_err(),
            "missing_location_timezone_or_geocode"
        );

        request.geocode_lookup = true;
        assert!(validate_location_create_request(&request).is_ok());
    }

    #[test]
    fn location_import_validation_route_contract_is_validation_only_and_documented() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import/validate\"",
            "post(validate_location_import)",
            "LocationImportValidateRequest",
            "LocationImportValidateResponse",
            "LocationImportValidationError",
            "validate_location_import",
            "validate_location_import_csv",
            "parse_location_import_csv",
            "validate_location_import_headers",
            "validate_location_import_row",
            "location_import_existing_identity_keys",
            "validation_only: true",
            "created_count: 0",
            "location_import_missing_required_column",
            "location_import_unknown_column",
            "duplicate_import_location",
            "duplicate_location",
            "invalid_location_timezone",
            "invalid_location_contact_email",
            "invalid_location_hours_payload",
            "invalid_location_geofence_latitude",
            "location_import_duplicate_lookup_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location import validation source contract {expected}"
            );
        }

        for expected in [
            "POST /api/locations/import/validate",
            "Location import validation",
            "validation_only=true",
            "created_count=0",
            "row-level errors",
            "duplicate_import_location",
            "duplicate_location",
            "invalid_location_timezone",
            "invalid_location_contact_email",
            "invalid_location_hours_payload",
            "invalid_location_geofence_latitude",
            "location_import_duplicate_lookup_failed",
            "browser `/locations/import`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location import validation route doc {expected}"
            );
        }
    }

    #[test]
    fn location_import_csv_parser_and_row_validation_cover_duplicate_and_bad_rows() {
        let csv = "Name,Type,Status,Address,City,State,Postal Code,Country,Timezone,Contact Email,Standard Business Hours,Geofence Enabled,Geofence Latitude,Geofence Longitude,Geofence Radius Meters\n\"Dallas, North\",Warehouse,Active,100 Market St,Dallas,TX,75001,US,America/Chicago,ops@example.com,\"[{\"\"day\"\":\"\"monday\"\",\"\"open_time\"\":\"\"08:00\"\",\"\"close_time\"\":\"\"17:00\"\"}]\",yes,32.7,-96.8,250\n\"Dallas, North\",Warehouse,Active,100 Market St,Dallas,TX,75001,US,America/Chicago,ops@example.com,\"[{\"\"day\"\":\"\"monday\"\",\"\"open_time\"\":\"\"08:00\"\",\"\"close_time\"\":\"\"17:00\"\"}]\",yes,32.7,-96.8,250\nBad Yard,Yard,Active,1,Dallas,TX,75001,US,Mars/Base,bad-email,not-json,yes,91,-181,10\n";
        let rows = super::parse_location_import_csv(csv).unwrap();
        assert_eq!(rows[1][0], "Dallas, North");

        let headers = rows[0]
            .iter()
            .map(|header| super::location_import_header_token(header))
            .collect::<Vec<_>>();
        let header_map = super::location_import_header_map(&headers);
        assert!(super::validate_location_import_headers(&headers, &header_map).is_empty());

        let mut identities = Vec::new();
        let mut errors = Vec::new();
        for (index, row) in rows.iter().enumerate().skip(1) {
            super::validate_location_import_row(
                index + 1,
                row,
                &header_map,
                &mut identities,
                &mut errors,
            );
        }

        let codes = errors
            .iter()
            .map(|error| error.code.as_str())
            .collect::<Vec<_>>();
        for expected in [
            "duplicate_import_location",
            "invalid_location_timezone",
            "invalid_location_contact_email",
            "invalid_location_hours_payload",
            "invalid_location_geofence_latitude",
            "invalid_location_geofence_longitude",
            "invalid_location_geofence_radius",
        ] {
            assert!(codes.contains(&expected), "missing import error {expected}");
        }
        assert_eq!(super::location_import_rejected_rows(&errors), 2);
        assert_eq!(
            super::location_import_validation_token("csv").len(),
            64,
            "validation token should be a sha256 hex digest"
        );
    }

    #[test]
    fn location_import_execution_requires_validation_idempotency_and_audits_results() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/import\"",
            "post(import_locations)",
            "LocationImportRequest",
            "LocationImportResponse",
            "import_locations",
            "execute_location_import",
            "location_import_rows_from_csv",
            "insert_location_import_location",
            "insert_location_import_contact",
            "insert_location_import_hours",
            "update_location_import_geofence",
            "location_import_idempotency_key",
            "location_import_idempotency_key_valid",
            "fetch_location_import_idempotency_replay",
            "location_import_replay_from_audit_filters",
            "location_import_request_hash",
            "location_import_audit_event",
            "write_location_import_audit_in_transaction",
            "location_import_validation_token_required",
            "location_import_validation_token_invalid",
            "location_import_idempotency_key_required",
            "invalid_location_import_idempotency_key",
            "location_import_idempotency_conflict",
            "location_import_idempotency_lookup_failed",
            "location_import_validation_failed",
            "location_import_failed",
            "location_import_audit_failed",
            "POST /api/locations/import",
        ] {
            assert!(
                source.contains(expected),
                "missing location import execution source contract {expected}"
            );
        }

        assert!(super::location_import_idempotency_key_valid(
            "location-import-45"
        ));
        assert!(!super::location_import_idempotency_key_valid("short"));
        assert_eq!(
            super::location_import_request_hash("csv", "token"),
            super::location_import_request_hash("csv", "token")
        );
        assert_ne!(
            super::location_import_request_hash("csv", "token"),
            super::location_import_request_hash("csv2", "token")
        );

        let response = LocationImportResponse {
            validation_only: false,
            imported: true,
            replayed: false,
            validation_token: "token".to_string(),
            idempotency_key: "location-import-45".to_string(),
            accepted_count: 1,
            rejected_count: 0,
            created_count: 1,
            created_location_ids: vec![Uuid::from_u128(733)],
            created_contact_count: 1,
            created_hours_count: 1,
            created_geofence_count: 1,
            errors: Vec::new(),
        };
        let filters = json!({
            "request_hash": "hash-1",
            "response": response,
        });
        let replay = super::location_import_replay_from_audit_filters(filters).unwrap();
        assert_eq!(replay.request_hash, "hash-1");
        assert_eq!(replay.response.created_count, 1);

        for expected in [
            "POST /api/locations/import",
            "Location import execution",
            "validation_token",
            "idempotency-key",
            "location_import_validation_token_required",
            "location_import_validation_token_invalid",
            "location_import_idempotency_key_required",
            "invalid_location_import_idempotency_key",
            "location_import_idempotency_conflict",
            "location_import_validation_failed",
            "location_import_failed",
            "location_import_audit_failed",
            "created_location_ids",
            "search_audit_log",
            "browser `/locations/import`",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location import execution route doc {expected}"
            );
        }
    }

    #[test]
    fn location_export_route_respects_filters_permissions_redaction_and_audit() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/export\", get(export_locations)",
            "LocationExportQuery",
            "LocationExportRecord",
            "export_locations",
            "fetch_location_export_records",
            "locations_export_csv",
            "redact_location_export_record",
            "location_export_csv_cell",
            "location_export_csv_response",
            "write_location_export_audit",
            "location_export_audit_event",
            "location_export_redacted_fields",
            "location_export_coordinates_allowed",
            "location_export_query_failed",
            "location_export_audit_failed",
            "GET /api/locations/export",
            "text/csv; charset=utf-8",
            "saber-locations-export.csv",
            "[redacted]",
        ] {
            assert!(
                source.contains(expected),
                "missing location export source contract {expected}"
            );
        }

        let record = LocationExportRecord {
            id: Uuid::from_u128(811),
            name: "Dallas, North".to_string(),
            location_type: Some("warehouse".to_string()),
            status: Some("active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            timezone: Some("America/Chicago".to_string()),
            latitude: Some(32.7767),
            longitude: Some(-96.7970),
            geofence_radius_meters: Some(250),
            geofence_enabled: Some(true),
            primary_contact: Some("Dock Desk".to_string()),
            contact_email: Some("dock@example.com".to_string()),
            contact_phone: Some("2145550100".to_string()),
            owner: Some("Ops".to_string()),
            restricted_instructions: Some("Gate code 1234".to_string()),
            credentials_reference: Some("secret://locations/dallas".to_string()),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 6, 1, 0, 0).unwrap(),
        };
        let restricted = AuthUser {
            id: Uuid::from_u128(812),
            email: "ops@example.com".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let permitted = AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "locations.coordinates".to_string(),
                "locations.contacts.sensitive".to_string(),
                "locations.restricted_instructions".to_string(),
                "locations.appointment.credentials".to_string(),
            ],
            ..restricted.clone()
        };

        let restricted_csv = locations_export_csv(std::slice::from_ref(&record), &restricted);
        assert!(restricted_csv.contains("[redacted]"));
        assert!(!restricted_csv.contains("32.7767"));
        assert!(!restricted_csv.contains("dock@example.com"));
        assert!(!restricted_csv.contains("Gate code 1234"));
        assert!(restricted_csv.contains("\"Dallas, North\""));

        let permitted_csv = locations_export_csv(&[record], &permitted);
        assert!(permitted_csv.contains("32.7767"));
        assert!(permitted_csv.contains("dock@example.com"));
        assert!(permitted_csv.contains("Gate code 1234"));
        assert_eq!(location_export_csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");
        assert_eq!(location_export_csv_cell("=cmd|calc"), "'=cmd|calc");
        assert_eq!(location_export_csv_cell("@lookup"), "'@lookup");

        let redacted = location_export_redacted_fields(&restricted);
        assert!(redacted.contains(&"latitude"));
        assert!(redacted.contains(&"contact_email"));
        assert!(redacted.contains(&"restricted_instructions"));
        assert!(redacted.contains(&"credentials_reference"));

        let query = LocationExportQuery {
            q: Some("Dallas".to_string()),
            status: Some("active".to_string()),
            ..Default::default()
        };
        let event = location_export_audit_event(
            &restricted,
            "Saber",
            1,
            &location_export_included_fields(),
            &redacted,
            &query,
            Some("corr-export"),
        );
        assert_eq!(event.route, "GET /api/locations/export");
        assert_eq!(event.operation, "location_export");
        assert_eq!(event.filters["result_count"], 1);
        assert_eq!(event.filters["redacted_fields"], json!(redacted));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-export"));

        for expected in [
            "GET  /api/locations/export",
            "Location export",
            "text/csv; charset=utf-8",
            "saber-locations-export.csv",
            "redacted_fields",
            "location_export_query_failed",
            "location_export_audit_failed",
            "precise coordinates",
            "restricted instructions",
            "credentials reference",
            "sensitive contacts",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location export route doc {expected}"
            );
        }
    }

    #[test]
    fn location_permissions_define_and_enforce_route_action_matrix() {
        let source = include_str!("locations.rs");
        let permissions_source = include_str!("permissions.rs");
        let migration = include_str!("../../../backend/migrations/0283_location_permissions.sql");

        for expected in [
            "LOCATIONS_READ",
            "LOCATIONS_CREATE",
            "LOCATIONS_UPDATE",
            "LOCATIONS_CONTACT",
            "LOCATIONS_HOURS",
            "LOCATIONS_APPOINTMENT",
            "LOCATIONS_ACCESS",
            "LOCATIONS_GEOFENCE",
            "LOCATIONS_RESTRICTED_INSTRUCTIONS",
            "LOCATIONS_EXPORT",
            "LOCATIONS_MERGE",
            "LOCATIONS_ARCHIVE",
            "LOCATIONS_ADMIN",
        ] {
            assert!(
                permissions_source.contains(expected),
                "missing location permission constant {expected}"
            );
        }

        for expected in [
            "locations.read",
            "locations.create",
            "locations.update",
            "locations.contact",
            "locations.hours",
            "locations.appointment",
            "locations.access",
            "locations.geofence",
            "locations.restricted_instructions",
            "locations.export",
            "locations.merge",
            "locations.archive",
            "locations.admin",
            "search_operator",
            "search_admin",
        ] {
            assert!(
                migration.contains(expected),
                "missing location permission migration seed {expected}"
            );
        }

        for expected in [
            "require_location_permission(&user, LOCATIONS_READ)",
            "require_location_permission(&user, LOCATIONS_CREATE)",
            "require_location_permission(&user, LOCATIONS_UPDATE)",
            "require_location_permission(&user, LOCATIONS_CONTACT)",
            "require_location_permission(&user, LOCATIONS_HOURS)",
            "require_location_permission(&user, LOCATIONS_APPOINTMENT)",
            "require_location_permission(&user, LOCATIONS_ACCESS)",
            "require_location_permission(&user, LOCATIONS_GEOFENCE)",
            "require_location_permission(&user, LOCATIONS_RESTRICTED_INSTRUCTIONS)",
            "require_location_permission(&user, LOCATIONS_EXPORT)",
            "require_location_permission(&user, LOCATIONS_MERGE)",
            "require_location_permission(&user, LOCATIONS_ARCHIVE)",
            "location_has_permission(user, LOCATIONS_UPDATE)",
            "location_has_permission(user, LOCATIONS_MERGE)",
        ] {
            assert!(
                source.contains(expected),
                "missing location route permission gate {expected}"
            );
        }

        let read_user = AuthUser {
            id: Uuid::from_u128(821),
            email: "read@example.com".to_string(),
            display_name: "Read".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![LOCATIONS_READ.to_string()],
        };
        let admin_user = AuthUser {
            permissions: vec![LOCATIONS_ADMIN.to_string()],
            ..read_user.clone()
        };
        let update_user = AuthUser {
            permissions: vec![LOCATIONS_UPDATE.to_string()],
            ..read_user.clone()
        };
        let contact_user = AuthUser {
            permissions: vec![LOCATIONS_CONTACT.to_string()],
            ..read_user.clone()
        };
        let appointment_user = AuthUser {
            permissions: vec![LOCATIONS_APPOINTMENT.to_string()],
            ..read_user.clone()
        };
        let restricted_user = AuthUser {
            permissions: vec![LOCATIONS_RESTRICTED_INSTRUCTIONS.to_string()],
            ..read_user.clone()
        };
        let geofence_user = AuthUser {
            permissions: vec![LOCATIONS_GEOFENCE.to_string()],
            ..read_user
        };

        assert!(location_has_permission(&admin_user, LOCATIONS_CREATE));
        assert!(location_has_permission(&admin_user, LOCATIONS_EXPORT));
        assert!(!location_has_permission(&update_user, LOCATIONS_EXPORT));
        assert!(location_task_create_allowed(&update_user));
        assert!(location_documents_allowed(&update_user));
        assert!(location_contact_sensitive_allowed(&contact_user));
        assert!(location_appointment_credentials_allowed(&appointment_user));
        assert!(location_restricted_instructions_allowed(&restricted_user));
        assert!(location_can_view_precise_coordinates(&geofence_user));
    }

    #[test]
    fn location_tenant_isolation_contract_scopes_route_families_and_guessed_ids() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "get_location",
            "update_location",
            "fetch_location_for_company",
            "list_location_contacts",
            "create_location_contact",
            "update_location_contact",
            "fetch_location_contact_for_company",
            "get_location_hours",
            "update_location_hours",
            "fetch_location_hours_for_company",
            "get_location_appointment_rules",
            "update_location_appointment_rules",
            "fetch_location_appointment_rules_for_company",
            "get_location_access_rules",
            "update_location_access_rules",
            "fetch_location_access_rules_for_company",
            "get_location_geofence",
            "update_location_geofence",
            "fetch_location_geofence_for_company",
            "list_location_documents",
            "update_location_documents",
            "fetch_location_documents",
            "validate_location_document_company_scope",
            "list_location_customers",
            "update_location_customers",
            "validate_location_customer_company_scope",
            "list_location_carriers",
            "update_location_carriers",
            "validate_location_carrier_company_scope",
            "export_locations",
            "fetch_location_export_records",
        ] {
            assert!(
                source.contains(expected),
                "missing company-scoped location route family member {expected}"
            );
        }

        for expected in [
            "where id = $1 and company_name = $2",
            "where locations.company_name = $1",
            "contacts.company_name = locations.company_name",
            "location_restricted_instructions.company_name = locations.company_name",
            "location_appointment_rules.company_name = locations.company_name",
            "where company_name = $1 and location_id = $2",
            "delete from location_customer_links where company_name = $1 and location_id = $2",
            "delete from location_carrier_links where company_name = $1 and location_id = $2",
            "delete from location_document_links where company_name = $1 and location_id = $2",
            "where company_name = $1 and id = any($2)",
            "entity_type = 'location'",
            "entity_id = $2",
            "search_audit_log",
        ] {
            assert!(
                source.contains(expected),
                "missing tenant scope or audit guard {expected}"
            );
        }

        for expected in [
            "Ok(None) => return location_api_error(&headers, StatusCode::NOT_FOUND, \"not_found\")",
            "Ok(None) => location_api_error(&headers, StatusCode::NOT_FOUND, \"not_found\")",
            "location_customer_not_found",
            "location_carrier_not_found",
            "location_document_not_found",
            "linked_appointment_contact_not_found",
            "duplicate_candidate_not_found",
            "duplicate_location_not_found",
            "missing_company_scope",
        ] {
            assert!(
                source.contains(expected),
                "missing safe negative tenant-isolation error {expected}"
            );
        }

        for expected in [
            "Location tenant isolation",
            "GET/PATCH /api/locations/:id",
            "GET/POST/PATCH /api/locations/:id/contacts",
            "GET/PUT /api/locations/:id/hours",
            "GET/PUT /api/locations/:id/appointment-rules",
            "GET/PUT /api/locations/:id/access-rules",
            "GET/PUT /api/locations/:id/geofence",
            "GET/PUT /api/locations/:id/documents",
            "GET/PUT /api/locations/:id/customers",
            "GET/PUT /api/locations/:id/carriers",
            "GET /api/locations/export",
            "cross-company",
            "guessed",
            "not_found",
            "location_tenant_isolation_contract_scopes_route_families_and_guessed_ids",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location tenant isolation route doc {expected}"
            );
        }
    }

    #[test]
    fn location_database_table_foundation_covers_company_scoped_storage() {
        let migration =
            include_str!("../../../backend/migrations/0284_location_database_table_foundation.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "create table if not exists locations",
            "create table if not exists contacts",
            "create table if not exists location_hours",
            "create table if not exists location_calendars",
            "create table if not exists location_appointment_rules",
            "create table if not exists location_access_rules",
            "create table if not exists location_geofences",
            "create table if not exists location_geofence_events",
            "create table if not exists location_customer_links",
            "create table if not exists location_carrier_links",
            "create table if not exists location_document_links",
            "create table if not exists location_notes",
            "create table if not exists location_audit_events",
        ] {
            assert!(
                migration.contains(expected),
                "missing location foundation table {expected}"
            );
        }

        for table in [
            "locations",
            "contacts",
            "location_hours",
            "location_calendars",
            "location_appointment_rules",
            "location_access_rules",
            "location_geofences",
            "location_geofence_events",
            "location_customer_links",
            "location_carrier_links",
            "location_document_links",
            "location_notes",
            "location_audit_events",
        ] {
            let table_start = migration
                .find(&format!("create table if not exists {table}"))
                .unwrap_or_else(|| panic!("missing create table block for {table}"));
            let table_slice = &migration[table_start..];
            assert!(
                table_slice.contains("company_name text not null"),
                "missing company_name text not null on {table}"
            );
        }

        for expected in [
            "foreign key (company_name, location_id) references locations(company_name, id)",
            "not valid",
            "location_hours_location_company_fk",
            "location_calendars_location_company_fk",
            "location_appointment_rules_location_company_fk",
            "location_access_rules_location_company_fk",
            "location_geofences_location_company_fk",
            "location_geofence_events_location_company_fk",
            "location_customer_links_location_company_fk",
            "location_carrier_links_location_company_fk",
            "location_document_links_location_company_fk",
            "location_notes_location_company_fk",
            "location_audit_events_location_company_fk",
        ] {
            assert!(
                migration.contains(expected),
                "missing safe Location foundation FK detail {expected}"
            );
        }

        for expected in [
            "Rollback notes:",
            "export durable audit and note evidence",
            "Do not drop shared locations or contacts",
            "Foreign keys are created as NOT VALID",
            "validate them after tenant cleanup",
        ] {
            assert!(
                migration.contains(expected),
                "missing Location foundation rollback note {expected}"
            );
        }

        for expected in [
            "Location database table foundation",
            "0284_location_database_table_foundation.sql",
            "locations",
            "contacts",
            "location_hours",
            "location_calendars",
            "location_appointment_rules",
            "location_access_rules",
            "location_geofences",
            "location_geofence_events",
            "location_customer_links",
            "location_carrier_links",
            "location_document_links",
            "location_notes",
            "location_audit_events",
            "company_name text not null",
            "NOT VALID",
            "Rollback notes",
            "51",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Location foundation API route doc {expected}"
            );
        }
    }

    #[test]
    fn location_query_indexes_cover_filters_search_and_pagination_plans() {
        let migration = include_str!("../../../backend/migrations/0285_location_query_indexes.sql");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "locations_query_company_updated_idx",
            "locations_query_company_name_idx",
            "locations_query_company_type_idx",
            "locations_query_company_status_idx",
            "locations_query_company_city_state_idx",
            "locations_query_company_state_idx",
            "locations_query_company_postal_code_idx",
            "locations_query_company_timezone_idx",
            "locations_query_company_owner_idx",
            "locations_query_company_geocode_state_idx",
            "locations_query_company_geofence_missing_idx",
            "locations_query_linked_customer_ids_gin",
            "locations_query_linked_carrier_ids_gin",
            "contacts_location_company_entity_idx",
            "location_customer_links_query_location_idx",
            "location_customer_links_query_customer_idx",
            "location_carrier_links_query_location_idx",
            "location_carrier_links_query_carrier_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing Location query index {expected}"
            );
        }

        for expected in [
            "locations_search_name_trgm_idx",
            "locations_search_address_trgm_idx",
            "locations_search_city_trgm_idx",
            "locations_search_state_trgm_idx",
            "locations_search_postal_code_trgm_idx",
            "contacts_location_search_trgm_idx",
            "customers_location_search_name_trgm_idx",
            "carriers_location_search_name_trgm_idx",
            "gin_trgm_ops",
            "create extension if not exists pg_trgm",
        ] {
            assert!(
                migration.contains(expected),
                "missing Location search index {expected}"
            );
        }

        for expected in [
            "company_name, updated_at desc, id",
            "company_name, lower(name), id",
            "company_name, status, updated_at desc, id",
            "company_name, location_type, updated_at desc, id",
            "company_name, lower(owner), updated_at desc, id",
            "company_name, geocode_state, geocode_required, updated_at desc, id",
            "route limit and",
            "cursor",
            "Expected query plans:",
            "Rollback notes:",
        ] {
            assert!(
                migration.contains(expected),
                "missing Location query plan or pagination detail {expected}"
            );
        }

        for expected in [
            "Location query indexes",
            "0285_location_query_indexes.sql",
            "company, name, type, status, city, state, postal code, timezone, owner, customer link, carrier link, geocode state, and updated date",
            "facility name, address, city, state, postal code, contact, customer, and carrier",
            "Expected query plans",
            "Pagination performance",
            "GET /api/locations",
            "GET /api/locations/export",
            "51",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing Location query index API route doc {expected}"
            );
        }
    }

    #[test]
    fn location_create_audit_event_records_route_operation_company_and_required_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(191),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let record = LocationRecord {
            id: Uuid::from_u128(192),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        let event = location_create_audit_event(
            &user,
            "Saber Logistics",
            &record,
            &request,
            Some("corr-9"),
        );

        assert_eq!(event.route, "POST /api/locations");
        assert_eq!(event.operation, "location_create");
        assert_eq!(event.result_type.as_deref(), Some("location"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-9"));
        assert_eq!(event.filters["after"]["facility_name"], "Dock 9");
        assert_eq!(event.filters["after"]["location_type"], "warehouse");
        assert_eq!(event.filters["after"]["location_type_label"], "Warehouse");
        assert_eq!(event.filters["after"]["status"], "Active");
        assert_eq!(event.filters["after"]["address"], "100 Market St");
        assert_eq!(event.filters["after"]["timezone"], "America/Chicago");
    }

    #[test]
    fn location_idempotency_audit_event_records_key_hash_response_and_correlation() {
        let reservation = LocationIdempotencyReservation {
            id: Uuid::from_u128(290),
            user_id: Uuid::from_u128(291),
            company_name: "Saber Logistics".to_string(),
            route: "PATCH /api/locations/:id",
            idempotency_key: "location-key-123".to_string(),
            request_hash: "abc123hash".to_string(),
        };
        let response_summary = location_idempotency_response_summary(
            StatusCode::OK,
            "application/json",
            None,
            Some(&json!({
                "location": { "id": "loc-1", "name": "Dock 9" },
                "changed_fields": ["name"]
            })),
            128,
        );

        let event =
            location_idempotency_audit_event(&reservation, &response_summary, Some("corr-290"));

        assert_eq!(event.route, "PATCH /api/locations/:id");
        assert_eq!(event.operation, "location_idempotency_response_recorded");
        assert_eq!(event.result_type.as_deref(), Some("location_idempotency"));
        let expected_record_id = reservation.id.to_string();
        assert_eq!(
            event.record_id.as_deref(),
            Some(expected_record_id.as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-290"));
        assert_eq!(event.filters["idempotency_key"], "location-key-123");
        assert_eq!(event.filters["request_hash"], "abc123hash");
        assert_eq!(event.filters["response_summary"]["http_status"], 200);
        assert_eq!(event.filters["response_summary"]["body_bytes"], 128);
        assert_eq!(
            event.filters["response_summary"]["json_shape"]["keys"],
            json!(["changed_fields", "location"])
        );
        assert_eq!(event.filters["sensitive_values_redacted"], true);
        assert!(!event.filters.to_string().contains("secret"));
    }

    #[test]
    fn location_mutation_audit_contract_covers_all_mutation_and_export_routes() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let covered_routes = [
            "POST /api/locations",
            "GET /api/locations/export",
            "POST /api/locations/import",
            "PATCH /api/locations/:id",
            "PATCH /api/locations/:id/address-correction",
            "POST /api/locations/:id/geocode",
            "POST /api/locations/:id/timezone",
            "POST /api/locations/:id/block",
            "POST /api/locations/:id/block/restore",
            "POST /api/locations/:id/needs-review",
            "POST /api/locations/:id/needs-review/complete",
            "POST /api/locations/:id/archive",
            "POST /api/locations/:id/archive/restore",
            "POST /api/locations/:id/tasks",
            "POST /api/locations/:id/duplicate-review",
            "POST /api/locations/:id/merge",
            "PUT /api/locations/:id/customers",
            "PUT /api/locations/:id/carriers",
            "PUT /api/locations/:id/documents",
            "PUT /api/locations/:id/instructions",
            "POST /api/locations/:id/contacts",
            "PATCH /api/locations/:id/contacts/:contact_id",
            "PUT /api/locations/:id/hours",
            "PUT /api/locations/:id/calendar",
            "PUT /api/locations/:id/appointment-rules",
            "PUT /api/locations/:id/access-rules",
            "PUT /api/locations/:id/geofence",
            "PUT /api/locations/:id/restricted-instructions",
        ];

        for route in covered_routes {
            assert!(
                source.contains(&format!(".with_route(\"{route}\")")),
                "missing Location audit route contract {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing Location audit route doc {route}"
            );
        }

        for expected in [
            "write_location_idempotency_audit",
            "location_idempotency_audit_event",
            "location_idempotency_response_summary",
            "idempotency_key",
            "request_hash",
            "response_summary",
            "sensitive_values_redacted",
            "changed_fields",
            "with_correlation_id",
            "Location audit events",
        ] {
            assert!(
                source.contains(expected) || route_docs.contains(expected),
                "missing Location audit contract {expected}"
            );
        }
    }

    #[test]
    fn location_address_validation_normalizes_original_and_flags_invalid_components() {
        let valid = validate_location_address(
            Some("  100   Market St  "),
            Some("  dallas "),
            Some(" tx "),
            Some(" 75001-1234 "),
            Some(" united states "),
        )
        .expect("valid address");

        assert_eq!(valid.original_address, "100   Market St");
        assert_eq!(
            valid.normalized_address,
            "100 Market St, Dallas, TX 75001-1234, US"
        );
        assert_eq!(valid.validation_state, "valid");
        assert!(!valid.correction_required);
        assert!(valid.validation_errors.is_empty());

        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("Texas"),
                Some("75001"),
                Some("US")
            )
            .unwrap_err(),
            "invalid_location_state"
        );
        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("TX"),
                Some("7500"),
                Some("US")
            )
            .unwrap_err(),
            "invalid_location_postal_code"
        );
        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("TX"),
                Some("75001"),
                Some("United States of America")
            )
            .unwrap_err(),
            "invalid_location_country"
        );
    }

    #[test]
    fn location_create_audit_records_address_validation_evidence() {
        let record = LocationRecord {
            id: Uuid::from_u128(193),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("  100   Market St  ".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        let snapshot = location_create_audit_snapshot(&record, &request);

        assert_eq!(snapshot["original_address"], "100   Market St");
        assert_eq!(
            snapshot["normalized_address"],
            "100 Market St, Dallas, TX 75001, US"
        );
        assert_eq!(snapshot["address_validation_state"], "valid");
        assert_eq!(snapshot["address_correction_required"], false);
        assert_eq!(
            snapshot["address_correction_route"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn location_address_correction_route_contract_validates_persists_and_audits() {
        let source = include_str!("locations.rs");

        assert!(
            source.contains(".route(\"/:id/address-correction\", patch(correct_location_address))")
        );
        assert!(source.contains("struct LocationAddressCorrectionRequest"));
        assert!(source.contains("validate_location_address_correction_request"));
        assert!(source.contains("location_address_correction_reason_required"));
        assert!(source.contains("location_address_correction"));
        assert!(source.contains("original_address"));
        assert!(source.contains("normalized_address"));
        assert!(source.contains("address_validation_state"));
        assert!(source.contains("address_correction_required"));
        assert!(source.contains("address_validation_errors"));
    }

    #[test]
    fn location_geocode_validation_classifies_missing_low_confidence_and_valid_results() {
        let missing =
            validate_location_geocode(None, None, None, Some("mapbox")).expect("missing geocode");
        assert_eq!(missing.geocode_state, "missing");
        assert!(missing.geocode_required);

        assert_eq!(
            validate_location_geocode(Some(95.0), Some(-96.8), Some(0.9), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_latitude"
        );
        assert_eq!(
            validate_location_geocode(Some(32.9), Some(-181.0), Some(0.9), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_longitude"
        );
        assert_eq!(
            validate_location_geocode(Some(32.9), Some(-96.8), Some(1.4), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_geocode_confidence"
        );

        let low = validate_location_geocode(Some(32.9), Some(-96.8), Some(0.61), Some("mapbox"))
            .expect("low confidence geocode");
        assert_eq!(low.geocode_state, "low_confidence");
        assert!(low.geocode_required);
        assert_eq!(low.geocode_source.as_deref(), Some("mapbox"));

        let valid = validate_location_geocode(Some(32.9), Some(-96.8), Some(0.92), Some("mapbox"))
            .expect("valid geocode");
        assert_eq!(valid.geocode_state, "valid");
        assert!(!valid.geocode_required);
    }

    #[test]
    fn location_geocode_redacts_precise_coordinates_without_permission() {
        let geocode = LocationGeocodeSummary {
            latitude: Some(32.9),
            longitude: Some(-96.8),
            confidence: Some(0.92),
            source: Some("mapbox".to_string()),
            geocoded_at: Some(chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap()),
            state: "valid".to_string(),
            required: false,
        };
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(2101),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.coordinates".to_string()],
            ..restricted.clone()
        };

        let redacted = location_geocode_response(&geocode, &restricted);
        assert_eq!(redacted["latitude"], serde_json::Value::Null);
        assert_eq!(redacted["longitude"], serde_json::Value::Null);
        assert_eq!(redacted["coordinates_restricted"], true);

        let visible = location_geocode_response(&geocode, &allowed);
        assert_eq!(visible["latitude"], 32.9);
        assert_eq!(visible["longitude"], -96.8);
        assert_eq!(visible["coordinates_restricted"], false);
    }

    #[test]
    fn location_geocode_route_contract_persists_and_audits_lookup_results() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/geocode\", post(update_location_geocode))"));
        assert!(source.contains("struct LocationGeocodeUpdateRequest"));
        assert!(source.contains("latitude"));
        assert!(source.contains("longitude"));
        assert!(source.contains("geocode_confidence"));
        assert!(source.contains("geocode_source"));
        assert!(source.contains("geocoded_at"));
        assert!(source.contains("geocode_state"));
        assert!(source.contains("geocode_required"));
        assert!(source.contains("location_geocode_update"));
        assert!(source.contains("locations.coordinates"));
    }

    #[test]
    fn location_timezone_validation_derives_flags_invalid_and_requires_override_reason() {
        assert_eq!(
            validate_location_timezone(Some("America/Chicago"), None, None)
                .expect("valid timezone")
                .timezone_state,
            "valid"
        );
        assert_eq!(
            validate_location_timezone(Some("Mars/Base"), None, None).unwrap_err(),
            "invalid_location_timezone"
        );

        let derived_from_geocode = derive_location_timezone(Some(32.9), Some(-96.8), None)
            .expect("timezone from coordinates");
        assert_eq!(
            derived_from_geocode.timezone.as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(derived_from_geocode.timezone_source, "geocode");
        assert!(!derived_from_geocode.timezone_required);

        let derived_from_address =
            derive_location_timezone(None, None, Some("TX")).expect("timezone from address");
        assert_eq!(
            derived_from_address.timezone.as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(derived_from_address.timezone_source, "address");

        assert_eq!(
            validate_location_timezone(Some("America/Denver"), Some("America/Chicago"), None)
                .unwrap_err(),
            "location_timezone_override_reason_required"
        );
        let override_timezone = validate_location_timezone(
            Some("America/Denver"),
            Some("America/Chicago"),
            Some("Facility uses mountain dispatch schedule"),
        )
        .expect("manual override with reason");
        assert_eq!(override_timezone.timezone_state, "manual_override");
        assert_eq!(
            override_timezone.timezone_override_reason.as_deref(),
            Some("Facility uses mountain dispatch schedule")
        );
    }

    #[test]
    fn location_timezone_route_contract_persists_and_audits_manual_overrides() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/timezone\", post(update_location_timezone))"));
        assert!(source.contains("struct LocationTimezoneUpdateRequest"));
        assert!(source.contains("timezone_source"));
        assert!(source.contains("timezone_state"));
        assert!(source.contains("timezone_required"));
        assert!(source.contains("timezone_override_reason"));
        assert!(source.contains("location_timezone_update"));
        assert!(source.contains("location_timezone_override_reason_required"));
        assert!(source.contains("invalid_location_timezone"));
    }

    #[test]
    fn location_duplicate_detection_scores_address_name_coordinates_and_links() {
        let base_customer = Uuid::from_u128(3001);
        let base_carrier = Uuid::from_u128(3002);
        let profile = LocationDuplicateProfile {
            id: Uuid::from_u128(3003),
            name: "Dock 9".to_string(),
            normalized_address: Some("100 Market St, Dallas, TX 75001, US".to_string()),
            latitude: Some(32.91),
            longitude: Some(-96.81),
            linked_customer_ids: vec![base_customer],
            linked_carrier_ids: vec![base_carrier],
        };
        let candidate = LocationDuplicateProfile {
            id: Uuid::from_u128(3004),
            name: "dock 9".to_string(),
            normalized_address: Some("100 Market St, Dallas, TX 75001, US".to_string()),
            latitude: Some(32.9102),
            longitude: Some(-96.8102),
            linked_customer_ids: vec![base_customer],
            linked_carrier_ids: vec![base_carrier],
        };

        let result =
            location_duplicate_candidate_match(&profile, &candidate).expect("duplicate candidate");

        assert_eq!(result.candidate_location_id, candidate.id);
        assert_eq!(result.duplicate_state, "candidate");
        assert!(result.score >= 90);
        assert!(result
            .match_reasons
            .contains(&"normalized_address".to_string()));
        assert!(result.match_reasons.contains(&"facility_name".to_string()));
        assert!(result.match_reasons.contains(&"coordinates".to_string()));
        assert!(result
            .match_reasons
            .contains(&"linked_customer".to_string()));
        assert!(result.match_reasons.contains(&"linked_carrier".to_string()));
    }

    #[test]
    fn location_duplicate_review_route_contract_records_decisions_without_merging() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/duplicate-candidates\""));
        assert!(source.contains("get(list_location_duplicate_candidates)"));
        assert!(source.contains("\"/:id/duplicate-review\""));
        assert!(source.contains("post(review_location_duplicate_candidate)"));
        assert!(source.contains("struct LocationDuplicateCandidate"));
        assert!(source.contains("struct LocationDuplicateReviewRequest"));
        assert!(source.contains("location_duplicate_review"));
        assert!(source.contains("duplicate_review_action"));
        assert!(source.contains("merge_ready"));
        assert!(source.contains("ignored"));
        assert!(source.contains("merge_performed: false"));
    }

    #[test]
    fn location_merge_validation_requires_distinct_duplicate_reason_and_confirmation() {
        let retained = Uuid::from_u128(4001);
        let duplicate = Uuid::from_u128(4002);

        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: None,
                    reason: Some("Duplicate facility".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_duplicate_required"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(retained),
                    reason: Some("Duplicate facility".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_self_reference"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(duplicate),
                    reason: Some(" ".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_reason_required"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(duplicate),
                    reason: Some("Duplicate facility".to_string()),
                    confirm: false,
                },
            )
            .expect("preview request")
            .confirm,
            false
        );
    }

    #[test]
    fn location_merge_route_contract_requires_admin_preview_and_irreversible_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/merge\", post(merge_location))"));
        assert!(source.contains("struct LocationMergeRequest"));
        assert!(source.contains("struct LocationMergeImpactSummary"));
        assert!(source.contains("location_can_merge"));
        assert!(source.contains("locations.admin"));
        assert!(source.contains("location_merge_preview"));
        assert!(source.contains("location_merge_committed"));
        assert!(source.contains("irreversible"));
        assert!(source.contains("affected_loads"));
        assert!(source.contains("affected_customers"));
        assert!(source.contains("affected_carriers"));
        assert!(source.contains("affected_documents"));
        assert!(source.contains("affected_tasks"));
        assert!(source.contains("affected_geofence_events"));
        assert!(source.contains("affected_audit_records"));
    }

    #[test]
    fn location_contact_validation_supports_required_roles_methods_and_flags() {
        for (input, expected) in [
            ("shipping", "shipping"),
            ("receiving", "receiving"),
            ("appointment desk", "appointment_desk"),
            ("guard shack", "guard_shack"),
            ("dock supervisor", "dock_supervisor"),
            ("after-hours", "after_hours"),
            ("billing/admin", "billing_admin"),
            ("escalation", "escalation"),
        ] {
            assert_eq!(
                normalize_location_contact_role(Some(input)).as_deref(),
                Some(expected)
            );
        }
        assert!(normalize_location_contact_role(Some("driver")).is_none());
        assert_eq!(
            normalize_location_contact_method(Some("sms")).as_deref(),
            Some("sms")
        );
        assert!(normalize_location_contact_method(Some("fax")).is_none());

        let missing_name = LocationContactCreateRequest {
            role: Some("shipping".to_string()),
            email: Some("ship@example.com".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_create_request(&missing_name).unwrap_err(),
            "location_contact_name_required"
        );

        let invalid_role = LocationContactCreateRequest {
            name: Some("Dock desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("ship@example.com".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_create_request(&invalid_role).unwrap_err(),
            "invalid_location_contact_role"
        );

        let valid = LocationContactCreateRequest {
            name: Some("Dock desk".to_string()),
            role: Some("Appointment Desk".to_string()),
            email: Some("dock@example.com".to_string()),
            preferred_communication_method: Some("email".to_string()),
            inactive: Some(true),
            do_not_contact: Some(false),
            ..Default::default()
        };
        assert!(validate_location_contact_create_request(&valid).is_ok());
    }

    #[test]
    fn location_contact_routes_mount_list_create_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/contacts\""));
        assert!(source.contains("get(list_location_contacts).post(create_location_contact)"));
        assert!(source.contains("struct LocationContactRecord"));
        assert!(source.contains("struct LocationContactCreateRequest"));
        assert!(source.contains("location_contact_create"));
        assert!(source.contains("preferred_communication_method"));
        assert!(source.contains("do_not_contact"));
        assert!(source.contains("active"));
        assert!(source.contains("entity_type = 'location'"));
    }

    #[test]
    fn location_contact_update_validation_checks_fields_and_noop_state() {
        let empty = LocationContactUpdateRequest::default();
        assert_eq!(
            validate_location_contact_update_request(&empty).unwrap_err(),
            "location_contact_update_no_changes"
        );

        let invalid_email = LocationContactUpdateRequest {
            email: Some("bad email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_update_request(&invalid_email).unwrap_err(),
            "invalid_location_contact_email"
        );

        let invalid_phone = LocationContactUpdateRequest {
            phone: Some("12".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_update_request(&invalid_phone).unwrap_err(),
            "invalid_location_contact_phone"
        );

        let invalid_method = LocationContactUpdateRequest {
            preferred_communication_method: Some("fax".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_update_request(&invalid_method).unwrap_err(),
            "invalid_location_contact_method"
        );

        let valid = LocationContactUpdateRequest {
            role: Some("guard shack".to_string()),
            preferred_communication_method: Some("phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            ..Default::default()
        };
        assert!(validate_location_contact_update_request(&valid).is_ok());
    }

    #[test]
    fn location_contact_update_permission_gates_sensitive_contact_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(840),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let sensitive_update = LocationContactUpdateRequest {
            email: Some("dock@example.com".to_string()),
            phone: Some("2145550100".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_location_contact_update_permission(&user, &sensitive_update).unwrap_err(),
            "location_contact_sensitive_forbidden"
        );
    }

    #[test]
    fn location_contact_update_routes_mount_validation_scope_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/contacts/:contact_id\""));
        assert!(source.contains("patch(update_location_contact)"));
        assert!(source.contains("struct LocationContactUpdateRequest"));
        assert!(source.contains("struct LocationContactUpdateResponse"));
        assert!(source.contains("validate_location_contact_update_request"));
        assert!(source.contains("validate_location_contact_update_permission"));
        assert!(source.contains("locations.contacts.sensitive"));
        assert!(source.contains("and entity_type = 'location'"));
        assert!(source.contains("and entity_id = $2"));
        assert!(source.contains("and id = $3"));
        assert!(source.contains("location_contact_update"));
        assert!(source.contains("PATCH /api/locations/:id/contacts/:contact_id"));
        assert!(source.contains("location_contact_update_audit_failed"));
    }

    #[test]
    fn location_customer_links_are_route_owned_scoped_rule_aware_and_audited() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0233_location_customer_links.sql");

        for expected in [
            "\"/:id/customers\"",
            "get(list_location_customers).put(update_location_customers)",
            "struct LocationCustomerLinkRecord",
            "struct LocationCustomerLinksUpdateRequest",
            "location_customer_links",
            "validate_location_customer_company_scope",
            "location_customer_not_found",
            "appointment_rules",
            "access_rules",
            "linked_customer_ids = $3",
            "location_customers_update",
            "PUT /api/locations/:id/customers",
            "location_customers_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location customer link contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/customers",
            "PUT  /api/locations/:id/customers",
            "Location linked customers",
            "location_customer_links",
            "location_customer_not_found",
            "backend/migrations/0233_location_customer_links.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location customer route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_customer_links",
            "location_id uuid not null references locations(id) on delete cascade",
            "customer_id uuid not null references customers(id) on delete cascade",
            "location_customer_links_unique_idx",
            "location_customer_links_location_idx",
            "location_customer_links_customer_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location customer migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_customer_link_validation_rejects_duplicates_bad_rules_and_relationships() {
        let customer_id = Uuid::from_u128(901);
        let valid = LocationCustomerLinksUpdateRequest {
            customers: vec![LocationCustomerLinkUpdateItem {
                customer_id,
                relationship_type: Some("preferred".to_string()),
                active: Some(true),
                appointment_rules: Some(json!({"appointment_required": true})),
                access_rules: Some(json!({"gate": "north"})),
                notes: Some("Customer-specific gate".to_string()),
            }],
        };
        let normalized = validate_location_customer_links_update(&valid).expect("valid links");
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].relationship_type, "preferred");
        assert_eq!(
            normalized[0].notes.as_deref(),
            Some("Customer-specific gate")
        );

        let duplicate = LocationCustomerLinksUpdateRequest {
            customers: vec![
                LocationCustomerLinkUpdateItem {
                    customer_id,
                    ..Default::default()
                },
                LocationCustomerLinkUpdateItem {
                    customer_id,
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_location_customer_links_update(&duplicate).unwrap_err(),
            "duplicate_location_customer_link"
        );

        let bad_relationship = LocationCustomerLinksUpdateRequest {
            customers: vec![LocationCustomerLinkUpdateItem {
                customer_id,
                relationship_type: Some("mystery".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_customer_links_update(&bad_relationship).unwrap_err(),
            "invalid_location_customer_relationship"
        );

        let bad_rules = LocationCustomerLinksUpdateRequest {
            customers: vec![LocationCustomerLinkUpdateItem {
                customer_id,
                appointment_rules: Some(json!(["not", "object"])),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_customer_links_update(&bad_rules).unwrap_err(),
            "invalid_location_customer_appointment_rules"
        );
    }

    #[test]
    fn location_carrier_links_are_route_owned_scoped_rule_aware_and_audited() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../../backend/migrations/0216_location_carrier_links.sql");

        for expected in [
            "\"/:id/carriers\"",
            "get(list_location_carriers).put(update_location_carriers)",
            "struct LocationCarrierLinkRecord",
            "struct LocationCarrierLinksUpdateRequest",
            "location_carrier_links",
            "validate_location_carrier_company_scope",
            "location_carrier_not_found",
            "terminal_rules",
            "yard_rules",
            "shop_rules",
            "linked_carrier_ids = $3",
            "location_carriers_update",
            "PUT /api/locations/:id/carriers",
            "location_carriers_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location carrier link contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/carriers",
            "PUT  /api/locations/:id/carriers",
            "Location linked carriers",
            "location_carrier_links",
            "location_carrier_not_found",
            "backend/migrations/0216_location_carrier_links.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location carrier route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_carrier_links",
            "location_id uuid not null references locations(id) on delete cascade",
            "carrier_id uuid not null references carriers(id) on delete cascade",
            "terminal_rules jsonb not null default '{}'::jsonb",
            "yard_rules jsonb not null default '{}'::jsonb",
            "shop_rules jsonb not null default '{}'::jsonb",
            "location_carrier_links_unique_idx",
            "location_carrier_links_location_idx",
            "location_carrier_links_carrier_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location carrier migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_carrier_link_validation_rejects_duplicates_bad_rules_and_relationships() {
        let carrier_id = Uuid::from_u128(951);
        let valid = LocationCarrierLinksUpdateRequest {
            carriers: vec![LocationCarrierLinkUpdateItem {
                carrier_id,
                relationship_type: Some("maintenance shop".to_string()),
                active: Some(true),
                terminal_rules: Some(json!({"dispatch_window": "24x7"})),
                yard_rules: Some(json!({"drop_trailer_allowed": true})),
                shop_rules: Some(json!({"pm_slots": true})),
                notes: Some("Carrier-specific terminal".to_string()),
            }],
        };
        let normalized = validate_location_carrier_links_update(&valid).expect("valid links");
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].relationship_type, "maintenance_shop");
        assert_eq!(
            normalized[0].notes.as_deref(),
            Some("Carrier-specific terminal")
        );

        let duplicate = LocationCarrierLinksUpdateRequest {
            carriers: vec![
                LocationCarrierLinkUpdateItem {
                    carrier_id,
                    ..Default::default()
                },
                LocationCarrierLinkUpdateItem {
                    carrier_id,
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_location_carrier_links_update(&duplicate).unwrap_err(),
            "duplicate_location_carrier_link"
        );

        let bad_relationship = LocationCarrierLinksUpdateRequest {
            carriers: vec![LocationCarrierLinkUpdateItem {
                carrier_id,
                relationship_type: Some("mystery".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_carrier_links_update(&bad_relationship).unwrap_err(),
            "invalid_location_carrier_relationship"
        );

        let bad_rules = LocationCarrierLinksUpdateRequest {
            carriers: vec![LocationCarrierLinkUpdateItem {
                carrier_id,
                shop_rules: Some(json!(["not", "object"])),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_carrier_links_update(&bad_rules).unwrap_err(),
            "invalid_location_carrier_shop_rules"
        );
    }

    #[test]
    fn location_load_history_is_bounded_route_owned_and_documented() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/load-history\"",
            "get(list_location_load_history)",
            "struct LocationLoadHistoryRecord",
            "struct LocationLoadHistoryQuery",
            "fetch_location_load_history",
            "origin_location_id = $2",
            "destination_location_id = $2",
            "tracking_geofence_configurations",
            "load_appointments",
            "load_detention_events",
            "dwell_minutes",
            "load_history_limit",
            "'/loads/' || loads.id::text as load_route",
            "location_load_history_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location load history contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/load-history",
            "GET /api/locations/:id/load-history",
            "Location load history",
            "pickup, delivery, yard, terminal, and shop",
            "load_history_limit",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location load history route doc {expected}"
            );
        }
    }

    #[test]
    fn location_load_history_limit_is_clamped_for_bounded_rows() {
        assert_eq!(location_load_history_limit(None), 25);
        assert_eq!(location_load_history_limit(Some(0)), 25);
        assert_eq!(location_load_history_limit(Some(10)), 10);
        assert_eq!(location_load_history_limit(Some(500)), 100);
    }

    #[test]
    fn location_open_loads_are_bounded_filtered_route_owned_and_documented() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/open-loads\"",
            "get(list_location_open_loads)",
            "struct LocationOpenLoadRecord",
            "struct LocationOpenLoadsQuery",
            "fetch_location_open_loads",
            "normalize_location_open_load_activity",
            "location_open_loads_limit",
            "not in ('delivered', 'closed', 'cancelled', 'canceled', 'archived')",
            "ranked_stops.activity_type = $3",
            "$3::text = 'appointment'",
            "'/loads/' || loads.id::text as load_route",
            "'/tracking?selected_id=' || loads.id::text as tracking_route",
            "location_open_loads_query_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location open loads contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/open-loads",
            "GET /api/locations/:id/open-loads",
            "Location open loads",
            "activity={pickup|delivery|yard|terminal|appointment|all}",
            "tracking_route",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location open loads route doc {expected}"
            );
        }
    }

    #[test]
    fn location_open_load_filters_and_limits_are_normalized() {
        assert_eq!(location_open_loads_limit(None), 25);
        assert_eq!(location_open_loads_limit(Some(-3)), 25);
        assert_eq!(location_open_loads_limit(Some(75)), 75);
        assert_eq!(location_open_loads_limit(Some(250)), 100);
        assert_eq!(
            normalize_location_open_load_activity(Some(" Pickup ")).unwrap(),
            Some("pickup".to_string())
        );
        assert_eq!(
            normalize_location_open_load_activity(Some("all")).unwrap(),
            None
        );
        assert_eq!(
            normalize_location_open_load_activity(Some("appointment")).unwrap(),
            Some("appointment".to_string())
        );
        assert_eq!(
            normalize_location_open_load_activity(Some("shop")).unwrap_err(),
            "invalid_location_open_load_activity"
        );
    }

    #[test]
    fn location_risk_flags_are_route_owned_documented_and_table_visible() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let frontend = include_str!("../../../frontend/src/pages/locations.rs");

        for expected in [
            "\"/:id/risk-flags\"",
            "get(get_location_risk_flags)",
            "struct LocationRiskFlagRecord",
            "struct LocationRiskFlagsResponse",
            "struct LocationRiskFlagInputs",
            "fetch_location_risk_flag_inputs",
            "location_risk_flags_from_inputs",
            "location_risk_score",
            "location_detention_risk_label",
            "location_risk_flags_query_failed",
            "risk_flags",
            "location_appointment_rules",
            "location_access_rules",
            "location_restricted_instructions",
            "load_detention_events",
            "missed_appointment_count",
        ] {
            assert!(
                source.contains(expected),
                "missing location risk flag contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/risk-flags",
            "GET /api/locations/:id/risk-flags",
            "Location risk flags",
            "missing_geocode",
            "invalid_timezone",
            "appointment_required_without_method",
            "low_address_confidence",
            "missing_restrictions",
            "location_risk_flags_query_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location risk route doc {expected}"
            );
        }

        assert!(frontend.contains("\"Risk\""));
        assert!(frontend.contains("optional_value(location.risk_flags.clone())"));
    }

    #[test]
    fn location_risk_flags_map_requested_operator_risks() {
        let location_id = Uuid::from_u128(990);
        let inputs = LocationRiskFlagInputs {
            missing_geocode: true,
            invalid_timezone: true,
            missing_hours: true,
            appointment_required_without_method: true,
            no_contact: true,
            blocked_status: true,
            duplicate_candidate: true,
            high_detention: true,
            missed_appointments: true,
            low_address_confidence: true,
            missing_restrictions: true,
            detention_event_count: 5,
            location_load_count: 10,
            missed_appointment_count: 2,
        };

        let flags = location_risk_flags_from_inputs(location_id, &inputs);
        let codes = flags
            .iter()
            .map(|flag| flag.code.as_str())
            .collect::<Vec<_>>();

        for expected in [
            "missing_geocode",
            "invalid_timezone",
            "missing_hours",
            "appointment_required_without_method",
            "no_contact",
            "blocked_status",
            "duplicate_candidate",
            "high_detention",
            "missed_appointments",
            "low_address_confidence",
            "missing_restrictions",
        ] {
            assert!(codes.contains(&expected), "missing risk code {expected}");
        }
        assert!(flags
            .iter()
            .any(|flag| flag.label == "Blocked location" && flag.severity == "critical"));
        assert!(flags
            .iter()
            .any(|flag| flag.route.as_deref()
                == Some("/tasks?related_type=location&related=00000000-0000-0000-0000-0000000003de&condition=missed_appointment")));
        assert_eq!(
            location_detention_risk_label(&inputs).as_deref(),
            Some("High")
        );
        assert!(location_risk_score(&flags) >= 50);
    }

    #[test]
    fn location_data_quality_checks_are_route_owned_documented_and_grouped() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/data-quality\"",
            "get(get_location_data_quality)",
            "struct LocationDataQualityIssue",
            "struct LocationDataQualityResponse",
            "struct LocationDataQualityInputs",
            "fetch_location_data_quality_inputs",
            "location_data_quality_issues_from_inputs",
            "location_data_quality_query_failed",
            "missing_required_fields",
            "invalid_address",
            "missing_appointment_contact",
            "impossible_coordinates",
            "location_hours",
            "location_appointment_rules",
            "location_access_rules",
        ] {
            assert!(
                source.contains(expected),
                "missing location data quality contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/data-quality",
            "GET /api/locations/:id/data-quality",
            "Location data quality checks",
            "missing_required_fields",
            "invalid_address",
            "invalid_timezone",
            "missing_geocode",
            "missing_hours",
            "duplicate_candidate",
            "missing_appointment_contact",
            "missing_access_rules",
            "impossible_coordinates",
            "location_data_quality_query_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location data quality route doc {expected}"
            );
        }
    }

    #[test]
    fn location_data_quality_issues_map_requested_checks_and_routes() {
        let location_id = Uuid::from_u128(991);
        let inputs = LocationDataQualityInputs {
            owner: Some("Ops".to_string()),
            customer: Some("Acme Foods".to_string()),
            carrier: Some("Blue Line".to_string()),
            location_type: Some("warehouse".to_string()),
            region: Some("Dallas, TX".to_string()),
            status: Some("needs_review".to_string()),
            missing_required_fields: true,
            invalid_address: true,
            invalid_timezone: true,
            missing_geocode: true,
            missing_hours: true,
            duplicate_candidate: true,
            missing_appointment_contact: true,
            missing_access_rules: true,
            impossible_coordinates: true,
        };

        let issues = location_data_quality_issues_from_inputs(location_id, &inputs);
        let codes = issues
            .iter()
            .map(|issue| issue.code.as_str())
            .collect::<Vec<_>>();

        for expected in [
            "missing_required_fields",
            "invalid_address",
            "invalid_timezone",
            "missing_geocode",
            "missing_hours",
            "duplicate_candidate",
            "missing_appointment_contact",
            "missing_access_rules",
            "impossible_coordinates",
        ] {
            assert!(
                codes.contains(&expected),
                "missing data quality code {expected}"
            );
        }

        assert_eq!(issues.len(), 9);
        assert!(issues
            .iter()
            .all(|issue| issue.owner.as_deref() == Some("Ops")));
        assert!(issues
            .iter()
            .any(|issue| issue.code == "impossible_coordinates"
                && issue.severity == "critical"
                && issue.correction_route
                    == "/locations/00000000-0000-0000-0000-0000000003df/geocode"));
        assert!(issues
            .iter()
            .any(|issue| issue.code == "missing_appointment_contact"
                && issue.correction_route
                    == "/locations/00000000-0000-0000-0000-0000000003df/appointment-rules"));
    }

    #[test]
    fn location_blocked_workflow_is_route_owned_documented_audited_and_migrated() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0276_location_block_workflow.sql");

        for expected in [
            "\"/:id/block\"",
            "get(get_location_block).post(post_location_block)",
            "\"/:id/block/restore\"",
            "post(post_location_block_restore)",
            "struct LocationBlockRecord",
            "struct LocationBlockRequest",
            "struct LocationBlockRestoreRequest",
            "fetch_location_block",
            "block_location",
            "restore_location_block",
            "validate_location_block_request",
            "validate_location_block_restore_request",
            "location_blocks_new_operational_use",
            "write_location_block_audit",
            "write_location_block_restore_audit",
            "location_block_audit_event",
            "location_block_restore_audit_event",
            "location_block_reason_required",
            "location_block_owner_required",
            "location_block_restore_reason_required",
            "location_block_not_active",
        ] {
            assert!(
                source.contains(expected),
                "missing location blocked workflow contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/block",
            "POST /api/locations/:id/block",
            "POST /api/locations/:id/block/restore",
            "Location blocked workflow",
            "location_block_records",
            "location_block_reason_required",
            "location_block_restore_reason_required",
            "location_block_not_active",
            "location_block_audit_failed",
            "location_block_restore_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location blocked workflow route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_block_records",
            "company_name text not null",
            "location_id uuid not null references locations(id) on delete cascade",
            "effective_date date not null",
            "expires_at date",
            "active boolean not null default true",
            "location_block_records_active_uidx",
            "location_block_records_company_location_idx",
            "location_block_records_owner_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location block migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_blocked_workflow_validates_dates_restore_and_operational_use() {
        let request = LocationBlockRequest {
            reason: Some("  Security gate closed  ".to_string()),
            owner: Some("  Ops Lead  ".to_string()),
            effective_date: Some("2026-06-06".to_string()),
            expires_at: Some("2026-06-10".to_string()),
            notes: Some("  notify dispatch  ".to_string()),
        };

        let normalized = validate_location_block_request(&request).unwrap();
        assert_eq!(normalized.reason, "Security gate closed");
        assert_eq!(normalized.owner, "Ops Lead");
        assert_eq!(
            normalized.effective_date,
            NaiveDate::from_ymd_opt(2026, 6, 6).unwrap()
        );
        assert_eq!(
            normalized.expires_at,
            Some(NaiveDate::from_ymd_opt(2026, 6, 10).unwrap())
        );
        assert_eq!(normalized.notes.as_deref(), Some("notify dispatch"));

        assert_eq!(
            validate_location_block_request(&LocationBlockRequest::default()).unwrap_err(),
            "location_block_reason_required"
        );
        assert_eq!(
            validate_location_block_request(&LocationBlockRequest {
                reason: Some("Reason".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_block_owner_required"
        );
        assert_eq!(
            validate_location_block_request(&LocationBlockRequest {
                reason: Some("Reason".to_string()),
                owner: Some("Owner".to_string()),
                effective_date: Some("tomorrow".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_block_effective_date_invalid"
        );
        assert_eq!(
            validate_location_block_request(&LocationBlockRequest {
                reason: Some("Reason".to_string()),
                owner: Some("Owner".to_string()),
                effective_date: Some("2026-06-10".to_string()),
                expires_at: Some("2026-06-09".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_block_expiration_invalid"
        );

        let restore = validate_location_block_restore_request(&LocationBlockRestoreRequest {
            restore_reason: Some("  Dock reopened  ".to_string()),
            restore_status: Some(" Needs Review ".to_string()),
            notes: Some("  supervisor approved  ".to_string()),
        })
        .unwrap();
        assert_eq!(restore.restore_reason, "Dock reopened");
        assert_eq!(restore.restore_status, "needs_review");
        assert_eq!(restore.notes.as_deref(), Some("supervisor approved"));
        assert_eq!(
            validate_location_block_restore_request(&LocationBlockRestoreRequest::default())
                .unwrap_err(),
            "location_block_restore_reason_required"
        );
        assert_eq!(
            validate_location_block_restore_request(&LocationBlockRestoreRequest {
                restore_reason: Some("Ready".to_string()),
                restore_status: Some("blocked".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_block_restore_status_invalid"
        );

        assert!(location_blocks_new_operational_use(Some("blocked"), false));
        assert!(location_blocks_new_operational_use(Some("active"), true));
        assert!(!location_blocks_new_operational_use(Some("active"), false));
    }

    #[test]
    fn location_blocked_workflow_audit_events_redact_reason_but_keep_evidence() {
        let actor = AuthUser {
            id: Uuid::from_u128(42),
            email: "ops@example.com".to_string(),
            display_name: "Ops User".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationStatusRecord {
            id: Uuid::from_u128(992),
            name: "Dallas Yard".to_string(),
            status: Some("active".to_string()),
            status_reason: None,
            owner: Some("Inbound".to_string()),
        };
        let after = LocationStatusRecord {
            status: Some("blocked".to_string()),
            status_reason: Some("Security gate closed".to_string()),
            owner: Some("Ops Lead".to_string()),
            ..before.clone()
        };
        let block = LocationBlockRecord {
            id: Uuid::from_u128(993),
            location_id: before.id,
            block_state: "active".to_string(),
            reason: "Security gate closed".to_string(),
            owner: "Ops Lead".to_string(),
            effective_date: NaiveDate::from_ymd_opt(2026, 6, 6).unwrap(),
            expires_at: Some(NaiveDate::from_ymd_opt(2026, 6, 10).unwrap()),
            restored_at: None,
            restore_reason: None,
            notes: Some("Private ops note".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 6, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 6, 1, 0, 0).unwrap(),
        };

        let event =
            location_block_audit_event(&actor, "Saber", &before, &after, &block, Some("corr-1"));
        assert_eq!(event.route, "POST /api/locations/:id/block");
        assert_eq!(event.operation, "location_block");
        assert_eq!(event.result_type.as_deref(), Some("location_block"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(block.id.to_string().as_str())
        );
        assert_eq!(event.filters["reason_present"], true);
        assert_eq!(event.filters["notes_present"], true);
        assert!(event.filters.get("reason").is_none());
        assert!(event.filters.get("notes").is_none());
        assert_eq!(event.filters["blocks_new_operational_use"], true);

        let restored = LocationBlockRecord {
            block_state: "restored".to_string(),
            restored_at: Some(chrono::Utc.with_ymd_and_hms(2026, 6, 7, 1, 0, 0).unwrap()),
            restore_reason: Some("Dock reopened".to_string()),
            ..block.clone()
        };
        let restored_location = LocationStatusRecord {
            status: Some("active".to_string()),
            status_reason: Some("Dock reopened".to_string()),
            ..after.clone()
        };
        let restore_event = location_block_restore_audit_event(
            &actor,
            "Saber",
            &after,
            &restored_location,
            &restored,
            Some("corr-2"),
        );
        assert_eq!(restore_event.route, "POST /api/locations/:id/block/restore");
        assert_eq!(restore_event.operation, "location_block_restore");
        assert_eq!(restore_event.filters["restore_reason_present"], true);
        assert_eq!(restore_event.filters["blocks_new_operational_use"], false);
        assert!(restore_event.filters.get("restore_reason").is_none());
    }

    #[test]
    fn location_needs_review_workflow_is_route_owned_documented_audited_and_migrated() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0277_location_needs_review_workflow.sql");

        for expected in [
            "\"/:id/needs-review\"",
            "get(get_location_needs_review).post(post_location_needs_review)",
            "\"/:id/needs-review/complete\"",
            "post(post_location_needs_review_complete)",
            "struct LocationNeedsReviewRecord",
            "struct LocationNeedsReviewRequest",
            "struct LocationNeedsReviewCompleteRequest",
            "fetch_location_needs_review",
            "mark_location_needs_review",
            "complete_location_needs_review",
            "validate_location_needs_review_request",
            "validate_location_needs_review_complete_request",
            "location_needs_review_task_route",
            "write_location_needs_review_audit",
            "write_location_needs_review_complete_audit",
            "location_needs_review_reason_required",
            "location_needs_review_owner_required",
            "location_needs_review_not_active",
        ] {
            assert!(
                source.contains(expected),
                "missing location needs-review contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/needs-review",
            "POST /api/locations/:id/needs-review",
            "POST /api/locations/:id/needs-review/complete",
            "Location needs-review workflow",
            "location_review_records",
            "location_needs_review_reason_required",
            "location_needs_review_completion_reason_required",
            "location_needs_review_not_active",
            "location_needs_review_audit_failed",
            "location_needs_review_complete_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location needs-review route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_review_records",
            "location_id uuid not null references locations(id) on delete cascade",
            "review_state text not null",
            "source text not null",
            "owner text not null",
            "next_review_date date",
            "location_review_records_active_uidx",
            "location_review_records_company_location_idx",
            "location_review_records_owner_idx",
            "location_review_records_next_review_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location review migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_needs_review_workflow_validates_source_dates_completion_and_task_route() {
        let request = LocationNeedsReviewRequest {
            reason: Some("  Missing appointment rules  ".to_string()),
            owner: Some("  Location Ops  ".to_string()),
            source: Some(" Data Quality ".to_string()),
            due_date: Some("2026-06-08".to_string()),
            next_review_date: Some("2026-07-08".to_string()),
            notes: Some("  queue for owner  ".to_string()),
        };
        let normalized = validate_location_needs_review_request(&request).unwrap();
        assert_eq!(normalized.reason, "Missing appointment rules");
        assert_eq!(normalized.owner, "Location Ops");
        assert_eq!(normalized.source, "data_quality");
        assert_eq!(
            normalized.due_date,
            Some(NaiveDate::from_ymd_opt(2026, 6, 8).unwrap())
        );
        assert_eq!(
            normalized.next_review_date,
            Some(NaiveDate::from_ymd_opt(2026, 7, 8).unwrap())
        );
        assert_eq!(normalized.notes.as_deref(), Some("queue for owner"));

        assert_eq!(
            validate_location_needs_review_request(&LocationNeedsReviewRequest::default())
                .unwrap_err(),
            "location_needs_review_reason_required"
        );
        assert_eq!(
            validate_location_needs_review_request(&LocationNeedsReviewRequest {
                reason: Some("Reason".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_needs_review_owner_required"
        );
        assert_eq!(
            validate_location_needs_review_request(&LocationNeedsReviewRequest {
                reason: Some("Reason".to_string()),
                owner: Some("Owner".to_string()),
                source: Some("spreadsheet".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_needs_review_source_invalid"
        );
        assert_eq!(
            validate_location_needs_review_request(&LocationNeedsReviewRequest {
                reason: Some("Reason".to_string()),
                owner: Some("Owner".to_string()),
                source: Some("operator".to_string()),
                due_date: Some("next week".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_needs_review_due_date_invalid"
        );

        let complete =
            validate_location_needs_review_complete_request(&LocationNeedsReviewCompleteRequest {
                completion_reason: Some("  Reviewed and fixed  ".to_string()),
                next_review_date: Some("2026-09-01".to_string()),
                restore_status: Some(" Geocode Review ".to_string()),
                notes: Some("  follow geocode  ".to_string()),
            })
            .unwrap();
        assert_eq!(complete.completion_reason, "Reviewed and fixed");
        assert_eq!(complete.restore_status, "geocode_review");
        assert_eq!(
            complete.next_review_date,
            Some(NaiveDate::from_ymd_opt(2026, 9, 1).unwrap())
        );
        assert_eq!(
            validate_location_needs_review_complete_request(
                &LocationNeedsReviewCompleteRequest::default()
            )
            .unwrap_err(),
            "location_needs_review_completion_reason_required"
        );
        assert_eq!(
            validate_location_needs_review_complete_request(&LocationNeedsReviewCompleteRequest {
                completion_reason: Some("Done".to_string()),
                restore_status: Some("blocked".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_needs_review_restore_status_invalid"
        );

        let location_id = Uuid::from_u128(994);
        assert_eq!(
            location_needs_review_task_route(location_id),
            "/tasks?related_type=location&related=00000000-0000-0000-0000-0000000003e2&condition=needs_review"
        );
    }

    #[test]
    fn location_needs_review_audit_events_redact_reason_but_keep_owner_and_task_evidence() {
        let actor = AuthUser {
            id: Uuid::from_u128(43),
            email: "reviewer@example.com".to_string(),
            display_name: "Review User".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationStatusRecord {
            id: Uuid::from_u128(995),
            name: "Fort Worth DC".to_string(),
            status: Some("active".to_string()),
            status_reason: None,
            owner: Some("Inbound".to_string()),
        };
        let after = LocationStatusRecord {
            status: Some("needs_review".to_string()),
            status_reason: Some("Missing appointment rules".to_string()),
            owner: Some("Location Ops".to_string()),
            ..before.clone()
        };
        let review = LocationNeedsReviewRecord {
            id: Uuid::from_u128(996),
            location_id: before.id,
            review_state: "needs_review".to_string(),
            source: "data_quality".to_string(),
            reason: "Missing appointment rules".to_string(),
            owner: "Location Ops".to_string(),
            due_date: Some(NaiveDate::from_ymd_opt(2026, 6, 8).unwrap()),
            next_review_date: Some(NaiveDate::from_ymd_opt(2026, 7, 8).unwrap()),
            completed_at: None,
            completion_reason: None,
            task_id: None,
            notes: Some("Private review note".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 6, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 6, 1, 0, 0).unwrap(),
        };
        let task_route = location_needs_review_task_route(before.id);

        let event = location_needs_review_audit_event(
            &actor,
            "Saber",
            &before,
            &after,
            &review,
            &task_route,
            Some("corr-review"),
        );
        assert_eq!(event.route, "POST /api/locations/:id/needs-review");
        assert_eq!(event.operation, "location_needs_review");
        assert_eq!(event.result_type.as_deref(), Some("location_review"));
        assert_eq!(event.filters["source"], "data_quality");
        assert_eq!(event.filters["owner"], "Location Ops");
        assert_eq!(event.filters["task_route"], task_route);
        assert_eq!(event.filters["reason_present"], true);
        assert_eq!(event.filters["notes_present"], true);
        assert!(event.filters.get("reason").is_none());
        assert!(event.filters.get("notes").is_none());

        let completed = LocationNeedsReviewRecord {
            review_state: "completed".to_string(),
            completed_at: Some(chrono::Utc.with_ymd_and_hms(2026, 6, 7, 1, 0, 0).unwrap()),
            completion_reason: Some("Reviewed and fixed".to_string()),
            ..review.clone()
        };
        let restored_location = LocationStatusRecord {
            status: Some("active".to_string()),
            status_reason: Some("Reviewed and fixed".to_string()),
            ..after.clone()
        };
        let complete_event = location_needs_review_complete_audit_event(
            &actor,
            "Saber",
            &after,
            &restored_location,
            &completed,
            Some("corr-complete"),
        );
        assert_eq!(
            complete_event.route,
            "POST /api/locations/:id/needs-review/complete"
        );
        assert_eq!(complete_event.operation, "location_needs_review_complete");
        assert_eq!(complete_event.filters["completion_reason_present"], true);
        assert!(complete_event.filters.get("completion_reason").is_none());
    }

    #[test]
    fn location_archive_workflow_preserves_history_blocks_use_restores_and_audits() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let migration =
            include_str!("../../../backend/migrations/0280_location_archive_workflow.sql");

        for expected in [
            "\"/:id/archive\"",
            "get(get_location_archive).post(post_location_archive)",
            "\"/:id/archive/restore\"",
            "post(post_location_archive_restore)",
            "struct LocationArchiveRecord",
            "struct LocationArchiveRequest",
            "struct LocationArchiveRestoreRequest",
            "fetch_location_archive",
            "archive_location",
            "restore_location_archive",
            "validate_location_archive_request",
            "validate_location_archive_restore_request",
            "write_location_archive_audit",
            "write_location_archive_restore_audit",
            "historical_loads_preserved",
            "location_archive_reason_required",
            "location_archive_owner_required",
            "location_archive_restore_reason_required",
            "location_archive_restore_status_invalid",
            "location_archive_not_active",
        ] {
            assert!(
                source.contains(expected),
                "missing location archive workflow contract {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/archive",
            "POST /api/locations/:id/archive",
            "POST /api/locations/:id/archive/restore",
            "Location archive workflow",
            "location_archive_records",
            "location_archive_reason_required",
            "location_archive_restore_reason_required",
            "location_archive_not_active",
            "location_archive_restore_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location archive route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_archive_records",
            "location_id uuid not null references locations(id) on delete cascade",
            "archive_state text not null",
            "archived_at timestamptz not null",
            "location_archive_records_active_uidx",
            "location_archive_records_company_location_idx",
            "location_archive_records_owner_idx",
            "location_archive_records_state_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location archive migration contract {expected}"
            );
        }

        assert!(location_blocks_new_operational_use(Some("archived"), false));

        let request = LocationArchiveRequest {
            reason: Some("  Facility closed  ".to_string()),
            owner: Some("  Archive Ops  ".to_string()),
            notes: Some("  preserve history  ".to_string()),
        };
        let normalized = validate_location_archive_request(&request).unwrap();
        assert_eq!(normalized.reason, "Facility closed");
        assert_eq!(normalized.owner, "Archive Ops");
        assert_eq!(normalized.notes.as_deref(), Some("preserve history"));
        assert_eq!(
            validate_location_archive_request(&LocationArchiveRequest::default()).unwrap_err(),
            "location_archive_reason_required"
        );
        assert_eq!(
            validate_location_archive_request(&LocationArchiveRequest {
                reason: Some("Reason".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_archive_owner_required"
        );

        let restore = validate_location_archive_restore_request(&LocationArchiveRestoreRequest {
            restore_reason: Some("  Reopened  ".to_string()),
            restore_status: Some(" Needs Review ".to_string()),
            notes: Some("  inspect first  ".to_string()),
        })
        .unwrap();
        assert_eq!(restore.restore_reason, "Reopened");
        assert_eq!(restore.restore_status, "needs_review");
        assert_eq!(restore.notes.as_deref(), Some("inspect first"));
        assert_eq!(
            validate_location_archive_restore_request(&LocationArchiveRestoreRequest::default())
                .unwrap_err(),
            "location_archive_restore_reason_required"
        );
        assert_eq!(
            validate_location_archive_restore_request(&LocationArchiveRestoreRequest {
                restore_reason: Some("Reopened".to_string()),
                restore_status: Some("Archived".to_string()),
                ..Default::default()
            })
            .unwrap_err(),
            "location_archive_restore_status_invalid"
        );
    }

    #[test]
    fn location_archive_audit_events_record_history_preservation_and_redact_notes() {
        let actor = AuthUser {
            id: Uuid::from_u128(44),
            email: "archive@example.com".to_string(),
            display_name: "Archive User".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationStatusRecord {
            id: Uuid::from_u128(997),
            name: "Closed Yard".to_string(),
            status: Some("active".to_string()),
            status_reason: None,
            owner: Some("Inbound".to_string()),
        };
        let after = LocationStatusRecord {
            status: Some("archived".to_string()),
            status_reason: Some("Facility closed".to_string()),
            owner: Some("Archive Ops".to_string()),
            ..before.clone()
        };
        let archive = LocationArchiveRecord {
            id: Uuid::from_u128(998),
            location_id: before.id,
            archive_state: "active".to_string(),
            reason: "Facility closed".to_string(),
            owner: "Archive Ops".to_string(),
            archived_at: chrono::Utc.with_ymd_and_hms(2026, 6, 8, 1, 0, 0).unwrap(),
            restored_at: None,
            restore_reason: None,
            restore_status: None,
            notes: Some("Private archive note".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 8, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 8, 1, 0, 0).unwrap(),
        };

        let event = location_archive_audit_event(
            &actor,
            "Saber",
            &before,
            &after,
            &archive,
            Some("corr-archive"),
        );
        assert_eq!(event.route, "POST /api/locations/:id/archive");
        assert_eq!(event.operation, "location_archive");
        assert_eq!(event.result_type.as_deref(), Some("location_archive"));
        assert_eq!(event.filters["historical_loads_preserved"], true);
        assert_eq!(event.filters["blocks_new_operational_use"], true);
        assert_eq!(event.filters["reason_present"], true);
        assert_eq!(event.filters["notes_present"], true);
        assert!(event.filters.get("reason").is_none());
        assert!(event.filters.get("notes").is_none());

        let restored = LocationArchiveRecord {
            archive_state: "restored".to_string(),
            restored_at: Some(chrono::Utc.with_ymd_and_hms(2026, 6, 9, 1, 0, 0).unwrap()),
            restore_reason: Some("Reopened".to_string()),
            restore_status: Some("active".to_string()),
            ..archive.clone()
        };
        let restored_location = LocationStatusRecord {
            status: Some("active".to_string()),
            status_reason: Some("Reopened".to_string()),
            ..after.clone()
        };
        let restore_event = location_archive_restore_audit_event(
            &actor,
            "Saber",
            &after,
            &restored_location,
            &restored,
            Some("corr-restore"),
        );
        assert_eq!(
            restore_event.route,
            "POST /api/locations/:id/archive/restore"
        );
        assert_eq!(restore_event.operation, "location_archive_restore");
        assert_eq!(restore_event.filters["historical_loads_preserved"], true);
        assert_eq!(restore_event.filters["restore_reason_present"], true);
        assert_eq!(restore_event.filters["blocks_new_operational_use"], false);
        assert!(restore_event.filters.get("restore_reason").is_none());
    }

    #[test]
    fn location_tasks_route_contract_links_open_tasks_and_blocks_duplicate_conditions() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for expected in [
            "\"/:id/tasks\"",
            "get(list_location_tasks).post(create_location_task)",
            "LocationTaskRecord",
            "LocationTaskListResponse",
            "LocationTaskCreateRequest",
            "LocationTaskCreateResponse",
            "fetch_location_tasks",
            "count_open_location_tasks",
            "fetch_duplicate_active_location_task",
            "insert_location_task",
            "location_task_source_record_ref",
            "location_task_create_allowed",
            "open_task_count",
            "tasks_route",
            "tasks.entity_type = 'location'",
            "'/locations/' || matched_locations.id::text || '/tasks' as tasks_route",
            "entity_type = 'location'",
            "source = 'location_inspector'",
            "source_record_ref",
            "duplicate_active_location_task",
            "location_task_create_audit_failed",
            "POST /api/locations/:id/tasks",
            "GET /api/locations/:id/tasks",
            "'/tasks/' || tasks.id::text",
        ] {
            assert!(
                source.contains(expected),
                "missing location tasks source contract {expected}"
            );
        }

        assert_eq!(
            super::location_task_source_record_ref(Uuid::from_u128(91), "needs_review"),
            "00000000-0000-0000-0000-00000000005b:needs_review"
        );
        assert_eq!(
            super::location_task_condition_token("missing geocode"),
            Some("geocode")
        );
        assert_eq!(
            super::location_task_condition_token("duplicate candidate"),
            Some("duplicate_candidate")
        );
        assert_eq!(
            super::location_task_condition_token("unknown condition"),
            None
        );

        for expected in [
            "GET  /api/locations/:id/tasks",
            "POST /api/locations/:id/tasks",
            "Location tasks integration",
            "open_task_count",
            "tasks_route",
            "duplicate_active_location_task",
            "source_record_ref='location_id:condition'",
            "GET /api/tasks",
            "POST /api/tasks",
            "browser `/locations/:location_id`",
            "browser `/tasks/:task_id`",
            "location_task_create_audit_failed",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location tasks route doc {expected}"
            );
        }
    }

    #[test]
    fn location_documents_are_route_owned_scan_aware_permissioned_and_audited() {
        let source = include_str!("locations.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        let documents_source = include_str!("documents.rs");
        let migration =
            include_str!("../../../backend/migrations/0220_location_document_links.sql");

        for expected in [
            "\"/:id/documents\"",
            "get(list_location_documents).put(update_location_documents)",
            "struct LocationDocumentRecord",
            "struct LocationDocumentsUpdateRequest",
            "location_document_links",
            "document_links",
            "linked_record_type = 'location'",
            "location_documents_allowed",
            "SEARCH_DOCUMENTS",
            "virus_scan_status",
            "blocked_state",
            "scan_pending",
            "scan_failed",
            "validate_location_document_company_scope",
            "location_document_not_found",
            "location_documents_update",
            "PUT /api/locations/:id/documents",
            "location_documents_audit_failed",
        ] {
            assert!(
                source.contains(expected),
                "missing location document contract {expected}"
            );
        }

        for expected in [
            "\"location\"",
            "from locations where company_name = $1 and id = $2",
            "\"load\" | \"carrier\" | \"customer\" | \"location\"",
        ] {
            assert!(
                documents_source.contains(expected),
                "missing generic document location support {expected}"
            );
        }

        for expected in [
            "GET  /api/locations/:id/documents",
            "PUT  /api/locations/:id/documents",
            "Location documents",
            "facility_instructions",
            "location_documents_update",
            "backend/migrations/0220_location_document_links.sql",
        ] {
            assert!(
                route_docs.contains(expected),
                "missing location document route doc {expected}"
            );
        }

        for expected in [
            "create table if not exists location_document_links",
            "'location'",
            "location_document_links_unique_idx",
            "location_document_links_location_idx",
            "location_document_links_document_idx",
        ] {
            assert!(
                migration.contains(expected),
                "missing location document migration contract {expected}"
            );
        }
    }

    #[test]
    fn location_document_validation_rejects_duplicates_bad_types_and_nil_ids() {
        let document_id = Uuid::from_u128(971);
        let valid = LocationDocumentsUpdateRequest {
            documents: vec![LocationDocumentLinkUpdateItem {
                document_id,
                location_document_type: Some("routing guide".to_string()),
                notes: Some("Use for north gate".to_string()),
            }],
        };
        let normalized = validate_location_documents_update(&valid).expect("valid document links");
        assert_eq!(normalized.len(), 1);
        assert_eq!(normalized[0].location_document_type, "routing_guide");
        assert_eq!(normalized[0].notes.as_deref(), Some("Use for north gate"));

        let duplicate = LocationDocumentsUpdateRequest {
            documents: vec![
                LocationDocumentLinkUpdateItem {
                    document_id,
                    ..Default::default()
                },
                LocationDocumentLinkUpdateItem {
                    document_id,
                    ..Default::default()
                },
            ],
        };
        assert_eq!(
            validate_location_documents_update(&duplicate).unwrap_err(),
            "duplicate_location_document_link"
        );

        let bad_type = LocationDocumentsUpdateRequest {
            documents: vec![LocationDocumentLinkUpdateItem {
                document_id,
                location_document_type: Some("menu".to_string()),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_documents_update(&bad_type).unwrap_err(),
            "invalid_location_document_type"
        );

        let nil_id = LocationDocumentsUpdateRequest {
            documents: vec![LocationDocumentLinkUpdateItem {
                document_id: Uuid::nil(),
                ..Default::default()
            }],
        };
        assert_eq!(
            validate_location_documents_update(&nil_id).unwrap_err(),
            "invalid_location_document_id"
        );
    }

    #[test]
    fn location_contact_update_audit_records_changed_fields_with_redacted_sensitive_values() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(841),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "locations.contacts.sensitive".to_string(),
            ],
        };
        let before = LocationContactRecord {
            id: Uuid::from_u128(842),
            location_id: Some(Uuid::from_u128(843)),
            name: "Dock Desk".to_string(),
            email: Some("old@example.com".to_string()),
            phone: Some("2145550100".to_string()),
            role: Some("shipping".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let mut after = before.clone();
        after.email = Some("new@example.com".to_string());
        after.do_not_contact = true;
        let changes = location_contact_record_changes(&before, &after);

        let event = location_contact_update_audit_event(
            &user,
            "Saber Logistics",
            before.location_id.unwrap(),
            &before,
            &after,
            &changes,
            Some("corr-contacts"),
        );

        assert_eq!(event.route, "PATCH /api/locations/:id/contacts/:contact_id");
        assert_eq!(event.operation, "location_contact_update");
        assert_eq!(event.result_type.as_deref(), Some("location_contact"));
        assert_eq!(
            event.filters["changed_fields"],
            json!(["email", "do_not_contact"])
        );
        assert_eq!(event.filters["changes"]["email"]["before"], "[redacted]");
        assert_eq!(event.filters["changes"]["email"]["after"], "[redacted]");
        assert_eq!(event.filters["changes"]["do_not_contact"]["after"], "true");
    }

    #[test]
    fn location_hours_validation_covers_supported_hours_and_closure_payloads() {
        let request = LocationHoursUpdateRequest {
            timezone: Some("America/Chicago".to_string()),
            standard_business_hours: Some(json!([
                {"day": "monday", "open_time": "08:00", "close_time": "17:00"},
                {"day": "friday", "open": "08:00", "close": "15:00"}
            ])),
            shipping_hours: Some(json!({"weekday": {"start_time": "07:00", "end_time": "16:00"}})),
            receiving_hours: Some(json!({"weekday": {"start": "09:00", "end": "18:00"}})),
            appointment_hours: Some(
                json!({"lead_window": {"start_time": "10:00", "end_time": "14:00"}}),
            ),
            guard_shack_hours: Some(
                json!({"monday": {"open_time": "06:00", "close_time": "20:00"}}),
            ),
            lunch_windows: Some(
                json!([{"day_of_week": "mon", "start_time": "12:00", "end_time": "12:30"}]),
            ),
            weekends: Some(
                json!({"saturday": {"open_time": "08:00", "close_time": "12:00"}, "sunday": "closed"}),
            ),
            holidays: Some(json!([{"date": "2026-12-25", "label": "Christmas", "closed": true}])),
            blackout_dates: Some(
                json!([{"start_date": "2026-07-01", "end_date": "2026-07-03", "reason": "inventory"}]),
            ),
            temporary_closures: Some(
                json!([{"start_date": "2026-08-10", "end_date": "2026-08-11", "reason": "storm"}]),
            ),
        };
        let normalized = validate_location_hours_update_request(&request).expect("valid hours");

        assert_eq!(normalized.timezone.as_deref(), Some("America/Chicago"));
        assert!(normalized.standard_business_hours.is_some());
        assert!(normalized.temporary_closures.is_some());

        let invalid_time = LocationHoursUpdateRequest {
            standard_business_hours: Some(
                json!([{"day": "monday", "open_time": "8:00", "close_time": "17:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_time).unwrap_err(),
            "invalid_location_hours_time"
        );

        let invalid_window = LocationHoursUpdateRequest {
            shipping_hours: Some(
                json!([{"day": "monday", "start_time": "18:00", "end_time": "17:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_window).unwrap_err(),
            "invalid_location_hours_window"
        );

        let invalid_day = LocationHoursUpdateRequest {
            receiving_hours: Some(
                json!([{"day": "funday", "start_time": "08:00", "end_time": "17:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_day).unwrap_err(),
            "invalid_location_hours_day"
        );

        let invalid_date_range = LocationHoursUpdateRequest {
            temporary_closures: Some(
                json!([{"start_date": "2026-09-10", "end_date": "2026-09-01"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_hours_update_request(&invalid_date_range).unwrap_err(),
            "invalid_location_hours_date_range"
        );
    }

    #[test]
    fn location_hours_routes_mount_get_put_contract_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/hours\""));
        assert!(source.contains("get(get_location_hours).put(update_location_hours)"));
        assert!(source.contains("struct LocationHoursUpdateRequest"));
        assert!(source.contains("struct LocationHoursUpdateResponse"));
        assert!(source.contains("location_hours_update"));
        assert!(source.contains("PUT /api/locations/:id/hours"));
        assert!(source.contains("GET /api/locations/:id/hours"));
        assert!(source.contains("missing_location_hours"));
        assert!(source.contains("location_hours_update_audit_failed"));
        assert!(source.contains("location_hours"));
        assert!(source.contains("standard_business_hours"));
        assert!(source.contains("temporary_closures"));
    }

    #[test]
    fn location_hours_update_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(850),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let hours = LocationHoursRecord {
            id: Uuid::from_u128(851),
            location_id: Uuid::from_u128(852),
            timezone: Some("America/Chicago".to_string()),
            standard_business_hours: json!([{"day": "monday", "open_time": "08:00", "close_time": "17:00"}]),
            shipping_hours: json!({}),
            receiving_hours: json!({}),
            appointment_hours: json!({}),
            guard_shack_hours: json!({}),
            lunch_windows: json!([]),
            weekends: json!({}),
            holidays: json!([]),
            blackout_dates: json!([]),
            temporary_closures: json!([]),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_hours_record_changes(None, &hours);

        let event = location_hours_update_audit_event(
            &user,
            "Saber Logistics",
            hours.location_id,
            None,
            &hours,
            &changes,
            Some("corr-hours"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/hours");
        assert_eq!(event.operation, "location_hours_update");
        assert_eq!(event.result_type.as_deref(), Some("location_hours"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-hours"));
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("standard_business_hours")));
        assert_eq!(event.filters["after"]["timezone"], "America/Chicago");
    }

    #[test]
    fn location_calendar_validation_rejects_impossible_dates_and_overlaps() {
        let valid = LocationCalendarUpdateRequest {
            timezone: Some("America/Chicago".to_string()),
            holidays: Some(json!([{"date": "2026-12-25", "label": "Christmas"}])),
            temporary_closures: Some(
                json!([{"start_date": "2026-07-01", "end_date": "2026-07-03", "reason": "inventory"}]),
            ),
            blackout_dates: Some(
                json!([{"start_date": "2026-08-01", "end_date": "2026-08-02", "reason": "maintenance"}]),
            ),
            special_operating_windows: Some(
                json!([{"start_date": "2026-09-01", "end_date": "2026-09-01", "start_time": "09:00", "end_time": "13:00", "reason": "holiday receiving"}]),
            ),
        };
        let normalized = validate_location_calendar_update_request(&valid).expect("valid calendar");

        assert_eq!(normalized.timezone.as_deref(), Some("America/Chicago"));
        assert!(normalized.holidays.is_some());
        assert!(normalized.special_operating_windows.is_some());

        let impossible_date = LocationCalendarUpdateRequest {
            holidays: Some(json!([{"date": "2026-02-31"}])),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&impossible_date).unwrap_err(),
            "invalid_location_calendar_date"
        );

        let reversed_range = LocationCalendarUpdateRequest {
            temporary_closures: Some(
                json!([{"start_date": "2026-07-10", "end_date": "2026-07-01"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&reversed_range).unwrap_err(),
            "invalid_location_calendar_date_range"
        );

        let overlap = LocationCalendarUpdateRequest {
            temporary_closures: Some(
                json!([{"start_date": "2026-07-01", "end_date": "2026-07-03"}]),
            ),
            blackout_dates: Some(json!([{"start_date": "2026-07-03", "end_date": "2026-07-04"}])),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&overlap).unwrap_err(),
            "location_calendar_entries_overlap"
        );

        let bad_window = LocationCalendarUpdateRequest {
            special_operating_windows: Some(
                json!([{"date": "2026-10-01", "start_time": "18:00", "end_time": "08:00"}]),
            ),
            ..Default::default()
        };
        assert_eq!(
            validate_location_calendar_update_request(&bad_window).unwrap_err(),
            "invalid_location_hours_window"
        );
    }

    #[test]
    fn location_calendar_routes_mount_link_workflows_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/calendar\""));
        assert!(source.contains("get(get_location_calendar).put(update_location_calendar)"));
        assert!(source.contains("struct LocationCalendarUpdateRequest"));
        assert!(source.contains("struct LocationCalendarUpdateResponse"));
        assert!(source.contains("location_calendar_update"));
        assert!(source.contains("GET /api/locations/:id/calendar"));
        assert!(source.contains("PUT /api/locations/:id/calendar"));
        assert!(source.contains("missing_location_calendar"));
        assert!(source.contains("location_calendar_entries_overlap"));
        assert!(source.contains("appointments"));
        assert!(source.contains("detention"));
        assert!(source.contains("tracking"));
        assert!(source.contains("tasks"));
    }

    #[test]
    fn location_calendar_update_audit_records_workflow_links_and_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(860),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let calendar = LocationCalendarRecord {
            id: Uuid::from_u128(861),
            location_id: Uuid::from_u128(862),
            timezone: Some("America/Chicago".to_string()),
            holidays: json!([{"date": "2026-12-25"}]),
            temporary_closures: json!([]),
            blackout_dates: json!([]),
            special_operating_windows: json!([{"date": "2026-12-24", "start_time": "08:00", "end_time": "12:00"}]),
            linked_workflows: location_calendar_linked_workflows()
                .into_iter()
                .map(str::to_string)
                .collect(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_calendar_record_changes(None, &calendar);

        let event = location_calendar_update_audit_event(
            &user,
            "Saber Logistics",
            calendar.location_id,
            None,
            &calendar,
            &changes,
            Some("corr-calendar"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/calendar");
        assert_eq!(event.operation, "location_calendar_update");
        assert_eq!(event.result_type.as_deref(), Some("location_calendar"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-calendar"));
        assert!(event.filters["linked_workflows"]
            .as_array()
            .unwrap()
            .contains(&json!("appointments")));
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("special_operating_windows")));
    }

    #[test]
    fn location_appointment_rules_validation_covers_required_fields_and_payloads() {
        let request = LocationAppointmentRulesUpdateRequest {
            appointment_required: Some(true),
            fcfs_allowed: Some(false),
            appointment_method: Some("Portal".to_string()),
            scheduling_lead_time_hours: Some(24),
            reschedule_rules: Some(json!({"allowed_until_hours_before": 4})),
            late_arrival_rules: Some(json!({"grace_period_minutes": 15})),
            cutoff_times: Some(
                json!({"day": "monday", "start_time": "08:00", "end_time": "16:00"}),
            ),
            check_in_requirements: Some(
                json!(["photo_id", {"open_time": "07:00", "close_time": "18:00"}]),
            ),
            confirmation_number_required: Some(true),
            appointment_contact_id: Some(Uuid::from_u128(870)),
            appointment_contact: Some("Appointment Desk".to_string()),
            scheduling_portal_url: Some("https://schedule.example.test/dock".to_string()),
            credentials_reference: Some("vault://locations/dock-9/appointment".to_string()),
        };
        let normalized =
            validate_location_appointment_rules_update_request(&request).expect("valid rules");

        assert_eq!(normalized.appointment_method.as_deref(), Some("portal"));
        assert_eq!(normalized.scheduling_lead_time_hours, Some(24));
        assert_eq!(
            normalized.credentials_reference.as_deref(),
            Some("vault://locations/dock-9/appointment")
        );
        assert!(normalized.cutoff_times.is_some());

        let invalid_method = LocationAppointmentRulesUpdateRequest {
            appointment_method: Some("unsupported method".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_method).unwrap_err(),
            "invalid_location_appointment_method"
        );

        let invalid_lead_time = LocationAppointmentRulesUpdateRequest {
            scheduling_lead_time_hours: Some(721),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_lead_time).unwrap_err(),
            "invalid_location_appointment_lead_time"
        );

        let invalid_portal = LocationAppointmentRulesUpdateRequest {
            scheduling_portal_url: Some("schedule.example.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_portal).unwrap_err(),
            "invalid_location_scheduling_portal_url"
        );

        let invalid_payload = LocationAppointmentRulesUpdateRequest {
            reschedule_rules: Some(json!("call first")),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_payload).unwrap_err(),
            "invalid_location_appointment_rule_payload"
        );

        let invalid_cutoff_window = LocationAppointmentRulesUpdateRequest {
            cutoff_times: Some(json!({"start_time": "17:00", "end_time": "08:00"})),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&invalid_cutoff_window).unwrap_err(),
            "invalid_location_hours_window"
        );

        let raw_credentials = LocationAppointmentRulesUpdateRequest {
            credentials_reference: Some("password=secret123".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_appointment_rules_update_request(&raw_credentials).unwrap_err(),
            "invalid_location_credentials_reference"
        );
    }

    #[test]
    fn location_appointment_rules_route_contract_persists_validates_and_audits() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/appointment-rules\""));
        assert!(source.contains(
            "get(get_location_appointment_rules).put(update_location_appointment_rules)"
        ));
        assert!(source.contains("struct LocationAppointmentRulesUpdateRequest"));
        assert!(source.contains("struct LocationAppointmentRulesUpdateResponse"));
        assert!(source.contains("location_appointment_rules_update"));
        assert!(source.contains("GET /api/locations/:id/appointment-rules"));
        assert!(source.contains("PUT /api/locations/:id/appointment-rules"));
        assert!(source.contains("missing_location_appointment_rules"));
        assert!(source.contains("missing_location_appointment_method"));
        assert!(source.contains("missing_location_appointment_lead_time"));
        assert!(source.contains("missing_location_appointment_contact"));
        assert!(source.contains("missing_location_scheduling_portal_url"));
        assert!(source.contains("missing_location_credentials_reference"));
        assert!(source.contains("location_appointment_credentials_forbidden"));
        assert!(source.contains("locations.appointment.credentials"));
        assert!(source.contains("linked_appointment_contact_not_found"));
        assert!(source.contains("linked_appointment_contact_lookup_failed"));
        assert!(source.contains("location_appointment_rules_update_audit_failed"));
        assert!(source.contains("location_appointment_rules"));
    }

    #[test]
    fn location_appointment_rules_audit_records_setup_blockers_and_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(880),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let rules = LocationAppointmentRulesRecord {
            id: Uuid::from_u128(881),
            location_id: Uuid::from_u128(882),
            appointment_required: true,
            fcfs_allowed: false,
            appointment_method: Some("portal".to_string()),
            scheduling_lead_time_hours: Some(24),
            reschedule_rules: json!({"allowed_until_hours_before": 4}),
            late_arrival_rules: json!({"grace_period_minutes": 15}),
            cutoff_times: json!({"day": "monday", "start_time": "08:00", "end_time": "16:00"}),
            check_in_requirements: json!(["photo_id"]),
            confirmation_number_required: true,
            appointment_contact_id: Some(Uuid::from_u128(883)),
            appointment_contact: Some("Appointment Desk".to_string()),
            scheduling_portal_url: Some("https://schedule.example.test/dock".to_string()),
            credentials_reference: Some("vault://locations/dock-9/appointment".to_string()),
            credentials_reference_present: true,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_appointment_rules_record_changes(None, &rules);

        let event = location_appointment_rules_update_audit_event(
            &user,
            "Saber Logistics",
            rules.location_id,
            None,
            &rules,
            &changes,
            Some("corr-appt"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/appointment-rules");
        assert_eq!(event.operation, "location_appointment_rules_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("location_appointment_rules")
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-appt"));
        assert_eq!(event.filters["setup_blockers"], json!([]));
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("appointment_required")));
        assert_eq!(event.filters["after"]["appointment_method"], "portal");
        assert_eq!(
            event.filters["after"]["credentials_reference_present"],
            true
        );
        assert_eq!(
            event.filters["changes"]["credentials_reference"]["after"],
            "present"
        );
    }

    #[test]
    fn location_appointment_credentials_are_permission_gated_and_redacted() {
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(884),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.appointment.credentials".to_string()],
            ..restricted.clone()
        };
        let rules = LocationAppointmentRulesRecord {
            id: Uuid::from_u128(885),
            location_id: Uuid::from_u128(886),
            appointment_required: true,
            fcfs_allowed: false,
            appointment_method: Some("portal".to_string()),
            scheduling_lead_time_hours: Some(24),
            reschedule_rules: json!({}),
            late_arrival_rules: json!({}),
            cutoff_times: json!({}),
            check_in_requirements: json!({}),
            confirmation_number_required: false,
            appointment_contact_id: None,
            appointment_contact: Some("Appointment Desk".to_string()),
            scheduling_portal_url: Some("https://schedule.example.test/dock".to_string()),
            credentials_reference: Some("vault://locations/dock-9/appointment".to_string()),
            credentials_reference_present: true,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };

        let redacted = location_appointment_rules_response_record(&rules, &restricted);
        assert_eq!(redacted.credentials_reference, None);
        assert!(redacted.credentials_reference_present);

        let visible = location_appointment_rules_response_record(&rules, &allowed);
        assert_eq!(
            visible.credentials_reference.as_deref(),
            Some("vault://locations/dock-9/appointment")
        );
        assert!(location_appointment_rule_setup_blockers(Some(&rules)).is_empty());
    }

    #[test]
    fn location_access_rules_validation_covers_supported_fields_and_bad_inputs() {
        let request = LocationAccessRulesUpdateRequest {
            dock_count: Some(12),
            dock_hours: Some(json!([
                {"day": "monday", "open_time": "06:00", "close_time": "18:00"},
                {"day": "friday", "start_time": "07:00", "end_time": "15:00"}
            ])),
            trailer_drop_allowed: Some(true),
            overnight_parking_allowed: Some(true),
            driver_restroom_available: Some(true),
            lumper_required: Some(true),
            scale_on_site: Some(true),
            pallet_exchange_required: Some(true),
            load_locks_required: Some(true),
            straps_required: Some(true),
            ppe_required: Some(true),
            ppe_requirements: Some("Vest and safety shoes".to_string()),
            truck_route_notes: Some("Use east gate from Industrial Rd".to_string()),
            hazmat_restrictions: Some("No class 1 explosives".to_string()),
            reefer_plugin_available: Some(true),
            reefer_plugin_instructions: Some("Use pedestal 4".to_string()),
        };
        let normalized =
            validate_location_access_rules_update_request(&request).expect("valid access rules");

        assert_eq!(normalized.dock_count, Some(12));
        assert!(normalized.trailer_drop_allowed.unwrap_or(false));
        assert_eq!(
            normalized.truck_route_notes.as_deref(),
            Some("Use east gate from Industrial Rd")
        );
        assert!(normalized.dock_hours.is_some());

        let missing = LocationAccessRulesUpdateRequest::default();
        assert_eq!(
            validate_location_access_rules_update_request(&missing).unwrap_err(),
            "missing_location_access_rules_update_fields"
        );

        let bad_dock_count = LocationAccessRulesUpdateRequest {
            dock_count: Some(1000),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&bad_dock_count).unwrap_err(),
            "invalid_location_access_dock_count"
        );

        let bad_payload = LocationAccessRulesUpdateRequest {
            dock_hours: Some(json!("always open")),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&bad_payload).unwrap_err(),
            "invalid_location_access_rules_payload"
        );

        let bad_window = LocationAccessRulesUpdateRequest {
            dock_hours: Some(json!({"open_time": "18:00", "close_time": "08:00"})),
            ..Default::default()
        };
        assert_eq!(
            validate_location_access_rules_update_request(&bad_window).unwrap_err(),
            "invalid_location_hours_window"
        );
    }

    #[test]
    fn location_access_rules_route_contract_persists_validates_and_audits() {
        let source = include_str!("locations.rs");
        let migration = include_str!("../../migrations/0201_location_access_rules.sql");

        assert!(source.contains("\"/:id/access-rules\""));
        assert!(source.contains("get(get_location_access_rules).put(update_location_access_rules)"));
        assert!(source.contains("struct LocationAccessRulesUpdateRequest"));
        assert!(source.contains("struct LocationAccessRulesUpdateResponse"));
        assert!(source.contains("location_access_rules_update"));
        assert!(source.contains("PUT /api/locations/:id/access-rules"));
        assert!(source.contains("missing_location_access_rules"));
        assert!(source.contains("invalid_location_access_dock_count"));
        assert!(source.contains("location_access_rules_update_audit_failed"));
        for token in [
            "dock_count",
            "dock_hours",
            "trailer_drop_allowed",
            "overnight_parking_allowed",
            "driver_restroom_available",
            "lumper_required",
            "scale_on_site",
            "pallet_exchange_required",
            "load_locks_required",
            "straps_required",
            "ppe_required",
            "truck_route_notes",
            "hazmat_restrictions",
            "reefer_plugin_available",
        ] {
            assert!(source.contains(token), "missing access token {token}");
            assert!(migration.contains(token), "missing migration token {token}");
        }
        assert!(migration.contains("create table if not exists location_access_rules"));
        assert!(migration.contains("location_access_rules_company_location_idx"));
    }

    #[test]
    fn location_access_rules_audit_records_safe_snapshot_and_changes() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(887),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let rules = LocationAccessRulesRecord {
            id: Uuid::from_u128(888),
            location_id: Uuid::from_u128(889),
            dock_count: Some(12),
            dock_hours: json!([{"day": "monday", "open_time": "06:00", "close_time": "18:00"}]),
            trailer_drop_allowed: true,
            overnight_parking_allowed: true,
            driver_restroom_available: true,
            lumper_required: true,
            scale_on_site: true,
            pallet_exchange_required: true,
            load_locks_required: true,
            straps_required: true,
            ppe_required: true,
            ppe_requirements: Some("Vest and safety shoes".to_string()),
            truck_route_notes: Some("Use east gate".to_string()),
            hazmat_restrictions: Some("No class 1 explosives".to_string()),
            reefer_plugin_available: true,
            reefer_plugin_instructions: Some("Use pedestal 4".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let changes = location_access_rules_record_changes(None, &rules);

        let event = location_access_rules_update_audit_event(
            &user,
            "Saber Logistics",
            rules.location_id,
            None,
            &rules,
            &changes,
            Some("corr-access"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/access-rules");
        assert_eq!(event.operation, "location_access_rules_update");
        assert_eq!(event.result_type.as_deref(), Some("location_access_rules"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-access"));
        assert_eq!(event.filters["after"]["dock_count"], 12);
        assert_eq!(event.filters["after"]["ppe_requirements_present"], true);
        assert_eq!(event.filters["after"]["truck_route_notes_present"], true);
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("dock_count")));
        assert!(location_access_rule_setup_blockers(Some(&rules)).is_empty());
    }

    #[test]
    fn location_geofence_validation_rejects_impossible_values_and_requires_complete_enabled_state()
    {
        let invalid_latitude = LocationGeofenceUpdateRequest {
            center_latitude: Some(91.0),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&invalid_latitude).unwrap_err(),
            "invalid_location_geofence_latitude"
        );

        let invalid_longitude = LocationGeofenceUpdateRequest {
            center_longitude: Some(-181.0),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&invalid_longitude).unwrap_err(),
            "invalid_location_geofence_longitude"
        );

        let invalid_radius = LocationGeofenceUpdateRequest {
            radius_meters: Some(49),
            ..Default::default()
        };
        assert_eq!(
            validate_location_geofence_update_request(&invalid_radius).unwrap_err(),
            "invalid_location_geofence_radius"
        );

        let empty = LocationGeofenceUpdateRequest::default();
        assert_eq!(
            validate_location_geofence_update_request(&empty).unwrap_err(),
            "missing_location_geofence_update_fields"
        );

        let incomplete_enabled = LocationGeofenceRecord {
            location_id: Uuid::from_u128(893),
            center_latitude: Some(32.7767),
            center_longitude: None,
            radius_meters: Some(250),
            confidence: Some(0.9),
            enabled: true,
            source: Some("manual".to_string()),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        assert_eq!(
            validate_projected_location_geofence(&incomplete_enabled).unwrap_err(),
            "location_geofence_coordinates_required"
        );

        let valid = LocationGeofenceUpdateRequest {
            center_latitude: Some(32.7767),
            center_longitude: Some(-96.7970),
            radius_meters: Some(250),
            confidence: Some(0.9),
            enabled: Some(true),
            source: Some("Manual survey".to_string()),
        };
        let normalized = validate_location_geofence_update_request(&valid).expect("valid geofence");
        assert_eq!(normalized.center_latitude, Some(32.7767));
        assert_eq!(normalized.source.as_deref(), Some("Manual survey"));
    }

    #[test]
    fn location_geofence_route_contract_validates_persists_and_audits() {
        let source = include_str!("locations.rs");
        let migration = include_str!("../../migrations/0194_location_geofence_confidence.sql");

        assert!(source.contains("\"/:id/geofence\""));
        assert!(source.contains("get(get_location_geofence).put(update_location_geofence)"));
        assert!(source.contains("struct LocationGeofenceUpdateRequest"));
        assert!(source.contains("location_geofence_update"));
        assert!(source.contains("PUT /api/locations/:id/geofence"));
        assert!(source.contains("location_geofence_update_no_changes"));
        assert!(source.contains("invalid_location_geofence_latitude"));
        assert!(source.contains("invalid_location_geofence_longitude"));
        assert!(source.contains("invalid_location_geofence_radius"));
        assert!(source.contains("invalid_location_geofence_confidence"));
        assert!(source.contains("location_geofence_update_audit_failed"));
        for token in [
            "center_latitude",
            "center_longitude",
            "radius_meters",
            "confidence",
            "enabled",
            "source",
        ] {
            assert!(source.contains(token), "missing geofence token {token}");
        }
        for token in [
            "geofence_confidence",
            "locations_geofence_latitude_check",
            "locations_geofence_longitude_check",
            "locations_geofence_radius_check",
            "locations_enabled_geofence_complete_check",
        ] {
            assert!(migration.contains(token), "missing migration token {token}");
        }
    }

    #[test]
    fn location_geofence_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(894),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationGeofenceRecord {
            location_id: Uuid::from_u128(895),
            center_latitude: None,
            center_longitude: None,
            radius_meters: None,
            confidence: None,
            enabled: false,
            source: None,
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };
        let after = LocationGeofenceRecord {
            center_latitude: Some(32.7767),
            center_longitude: Some(-96.7970),
            radius_meters: Some(250),
            confidence: Some(0.9),
            enabled: true,
            source: Some("Manual survey".to_string()),
            ..before.clone()
        };
        let changes = location_geofence_record_changes(&before, &after);
        let event = location_geofence_update_audit_event(
            &user,
            "Saber Logistics",
            after.location_id,
            &before,
            &after,
            &changes,
            Some("corr-geofence"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/geofence");
        assert_eq!(event.operation, "location_geofence_update");
        assert_eq!(event.result_type.as_deref(), Some("location_geofence"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-geofence"));
        assert_eq!(event.filters["after"]["enabled"], true);
        assert_eq!(event.filters["after"]["radius_meters"], 250);
        assert!(event.filters["changed_fields"]
            .as_array()
            .unwrap()
            .contains(&json!("center_latitude")));
    }

    #[test]
    fn location_restricted_instructions_validation_requires_reason_and_field() {
        let request = LocationRestrictedInstructionsUpdateRequest {
            gate_code: Some("Gate 42".to_string()),
            security_instructions: Some("Check in with guard shack".to_string()),
            restricted_routing_notes: Some("Use east gate only".to_string()),
            sensitive_facility_instructions: Some("Do not stage near tank farm".to_string()),
            reason: Some("New facility security packet".to_string()),
        };
        let normalized = validate_location_restricted_instructions_update_request(&request)
            .expect("valid restricted instructions");

        assert_eq!(normalized.gate_code.as_deref(), Some("Gate 42"));
        assert_eq!(normalized.reason.as_str(), "New facility security packet");

        let missing_reason = LocationRestrictedInstructionsUpdateRequest {
            gate_code: Some("Gate 42".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_restricted_instructions_update_request(&missing_reason).unwrap_err(),
            "location_restricted_instructions_reason_required"
        );

        let missing_field = LocationRestrictedInstructionsUpdateRequest {
            reason: Some("Routine update".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_restricted_instructions_update_request(&missing_field).unwrap_err(),
            "missing_location_restricted_instructions_update_fields"
        );

        let blank_gate_code = LocationRestrictedInstructionsUpdateRequest {
            gate_code: Some(" ".to_string()),
            reason: Some("Routine update".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_restricted_instructions_update_request(&blank_gate_code).unwrap_err(),
            "missing_location_gate_code"
        );
    }

    #[test]
    fn location_restricted_instructions_route_contract_redacts_and_audits() {
        let source = include_str!("locations.rs");
        let migration = include_str!("../../migrations/0193_location_restricted_instructions.sql");

        assert!(source.contains("\"/:id/restricted-instructions\""));
        assert!(source.contains(
            "get(get_location_restricted_instructions).put(update_location_restricted_instructions)"
        ));
        assert!(source.contains("struct LocationRestrictedInstructionsUpdateRequest"));
        assert!(source.contains("location_restricted_instructions_update"));
        assert!(source.contains("PUT /api/locations/:id/restricted-instructions"));
        assert!(source.contains("location_restricted_instructions_forbidden"));
        assert!(source.contains("location_restricted_instructions_reason_required"));
        assert!(source.contains("location_restricted_instructions_change_audit_map"));
        assert!(source.contains("locations.restricted_instructions"));
        for token in [
            "gate_code",
            "security_instructions",
            "restricted_routing_notes",
            "sensitive_facility_instructions",
            "last_update_reason",
        ] {
            assert!(
                source.contains(token),
                "missing restricted instruction token {token}"
            );
            assert!(migration.contains(token), "missing migration token {token}");
        }
        assert!(migration.contains("create table if not exists location_restricted_instructions"));
        assert!(migration.contains("location_restricted_instructions_company_location_idx"));
    }

    #[test]
    fn location_restricted_instructions_response_and_audit_redact_values() {
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(890),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.restricted_instructions".to_string()],
            ..restricted.clone()
        };
        let record = LocationRestrictedInstructionsRecord {
            id: Uuid::from_u128(891),
            location_id: Uuid::from_u128(892),
            gate_code: Some("Gate 42".to_string()),
            security_instructions: Some("Check in with guard shack".to_string()),
            restricted_routing_notes: Some("Use east gate only".to_string()),
            sensitive_facility_instructions: Some("Do not stage near tank farm".to_string()),
            restricted_fields_redacted: false,
            redaction_reason: None,
            last_update_reason: Some("New security packet".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };

        let redacted = location_restricted_instructions_response_record(&record, &restricted);
        assert_eq!(redacted.gate_code.as_deref(), Some("[restricted]"));
        assert!(redacted.restricted_fields_redacted);
        assert_eq!(
            redacted.redaction_reason,
            Some("location_restricted_instructions_permission_required")
        );

        let visible = location_restricted_instructions_response_record(&record, &allowed);
        assert_eq!(visible.gate_code.as_deref(), Some("Gate 42"));
        assert!(!visible.restricted_fields_redacted);

        let changes = location_restricted_instructions_record_changes(None, &record);
        let event = location_restricted_instructions_update_audit_event(
            &allowed,
            "Saber Logistics",
            record.location_id,
            None,
            &record,
            &changes,
            "New security packet",
            Some("corr-restricted"),
        );

        assert_eq!(
            event.route,
            "PUT /api/locations/:id/restricted-instructions"
        );
        assert_eq!(event.operation, "location_restricted_instructions_update");
        assert_eq!(
            event.result_type.as_deref(),
            Some("location_restricted_instructions")
        );
        assert_eq!(event.filters["after"]["gate_code_present"], true);
        assert_eq!(event.filters["changes"]["gate_code"]["after"], "[redacted]");
        assert_eq!(event.filters["reason"], "New security packet");
    }

    #[test]
    fn location_instruction_management_validation_requires_fields_and_reasons() {
        let request = LocationInstructionsUpdateRequest {
            internal_dispatch_instructions: Some("Call dispatch before arrival".to_string()),
            driver_facing_instructions: Some("Use door 12".to_string()),
            restricted_instructions: Some("Security escort required".to_string()),
            link_to_loads: Some(true),
            link_to_new_load: Some(false),
            reason: Some("Facility policy update".to_string()),
        };
        let normalized =
            validate_location_instructions_update_request(&request).expect("valid instructions");

        assert_eq!(
            normalized.internal_dispatch_instructions.as_deref(),
            Some("Call dispatch before arrival")
        );
        assert_eq!(
            normalized.driver_facing_instructions.as_deref(),
            Some("Use door 12")
        );
        assert_eq!(
            normalized.restricted_instructions.as_deref(),
            Some("Security escort required")
        );
        assert_eq!(normalized.link_to_loads, Some(true));
        assert_eq!(normalized.link_to_new_load, Some(false));
        assert_eq!(normalized.reason.as_deref(), Some("Facility policy update"));

        let missing_reason = LocationInstructionsUpdateRequest {
            restricted_instructions: Some("Security escort required".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_instructions_update_request(&missing_reason).unwrap_err(),
            "location_restricted_instructions_reason_required"
        );

        let missing_field = LocationInstructionsUpdateRequest::default();
        assert_eq!(
            validate_location_instructions_update_request(&missing_field).unwrap_err(),
            "missing_location_instructions_update_fields"
        );

        let blank_driver = LocationInstructionsUpdateRequest {
            driver_facing_instructions: Some(" ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_instructions_update_request(&blank_driver).unwrap_err(),
            "missing_location_driver_facing_instructions"
        );
    }

    #[test]
    fn location_instruction_management_routes_persist_link_and_audit_contract() {
        let source = include_str!("locations.rs");
        let routes = include_str!("../../../apiroutes.md");
        let migration = include_str!("../../migrations/0237_location_instructions.sql");

        assert!(source.contains("\"/:id/instructions\""));
        assert!(source.contains("get(get_location_instructions).put(update_location_instructions)"));
        assert!(source.contains("struct LocationInstructionsRecord"));
        assert!(source.contains("struct LocationInstructionsUpdateRequest"));
        assert!(source.contains("location_instructions_update"));
        assert!(source.contains("PUT /api/locations/:id/instructions"));
        assert!(source.contains("location_restricted_instructions_allowed(&user)"));
        assert!(source.contains("location_restricted_instructions_forbidden"));
        assert!(source.contains("location_restricted_instructions_reason_required"));
        assert!(source.contains("location_instructions_record_changes"));
        assert!(source.contains("location_instructions_change_audit_map"));
        assert!(source.contains("location_instructions_audit_failed"));
        assert!(source.contains("loads_route: format!(\"/loads?location_id={}\", row.location_id)"));
        assert!(source
            .contains("new_load_route: format!(\"/loads/new?location_id={}\", row.location_id)"));
        assert!(source.contains("case when $14 then excluded.link_to_loads"));
        assert!(source.contains("case when $15 then excluded.link_to_new_load"));

        for token in [
            "internal_dispatch_instructions",
            "driver_facing_instructions",
            "restricted_instructions",
            "link_to_loads",
            "link_to_new_load",
            "last_update_reason",
        ] {
            assert!(source.contains(token), "missing source token {token}");
            assert!(migration.contains(token), "missing migration token {token}");
        }

        assert!(migration.contains("create table if not exists location_instructions"));
        assert!(migration.contains("location_instructions_company_location_idx"));
        assert!(migration.contains("location_instructions_restricted_reason_required"));

        assert!(routes.contains("GET  /api/locations/:id/instructions"));
        assert!(routes.contains("PUT  /api/locations/:id/instructions"));
        assert!(routes.contains("Location instruction management uses"));
        assert!(routes.contains("backend/migrations/0237_location_instructions.sql"));
        assert!(routes.contains("/loads?location_id=:id"));
        assert!(routes.contains("/loads/new?location_id=:id"));
    }

    #[test]
    fn location_instruction_management_response_and_audit_redact_restricted_values() {
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(901),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.restricted_instructions".to_string()],
            ..restricted.clone()
        };
        let record = LocationInstructionsRow {
            id: Uuid::from_u128(902),
            location_id: Uuid::from_u128(903),
            internal_dispatch_instructions: Some("Call dispatch before arrival".to_string()),
            driver_facing_instructions: Some("Use door 12".to_string()),
            restricted_instructions: Some("Security escort required".to_string()),
            link_to_loads: true,
            link_to_new_load: false,
            last_update_reason: Some("Facility policy update".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 6, 5, 1, 0, 0).unwrap(),
        };

        let redacted = location_instructions_response_record(&record, &restricted);
        assert_eq!(
            redacted.internal_dispatch_instructions.as_deref(),
            Some("Call dispatch before arrival")
        );
        assert_eq!(
            redacted.restricted_instructions.as_deref(),
            Some("[restricted]")
        );
        assert!(redacted.restricted_fields_redacted);
        assert_eq!(
            redacted.redaction_reason,
            Some("location_restricted_instructions_permission_required")
        );
        assert_eq!(
            redacted.loads_route,
            format!("/loads?location_id={}", record.location_id)
        );
        assert_eq!(
            redacted.new_load_route,
            format!("/loads/new?location_id={}", record.location_id)
        );

        let visible = location_instructions_response_record(&record, &allowed);
        assert_eq!(
            visible.restricted_instructions.as_deref(),
            Some("Security escort required")
        );
        assert!(!visible.restricted_fields_redacted);

        let changes = location_instructions_record_changes(None, &record);
        let location = LocationRecord {
            id: record.location_id,
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };
        let event = location_instructions_update_audit_event(
            &allowed,
            "Saber Logistics",
            &location,
            None,
            &record,
            &changes,
            None,
            Some("corr-location-instructions"),
        );

        assert_eq!(event.route, "PUT /api/locations/:id/instructions");
        assert_eq!(event.operation, "location_instructions_update");
        assert_eq!(event.result_type.as_deref(), Some("location_instructions"));
        assert_eq!(
            event.filters["after"]["restricted_instructions_present"],
            true
        );
        assert_eq!(
            event.filters["changes"]["restricted_instructions"]["after"],
            "[redacted]"
        );
        assert_eq!(
            event.correlation_id.as_deref(),
            Some("corr-location-instructions")
        );
    }

    #[test]
    fn location_update_route_contract_supports_controlled_fields_scope_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id\", get(get_location).patch(update_location))"));
        assert!(source.contains("struct LocationUpdateRequest"));
        assert!(source.contains("location_update_no_changes"));
        assert!(source.contains("location_update_duplicate"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("write_location_update_audit"));
        assert!(source.contains("location_update_audit_failed"));
        assert!(source.contains("restricted_instructions_reason"));
        assert!(source.contains("location_restricted_instructions_allowed(&user)"));
        assert!(source.contains("location_restricted_instructions_forbidden"));
        assert!(source.contains("location_restricted_instructions_reason_required"));
        for field in [
            "facility_name",
            "location_type",
            "status",
            "address",
            "timezone",
            "primary_contact",
            "after_hours_contact",
            "dispatch_instructions",
            "restricted_instructions",
            "owner",
            "linked_customer_ids",
            "linked_carrier_ids",
        ] {
            assert!(source.contains(field), "missing update field {field}");
        }
    }

    #[test]
    fn location_update_validation_rejects_empty_controlled_values_and_no_changes() {
        let empty = LocationUpdateRequest::default();
        assert_eq!(
            validate_location_update_request(&empty).unwrap_err(),
            "location_update_no_changes"
        );

        let invalid = LocationUpdateRequest {
            facility_name: Some("  ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&invalid).unwrap_err(),
            "missing_location_facility_name"
        );

        let restricted_without_reason = LocationUpdateRequest {
            restricted_instructions: Some("Use guard shack gate code".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&restricted_without_reason).unwrap_err(),
            "location_restricted_instructions_reason_required"
        );

        let restricted_with_reason = LocationUpdateRequest {
            restricted_instructions: Some("Use guard shack gate code".to_string()),
            restricted_instructions_reason: Some("Security update".to_string()),
            ..Default::default()
        };
        assert!(validate_location_update_request(&restricted_with_reason).is_ok());

        let valid = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            timezone: Some("America/Denver".to_string()),
            linked_customer_ids: Some(vec![Uuid::from_u128(501)]),
            ..Default::default()
        };
        assert!(validate_location_update_request(&valid).is_ok());
    }

    #[test]
    fn location_update_changes_capture_every_supplied_field() {
        let before = LocationRecord {
            id: Uuid::from_u128(602),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            status: Some("Needs Review".to_string()),
            city: Some("Fort Worth".to_string()),
            owner: Some("Ops".to_string()),
            linked_carrier_ids: Some(vec![Uuid::from_u128(701), Uuid::from_u128(702)]),
            ..Default::default()
        };

        let changes = location_update_changes(&before, &request);
        let fields: Vec<_> = changes.iter().map(|change| change.field).collect();

        assert_eq!(
            fields,
            vec![
                "facility_name",
                "status",
                "city",
                "owner",
                "linked_carrier_ids"
            ]
        );
        assert_eq!(changes[0].before.as_deref(), Some("Dock 9"));
        assert_eq!(changes[0].after.as_deref(), Some("Dock 10"));
        assert_eq!(
            changes[4].after.as_deref(),
            Some("00000000-0000-0000-0000-0000000002bd,00000000-0000-0000-0000-0000000002be")
        );
    }

    #[test]
    fn location_update_audit_event_records_every_changed_field() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(801),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationRecord {
            id: Uuid::from_u128(802),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let after = LocationRecord {
            name: "Dock 10".to_string(),
            city: Some("Fort Worth".to_string()),
            ..before.clone()
        };
        let request = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            city: Some("Fort Worth".to_string()),
            dispatch_instructions: Some("Use north gate".to_string()),
            restricted_instructions: Some("Gate code 1234".to_string()),
            restricted_instructions_reason: Some("Security update".to_string()),
            ..Default::default()
        };
        let changes = location_update_changes(&before, &request);

        let event = location_update_audit_event(
            &user,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("Security update"),
            Some("corr-10"),
        );

        assert_eq!(event.route, "PATCH /api/locations/:id");
        assert_eq!(event.operation, "location_update");
        assert_eq!(event.result_type.as_deref(), Some("location"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(before.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-10"));
        assert_eq!(event.filters["changed_fields"][0], "facility_name");
        assert_eq!(event.filters["changed_fields"][1], "city");
        assert_eq!(event.filters["changed_fields"][2], "dispatch_instructions");
        assert_eq!(
            event.filters["changed_fields"][3],
            "restricted_instructions"
        );
        assert_eq!(
            event.filters["changes"]["facility_name"]["before"],
            "Dock 9"
        );
        assert_eq!(
            event.filters["changes"]["facility_name"]["after"],
            "Dock 10"
        );
        assert_eq!(
            event.filters["changes"]["restricted_instructions"]["after"],
            "[redacted]"
        );
        assert_eq!(
            event.filters["restricted_instructions_reason"],
            "Security update"
        );
    }

    #[test]
    fn location_status_controls_normalize_supported_states_and_require_reasons() {
        assert_eq!(
            normalize_location_status(Some("Active")).as_deref(),
            Some("active")
        );
        assert_eq!(
            normalize_location_status(Some("Needs Review")).as_deref(),
            Some("needs_review")
        );
        assert_eq!(
            normalize_location_status(Some("geocode review")).as_deref(),
            Some("geocode_review")
        );
        assert!(normalize_location_status(Some("pending")).is_none());

        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Blocked".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "location_status_reason_required"
        );

        create.status_reason = Some("Facility closed".to_string());
        assert!(validate_location_create_request(&create).is_ok());

        let update = LocationUpdateRequest {
            status: Some("Archived".to_string()),
            status_reason: None,
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&update).unwrap_err(),
            "location_status_reason_required"
        );
    }

    #[test]
    fn location_status_update_audit_records_status_and_reason_changes() {
        let before = LocationRecord {
            id: Uuid::from_u128(902),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationUpdateRequest {
            status: Some("Blocked".to_string()),
            status_reason: Some("Flood damage".to_string()),
            ..Default::default()
        };

        let changes = location_update_changes(&before, &request);
        let fields: Vec<_> = changes.iter().map(|change| change.field).collect();

        assert!(fields.contains(&"status"));
        assert!(fields.contains(&"status_reason"));
        assert_eq!(
            changes
                .iter()
                .find(|change| change.field == "status")
                .and_then(|change| change.after.as_deref()),
            Some("blocked")
        );
        assert_eq!(
            changes
                .iter()
                .find(|change| change.field == "status_reason")
                .and_then(|change| change.after.as_deref()),
            Some("Flood damage")
        );
    }

    #[test]
    fn location_type_classification_normalizes_supported_types_and_labels() {
        let cases = [
            ("shipper", "shipper", "Shipper"),
            ("receiver", "receiver", "Receiver"),
            ("yard", "yard", "Yard"),
            ("terminal", "terminal", "Terminal"),
            ("port", "port", "Port"),
            ("rail ramp", "rail_ramp", "Rail ramp"),
            ("warehouse", "warehouse", "Warehouse"),
            ("cross-dock", "cross_dock", "Cross-dock"),
            ("shop", "shop", "Shop"),
            (
                "customer facility",
                "customer_facility",
                "Customer facility",
            ),
            ("carrier facility", "carrier_facility", "Carrier facility"),
            ("other", "other", "Other"),
        ];

        for (input, token, label) in cases {
            assert_eq!(normalize_location_type(Some(input)).as_deref(), Some(token));
            assert_eq!(location_type_label(token), label);
        }
        assert!(normalize_location_type(Some("random")).is_none());
    }

    #[test]
    fn location_type_classification_links_workflow_behavior() {
        let shipper = location_type_classification("shipper").expect("shipper classification");
        assert_eq!(shipper.appointment_profile, "pickup");
        assert_eq!(shipper.access_profile, "driver_check_in");
        assert_eq!(shipper.geofence_profile, "dock_or_gate");
        assert_eq!(shipper.load_workflow, "origin");

        let receiver = location_type_classification("receiver").expect("receiver classification");
        assert_eq!(receiver.appointment_profile, "delivery");
        assert_eq!(receiver.load_workflow, "destination");

        let shop = location_type_classification("shop").expect("shop classification");
        assert_eq!(shop.appointment_profile, "service");
        assert_eq!(shop.load_workflow, "maintenance");
    }

    #[test]
    fn location_create_and_update_reject_invalid_type_and_audit_canonical_type_label() {
        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("not a type".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "invalid_location_type"
        );

        create.location_type = Some("Rail Ramp".to_string());
        assert!(validate_location_create_request(&create).is_ok());

        let update = LocationUpdateRequest {
            location_type: Some("bad type".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&update).unwrap_err(),
            "invalid_location_type"
        );

        let record = LocationRecord {
            id: Uuid::from_u128(952),
            name: "Ramp 1".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        create.location_type = Some("Rail Ramp".to_string());
        let snapshot = location_create_audit_snapshot(&record, &create);

        assert_eq!(snapshot["location_type"], "rail_ramp");
        assert_eq!(snapshot["location_type_label"], "Rail ramp");
    }
}
