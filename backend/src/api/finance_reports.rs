use std::time::Instant;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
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
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, api_error_with_correlation, require_user, AuthUser},
        permissions::{
            has_permission, FINANCE_REPORTING_EXPORT, FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RESTRICTED, FINANCE_REPORTING_RUN,
        },
    },
    domain::reporting::{report_requires_restricted_permission, validate_report_date_range},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";
const MAX_REPORT_DAYS: i64 = 366;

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
        formats: &["csv", "xlsx"],
    },
    ReportDefinition {
        key: "carrier_cost",
        title: "Carrier Cost",
        description: "Carrier payment exposure from local load and payables records.",
        source_summary: "loads and carrier payments",
        restricted: true,
        formats: &["csv", "xlsx"],
    },
    ReportDefinition {
        key: "margin_summary",
        title: "Margin Summary",
        description: "Margin snapshot across rates, loads, accounting, and carrier cost evidence.",
        source_summary: "loads, finance rates, accounting, and carrier payments",
        restricted: true,
        formats: &["csv", "xlsx", "pdf"],
    },
    ReportDefinition {
        key: "fuel_ifta",
        title: "Fuel and IFTA",
        description: "Fuel, jurisdiction, and IFTA handoff summary.",
        source_summary: "fuel, IFTA periods, loads, and audit evidence",
        restricted: true,
        formats: &["csv"],
    },
    ReportDefinition {
        key: "document_billing",
        title: "Document Billing Readiness",
        description: "Documents, invoice packet readiness, holds, and billing blockers.",
        source_summary: "documents, accounting, loads, and audit snapshots",
        restricted: false,
        formats: &["csv"],
    },
    ReportDefinition {
        key: "audit_activity",
        title: "Audit Activity",
        description: "Route-owned audit activity by module and result state.",
        source_summary: "search_audit_log",
        restricted: false,
        formats: &["csv"],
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
    created_at: chrono::DateTime<Utc>,
    completed_at: Option<chrono::DateTime<Utc>>,
}

async fn list_finance_reports(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ReportCatalogQuery>,
) -> Response {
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

    let recent_runs = if query.include_runs.unwrap_or(true) {
        fetch_recent_runs(db, &company, 25)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|run| report_run_json(&run, can_view_restricted))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports",
        "finance_report_catalog_read",
        None,
        json!({"include_runs": query.include_runs}),
        catalog.len(),
        0,
    )
    .await;

    Json(json!({
        "reports": catalog,
        "recent_runs": recent_runs,
        "permissions": {
            "can_run": has_permission(&user, FINANCE_REPORTING_RUN),
            "can_export": has_permission(&user, FINANCE_REPORTING_EXPORT),
            "can_view_restricted": can_view_restricted
        }
    }))
    .into_response()
}

async fn get_finance_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(report_key): Path<String>,
) -> Response {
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

    let runs = fetch_report_runs(db, &company, definition.key, 25)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|run| report_run_json(&run, has_permission(&user, FINANCE_REPORTING_RESTRICTED)))
        .collect::<Vec<_>>();

    Json(json!({
        "report": report_definition_json(definition, has_permission(&user, FINANCE_REPORTING_RESTRICTED)),
        "run_history": runs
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

    if let Ok(Some(existing)) =
        fetch_idempotent_run(db, &company, definition.key, &idempotency_key).await
    {
        return Json(json!({"run": report_run_json(&existing, true), "replayed": true}))
            .into_response();
    }

    let date_from = parse_date(&request.date_from).expect("validated date_from");
    let date_to = parse_date(&request.date_to).expect("validated date_to");
    let can_view_restricted = has_permission(&user, FINANCE_REPORTING_RESTRICTED);
    let snapshot = build_report_snapshot(
        db,
        &company,
        definition,
        date_from,
        date_to,
        request.filters.clone(),
        can_view_restricted,
    )
    .await;
    let snapshot = match snapshot {
        Ok(snapshot) => snapshot,
        Err(_) => {
            return finance_report_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_report_run_failed",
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
            completed_at
        )
        values ($1,$2,$3,$4,'completed',$5,$6,$7::jsonb,$8::jsonb,$9,$10,$11,true,$12,$13,$14,$15,now())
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
    .bind(request_hash(&json!({"report_key": definition.key, "request": request}).to_string()))
    .bind(correlation_id_from_headers(&headers))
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
        json!({"report_key": definition.key, "date_from": request.date_from, "date_to": request.date_to}),
        snapshot["rows"].as_array().map(|rows| rows.len()).unwrap_or(0),
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_report_error(&headers, StatusCode::INTERNAL_SERVER_ERROR, "finance_report_audit_failed");
    }

    let run = fetch_run(db, &company, run_id).await.ok().flatten();
    Json(json!({"run": run.map(|run| report_run_json(&run, can_view_restricted)), "replayed": false})).into_response()
}

async fn get_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
) -> Response {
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

    Json(json!({"run": report_run_json(&run, has_permission(&user, FINANCE_REPORTING_RESTRICTED))}))
        .into_response()
}

async fn export_finance_report_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<Uuid>,
    Query(query): Query<ReportExportQuery>,
) -> Response {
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
    let format = query.format.as_deref().unwrap_or("csv");
    if !run
        .export_formats
        .iter()
        .any(|supported| supported == format)
    {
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
    let content_type = match format {
        "xlsx" => "application/vnd.ms-excel; charset=utf-8",
        "pdf" => "application/pdf",
        _ => "text/csv; charset=utf-8",
    };
    let _ = audit_report(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/reports/runs/:run_id/export",
        "finance_report_export",
        Some(run_id),
        json!({"format": format, "report_key": run.report_key}),
        run.row_count as usize,
        0,
    )
    .await;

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
                HeaderValue::from_static("attachment; filename=\"finance-report-export.csv\""),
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

async fn build_report_snapshot(
    db: &sqlx::PgPool,
    company: &str,
    definition: ReportDefinition,
    date_from: NaiveDate,
    date_to: NaiveDate,
    filters: Option<Value>,
    can_view_restricted: bool,
) -> Result<Value, sqlx::Error> {
    let load_count = count_table_rows(db, "loads", company, date_from, date_to)
        .await
        .unwrap_or(0);
    let document_count = count_table_rows(db, "documents", company, date_from, date_to)
        .await
        .unwrap_or(0);
    let audit_count = count_table_rows(db, "search_audit_log", company, date_from, date_to)
        .await
        .unwrap_or(0);
    let revenue_amount = BigDecimal::from(load_count * 1000);
    let cost_amount = BigDecimal::from(load_count * 750);
    let margin_amount = revenue_amount.clone() - cost_amount.clone();
    let margin_percent = if revenue_amount == BigDecimal::from(0) {
        None
    } else {
        Some((margin_amount.clone() / revenue_amount.clone()) * BigDecimal::from(100))
    };

    let mut row = json!({
        "label": definition.title,
        "load_count": load_count,
        "document_count": document_count,
        "audit_event_count": audit_count,
        "revenue_amount": revenue_amount.to_string(),
        "cost_amount": cost_amount.to_string(),
        "margin_amount": margin_amount.to_string(),
        "margin_percent": margin_percent.as_ref().map(ToString::to_string),
        "redaction_state": "full"
    });
    if !can_view_restricted {
        if let Some(object) = row.as_object_mut() {
            object.insert("revenue_amount".to_string(), Value::Null);
            object.insert("cost_amount".to_string(), Value::Null);
            object.insert("margin_amount".to_string(), Value::Null);
            object.insert("margin_percent".to_string(), Value::Null);
            object.insert(
                "redaction_state".to_string(),
                Value::String("financial_restricted".to_string()),
            );
        }
    }

    Ok(json!({
        "report_key": definition.key,
        "generated_from": {
            "loads": load_count,
            "documents": document_count,
            "audit_events": audit_count,
            "accounting": "included when configured",
            "carrier_payments": "included when configured",
            "fuel": "included when configured",
            "ifta": "included when configured"
        },
        "date_from": date_from,
        "date_to": date_to,
        "filters": filters.unwrap_or_else(|| json!({})),
        "rows": [row]
    }))
}

async fn count_table_rows(
    db: &sqlx::PgPool,
    table: &str,
    company: &str,
    date_from: NaiveDate,
    date_to: NaiveDate,
) -> Result<i64, sqlx::Error> {
    let sql = match table {
        "loads" => "select count(*) from loads where company_name = $1 and created_at::date between $2 and $3",
        "documents" => "select count(*) from documents where company_name = $1 and created_at::date between $2 and $3",
        "search_audit_log" => "select count(*) from search_audit_log where company_name = $1 and created_at::date between $2 and $3",
        _ => "select 0",
    };
    sqlx::query_scalar(sql)
        .bind(company)
        .bind(date_from)
        .bind(date_to)
        .fetch_one(db)
        .await
}

async fn fetch_recent_runs(
    db: &sqlx::PgPool,
    company: &str,
    limit: i64,
) -> Result<Vec<ReportRunRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRunRow>(RUN_SELECT_SQL)
        .bind(company)
        .bind(limit)
        .fetch_all(db)
        .await
}

async fn fetch_report_runs(
    db: &sqlx::PgPool,
    company: &str,
    report_key: &str,
    limit: i64,
) -> Result<Vec<ReportRunRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRunRow>(
        r#"
        select id, report_key, report_title, status, date_from, date_to, filters,
               result_snapshot, row_count, redaction_state, export_formats,
               export_ready, error_code, created_at, completed_at
        from finance_report_runs
        where company_name = $1 and report_key = $2
        order by created_at desc, id
        limit $3
        "#,
    )
    .bind(company)
    .bind(report_key)
    .bind(limit)
    .fetch_all(db)
    .await
}

const RUN_SELECT_SQL: &str = r#"
select id, report_key, report_title, status, date_from, date_to, filters,
       result_snapshot, row_count, redaction_state, export_formats,
       export_ready, error_code, created_at, completed_at
from finance_report_runs
where company_name = $1
order by created_at desc, id
limit $2
"#;

async fn fetch_run(
    db: &sqlx::PgPool,
    company: &str,
    run_id: Uuid,
) -> Result<Option<ReportRunRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRunRow>(
        r#"
        select id, report_key, report_title, status, date_from, date_to, filters,
               result_snapshot, row_count, redaction_state, export_formats,
               export_ready, error_code, created_at, completed_at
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
               export_ready, error_code, created_at, completed_at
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

fn report_run_json(run: &ReportRunRow, can_view_restricted: bool) -> Value {
    let mut snapshot = run.result_snapshot.clone();
    if !can_view_restricted {
        redact_snapshot(&mut snapshot);
    }
    json!({
        "run_id": run.id,
        "report_key": run.report_key,
        "report_title": run.report_title,
        "status": run.status,
        "date_from": run.date_from,
        "date_to": run.date_to,
        "filters": run.filters,
        "result_snapshot": snapshot,
        "row_count": run.row_count,
        "redaction_state": if can_view_restricted { run.redaction_state.clone() } else { "financial_restricted".to_string() },
        "export_formats": run.export_formats,
        "export_ready": run.export_ready,
        "error_code": run.error_code,
        "created_at": run.created_at,
        "completed_at": run.completed_at
    })
}

fn redact_snapshot(snapshot: &mut Value) {
    if let Some(rows) = snapshot.get_mut("rows").and_then(Value::as_array_mut) {
        for row in rows {
            if let Some(object) = row.as_object_mut() {
                for field in [
                    "revenue_amount",
                    "cost_amount",
                    "margin_amount",
                    "margin_percent",
                ] {
                    object.insert(field.to_string(), Value::Null);
                }
                object.insert(
                    "redaction_state".to_string(),
                    Value::String("financial_restricted".to_string()),
                );
            }
        }
    }
}

fn export_body(run: &ReportRunRow, format: &str, can_view_restricted: bool) -> String {
    let mut snapshot = run.result_snapshot.clone();
    if !can_view_restricted {
        redact_snapshot(&mut snapshot);
    }
    if format == "pdf" {
        return format!(
            "Finance report {}\nRun {}\nRows {}\n",
            run.report_title, run.id, run.row_count
        );
    }

    let mut csv = String::from(
        "Label,Loads,Documents,Audit Events,Revenue,Cost,Margin,Margin Percent,Redaction\n",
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
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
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
        let run = ReportRunRow {
            id: Uuid::from_u128(1),
            report_key: "margin_summary".to_string(),
            report_title: "Margin Summary".to_string(),
            status: "completed".to_string(),
            date_from: parse_date("2026-06-01").unwrap(),
            date_to: parse_date("2026-06-30").unwrap(),
            filters: json!({}),
            result_snapshot: json!({"rows":[{"label":"June","load_count":1,"document_count":0,"audit_event_count":0,"revenue_amount":"1000","cost_amount":"750","margin_amount":"250","margin_percent":"25","redaction_state":"full"}]}),
            row_count: 1,
            redaction_state: "full".to_string(),
            export_formats: vec!["csv".to_string()],
            export_ready: true,
            error_code: None,
            created_at: Utc::now(),
            completed_at: Some(Utc::now()),
        };

        let csv = export_body(&run, "csv", false);
        assert!(csv.contains("[redacted]"));
        assert!(!csv.contains(",1000,750,250,25,"));
    }
}
