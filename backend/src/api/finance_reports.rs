use std::time::Instant;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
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
const REPORT_EXPORT_FORMATS: &[&str] = &["csv"];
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
        .route(
            "/:report_key",
            get(get_finance_report).post(run_finance_report),
        )
        .route("/:report_key/run", post(run_finance_report))
        .route("/runs/:run_id", get(get_finance_report_run))
        .route("/runs/:run_id/export", get(export_finance_report_run))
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
    queued_at: Option<chrono::DateTime<Utc>>,
    started_at: Option<chrono::DateTime<Utc>>,
    created_at: chrono::DateTime<Utc>,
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

    let date_from = parse_date(&request.date_from).expect("validated date_from");
    let date_to = parse_date(&request.date_to).expect("validated date_to");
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
        "run_route": format!("/api/finance/reports/{}/run", definition.key)
    })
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
        "as_of_timestamp": Utc::now(),
        "timezone": REPORTING_TIMEZONE,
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
        "queued" | "running" | "completed" | "failed" | "expired" | "cancelled"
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
            "cancellation_supported": false,
            "cancellation_state": "unsupported_synchronous_v1"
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
        _ => None,
    }
}

fn export_file_extension(format: &str) -> Option<&'static str> {
    match format {
        "csv" => Some("csv"),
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

fn export_body(run: &ReportRunRow, _format: &str, can_view_restricted: bool) -> String {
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
    csv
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

        let csv = export_body(&run, "csv", false);
        assert!(csv.contains("[redacted]"));
        assert!(csv.contains("Redacted Fields"));
        assert!(!csv.contains(",1000,750,250,25,"));
    }

    #[test]
    fn finance_reporting_export_v1_advertises_only_real_csv() {
        let run = report_run_fixture("margin_summary");

        assert!(export_format_supported(&run, "csv"));
        assert_eq!(export_content_type("csv"), Some("text/csv; charset=utf-8"));
        assert_eq!(export_file_extension("csv"), Some("csv"));
        assert!(!export_format_supported(&run, "xlsx"));
        assert!(!export_format_supported(&run, "pdf"));
        assert_eq!(export_content_type("xlsx"), None);
        assert_eq!(export_content_type("pdf"), None);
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

        let csv = export_body(&run, "csv", true);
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
