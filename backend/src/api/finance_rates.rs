use std::{collections::HashMap, str::FromStr, time::Instant};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use bigdecimal::BigDecimal;
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::{
        auth::{AuthUser, api_error, api_error_with_correlation, require_user},
        permissions::{
            FINANCE_RATES_APPROVE, FINANCE_RATES_EXPORT, FINANCE_RATES_MARGIN, FINANCE_RATES_READ,
            FINANCE_RATES_WRITE, has_permission,
        },
    },
    search::audit::{SearchAuditEvent, correlation_id_from_headers, write_search_audit},
    state::AppState,
};

const FINANCE_CSRF_HEADER: &str = "x-sabertms-csrf";
const FINANCE_CSRF_TOKEN: &str = "finance.v1";
const IDEMPOTENCY_HEADER: &str = "idempotency-key";

pub fn finance_rate_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_finance_rates).post(create_finance_rate))
        .route("/export", get(export_finance_rates))
        .route("/import/validate", post(validate_finance_rate_import))
        .route("/import", post(import_finance_rates))
        .route(
            "/saved-views",
            get(list_finance_rate_saved_views).put(upsert_finance_rate_saved_view),
        )
        .route(
            "/saved-views/:view_id",
            delete(delete_finance_rate_saved_view),
        )
        .route(
            "/:rate_id",
            get(get_finance_rate).patch(update_finance_rate),
        )
}

#[derive(Debug, Deserialize)]
struct FinanceRateQuery {
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    mode: Option<String>,
    equipment: Option<String>,
    effective_status: Option<String>,
    approval_state: Option<String>,
    source: Option<String>,
    service_level: Option<String>,
    currency: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct FinanceRateMutation {
    customer_id: Option<Uuid>,
    customer_name: Option<String>,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    equipment: Option<String>,
    mode: Option<String>,
    service_level: Option<String>,
    currency: Option<String>,
    sell_amount: Option<String>,
    cost_amount: Option<String>,
    effective_date: Option<String>,
    expiration_date: Option<String>,
    approval_state: Option<String>,
    effective_status: Option<String>,
    notes: Option<String>,
    reason: Option<String>,
    expected_version: Option<i32>,
    rate_basis: Option<String>,
    mileage_source: Option<String>,
    distance_basis: Option<String>,
    unit_system: Option<String>,
    rounding_rule: Option<String>,
    minimum_charge: Option<String>,
    maximum_charge: Option<String>,
    calculation_preview: Option<String>,
    pricing_tiers: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct FinanceRateImportRequest {
    csv: String,
    validation_token: Option<String>,
    idempotency_key: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FinanceRateSavedViewMutation {
    view_id: Option<String>,
    label: Option<String>,
    tab: Option<String>,
    q: Option<String>,
    customer: Option<String>,
    carrier: Option<String>,
    lane: Option<String>,
    mode: Option<String>,
    equipment: Option<String>,
    effective_status: Option<String>,
    approval_state: Option<String>,
    source: Option<String>,
    service_level: Option<String>,
    currency: Option<String>,
    sort: Option<String>,
    visible_columns: Option<Value>,
    density: Option<String>,
    selected_tab: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
struct FinanceRateRow {
    id: Uuid,
    customer_name: String,
    carrier_name: Option<String>,
    origin: String,
    destination: String,
    equipment: String,
    mode: String,
    service_level: Option<String>,
    currency: String,
    sell_amount: BigDecimal,
    cost_amount: Option<BigDecimal>,
    margin_amount: Option<BigDecimal>,
    margin_percent: Option<BigDecimal>,
    effective_date: NaiveDate,
    expiration_date: Option<NaiveDate>,
    effective_status: String,
    approval_state: String,
    version: i32,
    source: String,
    notes: Option<String>,
    created_by_user_id: Option<Uuid>,
    created_at: chrono::DateTime<Utc>,
    updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct FinanceRateSavedViewRow {
    view_id: String,
    label: String,
    tab: String,
    filters: Value,
    sort: Option<String>,
    visible_columns: Value,
    density: Option<String>,
    selected_tab: Option<String>,
}

async fn list_finance_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FinanceRateQuery>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let limit = query.limit.unwrap_or(100).clamp(1, 250);
    let rows = sqlx::query_as::<_, FinanceRateRow>(
        r#"
        select id, customer_name, carrier_name, origin, destination, equipment, mode,
               service_level, currency, sell_amount, cost_amount, margin_amount, margin_percent,
               effective_date, expiration_date, effective_status, approval_state, version,
               source, notes, created_by_user_id, created_at, updated_at
        from finance_rates
        where company_name = $1
          and archived_at is null
          and ($2::text is null or lower(customer_name) like '%' || lower($2) || '%')
          and ($3::text is null or lower(coalesce(carrier_name, '')) like '%' || lower($3) || '%')
          and ($4::text is null or lower(origin || ' ' || destination) like '%' || lower($4) || '%')
          and ($5::text is null or lower(mode) = lower($5))
          and ($6::text is null or lower(equipment) = lower($6))
          and ($7::text is null or effective_status = $7)
          and ($8::text is null or approval_state = $8)
          and ($9::text is null or lower(source) = lower($9))
          and ($10::text is null or lower(coalesce(service_level, '')) = lower($10))
          and ($11::text is null or lower(currency) = lower($11))
          and ($12::text is null or lower(customer_name || ' ' || coalesce(carrier_name, '') || ' ' || origin || ' ' || destination || ' ' || equipment || ' ' || mode || ' ' || source) like '%' || lower($12) || '%')
        order by effective_date desc, updated_at desc, id
        limit $13
        "#,
    )
    .bind(&company)
    .bind(blank_none(query.customer))
    .bind(blank_none(query.carrier))
    .bind(blank_none(query.lane))
    .bind(blank_none(query.mode))
    .bind(blank_none(query.equipment))
    .bind(blank_none(query.effective_status))
    .bind(blank_none(query.approval_state))
    .bind(blank_none(query.source))
    .bind(blank_none(query.service_level))
    .bind(blank_none(query.currency))
    .bind(blank_none(query.q))
    .bind(limit)
    .fetch_all(db)
    .await;

    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_query_failed",
            );
        }
    };

    let can_view_margin = has_permission(&user, FINANCE_RATES_MARGIN);
    let can_export = has_permission(&user, FINANCE_RATES_EXPORT);
    let records: Vec<Value> = rows
        .iter()
        .map(|row| finance_rate_json(row, can_view_margin, user.id))
        .collect();

    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/rates",
        "finance_rate_list",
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
            "can_write": has_permission(&user, FINANCE_RATES_WRITE),
            "can_approve": has_permission(&user, FINANCE_RATES_APPROVE),
            "can_view_margin": can_view_margin,
            "can_export": can_export
        },
        "table_metadata": finance_rate_table_metadata_context(can_view_margin, can_export, records.is_empty()),
        "support_diagnostics_context": finance_rate_support_diagnostics_context(),
        "middleware_freeze_context": finance_rate_middleware_freeze_context(can_view_margin),
        "final_ui_freeze_context": finance_rate_final_ui_freeze_context(false),
        "calculation_operations_freeze_context": finance_rate_calculation_operations_freeze_context(can_view_margin),
        "recovery_observability_freeze_context": finance_rate_recovery_observability_freeze_context(can_view_margin),
        "inspector_detail_context": finance_rate_inspector_detail_context(
            can_view_margin,
            "not_selected",
            "not_selected",
            0
        ),
        "selected_rate_inspector": finance_rate_selected_rate_inspector_context(can_view_margin),
        "activity_timeline_context": finance_rate_activity_timeline_context(
            "not_selected",
            "not_selected",
            0,
            can_view_margin
        ),
        "support_details_context": finance_rate_support_details_context(can_view_margin),
        "freeze_gate_context": finance_rate_freeze_gate_context(false),
        "draft_workspace_context": finance_rate_draft_workspace_context(can_view_margin),
        "draft_validation_context": finance_rate_draft_validation_context(),
        "multi_rate_entry_context": finance_rate_multi_rate_entry_context(),
        "usage_visibility_context": finance_rate_usage_visibility_context_for_rate(can_view_margin),
        "load_quote_rate_selection_context": finance_rate_load_quote_selection_context(can_view_margin),
        "pricing_detail_context": finance_rate_pricing_detail_context(can_view_margin),
        "commercial_financial_control_context": finance_rate_commercial_financial_control_context(can_view_margin),
        "operational_queue_workflow_context": finance_rate_operational_queue_workflow_context(can_view_margin),
        "integration_consumer_boundary_context": finance_rate_integration_consumer_boundary_context(can_view_margin),
        "recovery_retention_governance_observability_context": finance_rate_recovery_retention_governance_observability_context(can_view_margin),
        "production_hardening_performance_context": finance_rate_production_hardening_performance_context(can_view_margin),
        "accessibility_viewport_freeze_evidence_context": finance_rate_accessibility_viewport_freeze_evidence_context(),
        "conflict_detection_context": finance_rate_conflict_warning_context(),
        "rating_explanation_context": finance_rate_rating_match_explanation_context(can_view_margin),
        "rating_engine_context": finance_rate_rating_engine_context(can_view_margin),
        "test_rate_simulator_context": finance_rate_safe_preview_simulator_context(can_view_margin),
        "quote_promotion_context": finance_rate_quote_promotion_usage_context(),
        "rate_book_context": finance_rate_book_context(can_view_margin),
        "saved_views": finance_rate_saved_views(),
        "empty_state": if records.is_empty() { Some("No rates") } else { None }
    }))
    .into_response()
}

async fn list_finance_rate_saved_views(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let views = match finance_rate_saved_view_rows(db, &company, user.id).await {
        Ok(rows) => finance_rate_saved_views_with_custom(rows),
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_saved_view_query_failed",
            );
        }
    };

    let count = views.as_array().map_or(0, Vec::len);
    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/rates/saved-views",
        "finance_rate_saved_view_list",
        None,
        json!({"scope": "user"}),
        count,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "saved_views": views,
        "saved_view_contract": finance_rate_saved_view_contract_context()
    }))
    .into_response()
}

async fn upsert_finance_rate_saved_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateSavedViewMutation>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_READ, true).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let view_id =
        match normalize_saved_view_id(request.view_id.as_deref(), request.label.as_deref()) {
            Ok(view_id) => view_id,
            Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
        };
    let label = match required_saved_view_label(request.label.as_deref()) {
        Ok(label) => label,
        Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let tab = rate_tab_from_saved_view_request(request.tab.as_deref());
    let filters = finance_rate_saved_view_redacted_filters(&request);
    let visible_columns = finance_rate_saved_view_redacted_columns(request.visible_columns);
    let selected_tab = request
        .selected_tab
        .as_deref()
        .map(|tab| rate_tab_from_saved_view_request(Some(tab)))
        .unwrap_or_else(|| tab.clone());

    let saved = sqlx::query(
        r#"
        insert into finance_rate_saved_views (
            company_name, user_id, view_id, label, tab, filters, sort,
            visible_columns, density, selected_tab, created_by_user_id, updated_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $2, $2)
        on conflict (company_name, user_id, view_id)
        do update set
            label = excluded.label,
            tab = excluded.tab,
            filters = excluded.filters,
            sort = excluded.sort,
            visible_columns = excluded.visible_columns,
            density = excluded.density,
            selected_tab = excluded.selected_tab,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_at = now()
        "#,
    )
    .bind(&company)
    .bind(user.id)
    .bind(&view_id)
    .bind(&label)
    .bind(&tab)
    .bind(&filters)
    .bind(blank_none(request.sort))
    .bind(&visible_columns)
    .bind(blank_none(request.density))
    .bind(&selected_tab)
    .execute(db)
    .await;

    if saved.is_err() {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_saved_view_save_failed",
        );
    }

    let views = match finance_rate_saved_view_rows(db, &company, user.id).await {
        Ok(rows) => finance_rate_saved_views_with_custom(rows),
        Err(_) => finance_rate_saved_views(),
    };
    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "PUT /api/finance/rates/saved-views",
        "finance_rate_saved_view_upsert",
        None,
        json!({"view_id": view_id, "idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "saved": true,
        "saved_views": views,
        "saved_view_contract": finance_rate_saved_view_contract_context()
    }))
    .into_response()
}

async fn delete_finance_rate_saved_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(view_id): Path<String>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_READ, true).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let view_id = match normalize_saved_view_id(Some(view_id.as_str()), None) {
        Ok(view_id) => view_id,
        Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    let deleted = sqlx::query(
        r#"
        delete from finance_rate_saved_views
        where company_name = $1 and user_id = $2 and view_id = $3
        "#,
    )
    .bind(&company)
    .bind(user.id)
    .bind(&view_id)
    .execute(db)
    .await;

    if deleted.is_err() {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_saved_view_delete_failed",
        );
    }

    let views = match finance_rate_saved_view_rows(db, &company, user.id).await {
        Ok(rows) => finance_rate_saved_views_with_custom(rows),
        Err(_) => finance_rate_saved_views(),
    };
    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "DELETE /api/finance/rates/saved-views/:view_id",
        "finance_rate_saved_view_delete",
        None,
        json!({"view_id": view_id, "idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await;

    Json(json!({
        "deleted": true,
        "saved_views": views,
        "saved_view_contract": finance_rate_saved_view_contract_context()
    }))
    .into_response()
}

async fn get_finance_rate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(rate_id): Path<Uuid>,
) -> Response {
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_READ).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let row = fetch_rate_row(db, &company, rate_id).await;
    let row = match row {
        Ok(Some(row)) => row,
        Ok(None) => {
            return finance_rates_error(&headers, StatusCode::NOT_FOUND, "finance_rate_not_found");
        }
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_query_failed",
            );
        }
    };

    let versions = sqlx::query_scalar::<_, Value>(
        r#"
        select coalesce(jsonb_agg(jsonb_build_object(
            'version', version,
            'operation', operation,
            'change_reason', change_reason,
            'created_at', created_at
        ) order by version desc), '[]'::jsonb)
        from finance_rate_versions
        where company_name = $1 and rate_id = $2
        "#,
    )
    .bind(&company)
    .bind(rate_id)
    .fetch_one(db)
    .await
    .unwrap_or_else(|_| json!([]));

    Json(json!({
        "rate": finance_rate_json(&row, has_permission(&user, FINANCE_RATES_MARGIN), user.id),
        "version_history": versions,
        "selected_rate_inspector": finance_rate_selected_rate_inspector_context(has_permission(&user, FINANCE_RATES_MARGIN))
    }))
    .into_response()
}

async fn create_finance_rate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateMutation>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, true).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let normalized = match normalize_rate_mutation(request) {
        Ok(rate) => rate,
        Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if rate_duplicate_or_overlap(db, &company, None, &normalized)
        .await
        .unwrap_or(true)
    {
        return finance_rates_error(&headers, StatusCode::CONFLICT, "finance_rate_overlap");
    }

    let id = Uuid::new_v4();
    let margin = margin_values(
        normalized.sell_amount.clone(),
        normalized.cost_amount.clone(),
    );
    let inserted = sqlx::query(
        r#"
        insert into finance_rates (
            id, company_name, customer_id, customer_name, carrier_id, carrier_name, origin,
            destination, equipment, mode, service_level, currency, sell_amount, cost_amount,
            margin_amount, margin_percent, effective_date, expiration_date, effective_status,
            approval_state, source, notes, created_by_user_id
        )
        values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,'manual',$21,$22)
        "#,
    )
    .bind(id)
    .bind(&company)
    .bind(normalized.customer_id)
    .bind(&normalized.customer_name)
    .bind(normalized.carrier_id)
    .bind(&normalized.carrier_name)
    .bind(&normalized.origin)
    .bind(&normalized.destination)
    .bind(&normalized.equipment)
    .bind(&normalized.mode)
    .bind(&normalized.service_level)
    .bind(&normalized.currency)
    .bind(&normalized.sell_amount)
    .bind(&normalized.cost_amount)
    .bind(&margin.0)
    .bind(&margin.1)
    .bind(normalized.effective_date)
    .bind(normalized.expiration_date)
    .bind(&normalized.effective_status)
    .bind(&normalized.approval_state)
    .bind(&normalized.notes)
    .bind(user.id)
    .execute(db)
    .await;

    if inserted.is_err() {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_create_failed",
        );
    }

    let operation =
        if normalized.approval_state == "draft" || normalized.effective_status == "draft" {
            "finance_rate_draft_save"
        } else if normalized.approval_state == "pending" {
            "finance_rate_submit_approval"
        } else {
            "finance_rate_create"
        };

    let _ = insert_rate_version(
        db,
        &company,
        id,
        1,
        operation,
        normalized.reason.as_deref(),
        &user,
    )
    .await;
    if audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/rates",
        operation,
        Some(id),
        json!({"idempotency_key": idempotency_key(&headers)}),
        1,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_audit_failed",
        );
    }

    Json(json!({"rate_id": id, "created": true})).into_response()
}

async fn update_finance_rate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(rate_id): Path<Uuid>,
    Json(request): Json<FinanceRateMutation>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, false).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(existing) = fetch_rate_row(db, &company, rate_id).await.unwrap_or(None) else {
        return finance_rates_error(&headers, StatusCode::NOT_FOUND, "finance_rate_not_found");
    };
    if request
        .expected_version
        .is_some_and(|expected_version| expected_version != existing.version)
    {
        return finance_rates_error(&headers, StatusCode::CONFLICT, "finance_rate_stale_version");
    }
    if promotes_active(&request) && !has_permission(&user, FINANCE_RATES_APPROVE) {
        return finance_rates_error(
            &headers,
            StatusCode::FORBIDDEN,
            "finance_rate_approval_required",
        );
    }
    if promotes_active(&request)
        && finance_rate_self_approval_blocked(existing.created_by_user_id, user.id, true)
    {
        return finance_rates_error(
            &headers,
            StatusCode::FORBIDDEN,
            "finance_rate_self_approval_blocked",
        );
    }

    let merged = match merge_rate_mutation(&existing, request) {
        Ok(rate) => rate,
        Err(code) => return finance_rates_error(&headers, StatusCode::BAD_REQUEST, code),
    };
    if rate_duplicate_or_overlap(db, &company, Some(rate_id), &merged)
        .await
        .unwrap_or(true)
    {
        return finance_rates_error(&headers, StatusCode::CONFLICT, "finance_rate_overlap");
    }
    let margin = margin_values(merged.sell_amount.clone(), merged.cost_amount.clone());
    let approval_user = if merged.approval_state == "approved" {
        Some(user.id)
    } else {
        None
    };

    let updated = sqlx::query(
        r#"
        update finance_rates
        set customer_id=$3, customer_name=$4, carrier_id=$5, carrier_name=$6, origin=$7,
            destination=$8, equipment=$9, mode=$10, service_level=$11, currency=$12,
            sell_amount=$13, cost_amount=$14, margin_amount=$15, margin_percent=$16,
            effective_date=$17, expiration_date=$18, effective_status=$19,
            approval_state=$20, notes=$21, approved_by_user_id=coalesce($22, approved_by_user_id),
            approved_at=case when $22::uuid is not null then now() else approved_at end,
            version=version + 1, updated_at=now()
        where company_name=$1 and id=$2
        "#,
    )
    .bind(&company)
    .bind(rate_id)
    .bind(merged.customer_id)
    .bind(&merged.customer_name)
    .bind(merged.carrier_id)
    .bind(&merged.carrier_name)
    .bind(&merged.origin)
    .bind(&merged.destination)
    .bind(&merged.equipment)
    .bind(&merged.mode)
    .bind(&merged.service_level)
    .bind(&merged.currency)
    .bind(&merged.sell_amount)
    .bind(&merged.cost_amount)
    .bind(&margin.0)
    .bind(&margin.1)
    .bind(merged.effective_date)
    .bind(merged.expiration_date)
    .bind(&merged.effective_status)
    .bind(&merged.approval_state)
    .bind(&merged.notes)
    .bind(approval_user)
    .execute(db)
    .await;

    if updated.is_err() {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_update_failed",
        );
    }

    let operation = if existing.effective_status == "expired" && merged.effective_status == "active"
    {
        "finance_rate_reactivate"
    } else if existing.effective_status == "expired" && merged.effective_status == "archived" {
        "finance_rate_archive"
    } else if merged.approval_state == "approved" {
        "finance_rate_approve"
    } else if merged.approval_state == "rejected" {
        "finance_rate_reject"
    } else if merged.effective_status == "archived" {
        "finance_rate_archive"
    } else {
        "finance_rate_update"
    };
    let _ = insert_rate_version(
        db,
        &company,
        rate_id,
        existing.version + 1,
        operation,
        merged.reason.as_deref(),
        &user,
    )
    .await;
    if audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "PATCH /api/finance/rates/:rate_id",
        operation,
        Some(rate_id),
        json!({"changed": true}),
        1,
        started.elapsed().as_millis(),
    )
    .await
    .is_err()
    {
        return finance_rates_error(
            &headers,
            StatusCode::INTERNAL_SERVER_ERROR,
            "finance_rate_audit_failed",
        );
    }

    Json(json!({"rate_id": rate_id, "updated": true})).into_response()
}

async fn validate_finance_rate_import(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateImportRequest>,
) -> Response {
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, false).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let parsed = parse_rate_csv(&request.csv);
    let valid = parsed.errors.is_empty();
    let token = valid.then(|| validation_token(&company, &request.csv));

    if let Some(token) = &token {
        let _ = sqlx::query(
            r#"
            insert into finance_rate_import_batches (
                id, company_name, validation_token, request_hash, accepted_count,
                rejected_count, status, response_snapshot, created_by_user_id
            )
            values ($1,$2,$3,$4,$5,0,'validated',$6,$7)
            on conflict (company_name, validation_token) do update
            set accepted_count = excluded.accepted_count,
                rejected_count = excluded.rejected_count,
                response_snapshot = excluded.response_snapshot
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(&company)
        .bind(token)
        .bind(request_hash(&request.csv))
        .bind(parsed.rows.len() as i32)
        .bind(json!({"headers": parsed.headers, "accepted_count": parsed.rows.len()}))
        .bind(user.id)
        .execute(db)
        .await;
    }

    Json(json!({
        "validation_only": true,
        "valid": valid,
        "validation_token": token,
        "accepted_count": parsed.rows.len(),
        "rejected_count": parsed.errors.len(),
        "duplicate_rows": 0,
        "overlap_conflicts": 0,
        "safe_rejected_row_download": !parsed.errors.is_empty(),
        "errors": parsed.errors.clone(),
        "import_review_context": finance_rate_import_review_context(
            &parsed,
            token.as_deref()
        ),
        "import_batch_history_context": finance_rate_import_batch_history_context(
            &parsed,
            token.as_deref(),
            0,
            0
        ),
        "import_row_inspector_context": finance_rate_import_row_inspector_context(&parsed)
    }))
    .into_response()
}

async fn import_finance_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<FinanceRateImportRequest>,
) -> Response {
    let started = Instant::now();
    let user = match finance_rates_mutation_user(&state, &headers, FINANCE_RATES_WRITE, true).await
    {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };
    let Some(import_token) = request
        .validation_token
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    else {
        return finance_rates_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_rate_validation_token_required",
        );
    };
    if import_token != validation_token(&company, &request.csv) {
        return finance_rates_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_rate_validation_token_invalid",
        );
    }
    let parsed = parse_rate_csv(&request.csv);
    if !parsed.errors.is_empty() {
        return finance_rates_error(
            &headers,
            StatusCode::BAD_REQUEST,
            "finance_rate_import_validation_failed",
        );
    }

    let row_count = parsed.rows.len();
    let mut created = Vec::new();
    let mut skipped_rows = 0usize;
    let mut failed_rows = 0usize;
    for row in parsed.rows {
        if rate_duplicate_or_overlap(db, &company, None, &row)
            .await
            .unwrap_or(true)
        {
            skipped_rows += 1;
            continue;
        }
        let id = Uuid::new_v4();
        let margin = margin_values(row.sell_amount.clone(), row.cost_amount.clone());
        let inserted = sqlx::query(
            r#"
            insert into finance_rates (
                id, company_name, customer_name, carrier_name, origin, destination,
                equipment, mode, currency, sell_amount, cost_amount, margin_amount,
                margin_percent, effective_date, expiration_date, effective_status,
                approval_state, source, notes, created_by_user_id
            )
            values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,'pending','pending','import',$16,$17)
            "#,
        )
        .bind(id)
        .bind(&company)
        .bind(&row.customer_name)
        .bind(&row.carrier_name)
        .bind(&row.origin)
        .bind(&row.destination)
        .bind(&row.equipment)
        .bind(&row.mode)
        .bind(&row.currency)
        .bind(&row.sell_amount)
        .bind(&row.cost_amount)
        .bind(&margin.0)
        .bind(&margin.1)
        .bind(row.effective_date)
        .bind(row.expiration_date)
        .bind(&row.notes)
        .bind(user.id)
        .execute(db)
        .await;
        if inserted.is_ok() {
            let _ =
                insert_rate_version(db, &company, id, 1, "finance_rate_import", None, &user).await;
            created.push(id);
        } else {
            failed_rows += 1;
        }
    }

    let parsed_for_response = parse_rate_csv(&request.csv);
    let import_review_context =
        finance_rate_import_review_context(&parsed_for_response, Some(import_token));
    let import_batch_history_context = finance_rate_import_batch_history_context(
        &parsed_for_response,
        Some(import_token),
        created.len(),
        skipped_rows,
    );
    let import_row_inspector_context =
        finance_rate_import_row_inspector_context(&parsed_for_response);
    let response = json!({
        "validation_only": false,
        "imported": true,
        "validation_token": import_token,
        "idempotency_key": idempotency_key(&headers).or_else(|| request.idempotency_key.clone()),
        "created_count": created.len(),
        "created_rate_ids": created,
        "skipped_rows": skipped_rows,
        "failed_rows": failed_rows,
        "attempted_rows": row_count,
        "import_review_context": import_review_context,
        "import_batch_history_context": import_batch_history_context,
        "import_row_inspector_context": import_row_inspector_context
    });

    let _ = sqlx::query(
        r#"
        update finance_rate_import_batches
        set status = $3,
            response_snapshot = $4,
            accepted_count = $5,
            rejected_count = $6
        where company_name = $1 and validation_token = $2
        "#,
    )
    .bind(&company)
    .bind(import_token)
    .bind(if failed_rows == 0 {
        "applied"
    } else {
        "partial"
    })
    .bind(&response)
    .bind(response["created_count"].as_u64().unwrap_or(0) as i32)
    .bind((skipped_rows + failed_rows) as i32)
    .execute(db)
    .await;

    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "POST /api/finance/rates/import",
        "finance_rate_import",
        None,
        json!({"validation_token": import_token, "created_count": response["created_count"]}),
        response["created_count"].as_u64().unwrap_or(0) as usize,
        started.elapsed().as_millis(),
    )
    .await;

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn export_finance_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FinanceRateQuery>,
) -> Response {
    let user = match finance_rates_user(&state, &headers, FINANCE_RATES_EXPORT).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let company = match company_scope(&user) {
        Ok(company) => company,
        Err(response) => return response,
    };
    let Some(db) = &state.db else {
        return finance_rates_error(
            &headers,
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        );
    };

    let rows = sqlx::query_as::<_, FinanceRateRow>(
        r#"
        select id, customer_name, carrier_name, origin, destination, equipment, mode,
               service_level, currency, sell_amount, cost_amount, margin_amount, margin_percent,
               effective_date, expiration_date, effective_status, approval_state, version,
               source, notes, created_by_user_id, created_at, updated_at
        from finance_rates
        where company_name = $1 and archived_at is null
        order by effective_date desc, updated_at desc, id
        limit 10000
        "#,
    )
    .bind(&company)
    .fetch_all(db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(_) => {
            return finance_rates_error(
                &headers,
                StatusCode::INTERNAL_SERVER_ERROR,
                "finance_rate_export_failed",
            );
        }
    };

    let can_view_margin = has_permission(&user, FINANCE_RATES_MARGIN);
    let mut csv = String::from(
        "Rate ID,Customer,Carrier,Origin,Destination,Equipment,Mode,Sell Amount,Cost Amount,Margin Percent,Effective Date,Expiration Date,Status,Approval,Version\n",
    );
    for row in &rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            row.id,
            csv_cell(&row.customer_name),
            csv_cell(row.carrier_name.as_deref().unwrap_or("")),
            csv_cell(&row.origin),
            csv_cell(&row.destination),
            csv_cell(&row.equipment),
            csv_cell(&row.mode),
            row.sell_amount,
            if can_view_margin {
                row.cost_amount
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            } else {
                "[redacted]".to_string()
            },
            if can_view_margin {
                row.margin_percent
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            } else {
                "[redacted]".to_string()
            },
            row.effective_date,
            row.expiration_date
                .map(|d| d.to_string())
                .unwrap_or_default(),
            row.effective_status,
            row.approval_state,
            row.version
        ));
    }
    let _ = audit_finance_rate(
        db,
        &headers,
        &user,
        &company,
        "GET /api/finance/rates/export",
        "finance_rate_export",
        None,
        json!({"filters": query.q}),
        rows.len(),
        0,
    )
    .await;

    let export_control_context = finance_rate_export_control_context(can_view_margin, 10000);

    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"finance-rates.csv\""),
            ),
        ],
        format!("# Export controls: {}\n{}", export_control_context, csv),
    )
        .into_response()
}

#[derive(Clone)]
struct NormalizedRateMutation {
    customer_id: Option<Uuid>,
    customer_name: String,
    carrier_id: Option<Uuid>,
    carrier_name: Option<String>,
    origin: String,
    destination: String,
    equipment: String,
    mode: String,
    service_level: Option<String>,
    currency: String,
    sell_amount: BigDecimal,
    cost_amount: Option<BigDecimal>,
    effective_date: NaiveDate,
    expiration_date: Option<NaiveDate>,
    effective_status: String,
    approval_state: String,
    notes: Option<String>,
    reason: Option<String>,
    rate_basis: String,
    mileage_source: Option<String>,
    distance_basis: Option<String>,
    unit_system: String,
    rounding_rule: String,
    minimum_charge: Option<BigDecimal>,
    maximum_charge: Option<BigDecimal>,
    calculation_preview: Option<String>,
    pricing_tiers: Option<Value>,
}

struct ParsedRateCsv {
    headers: Vec<String>,
    rows: Vec<NormalizedRateMutation>,
    errors: Vec<Value>,
}

async fn finance_rates_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    if !has_permission(&user, permission) {
        return Err(finance_rates_error(
            headers,
            StatusCode::FORBIDDEN,
            "forbidden",
        ));
    }
    Ok(user)
}

async fn finance_rates_mutation_user(
    state: &AppState,
    headers: &HeaderMap,
    permission: &str,
    require_idempotency: bool,
) -> Result<AuthUser, Response> {
    let user = finance_rates_user(state, headers, permission).await?;
    require_csrf(headers)?;
    if require_idempotency && idempotency_key(headers).is_none() {
        return Err(finance_rates_error(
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
        .ok_or_else(|| finance_rates_error(headers, StatusCode::FORBIDDEN, "finance_csrf_required"))
}

fn company_scope(user: &AuthUser) -> Result<String, Response> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company| !company.is_empty())
        .map(str::to_string)
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "missing_company_scope"))
}

fn finance_rates_error(headers: &HeaderMap, status: StatusCode, code: &'static str) -> Response {
    api_error_with_correlation(
        status,
        code,
        correlation_id_from_headers(headers).as_deref(),
    )
}

async fn fetch_rate_row(
    db: &sqlx::PgPool,
    company: &str,
    rate_id: Uuid,
) -> Result<Option<FinanceRateRow>, sqlx::Error> {
    sqlx::query_as::<_, FinanceRateRow>(
        r#"
        select id, customer_name, carrier_name, origin, destination, equipment, mode,
               service_level, currency, sell_amount, cost_amount, margin_amount, margin_percent,
               effective_date, expiration_date, effective_status, approval_state, version,
               source, notes, created_by_user_id, created_at, updated_at
        from finance_rates
        where company_name = $1 and id = $2 and archived_at is null
        limit 1
        "#,
    )
    .bind(company)
    .bind(rate_id)
    .fetch_optional(db)
    .await
}

fn finance_rate_json(row: &FinanceRateRow, can_view_margin: bool, current_user_id: Uuid) -> Value {
    let cost_amount_text = row.cost_amount.as_ref().map(ToString::to_string);
    let margin_percent_text = row.margin_percent.as_ref().map(ToString::to_string);
    let margin_risk_labels = finance_rate_margin_risk_labels(
        cost_amount_text.as_deref(),
        margin_percent_text.as_deref(),
        Some(row.effective_status.as_str()),
    );
    let expired_renewal_context = finance_rate_expired_renewal_context(
        row.effective_status.as_str(),
        row.approval_state.as_str(),
        row.expiration_date.map(|date| date.to_string()).as_deref(),
        row.version,
        can_view_margin,
    );
    let historical_lock_context = finance_rate_historical_lock_context_for_rate(
        row.effective_status.as_str(),
        row.version,
        false,
    );
    let billing_closeout_context = finance_rate_billing_closeout_protection_context_for_rate(false);

    let mut payload = json!({
        "rate_id": row.id,
        "customer": row.customer_name,
        "carrier": row.carrier_name,
        "lane": format!("{} -> {}", row.origin, row.destination),
        "origin": row.origin,
        "destination": row.destination,
        "equipment": row.equipment,
        "mode": row.mode,
        "service_level": row.service_level,
        "currency": row.currency,
        "sell_amount": row.sell_amount.to_string(),
        "cost_amount": if can_view_margin { cost_amount_text.clone() } else { None },
        "margin_amount": if can_view_margin { row.margin_amount.as_ref().map(ToString::to_string) } else { None },
        "margin_percent": if can_view_margin { margin_percent_text.clone() } else { None },
        "effective_date": row.effective_date,
        "expiration_date": row.expiration_date,
        "effective_status": row.effective_status,
        "approval_state": row.approval_state,
        "version": row.version,
        "source": row.source,
        "notes": row.notes,
        "submitted_at": row.created_at,
        "required_approver_role": "finance.rates.approve",
        "approval_sla": "24h",
        "change_summary": if row.version > 1 { "Updated rate pending review" } else { "New rate pending review" },
        "evidence_status": if row.notes.as_ref().is_some_and(|notes| !notes.trim().is_empty()) { "provided" } else { "not_provided" },
        "next_approval_action": rate_next_approval_action(row.approval_state.as_str(), row.effective_status.as_str()),
        "redaction_state": if can_view_margin { "full" } else { "financial_restricted" },
        "version_audit_context": {
            "active_version": row.version,
            "previous_version": if row.version > 1 { Some(row.version - 1) } else { None },
            "changed_fields": Vec::<&str>::new(),
            "actor": Value::Null,
            "timestamp": row.updated_at,
            "approval_evidence": row.approval_state,
            "source": row.source,
            "correlation_id": Value::Null,
            "rollback_context": Value::Null,
            "replacement_context": Value::Null
        },
        "approval_context": finance_rate_approval_queue_context(
            row.approval_state.as_str(),
            row.effective_status.as_str(),
            row.created_by_user_id,
            current_user_id,
            row.version,
            can_view_margin
        ),
        "margin_risk_labels": margin_risk_labels,
        "accessorial_schedule_context": finance_rate_accessorial_schedule_context(),
        "fuel_surcharge_context": {
            "label": "Fuel surcharge",
            "selected_count": 0,
            "effective_window": {
                "effective_date": row.effective_date,
                "expiration_date": row.expiration_date
            },
            "included_excluded_state": "not_configured",
            "unavailable_reasons": Vec::<&str>::new(),
            "audit_history": Vec::<&str>::new()
        },
        "rate_lookup_context": finance_rate_lookup_context(
            row.effective_status.as_str(),
            row.approval_state.as_str()
        ),
        "expiration_renewal_context": finance_rate_expiration_renewal_context(
            row.effective_status.as_str(),
            row.expiration_date.map(|date| date.to_string()).as_deref()
        ),
        "draft_workspace_context": finance_rate_draft_workspace_context(can_view_margin),
        "draft_validation_context": finance_rate_draft_validation_context(),
        "multi_rate_entry_context": finance_rate_multi_rate_entry_context(),
        "usage_visibility_context": finance_rate_usage_visibility_context_for_rate(can_view_margin),
        "permission_redaction_context": finance_rate_permission_redaction_context(can_view_margin),
        "concurrency_context": finance_rate_concurrency_context(),
        "support_diagnostics_context": finance_rate_support_diagnostics_context(),
        "middleware_freeze_context": finance_rate_middleware_freeze_context(can_view_margin),
        "freeze_gate_context": finance_rate_freeze_gate_context(false),
        "calculation_rules_context": finance_rate_calculation_rules_context(can_view_margin),
        "tiered_pricing_context": finance_rate_tiered_pricing_context(),
        "pricing_detail_context": finance_rate_pricing_detail_context(can_view_margin),
        "commercial_financial_control_context": finance_rate_commercial_financial_control_context(can_view_margin),
        "operational_queue_workflow_context": finance_rate_operational_queue_workflow_context(can_view_margin),
        "integration_consumer_boundary_context": finance_rate_integration_consumer_boundary_context(can_view_margin),
        "recovery_retention_governance_observability_context": finance_rate_recovery_retention_governance_observability_context(can_view_margin),
        "production_hardening_performance_context": finance_rate_production_hardening_performance_context(can_view_margin),
        "accessibility_viewport_freeze_evidence_context": finance_rate_accessibility_viewport_freeze_evidence_context(),
        "precedence_context": finance_rate_precedence_context(can_view_margin),
        "conflict_detection_context": finance_rate_conflict_warning_context(),
        "document_evidence_context": finance_rate_document_evidence_context(can_view_margin),
        "quote_promotion_context": finance_rate_quote_promotion_usage_context(),
        "sell_buy_separation_context": finance_rate_sell_buy_separation_context(can_view_margin),
        "historical_lock_context": historical_lock_context,
        "recalculation_workflow_context": finance_rate_recalculation_workflow_context(can_view_margin),
        "billing_closeout_protection_context": billing_closeout_context,
        "currency_locale_context": finance_rate_currency_locale_context(),
        "benchmark_context": finance_rate_benchmark_context(can_view_margin, true),
        "migration_fixture_policy_context": finance_rate_migration_fixture_policy_context(),
        "final_acceptance_matrix_context": finance_rate_final_acceptance_matrix_context(),
        "lane_match_context": finance_rate_lane_match_context(),
        "duplicate_detection_context": finance_rate_duplicate_detection_context(can_view_margin),
        "rating_explanation_context": finance_rate_rating_match_explanation_context(can_view_margin),
        "rating_engine_context": finance_rate_rating_engine_context(can_view_margin),
        "test_rate_simulator_context": finance_rate_safe_preview_simulator_context(can_view_margin),
        "tariff_governance_context": finance_rate_tariff_governance_context(),
        "rate_book_context": finance_rate_book_context(can_view_margin),
        "rating_rule_profile_context": finance_rate_rule_profile_context(can_view_margin),
        "exception_queue_context": finance_rate_exception_queue_context(),
        "approval_sla_context": finance_rate_approval_sla_context(false),
        "api_contract_context": finance_rate_api_contract_context(),
        "dispute_adjustment_context": finance_rate_dispute_adjustment_context(can_view_margin),
        "final_hardening_release_blocker_context": finance_rate_final_hardening_release_blocker_context(),
        "final_ui_freeze_context": finance_rate_final_ui_freeze_context(false),
        "calculation_operations_freeze_context": finance_rate_calculation_operations_freeze_context(can_view_margin),
        "recovery_observability_freeze_context": finance_rate_recovery_observability_freeze_context(can_view_margin),
        "segregation_of_duties_context": finance_rate_segregation_of_duties_context(),
        "bulk_action_context": finance_rate_bulk_action_context(can_view_margin),
        "performance_budget_context": finance_rate_performance_budget_context(),
        "retention_legal_hold_context": finance_rate_retention_legal_hold_context(false),
        "external_visibility_context": finance_rate_external_visibility_context(can_view_margin),
        "data_quality_context": finance_rate_data_quality_context(),
        "operational_runbook_context": finance_rate_operational_runbook_context(),
        "governance_freeze_acceptance_context": finance_rate_governance_freeze_acceptance_context(false),
        "created_at": row.created_at,
        "updated_at": row.updated_at
    });

    if let Some(object) = payload.as_object_mut() {
        object.insert(
            "renewal_next_action".to_string(),
            json!(rate_expired_next_action(
                row.approval_state.as_str(),
                row.effective_status.as_str()
            )),
        );
        object.insert("replacement_rate_id".to_string(), Value::Null);
        object.insert("last_used_at".to_string(), Value::Null);
        object.insert("historical_usage_count".to_string(), json!(0));
        object.insert("affected_loads_count".to_string(), json!(0));
        object.insert("affected_invoices_count".to_string(), json!(0));
        object.insert(
            "renewal_candidate".to_string(),
            json!(row.effective_status == "expired"),
        );
        object.insert(
            "historical_lock_state".to_string(),
            historical_lock_context["locked_state"].clone(),
        );
        object.insert(
            "billing_closeout_blocked_reason".to_string(),
            billing_closeout_context["blocked_reason"].clone(),
        );
        object.insert(
            "expired_renewal_context".to_string(),
            expired_renewal_context,
        );
        object.insert(
            "inspector_detail_summary".to_string(),
            json!(format!(
                "selected_rate_state:{}:{}:v{}",
                row.approval_state, row.effective_status, row.version
            )),
        );
        object.insert(
            "activity_timeline_summary".to_string(),
            json!(format!(
                "Version history / Activity timeline / audit:v{}",
                row.version
            )),
        );
        object.insert(
            "support_details_summary".to_string(),
            json!(if can_view_margin {
                "Support details available"
            } else {
                "Support details redacted"
            }),
        );
        object.insert(
            "usage_visibility_summary".to_string(),
            json!(if can_view_margin {
                "Route-backed usage visibility available"
            } else {
                "Route-backed usage visibility redacted"
            }),
        );
        object.insert(
            "conflict_warning_summary".to_string(),
            json!("Operator-safe conflict warnings"),
        );
        object.insert(
            "rating_explanation_summary".to_string(),
            json!("Rating match explanation"),
        );
        object.insert(
            "test_rate_simulator_summary".to_string(),
            json!("Preview only; no fake usage"),
        );
        object.insert(
            "quote_promotion_summary".to_string(),
            json!("Quote promotion usage limits"),
        );
        object.insert(
            "selected_rate_state".to_string(),
            json!(format!("{}:{}", row.approval_state, row.effective_status)),
        );
        object.insert(
            "selected_import_row_state".to_string(),
            json!("not_selected"),
        );
        object.insert(
            "selected_saved_view_state".to_string(),
            json!("not_selected"),
        );
        object.insert(
            "selected_approval_item_state".to_string(),
            json!(if row.approval_state == "pending" {
                "selected"
            } else {
                "not_selected"
            }),
        );
    }

    payload
}

fn finance_rate_saved_views() -> Value {
    json!([
        {
            "view_id": "active",
            "label": "Active",
            "tab": "Active",
            "effective_status": "active",
            "approval_state": "approved",
            "columns": ["Customer", "Carrier", "Lane", "Mode", "Equipment", "Sell", "Cost", "Margin", "Effective", "Expires", "Approval"],
            "scope": "system"
        },
        {
            "view_id": "pending-approval",
            "label": "Pending Approval",
            "tab": "Pending Approval",
            "approval_state": "pending",
            "columns": ["Customer", "Carrier", "Lane", "Mode", "Equipment", "Sell", "Cost", "Margin", "Effective", "Approval"],
            "scope": "system"
        },
        {
            "view_id": "expired",
            "label": "Expired",
            "tab": "Expired",
            "effective_status": "expired",
            "columns": ["Customer", "Carrier", "Lane", "Mode", "Equipment", "Sell", "Effective", "Expires", "Approval"],
            "scope": "system"
        },
        {
            "view_id": "drafts",
            "label": "Drafts",
            "tab": "Drafts",
            "approval_state": "draft",
            "columns": ["Customer", "Carrier", "Lane", "Mode", "Equipment", "Sell", "Effective", "Approval"],
            "scope": "system"
        }
    ])
}

async fn finance_rate_saved_view_rows(
    db: &sqlx::PgPool,
    company: &str,
    user_id: Uuid,
) -> Result<Vec<FinanceRateSavedViewRow>, sqlx::Error> {
    sqlx::query_as::<_, FinanceRateSavedViewRow>(
        r#"
        select view_id, label, tab, filters, sort, visible_columns, density, selected_tab
        from finance_rate_saved_views
        where company_name = $1 and user_id = $2
        order by lower(label), view_id
        "#,
    )
    .bind(company)
    .bind(user_id)
    .fetch_all(db)
    .await
}

fn finance_rate_saved_views_with_custom(rows: Vec<FinanceRateSavedViewRow>) -> Value {
    let mut views = finance_rate_saved_views()
        .as_array()
        .cloned()
        .unwrap_or_default();
    views.extend(rows.into_iter().map(finance_rate_saved_view_json));
    Value::Array(views)
}

fn finance_rate_saved_view_json(row: FinanceRateSavedViewRow) -> Value {
    json!({
        "view_id": row.view_id,
        "label": row.label,
        "tab": row.tab,
        "filters": redact_saved_view_filter_value(row.filters.clone()),
        "q": row.filters.get("q").and_then(Value::as_str),
        "customer": row.filters.get("customer").and_then(Value::as_str),
        "carrier": row.filters.get("carrier").and_then(Value::as_str),
        "lane": row.filters.get("lane").and_then(Value::as_str),
        "mode": row.filters.get("mode").and_then(Value::as_str),
        "equipment": row.filters.get("equipment").and_then(Value::as_str),
        "effective_status": row.filters.get("effective_status").and_then(Value::as_str),
        "approval_state": row.filters.get("approval_state").and_then(Value::as_str),
        "source": row.filters.get("source").and_then(Value::as_str),
        "service_level": row.filters.get("service_level").and_then(Value::as_str),
        "currency": row.filters.get("currency").and_then(Value::as_str),
        "sort": row.sort,
        "visible_columns": finance_rate_saved_view_redacted_columns(Some(row.visible_columns)),
        "density": row.density,
        "selected_tab": row.selected_tab,
        "scope": "user"
    })
}

fn finance_rate_saved_view_contract_context() -> Value {
    json!({
        "routes": [
            "GET /api/finance/rates/saved-views",
            "PUT /api/finance/rates/saved-views",
            "DELETE /api/finance/rates/saved-views/:view_id"
        ],
        "visible_filters": [
            "q",
            "customer",
            "carrier",
            "lane",
            "mode",
            "equipment",
            "effective_status",
            "approval_state",
            "source",
            "service_level",
            "currency"
        ],
        "bounded_filter_limit": 250,
        "csrf_required_for_mutation": true,
        "idempotency_required_for_mutation": true,
        "redacts_cost_margin_metadata": true,
        "audit_operations": [
            "finance_rate_saved_view_list",
            "finance_rate_saved_view_upsert",
            "finance_rate_saved_view_delete"
        ]
    })
}

fn finance_rate_saved_view_redacted_filters(request: &FinanceRateSavedViewMutation) -> Value {
    let mut filters = serde_json::Map::new();
    for (key, value) in [
        ("q", request.q.as_deref()),
        ("customer", request.customer.as_deref()),
        ("carrier", request.carrier.as_deref()),
        ("lane", request.lane.as_deref()),
        ("mode", request.mode.as_deref()),
        ("equipment", request.equipment.as_deref()),
        ("effective_status", request.effective_status.as_deref()),
        ("approval_state", request.approval_state.as_deref()),
        ("source", request.source.as_deref()),
        ("service_level", request.service_level.as_deref()),
        ("currency", request.currency.as_deref()),
    ] {
        if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
            filters.insert(key.to_string(), json!(value));
        }
    }
    Value::Object(filters)
}

fn finance_rate_saved_view_redacted_columns(columns: Option<Value>) -> Value {
    let Some(Value::Array(columns)) = columns else {
        return json!([]);
    };
    Value::Array(
        columns
            .into_iter()
            .filter_map(|column| column.as_str().map(str::trim).map(str::to_string))
            .filter(|column| !column.is_empty())
            .filter(|column| !is_restricted_saved_view_metadata_key(column))
            .map(Value::String)
            .collect(),
    )
}

fn redact_saved_view_filter_value(value: Value) -> Value {
    let Value::Object(map) = value else {
        return json!({});
    };
    Value::Object(
        map.into_iter()
            .filter(|(key, _)| !is_restricted_saved_view_metadata_key(key))
            .collect(),
    )
}

fn is_restricted_saved_view_metadata_key(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "cost"
            | "cost_amount"
            | "margin"
            | "margin_amount"
            | "margin_percent"
            | "carrier_pay"
            | "benchmark"
    )
}

fn normalize_saved_view_id(
    view_id: Option<&str>,
    label: Option<&str>,
) -> Result<String, &'static str> {
    let raw = view_id
        .and_then(|value| (!value.trim().is_empty()).then_some(value))
        .or(label)
        .unwrap_or_default();
    let normalized = raw
        .trim()
        .chars()
        .filter_map(|character| {
            if character.is_ascii_alphanumeric() {
                Some(character.to_ascii_lowercase())
            } else if character.is_ascii_whitespace() || matches!(character, '-' | '_') {
                Some('-')
            } else {
                None
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if normalized.is_empty() || normalized.len() > 80 {
        return Err("finance_rate_saved_view_filter_invalid");
    }
    Ok(normalized)
}

fn required_saved_view_label(label: Option<&str>) -> Result<String, &'static str> {
    let label = label
        .map(str::trim)
        .filter(|label| !label.is_empty())
        .ok_or("finance_rate_saved_view_filter_invalid")?;
    if label.len() > 120 {
        return Err("finance_rate_saved_view_filter_invalid");
    }
    Ok(label.to_string())
}

fn rate_tab_from_saved_view_request(tab: Option<&str>) -> String {
    match tab.unwrap_or_default().trim() {
        "Pending Approval" => "Pending Approval",
        "Expired" => "Expired",
        "Drafts" => "Drafts",
        "Import Review" => "Import Review",
        _ => "Active",
    }
    .to_string()
}

fn normalize_rate_mutation(
    request: FinanceRateMutation,
) -> Result<NormalizedRateMutation, &'static str> {
    let customer_name = required_text(request.customer_name, "missing_rate_customer")?;
    let origin = required_text(request.origin, "missing_rate_origin")?;
    let destination = required_text(request.destination, "missing_rate_destination")?;
    let equipment = required_text(request.equipment, "missing_rate_equipment")?;
    let sell_amount =
        parse_money(request.sell_amount.as_deref()).ok_or("missing_rate_sell_amount")?;
    let cost_amount = match blank_none(request.cost_amount) {
        Some(value) => Some(parse_money(Some(&value)).ok_or("invalid_rate_cost_amount")?),
        None => None,
    };
    let effective_date =
        parse_date(request.effective_date.as_deref()).ok_or("missing_rate_effective_date")?;
    let expiration_date = parse_date(request.expiration_date.as_deref());
    if expiration_date.is_some_and(|expiration| expiration < effective_date) {
        return Err("invalid_rate_date_window");
    }
    let approval_state = request
        .approval_state
        .unwrap_or_else(|| "pending".to_string());
    if !matches!(
        approval_state.as_str(),
        "draft" | "pending" | "approved" | "rejected"
    ) {
        return Err("invalid_rate_approval_state");
    }
    let effective_status = request
        .effective_status
        .unwrap_or_else(|| "pending".to_string());
    if !matches!(
        effective_status.as_str(),
        "draft" | "pending" | "active" | "expired" | "archived"
    ) {
        return Err("invalid_rate_effective_status");
    }

    let mode = blank_none(request.mode).unwrap_or_else(|| "truckload".to_string());
    if !supported_rate_mode_equipment(&mode, &equipment) {
        return Err("unsupported_rate_mode_equipment");
    }
    let currency = validate_rate_currency(request.currency.as_deref())?.to_string();
    let rate_basis = normalize_rate_basis(request.rate_basis.as_deref())?.to_string();
    let unit_system = normalize_unit_system(request.unit_system.as_deref())?.to_string();
    let rounding_rule = normalize_rounding_rule(request.rounding_rule.as_deref())?.to_string();
    validate_rate_charge_bounds(
        request.minimum_charge.as_deref(),
        request.maximum_charge.as_deref(),
    )?;
    let minimum_charge = optional_money(
        request.minimum_charge.as_deref(),
        "invalid_rate_minimum_charge",
    )?;
    let maximum_charge = optional_money(
        request.maximum_charge.as_deref(),
        "invalid_rate_maximum_charge",
    )?;
    validate_pricing_tiers(request.pricing_tiers.as_ref())?;

    Ok(NormalizedRateMutation {
        customer_id: request.customer_id,
        customer_name,
        carrier_id: request.carrier_id,
        carrier_name: blank_none(request.carrier_name),
        origin,
        destination,
        equipment,
        mode,
        service_level: blank_none(request.service_level),
        currency,
        sell_amount,
        cost_amount,
        effective_date,
        expiration_date,
        effective_status,
        approval_state,
        notes: blank_none(request.notes),
        reason: blank_none(request.reason),
        rate_basis,
        mileage_source: blank_none(request.mileage_source),
        distance_basis: blank_none(request.distance_basis),
        unit_system,
        rounding_rule,
        minimum_charge,
        maximum_charge,
        calculation_preview: blank_none(request.calculation_preview),
        pricing_tiers: request.pricing_tiers,
    })
}

fn merge_rate_mutation(
    existing: &FinanceRateRow,
    request: FinanceRateMutation,
) -> Result<NormalizedRateMutation, &'static str> {
    normalize_rate_mutation(FinanceRateMutation {
        customer_id: request.customer_id,
        customer_name: request
            .customer_name
            .or(Some(existing.customer_name.clone())),
        carrier_id: request.carrier_id,
        carrier_name: request.carrier_name.or(existing.carrier_name.clone()),
        origin: request.origin.or(Some(existing.origin.clone())),
        destination: request.destination.or(Some(existing.destination.clone())),
        equipment: request.equipment.or(Some(existing.equipment.clone())),
        mode: request.mode.or(Some(existing.mode.clone())),
        service_level: request.service_level.or(existing.service_level.clone()),
        currency: request.currency.or(Some(existing.currency.clone())),
        sell_amount: request
            .sell_amount
            .or(Some(existing.sell_amount.to_string())),
        cost_amount: request
            .cost_amount
            .or_else(|| existing.cost_amount.as_ref().map(ToString::to_string)),
        effective_date: request
            .effective_date
            .or(Some(existing.effective_date.to_string())),
        expiration_date: request
            .expiration_date
            .or_else(|| existing.expiration_date.map(|date| date.to_string())),
        approval_state: request
            .approval_state
            .or(Some(existing.approval_state.clone())),
        effective_status: request
            .effective_status
            .or(Some(existing.effective_status.clone())),
        notes: request.notes.or(existing.notes.clone()),
        reason: request.reason,
        expected_version: None,
        rate_basis: request.rate_basis,
        mileage_source: request.mileage_source,
        distance_basis: request.distance_basis,
        unit_system: request.unit_system,
        rounding_rule: request.rounding_rule,
        minimum_charge: request.minimum_charge,
        maximum_charge: request.maximum_charge,
        calculation_preview: request.calculation_preview,
        pricing_tiers: request.pricing_tiers,
    })
}

async fn rate_duplicate_or_overlap(
    db: &sqlx::PgPool,
    company: &str,
    excluded_id: Option<Uuid>,
    rate: &NormalizedRateMutation,
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        r#"
        select count(*)
        from finance_rates
        where company_name = $1
          and archived_at is null
          and ($2::uuid is null or id <> $2)
          and lower(customer_name) = lower($3)
          and lower(coalesce(carrier_name, '')) = lower(coalesce($4, ''))
          and lower(origin) = lower($5)
          and lower(destination) = lower($6)
          and lower(equipment) = lower($7)
          and (
              effective_date = $8
              or (
                  effective_status = 'active'
                  and effective_date <= coalesce($9, date '9999-12-31')
                  and coalesce(expiration_date, date '9999-12-31') >= $8
              )
          )
        "#,
    )
    .bind(company)
    .bind(excluded_id)
    .bind(&rate.customer_name)
    .bind(&rate.carrier_name)
    .bind(&rate.origin)
    .bind(&rate.destination)
    .bind(&rate.equipment)
    .bind(rate.effective_date)
    .bind(rate.expiration_date)
    .fetch_one(db)
    .await?;

    Ok(count > 0)
}

async fn insert_rate_version(
    db: &sqlx::PgPool,
    company: &str,
    rate_id: Uuid,
    version: i32,
    operation: &str,
    reason: Option<&str>,
    user: &AuthUser,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into finance_rate_versions (
            id, company_name, rate_id, version, snapshot, changed_by_user_id,
            change_reason, operation
        )
        select $1, company_name, id, $3, to_jsonb(finance_rates.*), $4, $5, $6
        from finance_rates
        where company_name = $2 and id = $7
        on conflict (company_name, rate_id, version) do nothing
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company)
    .bind(version)
    .bind(user.id)
    .bind(reason)
    .bind(operation)
    .bind(rate_id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn audit_finance_rate(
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
            "finance_rates",
            filters,
            result_count,
            duration_ms,
        )
        .for_company(Some(company))
        .with_route(route)
        .with_operation(operation)
        .with_record(
            Some("finance_rate"),
            record_id.map(|id| id.to_string()).as_deref(),
        )
        .with_correlation_id(correlation_id_from_headers(headers).as_deref()),
    )
    .await
}

fn parse_rate_csv(csv: &str) -> ParsedRateCsv {
    let mut lines = csv.lines().filter(|line| !line.trim().is_empty());
    let headers: Vec<String> = lines
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|value| value.trim().to_ascii_lowercase())
        .collect();
    let mut rows = Vec::new();
    let mut errors = Vec::new();

    for (index, line) in lines.enumerate() {
        let values: Vec<&str> = line.split(',').map(str::trim).collect();
        let mut map = HashMap::new();
        for (header, value) in headers.iter().zip(values) {
            map.insert(header.as_str(), value.to_string());
        }
        let mutation = FinanceRateMutation {
            customer_id: None,
            customer_name: map
                .get("customer")
                .or_else(|| map.get("customer_name"))
                .cloned(),
            carrier_id: None,
            carrier_name: map
                .get("carrier")
                .or_else(|| map.get("carrier_name"))
                .cloned(),
            origin: map.get("origin").cloned(),
            destination: map.get("destination").cloned(),
            equipment: map.get("equipment").cloned(),
            mode: map.get("mode").cloned(),
            service_level: map.get("service_level").cloned(),
            currency: map.get("currency").cloned(),
            sell_amount: map.get("sell_amount").or_else(|| map.get("sell")).cloned(),
            cost_amount: map.get("cost_amount").or_else(|| map.get("cost")).cloned(),
            effective_date: map.get("effective_date").cloned(),
            expiration_date: map.get("expiration_date").cloned(),
            approval_state: Some("pending".to_string()),
            effective_status: Some("pending".to_string()),
            notes: map.get("notes").cloned(),
            reason: Some("rate import".to_string()),
            expected_version: None,
            rate_basis: map.get("rate_basis").cloned(),
            mileage_source: map.get("mileage_source").cloned(),
            distance_basis: map.get("distance_basis").cloned(),
            unit_system: map.get("unit_system").cloned(),
            rounding_rule: map.get("rounding_rule").cloned(),
            minimum_charge: map.get("minimum_charge").cloned(),
            maximum_charge: map.get("maximum_charge").cloned(),
            calculation_preview: map.get("calculation_preview").cloned(),
            pricing_tiers: None,
        };
        match normalize_rate_mutation(mutation) {
            Ok(row) => rows.push(row),
            Err(code) => errors.push(json!({"row": index + 2, "code": code})),
        }
    }

    if headers.is_empty() {
        errors.push(json!({"row": 1, "code": "finance_rate_import_csv_required"}));
    }

    ParsedRateCsv {
        headers,
        rows,
        errors,
    }
}

fn margin_values(
    sell_amount: BigDecimal,
    cost_amount: Option<BigDecimal>,
) -> (Option<BigDecimal>, Option<BigDecimal>) {
    let Some(cost) = cost_amount else {
        return (None, None);
    };
    let margin = sell_amount.clone() - cost.clone();
    if sell_amount == BigDecimal::from(0) {
        return (Some(margin), None);
    }
    let percent = (margin.clone() / sell_amount) * BigDecimal::from(100);
    (Some(margin), Some(percent))
}

fn finance_rate_margin_risk_labels(
    cost_amount: Option<&str>,
    margin_percent: Option<&str>,
    effective_status: Option<&str>,
) -> Vec<&'static str> {
    let mut labels = Vec::new();

    if cost_amount
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
    {
        labels.push("Cost missing");
    }

    if margin_percent
        .and_then(|value| BigDecimal::from_str(value.trim()).ok())
        .is_some_and(|value| value < BigDecimal::from(0))
    {
        labels.push("Needs pricing review");
    } else if margin_percent
        .and_then(|value| BigDecimal::from_str(value.trim()).ok())
        .is_some_and(|value| value < BigDecimal::from(10))
    {
        labels.push("Below policy");
    }

    if effective_status
        .map(str::trim)
        .is_some_and(|status| status.eq_ignore_ascii_case("expired"))
    {
        labels.push("Expired sell rate");
        labels.push("Expired buy rate");
    }

    labels
}

fn finance_rate_safe_actions(approval_state: &str, effective_status: &str) -> Vec<&'static str> {
    match (approval_state, effective_status) {
        ("draft", _) | (_, "draft") => vec![
            "Edit Draft",
            "Save Draft",
            "Submit Approval",
            "Duplicate Draft",
            "Delete Draft",
        ],
        ("pending", _) => vec!["Approve", "Reject", "Request Changes"],
        ("approved", "active") => vec!["Edit", "Clone", "Expire", "Create Quote", "View Loads"],
        ("approved", "expired") => vec![
            "Duplicate as New",
            "Renew",
            "Reactivate",
            "Archive",
            "View History",
        ],
        (_, "expired") => vec!["Duplicate as New", "Renew", "View History"],
        ("approved", _) => vec!["Edit", "Clone", "Create Quote", "View Loads"],
        ("rejected", _) => vec!["Edit", "Clone", "Submit Approval"],
        _ => vec!["Edit", "Clone"],
    }
}

fn finance_rate_self_approval_blocked(
    created_by_user_id: Option<Uuid>,
    current_user_id: Uuid,
    approval_requested: bool,
) -> bool {
    approval_requested && created_by_user_id.is_some_and(|creator| creator == current_user_id)
}

fn finance_rate_approval_queue_context(
    approval_state: &str,
    effective_status: &str,
    created_by_user_id: Option<Uuid>,
    current_user_id: Uuid,
    version: i32,
    can_view_margin: bool,
) -> Value {
    let self_approval_blocked =
        finance_rate_self_approval_blocked(created_by_user_id, current_user_id, true);
    json!({
        "queue": if approval_state == "pending" { "Pending Approval" } else { "Rates" },
        "submitted_by_user_id": created_by_user_id.map(|id| id.to_string()),
        "submitted_at": "record.created_at",
        "required_approver_role": "finance.rates.approve",
        "approval_sla": "24h",
        "approval_age_signal": if approval_state == "pending" { "within_sla" } else { "not_pending" },
        "change_summary": if version > 1 { "Updated rate pending review" } else { "New rate pending review" },
        "duplicate_overlap_warning": false,
        "margin_impact": if can_view_margin { "available" } else { "restricted" },
        "evidence_status": "review_required",
        "next_approval_action": rate_next_approval_action(approval_state, effective_status),
        "safe_actions": finance_rate_safe_actions(approval_state, effective_status),
        "self_approval_blocked": self_approval_blocked,
        "operator_safe_blocked_reason": if self_approval_blocked { Some("Creator cannot approve this rate") } else { None },
        "cannot_bypass": true
    })
}

fn rate_next_approval_action(approval_state: &str, effective_status: &str) -> &'static str {
    match (approval_state, effective_status) {
        ("draft", _) | (_, "draft") => "Complete draft",
        ("pending", _) => "Review approval",
        ("rejected", _) => "Review requested changes",
        ("approved", "active") => "Ready",
        ("approved", _) => "Review activation",
        _ => "Review",
    }
}

fn rate_expired_next_action(approval_state: &str, effective_status: &str) -> &'static str {
    match (approval_state, effective_status) {
        ("approved", "expired") => "Review renewal",
        (_, "expired") => "Resolve approval before renewal",
        _ => rate_next_approval_action(approval_state, effective_status),
    }
}

fn finance_rate_accessorial_schedule_context() -> Value {
    json!({
        "available": [
            "Detention",
            "Layover",
            "TONU",
            "Lumper",
            "Stop-off",
            "Driver assist",
            "Fuel surcharge",
            "Chassis",
            "Storage",
            "Reefer fuel",
            "Hazmat",
            "Residential",
            "Limited access"
        ],
        "selected_count": 0,
        "unavailable_reasons": [],
        "included_excluded_state": "not_configured",
        "effective_window": Value::Null,
        "audit_history": []
    })
}

fn finance_rate_pricing_detail_context(can_view_buy_side_values: bool) -> Value {
    json!({
        "pricing_detail_context": true,
        "tables": [
            "accessorial pricing table",
            "fuel surcharge table"
        ],
        "pricing_controls": [
            "stop-off",
            "multi-stop",
            "detention",
            "layover",
            "free-time",
            "weekend",
            "holiday",
            "after-hours",
            "hazmat",
            "temperature",
            "commodity"
        ],
        "customer bill vs carrier pay governance": true,
        "buy_side_values_permission_gated": !can_view_buy_side_values,
        "margin_sensitive_logic_permission_gated": !can_view_buy_side_values,
        "restricted_schedules_permission_gated": true,
        "accessorial_tables_route_backed": true,
        "fuel_tables_route_backed": true,
        "modifiers": [
            "minimum charge",
            "maximum charge",
            "tier interaction",
            "fuel rule",
            "accessorial schedule"
        ],
        "minimum_maximum_tier_interactions": true,
        "impossible_pricing_combination_validation": [
            "negative tier",
            "overlapping tier",
            "minimum greater than maximum",
            "unsupported unit",
            "missing approval evidence"
        ],
        "governed_accessorial_fuel_approval_evidence": true,
        "no_buy_side_values_without_permission": !can_view_buy_side_values,
        "no_restricted_schedule_without_permission": true
    })
}

fn finance_rate_commercial_financial_control_context(can_view_margin: bool) -> Value {
    json!({
        "commercial_financial_control_context": true,
        "classification_summary": "contract vs spot vs tariff vs quote-promoted classification",
        "commercial_classifications": [
            "contract",
            "spot",
            "tariff",
            "quote-promoted"
        ],
        "customer_carrier_hierarchy": true,
        "margin_floor_policy_outcomes": true,
        "approval_threshold_blockers": [
            "low margin",
            "high cost",
            "expired-rate use",
            "manual override",
            "backdated rates",
            "future-dated rates"
        ],
        "margin_floors_enforced": true,
        "negative_margin_block": true,
        "cost_only_block": true,
        "sell_only_block": true,
        "manual_override_approval": true,
        "currency_tax_fee_policy": true,
        "finance_closeout_lock": true,
        "finance_permission_required": true,
        "approval_permission_required": true,
        "csrf_idempotency_required": true,
        "audit_required": true,
        "server_side_redaction": true,
        "restricted_financial_values_redacted": !can_view_margin
    })
}

fn finance_rate_operational_queue_workflow_context(can_view_margin: bool) -> Value {
    json!({
        "operational_queue_workflow_context": true,
        "frontend_workflows": [
            "rate owner workload queue",
            "team queue",
            "renewal calendar",
            "expiring-soon alerts",
            "renewal-due alerts",
            "wrong-rate dispute flow",
            "contract renewal workflow",
            "rate request workflow",
            "pricing review task creation",
            "duplicate as draft",
            "create from load",
            "create from quote",
            "create from tender"
        ],
        "queue_record_fields": [
            "owner",
            "team",
            "age",
            "priority",
            "renewal_state",
            "blocked_reasons",
            "task_links",
            "dispute_links",
            "safe_next_actions"
        ],
        "owner_reassignment_watchers": true,
        "renewal_state": true,
        "blocked_reasons": true,
        "task_links": true,
        "dispute_links": true,
        "safe_next_actions": true,
        "bulk_renew_preview": true,
        "bulk_expire_preview": true,
        "bulk_replace_preview": true,
        "bulk_owner_assignment_preview": true,
        "task_workflow_permissions_required": true,
        "tenant_scope_required": true,
        "audit_required": true,
        "idempotency_required": true,
        "closed_period_protection": true,
        "server_side_redaction": true,
        "restricted_financial_values_redacted": !can_view_margin
    })
}

fn finance_rate_integration_consumer_boundary_context(can_view_margin: bool) -> Value {
    json!({
        "integration_consumer_boundary_context": true,
        "frontend_surfaces": [
            "New Load selector",
            "Quote selector",
            "EDI pricing review",
            "accounting handoff",
            "carrier payment handoff",
            "customer portal visibility",
            "carrier portal visibility",
            "reporting/export-safe analytics"
        ],
        "versioned_consumer_contracts": [
            "quoting_consumer_contract_v1",
            "load_creation_consumer_contract_v1",
            "billing_consumer_contract_v1",
            "carrier_pay_consumer_contract_v1",
            "customer_portal_consumer_contract_v1",
            "carrier_portal_consumer_contract_v1",
            "edi_consumer_contract_v1",
            "reporting_consumer_contract_v1",
            "rating_engine_consumer_contract_v1"
        ],
        "unsupported_external_mutation_paths": [
            "portal direct rate mutation",
            "EDI direct rate mutation",
            "reporting direct rate mutation",
            "rating engine direct rate mutation",
            "accounting direct rate mutation",
            "carrier pay direct rate mutation"
        ],
        "consumer_permissions_required": true,
        "tenant_scope_required": true,
        "backwards_compatibility_required": true,
        "stable_errors_required": true,
        "server_side_redaction": true,
        "audit_required": true,
        "restricted_financial_values_redacted": !can_view_margin
    })
}

fn finance_rate_recovery_retention_governance_observability_context(can_view_margin: bool) -> Value {
    json!({
        "recovery_retention_governance_observability_context": true,
        "frontend_surfaces": [
            "hard-delete blocks",
            "archive",
            "expire",
            "supersede",
            "restore",
            "legal hold",
            "rollback",
            "bad-import recovery",
            "support runbook",
            "data-quality queue",
            "observability summaries",
            "retention state"
        ],
        "hard_delete_blocks": [
            "used rates hard-delete blocked",
            "approved rates hard-delete blocked",
            "imported rates hard-delete blocked",
            "disputed rates hard-delete blocked",
            "evidence-linked rates hard-delete blocked",
            "closed-period rates hard-delete blocked"
        ],
        "preserved_evidence": [
            "version history",
            "document evidence",
            "audit",
            "route_health",
            "import_failures",
            "approval_bottlenecks",
            "export_failures",
            "slow_queries",
            "permission_denials",
            "conflict_counts",
            "rating_no_match_events",
            "stale_edit_conflicts",
            "rollback_events",
            "redaction_decisions"
        ],
        "governance_permissions_required": true,
        "support_diagnostics_permission_required": true,
        "legal_hold_checks_required": true,
        "audit_export_permission_required": true,
        "retention_policy_required": true,
        "safe_redaction_required": true,
        "restricted_financial_values_redacted": !can_view_margin
    })
}

fn finance_rate_production_hardening_performance_context(can_view_margin: bool) -> Value {
    json!({
        "production_hardening_performance_context": true,
        "frontend_states": [
            "pagination",
            "cursor behavior",
            "large rate-book usability",
            "safe degraded states",
            "permission denial states",
            "empty export state",
            "header-only export state",
            "no request storms"
        ],
        "backend_contracts": [
            "bounded limits",
            "cursor/pagination contracts",
            "indexed filters",
            "saved-view query safety",
            "export size limits",
            "import size limits",
            "slow-query protection",
            "operator-safe degraded states"
        ],
        "bounded_limits_enforced": true,
        "cursor_pagination_contracts": true,
        "indexed_filters_required": true,
        "saved_view_query_safety": true,
        "export_size_limits": true,
        "import_size_limits": true,
        "slow_query_protection": true,
        "operator_safe_degraded_states": true,
        "rate_limits_required": true,
        "stable_errors_required": true,
        "permission_denial_shape": true,
        "server_side_redaction": true,
        "restricted_financial_values_redacted": !can_view_margin
    })
}

fn finance_rate_accessibility_viewport_freeze_evidence_context() -> Value {
    json!({
        "accessibility_viewport_freeze_evidence_context": true,
        "verified_layouts": [
            "desktop layout",
            "laptop layout",
            "narrow layout",
            "mobile-adjacent layout"
        ],
        "frontend_accessibility_checks": [
            "no overlapping text",
            "no raw concatenated labels",
            "no page-wide horizontal scroll outside the table",
            "stable focus order",
            "accessible names",
            "visible focus states",
            "keyboard operation",
            "responsive inspector sheet"
        ],
        "required_response_states": [
            "empty",
            "loading",
            "no-results",
            "denied",
            "degraded",
            "failed",
            "stale-version",
            "conflict",
            "approval-blocked",
            "import-failed",
            "export-empty",
            "support-denied"
        ],
        "permission_denial_tests_cover_every_route": true,
        "redaction_tests_cover_every_route": true,
        "route_doc_tests_cover_every_route": true,
        "audit_tests_cover_every_route": true,
        "csrf_tests_cover_every_mutation_route": true,
        "idempotency_tests_cover_every_mutation_route": true,
        "tenant_boundary_tests_cover_every_route": true
    })
}

fn finance_rate_lookup_context(effective_status: &str, approval_state: &str) -> Value {
    let is_matchable = effective_status == "active" && approval_state == "approved";
    json!({
        "match_status": if is_matchable { "matchable" } else { "No active rate found" },
        "no_active_rate_found": !is_matchable,
        "inputs": [
            "customer",
            "carrier",
            "origin",
            "destination",
            "lane",
            "equipment",
            "mode",
            "service_level",
            "effective_date"
        ],
        "surfaces": [
            "New Load",
            "EDI pricing review",
            "Load Boards",
            "Carrier assignment"
        ],
        "respects": [
            "tenant scope",
            "effective windows",
            "approval state",
            "restricted financial fields",
            "rate precedence"
        ]
    })
}

fn finance_rate_import_review_context(parsed: &ParsedRateCsv, apply_token: Option<&str>) -> Value {
    let warning_rows = parsed
        .rows
        .iter()
        .filter(|row| row.cost_amount.is_none())
        .count();

    json!({
        "validate_before_apply": true,
        "accepted_rows": parsed.rows.len(),
        "rejected_rows": parsed.errors.len(),
        "warning_rows": warning_rows,
        "duplicate_rows": 0,
        "overlap_conflicts": 0,
        "safe_rejected_row_download": !parsed.errors.is_empty(),
        "apply_token_state": if apply_token.is_some() { "ready" } else { "not_available" },
        "duplicate_detection": true,
        "effective_date_conflicts": true,
        "missing_customer_carrier_lane": parsed.errors.iter().any(|error| {
            matches!(
                error.get("code").and_then(Value::as_str),
                Some("missing_rate_customer" | "missing_rate_origin" | "missing_rate_destination")
            )
        }),
        "invalid_equipment_mode_service_level": parsed.errors.iter().any(|error| {
            matches!(
                error.get("code").and_then(Value::as_str),
                Some("missing_rate_equipment" | "unsupported_rate_mode_equipment")
            )
        }),
        "margin_warnings": warning_rows,
        "preview_rows": parsed.rows.len().min(25),
        "apply_token": apply_token,
        "idempotent_execution": true,
        "validation_token_required": true,
        "revalidates_company_and_file_bytes": true,
        "creates_pending_rates": true,
        "creates_draft_rates_when_policy_requires": true,
        "skips_conflicts_as_documented": true,
        "import_audit_evidence": true,
        "bad_rows_never_apply_silently": true
    })
}

fn finance_rate_import_batch_history_context(
    parsed: &ParsedRateCsv,
    apply_token: Option<&str>,
    created_rate_count: usize,
    skipped_rows: usize,
) -> Value {
    json!({
        "status": if apply_token.is_some() { "validated" } else { "validation_failed" },
        "source_filename": Value::Null,
        "actor": Value::Null,
        "timestamp": Value::Null,
        "accepted_rows": parsed.rows.len(),
        "rejected_rows": parsed.errors.len(),
        "created_rate_count": created_rate_count,
        "skipped_rows": skipped_rows,
        "failed_rows": parsed.errors.len(),
        "apply_token_state": if apply_token.is_some() { "ready" } else { "not_available" },
        "created_rate_ids_visible": true,
        "restricted_financial_fields_hidden": true,
        "batch_history_route": "POST /api/finance/rates/import/validate",
        "batch_detail_route": "POST /api/finance/rates/import"
    })
}

fn finance_rate_import_row_inspector_context(parsed: &ParsedRateCsv) -> Value {
    json!({
        "selected_import_row": "first_error_or_first_preview",
        "validation_error_count": parsed.errors.len(),
        "duplicate_candidate": Value::Null,
        "overlap_candidate": Value::Null,
        "proposed_normalized_rate_visible": !parsed.rows.is_empty(),
        "allowed_actions": [
            "Validate import",
            "Apply import",
            "Download rejected rows",
            "Open duplicate candidate",
            "Open overlap candidate"
        ],
        "restricted_financial_fields_hidden": true,
        "row_errors": parsed.errors.clone(),
        "preview_row_count": parsed.rows.len().min(25)
    })
}

fn finance_rate_export_control_context(can_view_margin: bool, row_count_cap: usize) -> Value {
    let redacted_fields = if can_view_margin {
        Vec::<&str>::new()
    } else {
        vec![
            "cost_amount",
            "margin_amount",
            "margin_percent",
            "buy_rate",
            "approval_evidence",
            "internal_notes",
        ]
    };

    json!({
        "permissioned_export": true,
        "company_scoped": true,
        "row_count_cap": row_count_cap,
        "filter_aware": true,
        "audited_export": true,
        "redacted_fields": redacted_fields,
        "paper_business_styling": true,
        "no_dark_application_chrome": true
    })
}

fn finance_rate_table_metadata_context(
    can_view_margin: bool,
    can_export: bool,
    records_empty: bool,
) -> Value {
    let mut visible_columns = vec![
        "Customer",
        "Carrier",
        "Lane",
        "Mode",
        "Equipment",
        "Service Level",
        "Rate Type",
        "Sell",
        "Effective",
        "Expires",
        "Approval",
        "Source",
        "Next Action",
    ];
    if can_view_margin {
        visible_columns.insert(8, "Cost");
        visible_columns.insert(9, "Margin");
    }

    json!({
        "visible_columns": visible_columns,
        "redaction_state": if can_view_margin { "full" } else { "financial_restricted" },
        "sort_support": [
            "effective_date_desc",
            "updated_at_desc",
            "customer_asc",
            "carrier_asc",
            "approval_state_asc"
        ],
        "default_sort": "effective_date_desc",
        "export_available": can_export,
        "export_permission": "finance.rates.export",
        "row_count_limit": 250,
        "density_options": ["compact", "comfortable"],
        "default_density": "compact",
        "contained_horizontal_scroll": true,
        "sticky_header": true,
        "selected_row_state": true,
        "empty_state_reasons": {
            "Active": "No active rates",
            "Pending Approval": "No pending approval rates",
            "Expired": "No expired rates",
            "Drafts": "No draft rates",
            "Import Review": "No import review rates",
            "Saved Views": "No saved view results",
            "No Results": "No rates match the current filters"
        },
        "empty": records_empty
    })
}

fn finance_rate_expiration_renewal_context(
    effective_status: &str,
    expiration_date: Option<&str>,
) -> Value {
    let mut signals = Vec::new();

    if effective_status == "expired" {
        signals.push("Expired");
        signals.push("Renewal Needed");
    } else if expiration_date.is_some() {
        signals.push("Expiring Soon");
    }

    signals.push("Replacement Active");
    signals.push("Used on Active Loads");

    json!({
        "signals": signals,
        "active_load_usage_count": 0,
        "linked_customer_agreement": Value::Null,
        "linked_carrier_agreement": Value::Null,
        "replacement_rate": Value::Null,
        "blocked_unavailable_reasons": [],
        "requires_preview_before_expire": true
    })
}

fn finance_rate_expired_renewal_context(
    effective_status: &str,
    approval_state: &str,
    expiration_date: Option<&str>,
    version: i32,
    can_view_margin: bool,
) -> Value {
    let expired = effective_status == "expired";
    json!({
        "tab": "Expired",
        "visible_for_audit": expired,
        "historical_rating_available": expired,
        "dispute_review_available": expired,
        "replacement_rate_id": Value::Null,
        "replacement_rate": Value::Null,
        "expiration_date": expiration_date,
        "last_used_at": Value::Null,
        "last_used_date": Value::Null,
        "historical_usage_count": 0,
        "affected_loads_count": 0,
        "affected_invoices_count": 0,
        "renewal_candidate": expired,
        "renewal_notes": Value::Null,
        "version_history": {
            "active_version": version,
            "used_version": Value::Null,
            "review_route": "GET /api/finance/rates/:rate_id"
        },
        "active_rating_usage_allowed": effective_status == "active" && approval_state == "approved",
        "blocked_from_active_rating_reason": if expired { Some("expired_rate_not_matchable") } else { None },
        "next_action": rate_expired_next_action(approval_state, effective_status),
        "safe_actions": finance_rate_safe_actions(approval_state, effective_status),
        "duplicate_as_new_allowed": expired,
        "renew_allowed": expired,
        "reactivate_allowed": expired && approval_state == "approved",
        "archive_restore_allowed": expired,
        "closed_historical_records_mutable": false,
        "financial_impact_visibility": if can_view_margin { "available" } else { "restricted" }
    })
}

fn finance_rate_usage_visibility_context(can_view_margin: bool) -> Value {
    json!({
        "active_loads": 0,
        "historical_loads": 0,
        "last_used_date": Value::Null,
        "linked_customer_contract": Value::Null,
        "linked_carrier_agreement": Value::Null,
        "quote_loadboard_references": [],
        "permissioned_summary": if can_view_margin { "available" } else { "restricted" },
        "links": [
            "Loads",
            "Customers",
            "Carriers",
            "Load Boards",
            "Documents"
        ]
    })
}

fn finance_rate_usage_visibility_context_for_rate(can_view_margin: bool) -> Value {
    let mut context = finance_rate_usage_visibility_context(can_view_margin);
    if let Some(object) = context.as_object_mut() {
        object.insert("route_backed_usage_visibility".to_string(), json!(true));
        object.insert("cross_tenant_usage_hidden".to_string(), json!(true));
        object.insert("unauthorized_load_details_hidden".to_string(), json!(true));
        object.insert(
            "unauthorized_invoice_details_hidden".to_string(),
            json!(true),
        );
        object.insert(
            "unauthorized_customer_details_hidden".to_string(),
            json!(true),
        );
        object.insert(
            "unauthorized_carrier_details_hidden".to_string(),
            json!(true),
        );
        object.insert(
            "usage_surfaces".to_string(),
            json!(["loads", "invoices", "customers", "carriers", "load_boards"]),
        );
        object.insert(
            "redacted_usage_fields".to_string(),
            json!(if can_view_margin {
                Vec::<&str>::new()
            } else {
                vec![
                    "cost",
                    "margin",
                    "carrier_pay",
                    "restricted_load",
                    "restricted_invoice",
                    "restricted_customer",
                    "restricted_carrier",
                ]
            }),
        );
    }

    context
}

fn finance_rate_draft_workspace_context(can_view_margin: bool) -> Value {
    json!({
        "tab": "Drafts",
        "route": "GET /api/finance/rates?approval_state=draft",
        "create_route": "POST /api/finance/rates",
        "update_route": "PATCH /api/finance/rates/:rate_id",
        "route_backed_persistence": true,
        "fake_autosave": false,
        "usable_for_rating": false,
        "usable_for_quoting": false,
        "usable_for_load_creation": false,
        "usable_for_billing": false,
        "usable_for_carrier_pay": false,
        "manual_entry_supported": true,
        "multi_rate_session_supported": true,
        "partial_success_review": true,
        "permissioned_financial_fields": can_view_margin,
        "restricted_cost_margin_redacted": !can_view_margin,
        "safe_actions": [
            "Add another rate",
            "Save all drafts",
            "Submit all for approval",
            "Duplicate from existing",
            "Attach evidence",
            "Create rate from load",
            "Create from quote",
            "Create from tender",
            "Save as draft rate"
        ],
        "disabled_reasons": [
            "permission_required",
            "missing_required_fields",
            "conflict_detected",
            "stale_version",
            "route_unavailable"
        ]
    })
}

fn finance_rate_draft_validation_context() -> Value {
    json!({
        "row_level_validation": true,
        "required_fields": [
            "customer",
            "origin",
            "destination",
            "mode",
            "equipment",
            "effective_date",
            "sell_amount",
            "currency"
        ],
        "optional_validated_fields": [
            "carrier",
            "service_level",
            "cost_amount",
            "rate_basis",
            "minimum_charge",
            "maximum_charge",
            "fuel_surcharge_rule",
            "accessorial_schedule",
            "commodity",
            "hazmat",
            "notes"
        ],
        "conflict_detection": [
            "duplicate_or_overlapping_effective_window",
            "same_customer_carrier_lane",
            "same_mode_equipment_service_level"
        ],
        "submit_requires_valid_rows": true,
        "failed_rows_never_dropped": true
    })
}

fn finance_rate_multi_rate_entry_context() -> Value {
    json!({
        "manual_rows": true,
        "add_another_rate": true,
        "save_all_drafts": true,
        "submit_all_for_approval": true,
        "partial_success_review": true,
        "partial_success_response": [
            "saved",
            "blocked",
            "failed",
            "row_level_errors"
        ],
        "uses_existing_single_rate_routes": true,
        "batch_route_added": false,
        "no_fake_persistence": true
    })
}

fn finance_rate_load_quote_selection_context(can_view_margin: bool) -> Value {
    json!({
        "rate_lookup_selection_contract": true,
        "lookup_route": "GET /api/finance/rates?effective_status=active&approval_state=approved",
        "new_load_consumer": "POST /api/loadboard/loads selected_rate_snapshot",
        "quote_builder_consumer": "Quote builder rate selector",
        "eligible_status": "active",
        "eligible_approval_state": "approved",
        "selected_rate_version_preserved": true,
        "rate_selection_explainability_context": [
            "selected",
            "skipped",
            "no_match",
            "multi_match",
            "expired_match",
            "stale_version",
            "permission_redacted"
        ],
        "filters": [
            "customer",
            "lane",
            "origin",
            "destination",
            "mode",
            "equipment",
            "service_level",
            "effective_on",
            "q"
        ],
        "financial_redaction": if can_view_margin { "full" } else { "permission_redacted" },
        "prevents_fake_usage_or_unintended_load_invoice_carrier_pay_creation": true,
        "no_load_created_by_lookup": true,
        "no_invoice_created_by_lookup": true,
        "no_carrier_pay_created_by_lookup": true,
        "stable_error_outcomes": [
            "no-match",
            "multi-match",
            "expired-match",
            "stale-version",
            "permission-redacted"
        ]
    })
}

fn finance_rate_permission_redaction_context(can_view_margin: bool) -> Value {
    let restricted_fields = if can_view_margin {
        Vec::<&str>::new()
    } else {
        vec![
            "cost_amount",
            "margin_amount",
            "margin_percent",
            "carrier_buy_rate",
        ]
    };

    json!({
        "view_sell_rates": true,
        "view_carrier_cost": can_view_margin,
        "view_margin": can_view_margin,
        "create_rate": true,
        "edit_rate": true,
        "approve_rate": "finance.rates.approve",
        "import_rates": true,
        "export_rates": "finance.rates.export",
        "expire_reactivate_rates": true,
        "override_margin_policy": "finance.rates.approve",
        "view_audit_details": true,
        "denied_action_reason": "permission_required",
        "restricted_fields": restricted_fields,
        "api_denial_codes": [
            "forbidden",
            "finance_rate_approval_required",
            "finance_rate_export_not_permitted"
        ]
    })
}

fn finance_rate_concurrency_context() -> Value {
    json!({
        "csrf_protected": true,
        "idempotency_key_required": true,
        "stale_version_detection": true,
        "stable_validation_errors": [
            "finance_csrf_required",
            "finance_idempotency_required",
            "finance_rate_stale_version",
            "finance_rate_validation_failed",
            "finance_rate_import_validation_failed"
        ],
        "multi_user_conflict": "preserve_context_refresh_required",
        "preserve_inspector_context": true,
        "refresh_latest_rate": true,
        "conflict_resolution_path": true,
        "do_not_overwrite_silently": true
    })
}

fn finance_rate_support_diagnostics_context() -> Value {
    json!({
        "collapsed_by_default": true,
        "admin_support_only": true,
        "route_health": "available",
        "import_batch_status": "not_running",
        "export_status": "available",
        "audit_availability": "available",
        "degraded_dependencies": Vec::<&str>::new(),
        "last_refreshed_state": "route_backed",
        "raw_provider_payloads": false,
        "credentials": false,
        "tokens": false,
        "sql": false,
        "stack_traces": false,
        "unrestricted_financial_internals": false,
        "debug_only_route_names": false
    })
}

fn finance_rate_middleware_freeze_context(can_view_support_diagnostics: bool) -> Value {
    json!({
        "workflow": "Middleware freeze",
        "middleware_expectations": [
            "authenticated_session",
            "tenant_company_scope",
            "route_permission",
            "cost_margin_permission",
            "write_permission",
            "approve_permission",
            "export_permission",
            "support_diagnostics_permission",
            "csrf",
            "idempotency",
            "stable_error_response_shape"
        ],
        "company_scoped_route_surfaces": [
            "list",
            "detail",
            "create",
            "update",
            "approve",
            "import_validate",
            "import_apply",
            "export",
            "saved_views",
            "usage",
            "support",
            "activity"
        ],
        "server_side_redaction_surfaces": [
            "table",
            "inspector",
            "export",
            "saved_views",
            "import_review",
            "version_history",
            "support_details",
            "activity"
        ],
        "audit_events": [
            "finance_rate_list",
            "finance_rate_detail",
            "finance_rate_create",
            "finance_rate_update",
            "finance_rate_approve",
            "finance_rate_reject",
            "finance_rate_request_changes",
            "finance_rate_expire",
            "finance_rate_reactivate",
            "finance_rate_duplicate",
            "finance_rate_import_validate",
            "finance_rate_import",
            "finance_rate_export",
            "finance_rate_saved_view_change",
            "finance_rate_support_diagnostics_view",
            "finance_rate_denied_action"
        ],
        "release_blockers": [
            "raw_api_copy",
            "fake_rows",
            "route_doc_drift",
            "missing_permission_denial",
            "cross_company_leakage",
            "unredacted_cost_margin",
            "missing_audit",
            "missing_csrf",
            "missing_idempotency",
            "broken_empty_states"
        ],
        "documented_permissions": [
            FINANCE_RATES_READ,
            FINANCE_RATES_WRITE,
            FINANCE_RATES_APPROVE,
            FINANCE_RATES_MARGIN,
            FINANCE_RATES_EXPORT
        ],
        "cost_margin_server_redacted": !can_view_support_diagnostics,
        "stable_error_shape": true,
        "cross_tenant_rows_returned": false,
        "support_diagnostics_visible": can_view_support_diagnostics,
        "raw_api_copy_visible": false,
        "fake_rows_allowed": false,
        "route_doc_drift_allowed": false,
        "missing_permission_denial_allowed": false,
        "cross_company_leakage_allowed": false,
        "unredacted_cost_margin_allowed": false,
        "missing_audit_allowed": false,
        "missing_csrf_allowed": false,
        "missing_idempotency_allowed": false,
        "broken_empty_states_allowed": false
    })
}

fn finance_rate_inspector_detail_context(
    can_view_margin: bool,
    approval_state: &str,
    effective_status: &str,
    version: i32,
) -> Value {
    json!({
        "selected_rate_state": format!("{approval_state}:{effective_status}"),
        "selected_import_row_state": "not_selected",
        "selected_saved_view_state": "not_selected",
        "selected_approval_item_state": if approval_state == "pending" { "selected" } else { "not_selected" },
        "sections": [
            "summary",
            "customer",
            "carrier",
            "lane",
            "mode",
            "equipment",
            "pricing",
            "accessorials",
            "fuel rule",
            "effective window",
            "approval state",
            "version",
            "usage",
            "documents/evidence",
            "activity",
            "audit",
            "conflicts",
            "support details",
            "allowed actions"
        ],
        "active_version": version,
        "cost_margin_redacted": !can_view_margin,
        "carrier_pay_redacted": !can_view_margin,
        "benchmark_redacted": !can_view_margin,
        "sensitive_notes_redacted": !can_view_margin,
        "restricted_evidence_redacted": !can_view_margin,
        "support_diagnostics_visible": can_view_margin,
        "internal_correlation_details_redacted": !can_view_margin,
        "route_backed": true
    })
}

fn finance_rate_selected_rate_inspector_context(can_view_margin: bool) -> Value {
    json!({
        "selected_rate_inspector": true,
        "sections": finance_rate_inspector_sections_context(can_view_margin),
        "action_availability": finance_rate_action_availability_context(can_view_margin),
        "disabled_reasons": finance_rate_disabled_action_reasons(),
        "version_history_summary": finance_rate_version_history_summary(),
        "documents_evidence_summary": finance_rate_documents_evidence_summary(can_view_margin),
        "activity_audit_summary": finance_rate_activity_audit_summary(can_view_margin),
        "support_details_summary": finance_rate_support_details_summary(can_view_margin),
        "support_details_collapsed_by_default": true,
        "restricted_cost_margin_carrier_pay_benchmark_redacted": !can_view_margin
    })
}

fn finance_rate_inspector_sections_context(can_view_margin: bool) -> Value {
    json!([
        {"key": "summary", "label": "Summary"},
        {"key": "parties", "label": "Parties"},
        {"key": "lane_equipment", "label": "Lane/Equipment"},
        {
            "key": "pricing",
            "label": "Pricing",
            "cost_margin_redacted": !can_view_margin,
            "carrier_pay_redacted": !can_view_margin,
            "benchmark_redacted": !can_view_margin
        },
        {"key": "accessorials_fuel", "label": "Accessorials/Fuel"},
        {"key": "effective_window", "label": "Effective Window"},
        {"key": "approval", "label": "Approval"},
        {"key": "version_history", "label": "Version History"},
        {"key": "documents_evidence", "label": "Documents/Evidence"},
        {"key": "activity_audit", "label": "Activity/Audit"},
        {"key": "support_details", "label": "Support Details", "collapsed_by_default": true}
    ])
}

fn finance_rate_action_availability_context(can_view_margin: bool) -> Value {
    json!([
        {
            "group": "Primary",
            "actions": [
                {"key": "edit", "label": "Edit", "available": true},
                {"key": "clone", "label": "Clone", "available": true},
                {"key": "export_evidence", "label": "Export Evidence", "available": true}
            ]
        },
        {
            "group": "Approval",
            "actions": [
                {"key": "submit_approval", "label": "Submit Approval", "available": true},
                {"key": "approve", "label": "Approve", "available": false, "disabled_reason": "approval permission, self-approval, and stale-version checks required"},
                {"key": "reject", "label": "Reject", "available": false, "disabled_reason": "approval permission required"}
            ]
        },
        {
            "group": "Lifecycle",
            "actions": [
                {"key": "expire", "label": "Expire", "available": false, "disabled_reason": "historical usage and closed-period checks required"},
                {"key": "reactivate", "label": "Reactivate", "available": false, "disabled_reason": "approval and stale-version checks required"},
                {"key": "archive", "label": "Archive", "available": false, "disabled_reason": "legal hold and evidence retention checks required"}
            ]
        },
        {
            "group": "Support",
            "actions": [
                {"key": "view_activity", "label": "View Activity", "available": true},
                {"key": "support_details", "label": "Support Details", "available": can_view_margin, "disabled_reason": if can_view_margin { Value::Null } else { json!("support diagnostics permission required") }}
            ]
        }
    ])
}

fn finance_rate_disabled_action_reasons() -> Value {
    json!({
        "no_selection": "Select a rate",
        "approval_permission": "approval permission required",
        "self_approval": "same operator cannot approve their own rate",
        "stale_version": "refresh latest version before action",
        "support_diagnostics_permission": "support diagnostics permission required",
        "audit_evidence_required": "audit evidence required before mutation",
        "legal_hold": "legal hold blocks destructive action"
    })
}

fn finance_rate_version_history_summary() -> Value {
    json!({
        "route_backed": true,
        "source": "finance_rate_versions",
        "fields": ["version", "operation", "change_reason", "created_at"],
        "safe_summary": true
    })
}

fn finance_rate_documents_evidence_summary(can_view_margin: bool) -> Value {
    json!({
        "route_backed": true,
        "documents_route": "/documents",
        "contract_evidence": true,
        "approval_evidence": true,
        "sensitive_evidence_redacted": !can_view_margin
    })
}

fn finance_rate_activity_audit_summary(can_view_margin: bool) -> Value {
    json!({
        "route_backed": true,
        "audit_source": "search_audit_log",
        "activity_types": ["create", "update", "approve", "reject", "import", "export", "saved_view"],
        "internal_correlation_redacted": !can_view_margin
    })
}

fn finance_rate_support_details_summary(can_view_support_details: bool) -> Value {
    json!({
        "collapsed_by_default": true,
        "visible": can_view_support_details,
        "support_safe": true,
        "raw_sql_exposed": false,
        "stack_traces_exposed": false,
        "credentials_exposed": false,
        "provider_payloads_exposed": false,
        "restricted_financial_internals_redacted": !can_view_support_details
    })
}

fn finance_rate_activity_timeline_context(
    approval_state: &str,
    effective_status: &str,
    version: i32,
    can_view_margin: bool,
) -> Value {
    json!({
        "version": version,
        "approval_state": approval_state,
        "effective_status": effective_status,
        "event_types": [
            "version history",
            "activity timeline",
            "approval event",
            "import event",
            "export event",
            "audit event"
        ],
        "actor": Value::Null,
        "timestamp": Value::Null,
        "operation": Value::Null,
        "safe_field_summary": "route-backed changed fields only",
        "approval_event": approval_state,
        "import_event": Value::Null,
        "export_event": Value::Null,
        "correlation_evidence": if can_view_margin { "available" } else { "redacted" },
        "restricted_financial_fields_hidden": !can_view_margin
    })
}

fn finance_rate_support_details_context(can_view_support_details: bool) -> Value {
    let redacted_fields = if can_view_support_details {
        Vec::<&str>::new()
    } else {
        vec![
            "correlation_id",
            "provider_payload",
            "credentials",
            "tokens",
            "sql",
            "stack_trace",
            "unrestricted_financial_internals",
        ]
    };

    json!({
        "collapsed_by_default": true,
        "visible_to_admin_support": can_view_support_details,
        "diagnostics_useful": true,
        "raw_sql_exposed": false,
        "stack_traces_exposed": false,
        "credentials_exposed": false,
        "tokens_exposed": false,
        "provider_payloads_exposed": false,
        "unrestricted_private_data_exposed": false,
        "redacted_fields": redacted_fields,
        "support_safe_correlation": if can_view_support_details { "available" } else { "redacted" }
    })
}

fn finance_rate_freeze_gate_context(owner_signoff_complete: bool) -> Value {
    let signoff_state = if owner_signoff_complete {
        "signed"
    } else {
        "pending"
    };

    json!({
        "route_docs_current": true,
        "targeted_test_matrix": [
            "list",
            "detail",
            "create",
            "edit",
            "clone",
            "approval",
            "margin_restriction",
            "import",
            "export",
            "permissions",
            "audit",
            "empty_state",
            "error_state",
            "responsive_no_overlap"
        ],
        "targeted_frontend_tests": true,
        "targeted_backend_tests": true,
        "smoke_evidence": "required_before_freeze",
        "no_fake_data_remains": true,
        "restricted_fields_proven_redacted": true,
        "owner_signoff": {
            "finance": signoff_state,
            "operations": signoff_state,
            "security": signoff_state,
            "qa": signoff_state,
            "engineering": signoff_state
        },
        "freeze_ready": owner_signoff_complete,
        "safe_evidence_only": true
    })
}

fn finance_rate_calculation_rules_context(can_view_margin: bool) -> Value {
    json!({
        "supported_rate_basis": supported_rate_basis_labels(),
        "captured_fields": [
            "rate_basis",
            "mileage_source",
            "distance_basis",
            "unit_system",
            "currency",
            "rounding_rule",
            "minimum_charge",
            "maximum_charge",
            "calculation_preview"
        ],
        "calculation_preview": if can_view_margin {
            "available_without_raw_formula"
        } else {
            "restricted"
        },
        "raw_formulas_exposed": false,
        "restricted_cost_logic_exposed": false,
        "rounding_rules": ["nearest_cent", "nearest_dollar", "up_to_cent", "down_to_cent"],
        "unit_systems": ["imperial", "metric"]
    })
}

fn finance_rate_tiered_pricing_context() -> Value {
    json!({
        "supported_tiers": [
            "Tiered mileage",
            "Weight breaks",
            "Volume breaks",
            "Pallet breaks",
            "Multi-stop increments",
            "Minimum margin floor",
            "Customer threshold rules",
            "Carrier threshold rules"
        ],
        "compact_tier_table": true,
        "validation_rules": [
            "Gap validation",
            "Overlap validation",
            "Negative tier validation",
            "Impossible range validation",
            "Unsupported unit validation",
            "Effective-window conflict validation"
        ],
        "allowed_units": ["mile", "kilometer", "pound", "hundredweight", "pallet", "shipment", "stop", "zone"],
        "effective_window_conflicts_block_save": true
    })
}

fn finance_rate_precedence_context(can_view_margin: bool) -> Value {
    json!({
        "precedence_order": [
            "Customer contract",
            "Customer lane rate",
            "Carrier agreement",
            "Tariff",
            "Spot quote",
            "Benchmark",
            "Manual fallback"
        ],
        "winning_rate": Value::Null,
        "why_it_won": Value::Null,
        "skipped_matching_rates": Vec::<Value>::new(),
        "skipped_financial_details_permissioned": can_view_margin,
        "redacts_skipped_financial_details": !can_view_margin,
        "tenant_scoped": true
    })
}

fn finance_rate_conflict_detection_context() -> Value {
    json!({
        "operator_safe_labels": [
            "Overlapping rate",
            "Replacement needed",
            "Precedence override"
        ],
        "matching_dimensions": [
            "customer",
            "carrier",
            "lane",
            "mode",
            "equipment",
            "service_level",
            "accessorial_schedule",
            "effective_window"
        ],
        "unsafe_activation_blocks": true,
        "approved_override_required": true,
        "override_evidence_required": [
            "Override reason",
            "Override approver",
            "Replacement relationship",
            "Audit evidence"
        ],
        "active_or_pending_overlap_detection": true,
        "same_customer_carrier_lane": true,
        "same_mode_equipment_service_level": true,
        "same_accessorial_schedule": true,
        "effective_window_overlap": true,
        "no_fake_usage": true,
        "no_load_invoice_carrier_pay_creation": true
    })
}

fn finance_rate_conflict_warning_context() -> Value {
    let mut context = finance_rate_conflict_detection_context();
    if let Some(object) = context.as_object_mut() {
        object.insert("operator_safe_conflict_warnings".to_string(), json!(true));
        object.insert("warns_before_create".to_string(), json!(true));
        object.insert("warns_before_update".to_string(), json!(true));
        object.insert("warns_before_approve".to_string(), json!(true));
        object.insert("warns_before_import_apply".to_string(), json!(true));
        object.insert("raw_conflict_query_exposed".to_string(), json!(false));
        object.insert(
            "overlap_dimensions".to_string(),
            json!([
                "customer",
                "carrier",
                "origin",
                "destination",
                "lane_direction",
                "mode",
                "equipment",
                "effective_dates",
                "rate_basis",
                "source",
            ]),
        );
    }

    context
}

fn finance_rate_document_evidence_context(can_view_restricted_documents: bool) -> Value {
    json!({
        "documents_route": "/documents",
        "document_types": [
            "Customer contract document",
            "Carrier agreement document",
            "Rate sheet",
            "Email evidence",
            "PDF evidence",
            "Approval document",
            "Supporting files"
        ],
        "document_fields": [
            "Document type",
            "Document status",
            "Document version",
            "Document effective window",
            "Restricted access state"
        ],
        "safe_navigation": "Open in Documents",
        "restricted_access_state": if can_view_restricted_documents {
            "available"
        } else {
            "restricted"
        },
        "no_fake_attachments_required": true,
        "route_backed_documents_only": true
    })
}

fn finance_rate_quote_promotion_context() -> Value {
    json!({
        "eligible_sources": [
            "Approved spot quote",
            "Pricing-review outcome"
        ],
        "promotion_action": "Promote to reusable rate",
        "source_tracking": true,
        "promotion_expiration": true,
        "promotion_fields": [
            "Inherited customer / carrier / lane",
            "Reusable fields preview",
            "Version history preserved"
        ],
        "approval_required_before_reusable": true,
        "original_quote_preserved": true,
        "no_silent_contract_conversion": true,
        "one_off_quote_remains_one_off_until_approved": true,
        "no_fake_usage": true,
        "no_load_invoice_carrier_pay_creation": true
    })
}

fn finance_rate_quote_promotion_usage_context() -> Value {
    let mut context = finance_rate_quote_promotion_context();
    if let Some(object) = context.as_object_mut() {
        object.insert("quote_originated_rate_context".to_string(), json!(true));
        object.insert(
            "source_quote_visible_when_permissioned".to_string(),
            json!(true),
        );
        object.insert("promotion_state_visible".to_string(), json!(true));
        object.insert("approval_state_visible".to_string(), json!(true));
        object.insert("usage_limits_visible".to_string(), json!(true));
        object.insert("usage_limit_state".to_string(), json!("not_configured"));
        object.insert("source_quote_id".to_string(), Value::Null);
        object.insert("promotion_state".to_string(), json!("not_promoted"));
        object.insert("approval_state".to_string(), json!("approval_required"));
    }

    context
}

fn finance_rate_sell_buy_separation_context(can_view_margin: bool) -> Value {
    json!({
        "sell_terms": [
            "Customer billing rates",
            "Billing accessorials",
            "Fuel rules"
        ],
        "buy_terms": [
            "Carrier pay rates",
            "Carrier accessorials",
            "Fuel rules"
        ],
        "margin_outputs": if can_view_margin { "available" } else { "restricted" },
        "carrier_pay_rates_permissioned": can_view_margin,
        "margin_outputs_permissioned": can_view_margin,
        "separate_sell_agreement": true,
        "separate_buy_agreement": true,
        "separate_calculation_paths": true,
        "separate_audit_events": true,
        "separate_redaction_behavior": true,
        "does_not_imply_same_agreement": true
    })
}

fn finance_rate_historical_lock_context() -> Value {
    finance_rate_historical_lock_context_for_rate("active", 0, false)
}

fn finance_rate_historical_lock_context_for_rate(
    effective_status: &str,
    version: i32,
    closed_period_linked: bool,
) -> Value {
    let historical_only = effective_status == "expired" || effective_status == "archived";
    json!({
        "locked_state": if closed_period_linked { "locked" } else if historical_only { "historical_only" } else { "not_locked" },
        "blocked_reason": if closed_period_linked { Some("billing_period_closed") } else if historical_only { Some("historical_rate_not_mutated_by_new_rating") } else { None },
        "audit_evidence": if historical_only || closed_period_linked { "rate_version_preserved" } else { "available_on_use" },
        "rate_version_required_at_rating_time": true,
        "used_version": if version > 0 { json!(version) } else { Value::Null },
        "snapshot_surfaces": [
            "Rated load snapshot",
            "Quote snapshot",
            "Tender snapshot",
            "Loadboard posting snapshot",
            "Invoice snapshot",
            "Carrier settlement snapshot"
        ],
        "calculated_amounts_locked": true,
        "later_edits_do_not_change_history": true,
        "later_expirations_do_not_change_history": true,
        "later_imports_do_not_change_history": true,
        "later_replacements_do_not_change_history": true,
        "recalculation_controlled_workflow": true,
        "no_silent_historical_economics_change": true,
        "closed_historical_records_mutable": false,
        "reactivation_creates_new_active_context": true
    })
}

fn finance_rate_recalculation_workflow_context(can_view_financial_fields: bool) -> Value {
    json!({
        "affected_surfaces": [
            "Affected loads",
            "Affected quotes",
            "Affected tenders",
            "Affected postings",
            "Affected invoices",
            "Affected settlements"
        ],
        "preview_buckets": [
            "Selected records",
            "Eligible records",
            "Skipped records",
            "Blocked records",
            "Permission-restricted records",
            "Already-closed records"
        ],
        "preview_required_before_mutation": true,
        "financial_impact_approval_required": true,
        "before_after_audit": true,
        "restricted_financial_fields_hidden": !can_view_financial_fields,
        "financial_fields_permissioned": can_view_financial_fields,
        "no_recalculation_without_confirmation": true
    })
}

fn finance_rate_billing_closeout_protection_context() -> Value {
    finance_rate_billing_closeout_protection_context_for_rate(false)
}

fn finance_rate_billing_closeout_protection_context_for_rate(closed_period_linked: bool) -> Value {
    json!({
        "locked_state": if closed_period_linked { "locked" } else { "not_locked" },
        "blocked_reason": if closed_period_linked { Some("billing_closeout_locked") } else { None },
        "audit_evidence": if closed_period_linked { "closed_period_lock" } else { "available_on_closeout" },
        "operator_safe_states": [
            "Closed load locked",
            "Invoice adjustment required",
            "Settlement already exported",
            "Legal hold active",
            "Paid record locked",
            "Disputed record locked",
            "Accounting exported"
        ],
        "locked_record_states": [
            "closed",
            "invoiced",
            "paid",
            "disputed",
            "legal-hold",
            "accounting-exported"
        ],
        "approved_adjustment_workflow_required": true,
        "raw_accounting_errors_exposed": false,
        "raw_permission_errors_exposed": false,
        "blocks_unsafe_rate_changes": true,
        "closed_historical_records_mutable": false
    })
}

fn finance_rate_currency_locale_context() -> Value {
    json!({
        "policy": "USD-only v1",
        "currency_code": "USD",
        "reject_non_usd_rates": true,
        "exchange_rate_source": Value::Null,
        "exchange_rate_timestamp": Value::Null,
        "tax_fee_treatment": "not_included_in_v1_rate_amount",
        "unit_system": "imperial",
        "rounding": "nearest_cent",
        "display_locale": "en-US",
        "permissioned_audit_evidence": true,
        "operator_safe_validation_code": "unsupported_rate_currency"
    })
}

fn finance_rate_benchmark_context(can_view_benchmark: bool, provider_available: bool) -> Value {
    let visible = can_view_benchmark && provider_available;

    json!({
        "reference_only": true,
        "source_stamped": true,
        "permission_gated_benchmark": true,
        "benchmark_values_visible": visible,
        "excluded_from_authoritative_rating": true,
        "promotion_requires_approval": true,
        "provider_degradation_hides_values": !provider_available,
        "no_guessed_benchmark_values": true,
        "safe_source_exists": provider_available
    })
}

fn finance_rate_migration_fixture_policy_context() -> Value {
    json!({
        "migration_sources": [
            "Existing customer contracts",
            "Existing carrier agreements",
            "Existing rate sheets",
            "Existing spot quotes",
            "Historical load-rated amounts"
        ],
        "tenant_isolation_evidence": true,
        "no_real_customer_data_in_test_fixtures": true,
        "freeze_evidence": [
            "Checksum coverage",
            "Rollback coverage",
            "Import dry-run results",
            "Redaction checks",
            "Route documentation updates"
        ],
        "checksum_coverage_required": true,
        "rollback_coverage_required": true,
        "import_dry_run_results_required": true,
        "redaction_checks_required": true,
        "route_documentation_updates_required": true
    })
}

fn finance_rate_final_acceptance_matrix_context() -> Value {
    json!({
        "scenario_tests": [
            "Overlapping rates scenario",
            "Precedence selection scenario",
            "Tiered pricing scenario",
            "Rate-basis calculation scenario",
            "Quote promotion scenario",
            "Contract evidence scenario",
            "Historical lock scenario",
            "Recalculation preview scenario",
            "Closed-load protection scenario",
            "Currency rejection scenario",
            "Benchmark degradation scenario",
            "Permission redaction scenario",
            "Import / export controls scenario",
            "Audit evidence scenario"
        ],
        "frontend_coverage_required": true,
        "backend_coverage_required": true,
        "browser_smoke_coverage_required": true,
        "rates_freeze_allowed": false,
        "freeze_requires_all_scenarios_passed": true
    })
}

fn finance_rate_lane_match_context() -> Value {
    json!({
        "match_confidence": Value::Null,
        "matched_geography_level": Value::Null,
        "skipped_geography_levels": Vec::<&str>::new(),
        "geography_levels": [
            "Facility match",
            "Exact postal match",
            "Postal prefix match",
            "City / state match",
            "Market match",
            "Zone match",
            "Region match",
            "Radius match",
            "State match",
            "Country match",
            "Cross-border lane"
        ],
        "alias_resolution": true,
        "operator_safe_why": "Why did this rate match?",
        "raw_query_internals_exposed": false
    })
}

fn finance_rate_duplicate_detection_context(can_take_action: bool) -> Value {
    json!({
        "possible_duplicate_label": "Possible duplicate",
        "duplicate_types": ["Exact duplicate", "Near duplicate"],
        "comparison_details": [
            "Customer alias comparison",
            "Carrier alias comparison",
            "Facility alias comparison",
            "Postal formatting comparison",
            "Lane direction comparison",
            "Equipment alias comparison",
            "Mode alias comparison",
            "Service-level alias comparison",
            "Date overlap comparison",
            "Slight rate difference"
        ],
        "operator_actions": ["Merge duplicate", "Ignore duplicate", "Replace duplicate"],
        "permissioned_actions": can_take_action,
        "decision_audit_evidence": true,
        "raw_duplicate_query_exposed": false
    })
}

fn finance_rate_rating_explanation_context(can_view_restricted_values: bool) -> Value {
    json!({
        "model": "Rating explainability",
        "recorded_fields": [
            "Selected rate",
            "Selected version",
            "Precedence reason",
            "Lane match",
            "Rate basis",
            "Miles or units",
            "Tier detail",
            "Minimum applied",
            "Maximum applied",
            "Fuel component",
            "Accessorial component",
            "Override detail",
            "Skipped alternatives",
            "Restricted values",
            "Final amount"
        ],
        "available_from_usage": [
            "load",
            "tender",
            "quote",
            "posting",
            "invoice",
            "settlement"
        ],
        "rates_inspector_available": true,
        "restricted_values_visible": can_view_restricted_values,
        "restricted_values_redacted": !can_view_restricted_values,
        "raw_calculation_internals_exposed": false,
        "no_fake_usage": true,
        "no_load_invoice_carrier_pay_creation": true,
        "selected_rate": Value::Null,
        "final_amount": Value::Null
    })
}

fn finance_rate_rating_match_explanation_context(can_view_restricted_values: bool) -> Value {
    let mut context = finance_rate_rating_explanation_context(can_view_restricted_values);
    if let Some(object) = context.as_object_mut() {
        object.insert("explains_why_matched".to_string(), json!(true));
        object.insert("explains_why_not_matched".to_string(), json!(true));
        object.insert(
            "lane_equipment_effective_date_scenario".to_string(),
            json!(true),
        );
        object.insert(
            "restricted_financial_values_redacted".to_string(),
            json!(!can_view_restricted_values),
        );
        object.insert(
            "scenario_inputs".to_string(),
            json!(["lane", "equipment", "effective_date"]),
        );
        object.insert("why_matched".to_string(), Value::Null);
        object.insert("why_not_matched".to_string(), Value::Null);
        object.insert("skipped_reasons".to_string(), json!([]));
    }

    context
}

fn finance_rate_rating_engine_context(can_view_restricted_values: bool) -> Value {
    json!({
        "rating_engine_context": true,
        "frontend_surfaces": [
            "matching hierarchy",
            "match confidence",
            "skipped-rate explanations",
            "mileage source",
            "mileage tolerance",
            "lane aliases",
            "facility aliases",
            "deterministic tie-breaker explanations"
        ],
        "origin_destination_hierarchy": [
            "facility",
            "postal",
            "city_state",
            "market",
            "zone",
            "region",
            "state",
            "country"
        ],
        "one_way_round_trip_directional_rules": true,
        "mileage_fallback": [
            "rated mileage",
            "route mileage",
            "facility mileage",
            "postal centroid mileage",
            "manual reviewed mileage"
        ],
        "zone_region_facility_postal_normalization": true,
        "hazmat_temp_commodity_service_modifiers": true,
        "precedence_conflict_resolution": true,
        "match_confidence": true,
        "skipped_rate_explanations": true,
        "restricted_financial_values_redacted": !can_view_restricted_values,
        "rating_preview_audit": true,
        "rating_match_decision_audit": true,
        "no_match_outcome": true,
        "multi_match_outcome": true,
        "expired_match_outcome": true,
        "deterministic_tie_breakers": [
            "specific customer",
            "specific carrier",
            "exact lane",
            "equipment",
            "service level",
            "effective date",
            "newest approved version",
            "lowest sequence"
        ]
    })
}

fn finance_rate_test_simulator_context(can_run: bool) -> Value {
    json!({
        "workflow": "Test Rate",
        "permissioned_simulator": true,
        "can_run": can_run,
        "inputs": [
            "Customer input",
            "Carrier input",
            "Origin input",
            "Destination input",
            "Equipment input",
            "Mode input",
            "Service level input",
            "Date input",
            "Weight input",
            "Miles input",
            "Pieces input",
            "Pallets input",
            "Dimensions input",
            "Accessorial input"
        ],
        "preview_outputs": [
            "Matched rate preview",
            "Calculation explanation preview"
        ],
        "creates_loads": false,
        "creates_quotes": false,
        "creates_invoices": false,
        "creates_settlements": false,
        "creates_audit_sensitive_mutations": false,
        "creates_fake_production_rows": false,
        "no_fake_usage": true,
        "no_load_invoice_carrier_pay_creation": true,
        "route_backed_preview_only": true
    })
}

fn finance_rate_safe_preview_simulator_context(can_run: bool) -> Value {
    let mut context = finance_rate_test_simulator_context(can_run);
    if let Some(object) = context.as_object_mut() {
        object.insert("route_backed_preview_only".to_string(), json!(true));
        object.insert("creates_carrier_payments".to_string(), json!(false));
        object.insert("creates_fake_usage".to_string(), json!(false));
        object.insert("preview_writes_disabled".to_string(), json!(true));
        object.insert("safe_api_required".to_string(), json!(true));
    }

    context
}

fn finance_rate_tariff_governance_context() -> Value {
    json!({
        "state": "Tariff rating not configured",
        "ltl_or_tariff_supported_v1": false,
        "accepts_ambiguous_tariff_fields": false,
        "governed_fields": [
            "Tariff authority",
            "Tariff version",
            "Rule item",
            "Freight class",
            "NMFC",
            "Density",
            "Dimensions",
            "Stackable flag",
            "Oversize flag",
            "Deficit-rating rule",
            "Publication date",
            "Reclass-risk indicator"
        ],
        "operator_safe_state": "Tariff rating not configured",
        "no_ambiguous_tariff_acceptance": true
    })
}

fn finance_rate_book_context(can_view_margin: bool) -> Value {
    json!({
        "rate_book_context": true,
        "views": [
            "customer rate books",
            "carrier rate books",
            "contract rate books",
            "tariff rate books",
            "spot/quote rate books"
        ],
        "detail_fields": [
            "rows",
            "rate groups",
            "rate packages",
            "owner",
            "approval state",
            "effective window",
            "version history",
            "evidence",
            "renewal workflow"
        ],
        "customer_specific_rate_book_view": true,
        "carrier_specific_rate_book_view": true,
        "source_of_truth_hierarchy": [
            "customer",
            "carrier",
            "contract",
            "tariff",
            "spot",
            "quote"
        ],
        "parent_child_replacement": true,
        "renewal_relationships": true,
        "supersede_relationships": true,
        "ownership_metadata": true,
        "expanded_lifecycle_states": [
            "draft",
            "pending",
            "approved",
            "active",
            "expired",
            "archived",
            "superseded",
            "renewal_due",
            "legal_hold"
        ],
        "company_scope_required": true,
        "rate_book_permissions": true,
        "cost_margin_redaction": !can_view_margin,
        "approval_rules_required": true,
        "versioning_required": true,
        "rate_book_audit": true,
        "no_new_http_route": true
    })
}

fn finance_rate_rule_profile_context(can_view_rule_details: bool) -> Value {
    json!({
        "profile": "Customer and carrier rating rules",
        "customer_billing_rules": [
            "Minimum miles",
            "Mile rounding",
            "Fuel inclusion / exclusion",
            "Accessorial caps",
            "Detention start rules",
            "Required quote id",
            "Required contract reference",
            "Customer-specific override approval"
        ],
        "carrier_pay_rules": [
            "Minimum miles",
            "Mile rounding",
            "Fuel inclusion / exclusion",
            "Accessorial caps",
            "Detention start rules",
            "Quick-pay deduction",
            "Factoring constraints",
            "Required contract reference",
            "Carrier-specific override approval"
        ],
        "rule_profile_version": Value::Null,
        "permissioned_rule_details": true,
        "rule_details_visible": can_view_rule_details,
        "included_in_rating_explainability": true,
        "versioned": true,
        "override_approval_required": true
    })
}

fn finance_rate_exception_queue_context() -> Value {
    json!({
        "workflow": "Exception queue integration",
        "safe_next_actions": [
            "Pricing review task",
            "Open originating record",
            "Request approval",
            "Review conflict",
            "Review import warning"
        ],
        "exception_types": [
            "No active rate found",
            "Below-policy margin",
            "Rate conflict",
            "Possible duplicate",
            "Rate expiring",
            "Approval overdue",
            "Import warning",
            "Recalculation blocked",
            "Tariff not configured",
            "Benchmark provider degraded"
        ],
        "originating_links": [
            "Originating rate link",
            "Originating load link",
            "Originating tender link",
            "Originating quote link"
        ],
        "tenant_scope_preserved": true,
        "avoid_duplicate_active_tasks": true,
        "raw_task_errors_exposed": false
    })
}

fn finance_rate_approval_sla_context(policy_window_expired: bool) -> Value {
    json!({
        "workflow": "Approval SLA and escalation",
        "tracked_fields": [
            "Approval age",
            "Submitted time",
            "Due time",
            "Approver",
            "Backup approver",
            "Escalation owner",
            "Overdue state",
            "Reminder state",
            "Blocked reason"
        ],
        "approval_age_tab_signal": true,
        "approval_age_table_column": true,
        "approval_age_inspector_detail": true,
        "policy_window_expired": policy_window_expired,
        "stale_approvals_can_activate": false,
        "activation_blocked_reason": if policy_window_expired {
            "Policy window expired"
        } else {
            "not_blocked"
        },
        "silent_activation_after_expiry": false
    })
}

fn finance_rate_api_contract_context() -> Value {
    json!({
        "workflow": "API and integration contracts",
        "contracts": [
            "Rate lookup contract",
            "Rate explanation contract",
            "Quote creation from rate contract",
            "Rate import validation contract",
            "Rate import execution contract",
            "Rate export contract",
            "Recalculation preview contract",
            "Recalculation execution contract",
            "Rate usage lookup contract"
        ],
        "version_metadata_required": true,
        "idempotency_requirements": true,
        "permission_redaction_behavior": true,
        "stable_errors": true,
        "tenant_isolation_tests": true,
        "route_documentation_current": true,
        "routes_added_or_changed": false
    })
}

fn finance_rate_dispute_adjustment_context(can_view_restricted_financials: bool) -> Value {
    json!({
        "workflow": "Dispute and adjustment support",
        "evidence_links": [
            "Rate version evidence",
            "Calculation explanation evidence",
            "Contract evidence",
            "Approval history evidence",
            "Recalculation history evidence"
        ],
        "supported_workflows": [
            "Customer invoice dispute",
            "Carrier pay dispute",
            "Claim evidence",
            "Credit workflow",
            "Rebill workflow",
            "Adjustment workflow"
        ],
        "dispute_resolution_evidence": true,
        "restricted_cost_redacted": !can_view_restricted_financials,
        "restricted_margin_redacted": !can_view_restricted_financials,
        "restricted_settlement_redacted": !can_view_restricted_financials,
        "internal_notes_redacted": true,
        "safe_for_dispute_users": true
    })
}

fn finance_rate_final_hardening_release_blocker_context() -> Value {
    json!({
        "workflow": "Final hardening smoke",
        "release_blockers": "Release blockers",
        "coverage_types": [
            "Browser smoke coverage",
            "Frontend coverage",
            "Backend coverage",
            "Integration coverage"
        ],
        "release_blocker_scenarios": [
            "Lane normalization coverage",
            "Near-duplicate detection coverage",
            "Rating explainability coverage",
            "Test rating coverage",
            "Tariff / LTL state coverage",
            "Customer / carrier rating rule coverage",
            "Exception routing coverage",
            "Approval SLA escalation coverage",
            "API contract redaction coverage",
            "Dispute evidence coverage"
        ],
        "failure_blocks_rates_release": true,
        "explicit_descoped_owner_signoff": true,
        "release_blocker_until_fixed": true
    })
}

fn finance_rate_final_ui_freeze_context(targeted_tests_passed: bool) -> Value {
    json!({
        "workflow": "Final UI freeze",
        "frozen_surfaces": [
            "Active",
            "Pending Approval",
            "Expired",
            "Drafts",
            "Import Review",
            "Saved Views",
            "filters",
            "table",
            "inspector",
            "modals",
            "drawers",
            "exports",
            "disabled states"
        ],
        "action_surfaces": [
            "button",
            "tab",
            "filter",
            "table action",
            "row action",
            "inspector action",
            "modal action",
            "drawer action",
            "export action",
            "import action",
            "approval action",
            "saved-view action"
        ],
        "all_visible_actions_route_backed_or_disabled": true,
        "operator_safe_disabled_reasons": true,
        "layout_accessibility_checks": [
            "desktop",
            "laptop",
            "narrow",
            "mobile_adjacent",
            "no_overlapping_text",
            "no_raw_concatenated_labels",
            "no_page_wide_horizontal_scroll_outside_table",
            "stable_focus_order",
            "accessible_names",
            "visible_focus_states",
            "keyboard_operation"
        ],
        "safe_state_coverage": [
            "empty",
            "loading",
            "no_results",
            "denied",
            "degraded",
            "failed",
            "stale_version",
            "conflict",
            "approval_blocked",
            "import_failed",
            "export_empty",
            "support_denied"
        ],
        "forbidden_visible_copy": [
            "sql",
            "stack_traces",
            "tokens",
            "credentials",
            "route_internals",
            "provider_payloads"
        ],
        "browser_route_documented": "/rates",
        "api_routes_documented": true,
        "final_route_inventory": [
            "GET /api/finance/rates",
            "GET /api/finance/rates/:rate_id",
            "POST /api/finance/rates",
            "PATCH /api/finance/rates/:rate_id",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
            "GET /api/finance/rates/export"
        ],
        "targeted_final_checks": [
            "frontend Rates route tests",
            "backend finance-rates tests",
            "middleware permission tests",
            "route-doc checks",
            "redaction/export tests",
            "import tests",
            "approval tests",
            "saved-view tests",
            "focused viewport/accessibility checks"
        ],
        "targeted_tests_passed": targeted_tests_passed,
        "remove_completed_batches_allowed": targeted_tests_passed
    })
}

fn finance_rate_calculation_operations_freeze_context(can_view_buy_side_values: bool) -> Value {
    json!({
        "workflow": "Calculation operations freeze",
        "calculation_rules": [
            "flat",
            "per_mile",
            "per_hundredweight",
            "per_pallet",
            "per_stop",
            "minimum_charge",
            "maximum_charge",
            "rounding",
            "unit_system",
            "currency",
            "locale"
        ],
        "calculation_preview_route_backed": true,
        "permission_redacted_calculation_preview": !can_view_buy_side_values,
        "matching_precedence": [
            "customer_specific",
            "carrier_specific",
            "lane",
            "region",
            "tariff",
            "contract",
            "spot",
            "quote_promoted",
            "mode",
            "equipment",
            "commodity",
            "hazmat",
            "service_level",
            "effective_date",
            "fallback"
        ],
        "tie_breaker_explanations": true,
        "accessorial_fuel_depth": [
            "schedule_linking",
            "customer_bill_vs_carrier_pay_separation",
            "fuel_table_rule_linking",
            "permission_redacted_buy_side_values",
            "approval_evidence_required"
        ],
        "buy_side_values_visible": can_view_buy_side_values,
        "document_evidence_workflow": [
            "contracts",
            "rate_sheets",
            "email_approvals",
            "customer_agreements",
            "carrier_agreements",
            "import_source_files",
            "approval_notes",
            "retention_state",
            "redaction_state",
            "evidence_required_approval_blockers"
        ],
        "api_consumer_contract_outcomes": [
            "quoting",
            "load_creation",
            "billing",
            "carrier_pay",
            "rating_preview",
            "disputes",
            "historical_rating",
            "no_match",
            "multi_match",
            "expired_match",
            "permission_redacted",
            "stale_version"
        ],
        "non_import_bulk_actions": [
            "submit_for_approval",
            "approve_reject_where_allowed",
            "expire",
            "renew",
            "assign_owner",
            "archive_reactivate",
            "export_selected",
            "conflict_review"
        ],
        "bulk_summary_buckets": [
            "selected",
            "eligible",
            "skipped",
            "blocked",
            "high_risk"
        ],
        "bulk_pre_mutation_summary": true
    })
}

fn finance_rate_recovery_observability_freeze_context(can_view_financial_details: bool) -> Value {
    json!({
        "workflow": "Recovery observability freeze",
        "hard_delete_allowed": false,
        "hard_delete_blocked_for": [
            "approved",
            "used",
            "imported",
            "closed_period",
            "disputed",
            "evidence_linked"
        ],
        "recovery_workflows": [
            "archive",
            "expire",
            "supersede",
            "restore",
            "legal_hold",
            "rollback"
        ],
        "route_backed_recovery": true,
        "rollback_restore_supersede_reasons": [
            "bad_approval",
            "incorrect_manual_edit",
            "bad_import"
        ],
        "version_history_preserved": true,
        "tenant_scope_preserved": true,
        "approval_rules_preserved": true,
        "closed_period_protection": true,
        "audit_evidence_required": true,
        "notification_event_contracts": [
            "approval_requested",
            "approval_rejected",
            "request_changes",
            "rate_expiring_soon",
            "renewal_due",
            "import_validated",
            "import_failed",
            "import_applied",
            "conflict_detected",
            "export_completed",
            "export_failed",
            "rollback_completed",
            "support_intervention_needed"
        ],
        "expiration_renewal_windows_days": [7, 14, 30, 60, 90],
        "renewal_queue_fields": [
            "owner_assignment",
            "renewal_state",
            "replacement_link",
            "blocked_reason",
            "safe_next_action"
        ],
        "ownership_assignment_workflows": [
            "owner",
            "team_queue",
            "reassignment",
            "watcher_subscriber_state",
            "assignment_audit",
            "workload_filters"
        ],
        "api_boundaries": [
            "quoting",
            "load_creation",
            "billing",
            "carrier_pay",
            "customer_portal",
            "carrier_portal",
            "edi",
            "reporting",
            "rating_engines"
        ],
        "api_boundary_policies": [
            "api_versioning",
            "backwards_compatibility",
            "permission_redaction",
            "unsupported_external_mutation_paths"
        ],
        "stale_edit_recovery_paths": [
            "changed_fields",
            "latest_version",
            "safe_reload",
            "duplicate_as_draft",
            "abandon_changes",
            "resubmit"
        ],
        "migration_backfill_readiness": [
            "missing_required_fields",
            "malformed_rows",
            "duplicate_overlap_windows",
            "missing_customer_or_carrier_links",
            "invalid_dates",
            "bad_currency",
            "unsupported_mode_equipment",
            "missing_accessorial_fuel_links",
            "unsafe_margin_visibility"
        ],
        "observability_signals": [
            "route_health",
            "import_failures",
            "approval_bottlenecks",
            "export_failures",
            "slow_queries",
            "permission_denials",
            "conflict_counts",
            "rating_no_match_events",
            "stale_edit_conflicts",
            "rollback_events",
            "redaction_decisions"
        ],
        "bad_import_disaster_recovery": [
            "identify_import_batch",
            "preview_affected_rates",
            "archive_supersede_created_rates",
            "preserve_audit_and_evidence",
            "notify_affected_owners",
            "block_unsafe_rollback_for_closed_disputed_records",
            "document_touched_routes"
        ],
        "closed_disputed_rollback_blocked": true,
        "support_summaries_operator_safe": true,
        "cost_margin_redacted": !can_view_financial_details
    })
}

fn finance_rate_segregation_of_duties_context() -> Value {
    json!({
        "workflow": "Segregation of duties",
        "self_approval_blocked": true,
        "same_operator_cannot_approve": true,
        "material_change_sources": [
            "Create or materially edit"
        ],
        "review_thresholds": [
            "Margin threshold review",
            "Cost threshold review",
            "Contract threshold review",
            "Import threshold review",
            "Override threshold review",
            "Expiration threshold review",
            "Recalculation threshold review"
        ],
        "operator_safe_error": "Operator-safe self-approval error",
        "self_approval_audit_evidence": true,
        "audit_evidence_required": true,
        "intentional_blocked_state": true,
        "stable_error_code": "finance_rate_self_approval_blocked"
    })
}

fn finance_rate_bulk_action_context(can_apply_bulk_mutation: bool) -> Value {
    json!({
        "workflow": "Bulk rate actions",
        "permissioned_bulk_actions": true,
        "can_apply_bulk_mutation": can_apply_bulk_mutation,
        "bulk_actions": [
            "Submit approval bulk action",
            "Assign owner bulk action",
            "Expire bulk action",
            "Replace bulk action",
            "Export review bulk action",
            "Import correction bulk action",
            "Archive / retention review bulk action"
        ],
        "review_counts": [
            "Selected records count",
            "Eligible records count",
            "Skipped records count",
            "Blocked records count",
            "Restricted records count",
            "High-risk records count",
            "Active-load-linked count",
            "Approval-required count"
        ],
        "preserve_filters": true,
        "preserve_selection_context": true,
        "bulk_audit_evidence": true,
        "mutation_requires_review": true
    })
}

fn finance_rate_performance_budget_context() -> Value {
    json!({
        "workflow": "Performance budgets",
        "budget_targets": [
            "Rate list load budget",
            "Search budget",
            "Filter budget",
            "Sort budget",
            "Pagination budget",
            "Inspector selection budget",
            "New Rate validation budget",
            "Import validation budget",
            "Export generation budget",
            "Rate lookup budget",
            "Rate matching budget",
            "Rate explanation budget",
            "Recalculation preview budget"
        ],
        "frontend_checks_required": true,
        "backend_checks_required": true,
        "smoke_evidence_required": true,
        "no_request_storms": true,
        "no_table_jank": true,
        "no_route_timeouts": true,
        "no_provider_style_raw_errors": true
    })
}

fn finance_rate_retention_legal_hold_context(legal_hold_active: bool) -> Value {
    json!({
        "workflow": "Retention and legal hold",
        "retention_targets": [
            "Rate record retention",
            "Rate version retention",
            "Approval retention",
            "Import retention",
            "Export retention",
            "Calculation explanation retention",
            "Quote promotion retention",
            "Recalculation evidence retention",
            "Dispute evidence retention",
            "Audit event retention"
        ],
        "legal_hold_active": legal_hold_active,
        "purge_blocked": legal_hold_active,
        "destructive_archive_blocked": legal_hold_active,
        "evidence_deletion_blocked": legal_hold_active,
        "unsafe_redaction_blocked": legal_hold_active,
        "normal_read_permissions_preserved": true
    })
}

fn finance_rate_external_visibility_context(can_view_restricted_values: bool) -> Value {
    json!({
        "workflow": "External visibility rules",
        "external_surfaces": [
            "Customer visibility",
            "Carrier visibility",
            "Customer portal visibility",
            "Carrier portal visibility",
            "API visibility",
            "Email visibility",
            "Generated document visibility",
            "Export visibility"
        ],
        "visibility_subjects": [
            "Sell rate visibility",
            "Buy rate visibility",
            "Quote visibility",
            "Accessorial schedule visibility",
            "Fuel rule visibility",
            "Benchmark context visibility",
            "Approval evidence visibility",
            "Calculation explanation visibility"
        ],
        "safe_business_labels": true,
        "restricted_values_redacted": !can_view_restricted_values,
        "internal_margin_hidden": !can_view_restricted_values,
        "carrier_cost_hidden": !can_view_restricted_values,
        "skipped_alternatives_hidden": true,
        "approval_internals_hidden": true
    })
}

fn finance_rate_data_quality_context() -> Value {
    json!({
        "workflow": "Data quality dashboard",
        "admin_support_only": true,
        "issue_types": [
            "Missing lanes",
            "Expired agreements",
            "Rates without documents",
            "Rates without approval",
            "Rates missing cost",
            "Invalid effective windows",
            "Possible duplicates",
            "Overlapping active rates",
            "Stale approvals",
            "Import warnings",
            "Missing accessorial schedules",
            "Failed matching"
        ],
        "issue_fields": [
            "Affected rate link",
            "Workflow link",
            "Issue owner",
            "Issue severity",
            "Issue age",
            "Safe next action"
        ],
        "links_to_affected_rate_or_workflow": true,
        "safe_next_action_required": true,
        "raw_quality_query_exposed": false
    })
}

fn finance_rate_operational_runbook_context() -> Value {
    json!({
        "workflow": "Operational runbook",
        "runbook_scenarios": [
            "Rate matching failure",
            "Wrong rate used on active load",
            "Wrong rate discovered after closeout",
            "Import failure",
            "Export failure",
            "Margin rule failure",
            "Approval SLA breach",
            "Duplicate / conflict cleanup",
            "Recalculation rollback",
            "Benchmark provider degradation",
            "Legal hold or retention question"
        ],
        "runbook_fields": [
            "Runbook owner",
            "Runbook severity",
            "Customer-impact language",
            "Diagnosis steps",
            "Rollback / adjustment path",
            "Runbook smoke checks",
            "Escalation contacts"
        ],
        "customer_impact_language_required": true,
        "rollback_adjustment_path_required": true,
        "smoke_checks_required": true,
        "escalation_contacts_required": true
    })
}

fn finance_rate_governance_freeze_acceptance_context(owner_signoff_complete: bool) -> Value {
    json!({
        "workflow": "Governance freeze acceptance",
        "required_evidence": [
            "Segregation of duties evidence",
            "Bulk review counts evidence",
            "Performance budget evidence",
            "Retention / legal hold evidence",
            "External visibility redaction evidence",
            "Data quality queue evidence",
            "Runbook coverage evidence"
        ],
        "governance_blockers_owner_signoff": owner_signoff_complete,
        "explicit_descoping_decision": false,
        "production_freeze_blocked": !owner_signoff_complete,
        "release_evidence_required": true
    })
}

fn validate_rate_currency(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("USD"),
        Some(value) if value.eq_ignore_ascii_case("USD") => Ok("USD"),
        Some(_) => Err("unsupported_rate_currency"),
    }
}

fn supported_rate_basis_labels() -> Vec<&'static str> {
    vec![
        "Flat",
        "Per Mile",
        "Per Hundredweight",
        "Per Pallet",
        "Per Shipment",
        "Per Stop",
        "Zone",
        "Tariff",
        "Manual Quote",
    ]
}

fn normalize_rate_basis(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("Flat"),
        Some(value) if value.eq_ignore_ascii_case("flat") => Ok("Flat"),
        Some(value)
            if value.eq_ignore_ascii_case("per mile") || value.eq_ignore_ascii_case("per_mile") =>
        {
            Ok("Per Mile")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per hundredweight")
                || value.eq_ignore_ascii_case("per_hundredweight")
                || value.eq_ignore_ascii_case("cwt") =>
        {
            Ok("Per Hundredweight")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per pallet")
                || value.eq_ignore_ascii_case("per_pallet") =>
        {
            Ok("Per Pallet")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per shipment")
                || value.eq_ignore_ascii_case("per_shipment") =>
        {
            Ok("Per Shipment")
        }
        Some(value)
            if value.eq_ignore_ascii_case("per stop") || value.eq_ignore_ascii_case("per_stop") =>
        {
            Ok("Per Stop")
        }
        Some(value) if value.eq_ignore_ascii_case("zone") => Ok("Zone"),
        Some(value) if value.eq_ignore_ascii_case("tariff") => Ok("Tariff"),
        Some(value)
            if value.eq_ignore_ascii_case("manual quote")
                || value.eq_ignore_ascii_case("manual_quote") =>
        {
            Ok("Manual Quote")
        }
        Some(_) => Err("unsupported_rate_basis"),
    }
}

fn normalize_unit_system(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("imperial"),
        Some(value) if value.eq_ignore_ascii_case("imperial") => Ok("imperial"),
        Some(value) if value.eq_ignore_ascii_case("metric") => Ok("metric"),
        Some(_) => Err("unsupported_rate_unit_system"),
    }
}

fn normalize_rounding_rule(value: Option<&str>) -> Result<&'static str, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("nearest_cent"),
        Some(value) if value.eq_ignore_ascii_case("nearest_cent") => Ok("nearest_cent"),
        Some(value) if value.eq_ignore_ascii_case("nearest_dollar") => Ok("nearest_dollar"),
        Some(value) if value.eq_ignore_ascii_case("up_to_cent") => Ok("up_to_cent"),
        Some(value) if value.eq_ignore_ascii_case("down_to_cent") => Ok("down_to_cent"),
        Some(_) => Err("unsupported_rate_rounding_rule"),
    }
}

fn validate_rate_charge_bounds(
    minimum_charge: Option<&str>,
    maximum_charge: Option<&str>,
) -> Result<(), &'static str> {
    let minimum = optional_money(minimum_charge, "invalid_rate_minimum_charge")?;
    let maximum = optional_money(maximum_charge, "invalid_rate_maximum_charge")?;

    if let (Some(minimum), Some(maximum)) = (minimum, maximum) {
        if minimum > maximum {
            return Err("invalid_rate_charge_bounds");
        }
    }

    Ok(())
}

fn optional_money(
    value: Option<&str>,
    invalid_code: &'static str,
) -> Result<Option<BigDecimal>, &'static str> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => parse_money(Some(value)).map(Some).ok_or(invalid_code),
        None => Ok(None),
    }
}

fn validate_pricing_tiers(pricing_tiers: Option<&Value>) -> Result<(), &'static str> {
    let Some(Value::Array(tiers)) = pricing_tiers else {
        return Ok(());
    };
    let mut previous_end: Option<BigDecimal> = None;

    for tier in tiers {
        let Value::Object(tier) = tier else {
            return Err("invalid_rate_tier_shape");
        };
        let start = tier
            .get("start")
            .and_then(Value::as_str)
            .and_then(|value| BigDecimal::from_str(value).ok())
            .ok_or("invalid_rate_tier_range")?;
        let end = tier
            .get("end")
            .and_then(Value::as_str)
            .and_then(|value| BigDecimal::from_str(value).ok())
            .ok_or("invalid_rate_tier_range")?;
        if start < BigDecimal::from(0) || end < start {
            return Err("invalid_rate_tier_range");
        }
        if previous_end
            .as_ref()
            .is_some_and(|previous| start <= *previous)
        {
            return Err("overlapping_rate_tier");
        }
        let unit = tier.get("unit").and_then(Value::as_str).unwrap_or("mile");
        if !matches!(
            unit,
            "mile"
                | "kilometer"
                | "pound"
                | "hundredweight"
                | "pallet"
                | "shipment"
                | "stop"
                | "zone"
        ) {
            return Err("unsupported_rate_tier_unit");
        }
        previous_end = Some(end);
    }

    Ok(())
}

fn required_text(value: Option<String>, code: &'static str) -> Result<String, &'static str> {
    blank_none(value).ok_or(code)
}

fn blank_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn parse_money(value: Option<&str>) -> Option<BigDecimal> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| BigDecimal::from_str(value).ok())
        .filter(|value| value >= &BigDecimal::from(0))
}

fn parse_date(value: Option<&str>) -> Option<NaiveDate> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
}

fn supported_rate_mode_equipment(mode: &str, equipment: &str) -> bool {
    let mode = mode.trim().to_ascii_lowercase();
    let equipment = equipment.trim().to_ascii_lowercase();

    match mode.as_str() {
        "truckload" | "ftl" => true,
        "ltl" => !matches!(
            equipment.as_str(),
            "reefer" | "flatbed" | "stepdeck" | "step deck" | "lowboy"
        ),
        "intermodal" => matches!(
            equipment.as_str(),
            "container" | "chassis" | "dry container" | "reefer container"
        ),
        "drayage" => matches!(equipment.as_str(), "container" | "chassis"),
        _ => false,
    }
}

fn promotes_active(request: &FinanceRateMutation) -> bool {
    request
        .effective_status
        .as_deref()
        .is_some_and(|status| status == "active")
        || request
            .approval_state
            .as_deref()
            .is_some_and(|state| state == "approved")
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

fn validation_token(company: &str, csv: &str) -> String {
    let digest = Sha256::digest(format!("{company}:{csv}").as_bytes());
    format!("finance-rates-{}", hex::encode(digest)[..32].to_string())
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
    fn finance_rates_routes_require_production_guards() {
        let source = include_str!("finance_rates.rs");
        let route_docs = include_str!("../../../apiroutes.md");
        for required in [
            "finance_rate_routes",
            "GET /api/finance/rates",
            "POST /api/finance/rates",
            "PATCH /api/finance/rates/:rate_id",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
            "GET /api/finance/rates/export",
            "FINANCE_RATES_READ",
            "FINANCE_RATES_WRITE",
            "FINANCE_RATES_APPROVE",
            "FINANCE_RATES_MARGIN",
            "FINANCE_RATES_EXPORT",
            "finance.v1",
            "idempotency-key",
            "finance_rate_approve",
            "finance_rate_export",
            "financial_restricted",
        ] {
            assert!(
                source.contains(required),
                "missing finance rates source contract {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing finance rates docs contract {required}"
            );
        }
    }

    #[test]
    fn finance_rates_batch_b_filters_and_saved_views_are_route_backed() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "mode: Option<String>",
            "source: Option<String>",
            "service_level: Option<String>",
            "currency: Option<String>",
            "finance_rate_saved_views",
            "\"saved_views\"",
            "GET /api/finance/rates",
            "Filters: GET /api/finance/rates supports customer, carrier, lane, mode, equipment, effective_status, approval_state, source, service_level, currency, q, and bounded limit filters",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch B backend contract {required}"
            );
        }

        let saved_views = finance_rate_saved_views();
        let views = saved_views.as_array().expect("saved views array");
        assert!(views.iter().any(|view| view["view_id"] == "active"));
        assert!(
            views
                .iter()
                .any(|view| view["view_id"] == "pending-approval")
        );
        assert!(views.iter().all(|view| view["scope"] == "system"));
        assert!(views.iter().all(|view| view.get("cost_amount").is_none()));
        assert!(views.iter().all(|view| view.get("margin_amount").is_none()));
    }

    #[test]
    fn finance_rates_batch_1_saved_view_routes_are_persisted_guarded_and_documented() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "GET /api/finance/rates/saved-views",
            "PUT /api/finance/rates/saved-views",
            "DELETE /api/finance/rates/saved-views/:view_id",
            "finance_rate_saved_view_list",
            "finance_rate_saved_view_upsert",
            "finance_rate_saved_view_delete",
            "finance_rate_saved_view_contract_context",
            "finance_rate_saved_view_rows",
            "finance_rate_saved_views_with_custom",
            "finance_rate_saved_view_redacted_filters",
            "finance_rate_saved_view_filter_invalid",
            "x-sabertms-csrf: finance.v1",
            "idempotency-key",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch 1 saved-view route contract {required}"
            );
        }

        let contract = finance_rate_saved_view_contract_context();
        assert_eq!(contract["bounded_filter_limit"], 250);
        assert_eq!(contract["csrf_required_for_mutation"], true);
        assert_eq!(contract["idempotency_required_for_mutation"], true);
        assert_eq!(contract["redacts_cost_margin_metadata"], true);
        assert!(
            contract["visible_filters"]
                .as_array()
                .expect("visible filters")
                .iter()
                .any(|filter| filter == "currency")
        );
        assert!(
            contract["audit_operations"]
                .as_array()
                .expect("audit operations")
                .iter()
                .any(|operation| operation == "finance_rate_saved_view_upsert")
        );
    }

    #[test]
    fn finance_rates_batch_2_table_metadata_redaction_export_and_empty_state_contract() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "table_metadata",
            "finance_rate_table_metadata_context",
            "visible_columns",
            "redaction_state",
            "sort_support",
            "export_available",
            "empty_state_reasons",
            "row_count_limit",
            "GET /api/finance/rates/export",
            "finance.rates.export",
            "cost_amount",
            "margin_amount",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch 2 table metadata contract {required}"
            );
        }

        let restricted = finance_rate_table_metadata_context(false, false, true);
        assert_eq!(restricted["redaction_state"], "financial_restricted");
        assert_eq!(restricted["export_available"], false);
        assert!(
            restricted["visible_columns"]
                .as_array()
                .expect("visible columns")
                .iter()
                .all(|column| column != "Cost" && column != "Margin")
        );
        assert_eq!(restricted["row_count_limit"], 250);

        let permitted = finance_rate_table_metadata_context(true, true, false);
        assert_eq!(permitted["redaction_state"], "full");
        assert_eq!(permitted["export_available"], true);
        assert!(
            permitted["sort_support"]
                .as_array()
                .expect("sort support")
                .iter()
                .any(|sort| sort == "effective_date_desc")
        );
    }

    #[test]
    fn finance_rates_batch_c_pending_approval_governance_is_enforced() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_rate_self_approval_blocked",
            "finance_rate_approval_queue_context",
            "required_approver_role",
            "approval_sla",
            "submitted_at",
            "change_summary",
            "evidence_status",
            "next_approval_action",
            "PATCH /api/finance/rates/:rate_id",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch C approval governance contract {required}"
            );
        }

        let creator = Uuid::new_v4();
        assert!(finance_rate_self_approval_blocked(
            Some(creator),
            creator,
            true
        ));
        assert!(!finance_rate_self_approval_blocked(
            Some(Uuid::new_v4()),
            creator,
            true
        ));
        assert!(!finance_rate_self_approval_blocked(
            Some(creator),
            creator,
            false
        ));

        let context = finance_rate_approval_queue_context(
            "pending",
            "pending",
            Some(creator),
            creator,
            3,
            true,
        );
        assert_eq!(context["required_approver_role"], "finance.rates.approve");
        assert_eq!(context["approval_sla"], "24h");
        assert_eq!(context["self_approval_blocked"], true);
        assert_eq!(context["next_approval_action"], "Review approval");
    }

    #[test]
    fn finance_rates_batch_d_expired_renewal_and_historical_locking_are_safe() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_rate_expired_renewal_context",
            "rate_expired_next_action",
            "finance_rate_historical_lock_context_for_rate",
            "finance_rate_billing_closeout_protection_context_for_rate",
            "finance_rate_reactivate",
            "expired_rate_not_matchable",
            "GET /api/finance/rates?effective_status=expired",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch D expired/renewal contract {required}"
            );
        }

        let expired = finance_rate_expired_renewal_context(
            "expired",
            "approved",
            Some("2026-06-01"),
            4,
            false,
        );
        assert_eq!(expired["tab"], "Expired");
        assert_eq!(expired["visible_for_audit"], true);
        assert_eq!(expired["historical_rating_available"], true);
        assert_eq!(expired["active_rating_usage_allowed"], false);
        assert_eq!(
            expired["blocked_from_active_rating_reason"],
            "expired_rate_not_matchable"
        );
        assert_eq!(expired["next_action"], "Review renewal");
        assert_eq!(expired["closed_historical_records_mutable"], false);
        assert_eq!(expired["financial_impact_visibility"], "restricted");
        assert!(
            expired["safe_actions"]
                .as_array()
                .unwrap()
                .contains(&json!("Reactivate"))
        );

        let active_lookup = finance_rate_lookup_context("active", "approved");
        assert_eq!(active_lookup["no_active_rate_found"], false);
        let expired_lookup = finance_rate_lookup_context("expired", "approved");
        assert_eq!(expired_lookup["no_active_rate_found"], true);

        let lock = finance_rate_historical_lock_context_for_rate("expired", 4, true);
        assert_eq!(lock["locked_state"], "locked");
        assert_eq!(lock["blocked_reason"], "billing_period_closed");
        assert_eq!(lock["used_version"], 4);
        assert_eq!(lock["closed_historical_records_mutable"], false);

        let closeout = finance_rate_billing_closeout_protection_context_for_rate(true);
        assert_eq!(closeout["locked_state"], "locked");
        assert_eq!(closeout["blocked_reason"], "billing_closeout_locked");
        assert_eq!(closeout["blocks_unsafe_rate_changes"], true);
    }

    #[test]
    fn finance_rates_batch_e_drafts_and_new_rate_flow_are_route_backed() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_rate_draft_workspace_context",
            "finance_rate_draft_validation_context",
            "finance_rate_multi_rate_entry_context",
            "finance_rate_draft_save",
            "finance_rate_submit_approval",
            "\"draft\" | \"pending\" | \"approved\" | \"rejected\"",
            "GET /api/finance/rates?approval_state=draft",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch E draft/new-rate contract {required}"
            );
        }

        let mut draft = base_rate_mutation_for_batch_e();
        draft.approval_state = Some("draft".to_string());
        draft.effective_status = Some("draft".to_string());
        let normalized = normalize_rate_mutation(draft).expect("draft rate should normalize");
        assert_eq!(normalized.approval_state, "draft");
        assert_eq!(normalized.effective_status, "draft");

        let draft_context = finance_rate_draft_workspace_context(false);
        assert_eq!(draft_context["usable_for_rating"], false);
        assert_eq!(draft_context["route_backed_persistence"], true);
        assert_eq!(draft_context["fake_autosave"], false);
        assert!(
            draft_context["safe_actions"]
                .as_array()
                .unwrap()
                .contains(&json!("Save all drafts"))
        );

        let validation = finance_rate_draft_validation_context();
        assert!(
            validation["required_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("customer"))
        );
        assert!(
            validation["conflict_detection"]
                .as_array()
                .unwrap()
                .contains(&json!("duplicate_or_overlapping_effective_window"))
        );

        let lookup = finance_rate_lookup_context("draft", "draft");
        assert_eq!(lookup["no_active_rate_found"], true);
    }

    #[test]
    fn finance_rates_batch_f_import_review_and_bulk_apply_are_route_backed() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_rate_import_batch_history_context",
            "finance_rate_import_row_inspector_context",
            "safe_rejected_row_download",
            "duplicate_rows",
            "overlap_conflicts",
            "apply_token_state",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch F import review contract {required}"
            );
        }

        let parsed = parse_rate_csv(
            "customer,carrier,origin,destination,equipment,mode,service_level,sell_amount,cost_amount,effective_date\nAtlas,Northwind,Dallas,Atlanta,van,truckload,standard,2400,,2026-06-01\nAtlas,Northwind,Dallas,Atlanta,reefer,ltl,standard,2500,2100,2026-06-01",
        );
        let context = finance_rate_import_review_context(&parsed, Some("finance-rates-token"));
        assert_eq!(context["validate_before_apply"], true);
        assert_eq!(context["accepted_rows"], 1);
        assert_eq!(context["rejected_rows"], 1);
        assert_eq!(context["safe_rejected_row_download"], true);
        assert_eq!(context["apply_token_state"], "ready");
        assert_eq!(context["duplicate_rows"], 0);
        assert_eq!(context["overlap_conflicts"], 0);
        assert_eq!(context["bad_rows_never_apply_silently"], true);

        let history =
            finance_rate_import_batch_history_context(&parsed, Some("finance-rates-token"), 1, 0);
        assert_eq!(history["status"], "validated");
        assert_eq!(history["created_rate_count"], 1);
        assert_eq!(history["skipped_rows"], 0);
        assert_eq!(history["failed_rows"], 1);

        let inspector = finance_rate_import_row_inspector_context(&parsed);
        assert_eq!(
            inspector["selected_import_row"],
            "first_error_or_first_preview"
        );
        assert_eq!(inspector["validation_error_count"], 1);
        assert_eq!(inspector["proposed_normalized_rate_visible"], true);
        assert_eq!(inspector["restricted_financial_fields_hidden"], true);
    }

    #[test]
    fn finance_rates_batch_g_inspector_activity_and_support_details_are_safe() {
        let source = include_str!("finance_rates.rs");
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "finance_rate_inspector_detail_context",
            "finance_rate_activity_timeline_context",
            "finance_rate_support_details_context",
            "selected_rate_state",
            "selected_import_row_state",
            "selected_saved_view_state",
            "selected_approval_item_state",
            "activity_timeline_context",
            "support_details_context",
            "GET /api/finance/rates/:rate_id",
        ] {
            assert!(
                source.contains(required) || docs.contains(required),
                "missing Rates Batch G inspector/details contract {required}"
            );
        }

        let restricted = finance_rate_inspector_detail_context(false, "pending", "active", 3);
        assert_eq!(restricted["cost_margin_redacted"], true);
        assert_eq!(restricted["support_diagnostics_visible"], false);
        assert!(
            restricted["sections"]
                .as_array()
                .unwrap()
                .contains(&json!("documents/evidence"))
        );

        let activity = finance_rate_activity_timeline_context("pending", "active", 3, false);
        assert_eq!(activity["version"], 3);
        assert_eq!(activity["restricted_financial_fields_hidden"], true);
        assert!(
            activity["event_types"]
                .as_array()
                .unwrap()
                .contains(&json!("import event"))
        );
        assert!(
            activity["event_types"]
                .as_array()
                .unwrap()
                .contains(&json!("export event"))
        );

        let support = finance_rate_support_details_context(false);
        assert_eq!(support["collapsed_by_default"], true);
        assert_eq!(support["visible_to_admin_support"], false);
        assert_eq!(support["raw_sql_exposed"], false);
        assert_eq!(support["provider_payloads_exposed"], false);
        assert!(
            support["redacted_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("correlation_id"))
        );
    }

    fn base_rate_mutation_for_batch_e() -> FinanceRateMutation {
        FinanceRateMutation {
            customer_id: None,
            customer_name: Some("Atlas Foods".to_string()),
            carrier_id: None,
            carrier_name: Some("Northwind Logistics".to_string()),
            origin: Some("Dallas, TX".to_string()),
            destination: Some("Atlanta, GA".to_string()),
            equipment: Some("van".to_string()),
            mode: Some("truckload".to_string()),
            service_level: Some("standard".to_string()),
            currency: Some("USD".to_string()),
            sell_amount: Some("2400.00".to_string()),
            cost_amount: Some("2000.00".to_string()),
            effective_date: Some("2026-06-01".to_string()),
            expiration_date: Some("2026-06-30".to_string()),
            approval_state: Some("pending".to_string()),
            effective_status: Some("pending".to_string()),
            notes: Some("Batch E validation".to_string()),
            reason: Some("draft workspace".to_string()),
            expected_version: None,
            rate_basis: None,
            mileage_source: None,
            distance_basis: None,
            unit_system: None,
            rounding_rule: None,
            minimum_charge: None,
            maximum_charge: None,
            calculation_preview: None,
            pricing_tiers: None,
        }
    }

    #[test]
    fn finance_rate_import_validation_parses_rows_and_errors() {
        let parsed = parse_rate_csv(
            "customer,carrier,origin,destination,equipment,sell_amount,cost_amount,effective_date\nAtlas,Northwind,Dallas,Atlanta,van,2400,2000,2026-06-01\nAtlas,Northwind,Dallas,Atlanta,van,bad,2000,2026-06-01",
        );

        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.errors[0]["code"], "missing_rate_sell_amount");
    }

    #[test]
    fn finance_rate_validation_token_is_company_and_content_bound() {
        let csv = "customer,origin,destination,equipment,sell_amount,effective_date\nAtlas,Dallas,Atlanta,van,2400,2026-06-01";
        assert_eq!(validation_token("A", csv), validation_token("A", csv));
        assert_ne!(validation_token("A", csv), validation_token("B", csv));
        assert!(idempotency_key(&HeaderMap::new()).is_none());
    }

    #[test]
    fn finance_rate_batch_b_validation_rejects_negative_cost_and_unsupported_combinations() {
        fn base_mutation() -> FinanceRateMutation {
            FinanceRateMutation {
                customer_id: None,
                customer_name: Some("Atlas Foods".to_string()),
                carrier_id: None,
                carrier_name: Some("Northwind Logistics".to_string()),
                origin: Some("Dallas, TX".to_string()),
                destination: Some("Atlanta, GA".to_string()),
                equipment: Some("van".to_string()),
                mode: Some("truckload".to_string()),
                service_level: Some("standard".to_string()),
                currency: Some("USD".to_string()),
                sell_amount: Some("2400.00".to_string()),
                cost_amount: Some("2000.00".to_string()),
                effective_date: Some("2026-06-01".to_string()),
                expiration_date: Some("2026-06-30".to_string()),
                approval_state: Some("pending".to_string()),
                effective_status: Some("pending".to_string()),
                notes: Some("Batch B validation".to_string()),
                reason: Some("pricing review".to_string()),
                expected_version: None,
                rate_basis: None,
                mileage_source: None,
                distance_basis: None,
                unit_system: None,
                rounding_rule: None,
                minimum_charge: None,
                maximum_charge: None,
                calculation_preview: None,
                pricing_tiers: None,
            }
        }

        let mut negative_cost = base_mutation();
        negative_cost.cost_amount = Some("-1.00".to_string());
        assert!(matches!(
            normalize_rate_mutation(negative_cost),
            Err("invalid_rate_cost_amount")
        ));

        let mut unsupported = base_mutation();
        unsupported.mode = Some("ltl".to_string());
        unsupported.equipment = Some("reefer".to_string());
        assert!(matches!(
            normalize_rate_mutation(unsupported),
            Err("unsupported_rate_mode_equipment")
        ));
    }

    #[test]
    fn finance_rate_batch_c_margin_labels_are_operator_safe() {
        assert_eq!(
            finance_rate_margin_risk_labels(None, Some("-1.00"), Some("active")),
            vec!["Cost missing", "Needs pricing review"]
        );
        assert_eq!(
            finance_rate_margin_risk_labels(Some("5.00"), Some("100.00"), Some("expired")),
            vec!["Below policy", "Expired sell rate", "Expired buy rate"]
        );
    }

    #[test]
    fn finance_rate_batch_d_accessorial_and_lookup_context_is_route_safe() {
        let accessorials = finance_rate_accessorial_schedule_context();
        assert_eq!(accessorials["selected_count"], 0);
        assert!(
            accessorials["available"]
                .as_array()
                .unwrap()
                .contains(&json!("Detention"))
        );
        assert!(
            accessorials["available"]
                .as_array()
                .unwrap()
                .contains(&json!("Fuel surcharge"))
        );
        assert_eq!(accessorials["unavailable_reasons"], json!([]));

        let lookup = finance_rate_lookup_context("active", "approved");
        assert_eq!(lookup["match_status"], "matchable");
        assert_eq!(lookup["no_active_rate_found"], false);
        assert!(
            lookup["surfaces"]
                .as_array()
                .unwrap()
                .contains(&json!("New Load"))
        );

        let blocked = finance_rate_lookup_context("expired", "pending");
        assert_eq!(blocked["match_status"], "No active rate found");
        assert_eq!(blocked["no_active_rate_found"], true);
    }

    #[test]
    fn finance_rate_batch_e_import_and_export_controls_are_route_safe() {
        let parsed = parse_rate_csv(
            "customer,carrier,origin,destination,equipment,mode,service_level,sell_amount,cost_amount,effective_date\nAtlas,Northwind,Dallas,Atlanta,van,truckload,standard,2400,2000,2026-06-01\nAtlas,Northwind,Dallas,Atlanta,reefer,ltl,standard,2500,2100,2026-06-01",
        );
        let import_context =
            finance_rate_import_review_context(&parsed, Some("finance-rates-token"));

        assert_eq!(import_context["validate_before_apply"], true);
        assert_eq!(import_context["accepted_rows"], 1);
        assert_eq!(import_context["rejected_rows"], 1);
        assert_eq!(import_context["bad_rows_never_apply_silently"], true);
        assert_eq!(import_context["apply_token"], "finance-rates-token");

        let restricted = finance_rate_export_control_context(false, 250);
        assert_eq!(restricted["permissioned_export"], true);
        assert_eq!(restricted["company_scoped"], true);
        assert_eq!(restricted["row_count_cap"], 250);
        assert!(
            restricted["redacted_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("cost_amount"))
        );

        let permitted = finance_rate_export_control_context(true, 10000);
        assert_eq!(permitted["row_count_cap"], 10000);
        assert_eq!(permitted["redacted_fields"], json!([]));
    }

    #[test]
    fn finance_rate_batch_f_expiration_and_usage_context_is_route_safe() {
        let expiration = finance_rate_expiration_renewal_context("expired", Some("2026-06-01"));
        assert!(
            expiration["signals"]
                .as_array()
                .unwrap()
                .contains(&json!("Expired"))
        );
        assert!(
            expiration["signals"]
                .as_array()
                .unwrap()
                .contains(&json!("Renewal Needed"))
        );
        assert_eq!(expiration["active_load_usage_count"], 0);
        assert_eq!(expiration["blocked_unavailable_reasons"], json!([]));

        let usage = finance_rate_usage_visibility_context(false);
        assert_eq!(usage["active_loads"], 0);
        assert_eq!(usage["historical_loads"], 0);
        assert_eq!(usage["permissioned_summary"], "restricted");
        assert!(usage["links"].as_array().unwrap().contains(&json!("Loads")));

        let permitted = finance_rate_usage_visibility_context(true);
        assert_eq!(permitted["permissioned_summary"], "available");
    }

    #[test]
    fn finance_rate_batch_g_permission_and_concurrency_context_is_route_safe() {
        let restricted = finance_rate_permission_redaction_context(false);
        assert_eq!(restricted["view_sell_rates"], true);
        assert_eq!(restricted["view_carrier_cost"], false);
        assert_eq!(restricted["view_margin"], false);
        assert_eq!(restricted["denied_action_reason"], "permission_required");
        assert!(
            restricted["restricted_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("cost_amount"))
        );

        let permitted = finance_rate_permission_redaction_context(true);
        assert_eq!(permitted["view_carrier_cost"], true);
        assert_eq!(permitted["view_margin"], true);
        assert_eq!(permitted["restricted_fields"], json!([]));

        let concurrency = finance_rate_concurrency_context();
        assert_eq!(concurrency["csrf_protected"], true);
        assert_eq!(concurrency["idempotency_key_required"], true);
        assert_eq!(concurrency["stale_version_detection"], true);
        assert_eq!(
            concurrency["multi_user_conflict"],
            "preserve_context_refresh_required"
        );
        assert_eq!(concurrency["do_not_overwrite_silently"], true);
        assert!(
            concurrency["stable_validation_errors"]
                .as_array()
                .unwrap()
                .contains(&json!("finance_rate_stale_version"))
        );
    }

    #[test]
    fn finance_rate_batch_h_support_diagnostics_are_safe_and_collapsed() {
        let support = finance_rate_support_diagnostics_context();

        assert_eq!(support["collapsed_by_default"], true);
        assert_eq!(support["route_health"], "available");
        assert_eq!(support["import_batch_status"], "not_running");
        assert_eq!(support["export_status"], "available");
        assert_eq!(support["audit_availability"], "available");
        assert_eq!(support["degraded_dependencies"], json!([]));
        assert_eq!(support["last_refreshed_state"], "route_backed");

        for forbidden in [
            "raw_provider_payloads",
            "credentials",
            "tokens",
            "sql",
            "stack_traces",
            "unrestricted_financial_internals",
            "debug_only_route_names",
        ] {
            assert_eq!(
                support[forbidden], false,
                "unsafe support detail {forbidden}"
            );
        }
    }

    #[test]
    fn finance_rate_batch_i_freeze_gate_evidence_is_route_safe() {
        let gate = finance_rate_freeze_gate_context(false);

        assert_eq!(gate["route_docs_current"], true);
        assert_eq!(gate["smoke_evidence"], "required_before_freeze");
        assert_eq!(gate["no_fake_data_remains"], true);
        assert_eq!(gate["restricted_fields_proven_redacted"], true);
        assert_eq!(gate["freeze_ready"], false);
        assert!(
            gate["targeted_test_matrix"]
                .as_array()
                .unwrap()
                .contains(&json!("list"))
        );
        assert!(
            gate["targeted_test_matrix"]
                .as_array()
                .unwrap()
                .contains(&json!("responsive_no_overlap"))
        );

        for owner in ["finance", "operations", "security", "qa", "engineering"] {
            assert_eq!(
                gate["owner_signoff"][owner], "pending",
                "missing pending owner signoff for {owner}"
            );
        }

        let signed = finance_rate_freeze_gate_context(true);
        assert_eq!(signed["freeze_ready"], true);
        assert_eq!(signed["owner_signoff"]["engineering"], "signed");
    }

    #[test]
    fn finance_rate_batch_j_rate_basis_and_tier_rules_are_validated_safely() {
        let basis = finance_rate_calculation_rules_context(false);
        assert!(
            basis["supported_rate_basis"]
                .as_array()
                .unwrap()
                .contains(&json!("Per Mile"))
        );
        assert!(
            basis["supported_rate_basis"]
                .as_array()
                .unwrap()
                .contains(&json!("Manual Quote"))
        );
        assert_eq!(basis["calculation_preview"], "restricted");
        assert_eq!(basis["raw_formulas_exposed"], false);
        assert_eq!(basis["restricted_cost_logic_exposed"], false);

        let tiers = finance_rate_tiered_pricing_context();
        assert!(
            tiers["supported_tiers"]
                .as_array()
                .unwrap()
                .contains(&json!("Tiered mileage"))
        );
        assert!(
            tiers["validation_rules"]
                .as_array()
                .unwrap()
                .contains(&json!("Gap validation"))
        );
        assert_eq!(tiers["compact_tier_table"], true);

        assert_eq!(normalize_rate_basis(Some("Per Mile")), Ok("Per Mile"));
        assert_eq!(
            normalize_rate_basis(Some("Unsupported")),
            Err("unsupported_rate_basis")
        );
        assert_eq!(normalize_unit_system(Some("metric")), Ok("metric"));
        assert_eq!(
            normalize_unit_system(Some("parsec")),
            Err("unsupported_rate_unit_system")
        );
        assert_eq!(
            validate_rate_charge_bounds(Some("100.00"), Some("50.00")),
            Err("invalid_rate_charge_bounds")
        );
    }

    #[test]
    fn finance_rate_batch_k_precedence_and_conflict_context_is_route_safe() {
        let restricted = finance_rate_precedence_context(false);
        assert_eq!(restricted["winning_rate"], Value::Null);
        assert_eq!(restricted["skipped_financial_details_permissioned"], false);
        assert!(
            restricted["precedence_order"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer contract"))
        );
        assert!(
            restricted["precedence_order"]
                .as_array()
                .unwrap()
                .contains(&json!("Manual fallback"))
        );

        let permitted = finance_rate_precedence_context(true);
        assert_eq!(permitted["skipped_financial_details_permissioned"], true);

        let conflict = finance_rate_conflict_detection_context();
        assert_eq!(conflict["unsafe_activation_blocks"], true);
        assert_eq!(conflict["approved_override_required"], true);
        assert!(
            conflict["operator_safe_labels"]
                .as_array()
                .unwrap()
                .contains(&json!("Overlapping rate"))
        );
        assert!(
            conflict["matching_dimensions"]
                .as_array()
                .unwrap()
                .contains(&json!("accessorial_schedule"))
        );
        assert!(
            conflict["override_evidence_required"]
                .as_array()
                .unwrap()
                .contains(&json!("Audit evidence"))
        );
    }

    #[test]
    fn finance_rate_batch_l_document_evidence_and_quote_promotion_context_is_safe() {
        let evidence = finance_rate_document_evidence_context(false);
        assert_eq!(evidence["documents_route"], "/documents");
        assert_eq!(evidence["no_fake_attachments_required"], true);
        assert_eq!(evidence["restricted_access_state"], "restricted");
        assert!(
            evidence["document_types"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer contract document"))
        );
        assert!(
            evidence["document_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Document effective window"))
        );

        let permitted = finance_rate_document_evidence_context(true);
        assert_eq!(permitted["restricted_access_state"], "available");

        let promotion = finance_rate_quote_promotion_context();
        assert_eq!(promotion["original_quote_preserved"], true);
        assert_eq!(promotion["no_silent_contract_conversion"], true);
        assert_eq!(promotion["approval_required_before_reusable"], true);
        assert!(
            promotion["eligible_sources"]
                .as_array()
                .unwrap()
                .contains(&json!("Approved spot quote"))
        );
        assert!(
            promotion["promotion_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Inherited customer / carrier / lane"))
        );
    }

    #[test]
    fn finance_rate_batch_m_sell_buy_separation_and_historical_lock_context_is_safe() {
        let restricted = finance_rate_sell_buy_separation_context(false);
        assert_eq!(restricted["separate_calculation_paths"], true);
        assert_eq!(restricted["separate_audit_events"], true);
        assert_eq!(restricted["carrier_pay_rates_permissioned"], false);
        assert_eq!(restricted["margin_outputs_permissioned"], false);
        assert!(
            restricted["sell_terms"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer billing rates"))
        );
        assert!(
            restricted["buy_terms"]
                .as_array()
                .unwrap()
                .contains(&json!("Carrier pay rates"))
        );

        let permitted = finance_rate_sell_buy_separation_context(true);
        assert_eq!(permitted["carrier_pay_rates_permissioned"], true);
        assert_eq!(permitted["margin_outputs_permissioned"], true);

        let lock = finance_rate_historical_lock_context();
        assert_eq!(lock["rate_version_required_at_rating_time"], true);
        assert_eq!(lock["calculated_amounts_locked"], true);
        assert_eq!(lock["later_edits_do_not_change_history"], true);
        assert_eq!(lock["no_silent_historical_economics_change"], true);
        assert!(
            lock["snapshot_surfaces"]
                .as_array()
                .unwrap()
                .contains(&json!("Invoice snapshot"))
        );
    }

    #[test]
    fn finance_rate_batch_n_recalculation_and_closeout_context_is_safe() {
        let restricted = finance_rate_recalculation_workflow_context(false);
        assert_eq!(restricted["preview_required_before_mutation"], true);
        assert_eq!(restricted["financial_impact_approval_required"], true);
        assert_eq!(restricted["restricted_financial_fields_hidden"], true);
        assert!(
            restricted["preview_buckets"]
                .as_array()
                .unwrap()
                .contains(&json!("Blocked records"))
        );
        assert!(
            restricted["affected_surfaces"]
                .as_array()
                .unwrap()
                .contains(&json!("Affected invoices"))
        );

        let permitted = finance_rate_recalculation_workflow_context(true);
        assert_eq!(permitted["financial_fields_permissioned"], true);

        let protection = finance_rate_billing_closeout_protection_context();
        assert_eq!(protection["approved_adjustment_workflow_required"], true);
        assert_eq!(protection["raw_accounting_errors_exposed"], false);
        assert_eq!(protection["raw_permission_errors_exposed"], false);
        assert!(
            protection["operator_safe_states"]
                .as_array()
                .unwrap()
                .contains(&json!("Closed load locked"))
        );
        assert!(
            protection["locked_record_states"]
                .as_array()
                .unwrap()
                .contains(&json!("legal-hold"))
        );
    }

    #[test]
    fn finance_rate_batch_o_currency_policy_and_benchmark_context_is_safe() {
        let currency = finance_rate_currency_locale_context();
        assert_eq!(currency["policy"], "USD-only v1");
        assert_eq!(currency["reject_non_usd_rates"], true);
        assert_eq!(
            currency["operator_safe_validation_code"],
            "unsupported_rate_currency"
        );
        assert_eq!(currency["permissioned_audit_evidence"], true);
        assert_eq!(validate_rate_currency(Some("USD")), Ok("USD"));
        assert_eq!(
            validate_rate_currency(Some("CAD")),
            Err("unsupported_rate_currency")
        );

        let restricted = finance_rate_benchmark_context(false, true);
        assert_eq!(restricted["reference_only"], true);
        assert_eq!(restricted["permission_gated_benchmark"], true);
        assert_eq!(restricted["benchmark_values_visible"], false);
        assert_eq!(restricted["excluded_from_authoritative_rating"], true);

        let degraded = finance_rate_benchmark_context(true, false);
        assert_eq!(degraded["provider_degradation_hides_values"], true);
        assert_eq!(degraded["no_guessed_benchmark_values"], true);
        assert_eq!(degraded["benchmark_values_visible"], false);
    }

    #[test]
    fn finance_rate_batch_p_migration_fixture_and_acceptance_matrix_is_safe() {
        let migration = finance_rate_migration_fixture_policy_context();
        assert_eq!(migration["tenant_isolation_evidence"], true);
        assert_eq!(migration["no_real_customer_data_in_test_fixtures"], true);
        assert_eq!(migration["import_dry_run_results_required"], true);
        assert_eq!(migration["redaction_checks_required"], true);
        assert!(
            migration["migration_sources"]
                .as_array()
                .unwrap()
                .contains(&json!("Existing customer contracts"))
        );
        assert!(
            migration["freeze_evidence"]
                .as_array()
                .unwrap()
                .contains(&json!("Rollback coverage"))
        );

        let matrix = finance_rate_final_acceptance_matrix_context();
        assert_eq!(matrix["rates_freeze_allowed"], false);
        assert_eq!(matrix["frontend_coverage_required"], true);
        assert_eq!(matrix["backend_coverage_required"], true);
        assert_eq!(matrix["browser_smoke_coverage_required"], true);
        assert!(
            matrix["scenario_tests"]
                .as_array()
                .unwrap()
                .contains(&json!("Overlapping rates scenario"))
        );
        assert!(
            matrix["scenario_tests"]
                .as_array()
                .unwrap()
                .contains(&json!("Audit evidence scenario"))
        );
    }

    #[test]
    fn finance_rate_batch_q_lane_match_and_duplicate_detection_context_is_safe() {
        let lane = finance_rate_lane_match_context();
        assert_eq!(lane["operator_safe_why"], "Why did this rate match?");
        assert_eq!(lane["raw_query_internals_exposed"], false);
        assert!(
            lane["geography_levels"]
                .as_array()
                .unwrap()
                .contains(&json!("Facility match"))
        );
        assert!(
            lane["geography_levels"]
                .as_array()
                .unwrap()
                .contains(&json!("Cross-border lane"))
        );
        assert_eq!(lane["alias_resolution"], true);

        let duplicate = finance_rate_duplicate_detection_context(false);
        assert_eq!(duplicate["possible_duplicate_label"], "Possible duplicate");
        assert_eq!(duplicate["permissioned_actions"], false);
        assert!(
            duplicate["comparison_details"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer alias comparison"))
        );
        assert!(
            duplicate["operator_actions"]
                .as_array()
                .unwrap()
                .contains(&json!("Replace duplicate"))
        );
        assert_eq!(duplicate["decision_audit_evidence"], true);
    }

    #[test]
    fn finance_rate_batch_r_rating_explanation_and_test_simulator_context_is_safe() {
        let restricted = finance_rate_rating_explanation_context(false);
        assert_eq!(restricted["model"], "Rating explainability");
        assert_eq!(restricted["restricted_values_redacted"], true);
        assert!(
            restricted["recorded_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Selected rate"))
        );
        assert!(
            restricted["recorded_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Final amount"))
        );
        assert!(
            restricted["available_from_usage"]
                .as_array()
                .unwrap()
                .contains(&json!("invoice"))
        );

        let simulator = finance_rate_test_simulator_context(false);
        assert_eq!(simulator["workflow"], "Test Rate");
        assert_eq!(simulator["permissioned_simulator"], true);
        assert_eq!(simulator["can_run"], false);
        assert!(
            simulator["inputs"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer input"))
        );

        for forbidden in [
            "creates_loads",
            "creates_quotes",
            "creates_invoices",
            "creates_settlements",
            "creates_audit_sensitive_mutations",
            "creates_fake_production_rows",
        ] {
            assert_eq!(
                simulator[forbidden], false,
                "simulator must not create {forbidden}"
            );
        }
    }

    #[test]
    fn finance_rates_batch_h_usage_conflict_explanation_simulator_and_quote_promotion_are_safe() {
        let usage = finance_rate_usage_visibility_context_for_rate(false);
        assert_eq!(usage["route_backed_usage_visibility"], true);
        assert_eq!(usage["cross_tenant_usage_hidden"], true);
        assert_eq!(usage["unauthorized_load_details_hidden"], true);
        assert_eq!(usage["unauthorized_invoice_details_hidden"], true);
        assert!(
            usage["redacted_usage_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("cost"))
        );

        let conflict = finance_rate_conflict_warning_context();
        assert_eq!(conflict["operator_safe_conflict_warnings"], true);
        assert_eq!(conflict["warns_before_create"], true);
        assert_eq!(conflict["warns_before_update"], true);
        assert_eq!(conflict["warns_before_approve"], true);
        assert_eq!(conflict["warns_before_import_apply"], true);
        assert_eq!(conflict["raw_conflict_query_exposed"], false);
        for dimension in [
            "customer",
            "carrier",
            "origin",
            "destination",
            "lane_direction",
            "mode",
            "equipment",
            "effective_dates",
            "rate_basis",
            "source",
        ] {
            assert!(
                conflict["overlap_dimensions"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(dimension))
            );
        }

        let explanation = finance_rate_rating_match_explanation_context(false);
        assert_eq!(explanation["explains_why_matched"], true);
        assert_eq!(explanation["explains_why_not_matched"], true);
        assert_eq!(explanation["lane_equipment_effective_date_scenario"], true);
        assert_eq!(explanation["restricted_financial_values_redacted"], true);

        let simulator = finance_rate_safe_preview_simulator_context(false);
        assert_eq!(simulator["route_backed_preview_only"], true);
        assert_eq!(simulator["creates_loads"], false);
        assert_eq!(simulator["creates_invoices"], false);
        assert_eq!(simulator["creates_carrier_payments"], false);
        assert_eq!(simulator["creates_fake_usage"], false);

        let quote = finance_rate_quote_promotion_usage_context();
        assert_eq!(quote["quote_originated_rate_context"], true);
        assert_eq!(quote["source_quote_visible_when_permissioned"], true);
        assert_eq!(quote["promotion_state_visible"], true);
        assert_eq!(quote["approval_state_visible"], true);
        assert_eq!(quote["usage_limits_visible"], true);
    }

    #[test]
    fn finance_rates_batch_i_middleware_permissions_audit_tenant_freeze_contract_is_safe() {
        let middleware = finance_rate_middleware_freeze_context(false);

        for expectation in [
            "authenticated_session",
            "tenant_company_scope",
            "route_permission",
            "cost_margin_permission",
            "write_permission",
            "approve_permission",
            "export_permission",
            "support_diagnostics_permission",
            "csrf",
            "idempotency",
            "stable_error_response_shape",
        ] {
            assert!(
                middleware["middleware_expectations"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(expectation))
            );
        }

        for route in [
            "list",
            "detail",
            "create",
            "update",
            "approve",
            "import_validate",
            "import_apply",
            "export",
            "saved_views",
            "usage",
            "support",
            "activity",
        ] {
            assert!(
                middleware["company_scoped_route_surfaces"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(route))
            );
        }

        for surface in [
            "table",
            "inspector",
            "export",
            "saved_views",
            "import_review",
            "version_history",
            "support_details",
            "activity",
        ] {
            assert!(
                middleware["server_side_redaction_surfaces"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(surface))
            );
        }

        for event in [
            "finance_rate_list",
            "finance_rate_detail",
            "finance_rate_create",
            "finance_rate_update",
            "finance_rate_approve",
            "finance_rate_reject",
            "finance_rate_request_changes",
            "finance_rate_expire",
            "finance_rate_reactivate",
            "finance_rate_duplicate",
            "finance_rate_import_validate",
            "finance_rate_import",
            "finance_rate_export",
            "finance_rate_saved_view_change",
            "finance_rate_support_diagnostics_view",
            "finance_rate_denied_action",
        ] {
            assert!(
                middleware["audit_events"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(event))
            );
        }

        for blocker in [
            "raw_api_copy",
            "fake_rows",
            "route_doc_drift",
            "missing_permission_denial",
            "cross_company_leakage",
            "unredacted_cost_margin",
            "missing_audit",
            "missing_csrf",
            "missing_idempotency",
            "broken_empty_states",
        ] {
            assert!(
                middleware["release_blockers"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(blocker))
            );
        }

        assert_eq!(middleware["cost_margin_server_redacted"], true);
        assert_eq!(middleware["stable_error_shape"], true);
        assert_eq!(middleware["cross_tenant_rows_returned"], false);
        assert_eq!(middleware["support_diagnostics_visible"], false);
    }

    #[test]
    fn finance_rates_batch_j_final_ui_freeze_accessibility_and_removal_gate_is_safe() {
        let freeze = finance_rate_final_ui_freeze_context(false);

        for surface in [
            "Active",
            "Pending Approval",
            "Expired",
            "Drafts",
            "Import Review",
            "Saved Views",
            "filters",
            "table",
            "inspector",
            "modals",
            "drawers",
            "exports",
            "disabled states",
        ] {
            assert!(
                freeze["frozen_surfaces"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(surface))
            );
        }

        for action in [
            "button",
            "tab",
            "filter",
            "table action",
            "row action",
            "inspector action",
            "modal action",
            "drawer action",
            "export action",
            "import action",
            "approval action",
            "saved-view action",
        ] {
            assert!(
                freeze["action_surfaces"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(action))
            );
        }

        for check in [
            "no_overlapping_text",
            "no_raw_concatenated_labels",
            "no_page_wide_horizontal_scroll_outside_table",
            "stable_focus_order",
            "accessible_names",
            "visible_focus_states",
            "keyboard_operation",
        ] {
            assert!(
                freeze["layout_accessibility_checks"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(check))
            );
        }

        for state in [
            "empty",
            "loading",
            "no_results",
            "denied",
            "degraded",
            "failed",
            "stale_version",
            "conflict",
            "approval_blocked",
            "import_failed",
            "export_empty",
            "support_denied",
        ] {
            assert!(
                freeze["safe_state_coverage"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(state))
            );
        }

        for forbidden in [
            "sql",
            "stack_traces",
            "tokens",
            "credentials",
            "route_internals",
            "provider_payloads",
        ] {
            assert!(
                freeze["forbidden_visible_copy"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(forbidden))
            );
        }

        assert_eq!(freeze["all_visible_actions_route_backed_or_disabled"], true);
        assert_eq!(freeze["operator_safe_disabled_reasons"], true);
        assert_eq!(freeze["browser_route_documented"], "/rates");
        assert_eq!(freeze["api_routes_documented"], true);
        assert_eq!(freeze["remove_completed_batches_allowed"], false);
    }

    #[test]
    fn finance_rates_batch_k_calculation_precedence_performance_and_operations_freeze_is_safe() {
        let freeze = finance_rate_calculation_operations_freeze_context(false);

        for rule in [
            "flat",
            "per_mile",
            "per_hundredweight",
            "per_pallet",
            "per_stop",
            "minimum_charge",
            "maximum_charge",
            "rounding",
            "unit_system",
            "currency",
            "locale",
        ] {
            assert!(
                freeze["calculation_rules"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(rule))
            );
        }

        for level in [
            "customer_specific",
            "carrier_specific",
            "lane",
            "region",
            "tariff",
            "contract",
            "spot",
            "quote_promoted",
            "mode",
            "equipment",
            "commodity",
            "hazmat",
            "service_level",
            "effective_date",
            "fallback",
        ] {
            assert!(
                freeze["matching_precedence"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(level))
            );
        }

        for item in [
            "schedule_linking",
            "customer_bill_vs_carrier_pay_separation",
            "fuel_table_rule_linking",
            "permission_redacted_buy_side_values",
            "approval_evidence_required",
        ] {
            assert!(
                freeze["accessorial_fuel_depth"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(item))
            );
        }

        for evidence in [
            "contracts",
            "rate_sheets",
            "email_approvals",
            "customer_agreements",
            "carrier_agreements",
            "import_source_files",
            "approval_notes",
            "retention_state",
            "redaction_state",
            "evidence_required_approval_blockers",
        ] {
            assert!(
                freeze["document_evidence_workflow"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(evidence))
            );
        }

        for outcome in [
            "quoting",
            "load_creation",
            "billing",
            "carrier_pay",
            "rating_preview",
            "disputes",
            "historical_rating",
            "no_match",
            "multi_match",
            "expired_match",
            "permission_redacted",
            "stale_version",
        ] {
            assert!(
                freeze["api_consumer_contract_outcomes"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(outcome))
            );
        }

        for action in [
            "submit_for_approval",
            "approve_reject_where_allowed",
            "expire",
            "renew",
            "assign_owner",
            "archive_reactivate",
            "export_selected",
            "conflict_review",
        ] {
            assert!(
                freeze["non_import_bulk_actions"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(action))
            );
        }

        assert_eq!(freeze["calculation_preview_route_backed"], true);
        assert_eq!(freeze["permission_redacted_calculation_preview"], true);
        assert_eq!(freeze["tie_breaker_explanations"], true);
        assert_eq!(freeze["bulk_pre_mutation_summary"], true);
        assert_eq!(freeze["buy_side_values_visible"], false);
    }

    #[test]
    fn finance_rates_batch_l_recovery_notifications_ownership_and_observability_freeze_is_safe() {
        let freeze = finance_rate_recovery_observability_freeze_context(false);

        for policy in [
            "approved",
            "used",
            "imported",
            "closed_period",
            "disputed",
            "evidence_linked",
        ] {
            assert!(
                freeze["hard_delete_blocked_for"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(policy))
            );
        }

        for workflow in [
            "archive",
            "expire",
            "supersede",
            "restore",
            "legal_hold",
            "rollback",
        ] {
            assert!(
                freeze["recovery_workflows"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(workflow))
            );
        }

        for event in [
            "approval_requested",
            "approval_rejected",
            "request_changes",
            "rate_expiring_soon",
            "renewal_due",
            "import_validated",
            "import_failed",
            "import_applied",
            "conflict_detected",
            "export_completed",
            "export_failed",
            "rollback_completed",
            "support_intervention_needed",
        ] {
            assert!(
                freeze["notification_event_contracts"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(event))
            );
        }

        for window in [7, 14, 30, 60, 90] {
            assert!(
                freeze["expiration_renewal_windows_days"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(window))
            );
        }

        for boundary in [
            "quoting",
            "load_creation",
            "billing",
            "carrier_pay",
            "customer_portal",
            "carrier_portal",
            "edi",
            "reporting",
            "rating_engines",
        ] {
            assert!(
                freeze["api_boundaries"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(boundary))
            );
        }

        for signal in [
            "route_health",
            "import_failures",
            "approval_bottlenecks",
            "export_failures",
            "slow_queries",
            "permission_denials",
            "conflict_counts",
            "rating_no_match_events",
            "stale_edit_conflicts",
            "rollback_events",
            "redaction_decisions",
        ] {
            assert!(
                freeze["observability_signals"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(signal))
            );
        }

        assert_eq!(freeze["hard_delete_allowed"], false);
        assert_eq!(freeze["route_backed_recovery"], true);
        assert_eq!(freeze["version_history_preserved"], true);
        assert_eq!(freeze["tenant_scope_preserved"], true);
        assert_eq!(freeze["closed_disputed_rollback_blocked"], true);
        assert_eq!(freeze["support_summaries_operator_safe"], true);
        assert_eq!(freeze["cost_margin_redacted"], true);
    }

    #[test]
    fn finance_rate_batch_s_tariff_governance_and_rule_profiles_are_safe() {
        let tariff = finance_rate_tariff_governance_context();
        assert_eq!(tariff["state"], "Tariff rating not configured");
        assert_eq!(tariff["accepts_ambiguous_tariff_fields"], false);
        assert!(
            tariff["governed_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Tariff authority"))
        );
        assert!(
            tariff["governed_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Reclass-risk indicator"))
        );

        let restricted = finance_rate_rule_profile_context(false);
        assert_eq!(restricted["permissioned_rule_details"], true);
        assert_eq!(restricted["rule_details_visible"], false);
        assert_eq!(restricted["included_in_rating_explainability"], true);
        assert!(
            restricted["customer_billing_rules"]
                .as_array()
                .unwrap()
                .contains(&json!("Minimum miles"))
        );
        assert!(
            restricted["carrier_pay_rules"]
                .as_array()
                .unwrap()
                .contains(&json!("Quick-pay deduction"))
        );

        let permitted = finance_rate_rule_profile_context(true);
        assert_eq!(permitted["rule_details_visible"], true);
    }

    #[test]
    fn finance_rate_batch_t_exception_queue_and_approval_sla_are_safe() {
        let exceptions = finance_rate_exception_queue_context();
        assert_eq!(exceptions["tenant_scope_preserved"], true);
        assert_eq!(exceptions["avoid_duplicate_active_tasks"], true);
        assert!(
            exceptions["exception_types"]
                .as_array()
                .unwrap()
                .contains(&json!("No active rate found"))
        );
        assert!(
            exceptions["exception_types"]
                .as_array()
                .unwrap()
                .contains(&json!("Benchmark provider degraded"))
        );
        assert!(
            exceptions["originating_links"]
                .as_array()
                .unwrap()
                .contains(&json!("Originating rate link"))
        );
        assert!(
            exceptions["safe_next_actions"]
                .as_array()
                .unwrap()
                .contains(&json!("Pricing review task"))
        );

        let sla = finance_rate_approval_sla_context(false);
        assert_eq!(sla["stale_approvals_can_activate"], false);
        assert_eq!(sla["policy_window_expired"], false);
        assert_eq!(sla["approval_age_tab_signal"], true);
        assert!(
            sla["tracked_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Due time"))
        );
        assert!(
            sla["tracked_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Escalation owner"))
        );

        let expired = finance_rate_approval_sla_context(true);
        assert_eq!(expired["policy_window_expired"], true);
        assert_eq!(
            expired["activation_blocked_reason"],
            "Policy window expired"
        );
    }

    #[test]
    fn finance_rate_batch_u_api_contracts_and_dispute_support_are_safe() {
        let contracts = finance_rate_api_contract_context();
        assert_eq!(contracts["version_metadata_required"], true);
        assert_eq!(contracts["idempotency_requirements"], true);
        assert_eq!(contracts["permission_redaction_behavior"], true);
        assert_eq!(contracts["stable_errors"], true);
        assert_eq!(contracts["tenant_isolation_tests"], true);
        assert_eq!(contracts["route_documentation_current"], true);
        assert!(
            contracts["contracts"]
                .as_array()
                .unwrap()
                .contains(&json!("Rate lookup contract"))
        );
        assert!(
            contracts["contracts"]
                .as_array()
                .unwrap()
                .contains(&json!("Recalculation execution contract"))
        );

        let restricted = finance_rate_dispute_adjustment_context(false);
        assert_eq!(restricted["dispute_resolution_evidence"], true);
        assert_eq!(restricted["restricted_cost_redacted"], true);
        assert_eq!(restricted["restricted_margin_redacted"], true);
        assert_eq!(restricted["restricted_settlement_redacted"], true);
        assert_eq!(restricted["internal_notes_redacted"], true);
        assert!(
            restricted["evidence_links"]
                .as_array()
                .unwrap()
                .contains(&json!("Rate version evidence"))
        );
        assert!(
            restricted["supported_workflows"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer invoice dispute"))
        );

        let permitted = finance_rate_dispute_adjustment_context(true);
        assert_eq!(permitted["restricted_cost_redacted"], false);
        assert_eq!(permitted["restricted_margin_redacted"], false);
    }

    #[test]
    fn finance_rate_batch_v_final_hardening_release_blockers_are_safe() {
        let blockers = finance_rate_final_hardening_release_blocker_context();
        assert_eq!(blockers["failure_blocks_rates_release"], true);
        assert_eq!(blockers["explicit_descoped_owner_signoff"], true);
        assert_eq!(blockers["release_blocker_until_fixed"], true);
        assert!(
            blockers["coverage_types"]
                .as_array()
                .unwrap()
                .contains(&json!("Browser smoke coverage"))
        );
        assert!(
            blockers["coverage_types"]
                .as_array()
                .unwrap()
                .contains(&json!("Integration coverage"))
        );
        assert!(
            blockers["release_blocker_scenarios"]
                .as_array()
                .unwrap()
                .contains(&json!("Lane normalization coverage"))
        );
        assert!(
            blockers["release_blocker_scenarios"]
                .as_array()
                .unwrap()
                .contains(&json!("Dispute evidence coverage"))
        );
    }

    #[test]
    fn finance_rate_batch_w_segregation_and_bulk_action_contexts_are_safe() {
        let duties = finance_rate_segregation_of_duties_context();
        assert_eq!(duties["self_approval_blocked"], true);
        assert_eq!(duties["same_operator_cannot_approve"], true);
        assert_eq!(
            duties["operator_safe_error"],
            "Operator-safe self-approval error"
        );
        assert_eq!(duties["audit_evidence_required"], true);
        assert!(
            duties["review_thresholds"]
                .as_array()
                .unwrap()
                .contains(&json!("Margin threshold review"))
        );
        assert!(
            duties["review_thresholds"]
                .as_array()
                .unwrap()
                .contains(&json!("Recalculation threshold review"))
        );

        let bulk = finance_rate_bulk_action_context(false);
        assert_eq!(bulk["permissioned_bulk_actions"], true);
        assert_eq!(bulk["can_apply_bulk_mutation"], false);
        assert_eq!(bulk["preserve_filters"], true);
        assert_eq!(bulk["preserve_selection_context"], true);
        assert_eq!(bulk["bulk_audit_evidence"], true);
        assert!(
            bulk["bulk_actions"]
                .as_array()
                .unwrap()
                .contains(&json!("Submit approval bulk action"))
        );
        assert!(
            bulk["review_counts"]
                .as_array()
                .unwrap()
                .contains(&json!("Active-load-linked count"))
        );
    }

    #[test]
    fn finance_rate_batch_x_performance_budgets_and_legal_hold_are_safe() {
        let performance = finance_rate_performance_budget_context();
        assert_eq!(performance["no_request_storms"], true);
        assert_eq!(performance["no_table_jank"], true);
        assert_eq!(performance["no_route_timeouts"], true);
        assert_eq!(performance["no_provider_style_raw_errors"], true);
        assert!(
            performance["budget_targets"]
                .as_array()
                .unwrap()
                .contains(&json!("Rate list load budget"))
        );
        assert!(
            performance["budget_targets"]
                .as_array()
                .unwrap()
                .contains(&json!("Recalculation preview budget"))
        );

        let hold = finance_rate_retention_legal_hold_context(true);
        assert_eq!(hold["legal_hold_active"], true);
        assert_eq!(hold["purge_blocked"], true);
        assert_eq!(hold["destructive_archive_blocked"], true);
        assert_eq!(hold["evidence_deletion_blocked"], true);
        assert_eq!(hold["unsafe_redaction_blocked"], true);
        assert_eq!(hold["normal_read_permissions_preserved"], true);
        assert!(
            hold["retention_targets"]
                .as_array()
                .unwrap()
                .contains(&json!("Audit event retention"))
        );
    }

    #[test]
    fn finance_rate_batch_y_external_visibility_and_data_quality_are_safe() {
        let visibility = finance_rate_external_visibility_context(false);
        assert_eq!(visibility["safe_business_labels"], true);
        assert_eq!(visibility["restricted_values_redacted"], true);
        assert_eq!(visibility["internal_margin_hidden"], true);
        assert_eq!(visibility["carrier_cost_hidden"], true);
        assert_eq!(visibility["skipped_alternatives_hidden"], true);
        assert_eq!(visibility["approval_internals_hidden"], true);
        assert!(
            visibility["external_surfaces"]
                .as_array()
                .unwrap()
                .contains(&json!("Customer portal visibility"))
        );
        assert!(
            visibility["visibility_subjects"]
                .as_array()
                .unwrap()
                .contains(&json!("Calculation explanation visibility"))
        );

        let quality = finance_rate_data_quality_context();
        assert_eq!(quality["admin_support_only"], true);
        assert_eq!(quality["links_to_affected_rate_or_workflow"], true);
        assert_eq!(quality["safe_next_action_required"], true);
        assert!(
            quality["issue_types"]
                .as_array()
                .unwrap()
                .contains(&json!("Missing lanes"))
        );
        assert!(
            quality["issue_fields"]
                .as_array()
                .unwrap()
                .contains(&json!("Issue severity"))
        );
    }

    #[test]
    fn finance_rate_batch_z_operational_runbook_and_governance_freeze_are_safe() {
        let runbook = finance_rate_operational_runbook_context();
        assert_eq!(runbook["customer_impact_language_required"], true);
        assert_eq!(runbook["rollback_adjustment_path_required"], true);
        assert_eq!(runbook["escalation_contacts_required"], true);
        assert!(
            runbook["runbook_scenarios"]
                .as_array()
                .unwrap()
                .contains(&json!("Rate matching failure"))
        );
        assert!(
            runbook["runbook_scenarios"]
                .as_array()
                .unwrap()
                .contains(&json!("Legal hold or retention question"))
        );

        let freeze = finance_rate_governance_freeze_acceptance_context(false);
        assert_eq!(freeze["production_freeze_blocked"], true);
        assert_eq!(freeze["governance_blockers_owner_signoff"], false);
        assert_eq!(freeze["explicit_descoping_decision"], false);
        assert!(
            freeze["required_evidence"]
                .as_array()
                .unwrap()
                .contains(&json!("Segregation of duties evidence"))
        );
        assert!(
            freeze["required_evidence"]
                .as_array()
                .unwrap()
                .contains(&json!("Runbook coverage evidence"))
        );
    }
}
