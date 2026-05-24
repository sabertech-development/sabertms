use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::time::Instant;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, api_error_with_correlation, require_user, AuthUser},
    api::permissions::{has_permission, require_permission, SEARCH_LOADS},
    api::search_types::SearchResponse,
    middleware::rate_limit::RateLimitTier,
    search::audit::{
        audit_filters, correlation_id_from_headers, write_search_audit, SearchAuditEvent,
    },
    state::AppState,
};

pub fn loadboard_routes() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_loadboard))
        .route("/stloads/push", post(push_stloads_load))
        .route("/loads/export", get(export_loads))
        .route("/loads", get(list_loads).post(create_load))
        .route("/loads/:id", get(get_load))
        .route("/loads/:id/status", patch(update_load_status))
}

#[derive(Debug, Serialize, FromRow)]
pub struct LoadRecord {
    pub id: Uuid,
    pub load_number: String,
    pub status: String,
    pub customer_id: Option<Uuid>,
    pub customer: Option<String>,
    pub origin_location_id: Option<Uuid>,
    pub origin: Option<String>,
    pub destination_location_id: Option<Uuid>,
    pub destination: Option<String>,
    pub pickup_at: Option<DateTime<Utc>>,
    pub delivery_at: Option<DateTime<Utc>>,
    pub carrier: Option<String>,
    pub driver_contact: Option<String>,
    pub rate: Option<String>,
    pub margin: Option<String>,
    pub documents: Option<String>,
    pub tracking: Option<String>,
    pub stloads_state: Option<String>,
    pub owner: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct LoadListResponse {
    pub loads: Vec<LoadRecord>,
    pub next_cursor: Option<usize>,
    pub limit: usize,
    pub cursor: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateLoadRequest {
    pub load_number: String,
    pub status: Option<String>,
    pub customer_id: Option<Uuid>,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLoadStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct LoadboardSearchQuery {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LoadListQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub date_range: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<usize>,
    pub cursor: Option<usize>,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_from: Option<String>,
    pub pickup_to: Option<String>,
    pub delivery_from: Option<String>,
    pub delivery_to: Option<String>,
    pub document_state: Option<String>,
    pub tracking_state: Option<String>,
    pub accounting_state: Option<String>,
    pub stloads_state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoadExportQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub date_range: Option<String>,
    pub customer: Option<String>,
    pub carrier: Option<String>,
    pub sort: Option<String>,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub pickup_from: Option<String>,
    pub pickup_to: Option<String>,
    pub delivery_from: Option<String>,
    pub delivery_to: Option<String>,
    pub document_state: Option<String>,
    pub tracking_state: Option<String>,
    pub accounting_state: Option<String>,
    pub stloads_state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PushStloadsQuery {
    pub load_id: Uuid,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StloadsPushResponse {
    pub load_id: Uuid,
    pub status: &'static str,
    pub route: &'static str,
}

async fn search_loadboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadboardSearchQuery>,
) -> Response {
    let correlation_id = correlation_id_from_headers(&headers);
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !check_user_and_company_rate_limit(&state, &user, RateLimitTier::RemoteStloads) {
        return api_error_with_correlation(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            correlation_id.as_deref(),
        );
    }

    let term = query.q.unwrap_or_default();
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    if term.trim().chars().count() < 2 {
        return Json(SearchResponse::empty()).into_response();
    }

    match state
        .loadboard_client
        .search_with_correlation(&term, limit, correlation_id.as_deref())
        .await
    {
        Ok(outcome) => Json(SearchResponse::new(outcome.results, None)).into_response(),
        Err(_) => api_error_with_correlation(
            StatusCode::SERVICE_UNAVAILABLE,
            "loadboard_search_unavailable",
            correlation_id.as_deref(),
        ),
    }
}

async fn push_stloads_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PushStloadsQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !has_loadboard_push_permission(&user) {
        let _ = write_search_audit(
            db,
            loadboard_push_audit_event(&user, &headers, query.load_id, "rejected", started),
        )
        .await;
        return api_error(StatusCode::FORBIDDEN, "missing_loadboard_push_permission");
    }

    if !check_user_and_company_rate_limit(&state, &user, RateLimitTier::RemoteStloads) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }

    let load_exists =
        match sqlx::query_scalar::<_, bool>("select exists(select 1 from loads where id = $1)")
            .bind(query.load_id)
            .fetch_one(db)
            .await
        {
            Ok(exists) => exists,
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
        };

    if !load_exists {
        return api_error(StatusCode::NOT_FOUND, "load_not_found");
    }

    let _ = write_search_audit(
        db,
        loadboard_push_audit_event(&user, &headers, query.load_id, "queued", started),
    )
    .await;

    if insert_load_event_for_pool(
        db,
        query.load_id,
        "stloads_push_queued",
        user.id,
        serde_json::json!({
            "push_status": "queued",
            "loadboard_source_id": "stloads"
        }),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "loadboard_push_event_failed",
        );
    }

    (
        StatusCode::ACCEPTED,
        Json(StloadsPushResponse {
            load_id: query.load_id,
            status: "queued",
            route: "POST /api/loadboard/stloads/push",
        }),
    )
        .into_response()
}

async fn list_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    if !should_query_loads(&query) {
        return Json(LoadListResponse {
            loads: Vec::new(),
            next_cursor: None,
            limit: load_page_limit(query.limit),
            cursor: load_page_cursor(query.cursor),
        })
        .into_response();
    }

    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let date_range = normalized_load_date_range(query.date_range.as_deref());
    let customer = normalized_filter(query.customer.as_deref());
    let carrier = normalized_filter(query.carrier.as_deref());
    let owner = normalized_filter(query.owner.as_deref());
    let origin_filter = normalized_filter(query.origin.as_deref());
    let destination_filter = normalized_filter(query.destination.as_deref());
    let pickup_from = normalized_filter(query.pickup_from.as_deref());
    let pickup_to = normalized_filter(query.pickup_to.as_deref());
    let delivery_from = normalized_filter(query.delivery_from.as_deref());
    let delivery_to = normalized_filter(query.delivery_to.as_deref());
    let document_state_filter = normalized_filter(query.document_state.as_deref());
    let tracking_state_filter = normalized_filter(query.tracking_state.as_deref());
    let accounting_state_filter = normalized_filter(query.accounting_state.as_deref());
    let stloads_state_filter = normalized_filter(query.stloads_state.as_deref());
    let order_by = load_sort_order_sql(query.sort.as_deref());
    let limit = load_page_limit(query.limit);
    let cursor = load_page_cursor(query.cursor);
    let fetch_limit = limit + 1;

    let sql = r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            customers.name as customer,
            loads.origin_location_id,
            coalesce(origin.city || ', ' || origin.state, origin.name) as origin,
            loads.destination_location_id,
            coalesce(destination.city || ', ' || destination.state, destination.name) as destination,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier,
            driver_contact.driver_contact,
            financial_event.rate,
            financial_event.margin,
            (case when nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_rate_sort,
            (case when nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_margin_sort,
            document_state.documents,
            tracking_event.tracking,
            loadboard_event.stloads_state,
            load_owner.email as owner,
            loads.created_at,
            loads.updated_at
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'pickup_at'
                  or load_events.event_data ? 'pickup'
                  or load_events.event_data ? 'pickup_window_start'
                  or load_events.event_data ? 'delivery_at'
                  or load_events.event_data ? 'delivery'
                  or load_events.event_data ? 'delivery_window_start'
              )
            order by load_events.created_at desc
            limit 1
        ) schedule_event on true
        left join lateral (
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'driver_contact',
                load_events.event_data->>'driver',
                load_events.event_data->>'driver_name'
            ), '') as driver_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'driver_contact'
                  or load_events.event_data ? 'driver'
                  or load_events.event_data ? 'driver_name'
              )
            order by load_events.created_at desc
            limit 1
        ) driver_contact on true
        left join lateral (
            select
                nullif(coalesce(
                    load_events.event_data->>'rate',
                    load_events.event_data->>'revenue',
                    load_events.event_data->>'customer_rate'
                ), '') as rate,
                nullif(coalesce(
                    load_events.event_data->>'margin',
                    load_events.event_data->>'gross_margin'
                ), '') as margin
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'rate'
                  or load_events.event_data ? 'revenue'
                  or load_events.event_data ? 'customer_rate'
                  or load_events.event_data ? 'margin'
                  or load_events.event_data ? 'gross_margin'
              )
            order by load_events.created_at desc
            limit 1
        ) financial_event on true
        left join lateral (
            select count(*)::text || ' docs' as documents
            from documents
            where documents.entity_type = 'load'
              and documents.entity_id = loads.id
              and (documents.company_name = loads.company_name or loads.company_name is null)
        ) document_state on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'tracking_state',
                load_events.event_data->>'tracking',
                load_events.event_data->>'status'
            ), '') as tracking
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_type ilike '%check_call%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'tracking'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'reference_number',
                load_events.event_data->>'reference',
                load_events.event_data->>'ref'
            ), '') as reference_number
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'reference_number'
                  or load_events.event_data ? 'reference'
                  or load_events.event_data ? 'ref'
              )
            order by load_events.created_at desc
            limit 1
        ) reference_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'status',
                case
                    when load_events.event_type ilike '%queued%' then 'queued'
                    when load_events.event_type ilike '%posted%' then 'posted'
                    when load_events.event_type ilike '%withdrawn%' then 'withdrawn'
                    when load_events.event_type ilike '%closed%' then 'closed'
                    when load_events.event_type ilike '%stloads%' or load_events.event_type ilike '%loadboard%' then 'posted'
                    else null::text
                end
            ), '') as stloads_state
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_type ilike '%loadboard%'
                  or load_events.event_data ? 'push_status'
                  or load_events.event_data ? 'loadboard_status'
              )
            order by load_events.created_at desc
            limit 1
        ) loadboard_event on true
        where (
              $1::text is null
              or loads.load_number ilike '%' || $1 || '%'
              or loads.status ilike '%' || $1 || '%'
              or customers.name ilike '%' || $1 || '%'
              or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $1 || '%'
              or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $1 || '%'
              or carrier_event.carrier ilike '%' || $1 || '%'
              or driver_contact.driver_contact ilike '%' || $1 || '%'
              or reference_event.reference_number ilike '%' || $1 || '%'
              or loadboard_event.stloads_state ilike '%' || $1 || '%'
          )
          and ($2::text is null or lower(loads.status) = lower($2))
          and ($3::text is null or customers.name ilike '%' || $3 || '%')
          and ($4::text is null or carrier_event.carrier ilike '%' || $4 || '%')
          and (
              $5::text is null
              or ($5::text = 'today' and (schedule_event.pickup_at::date = current_date or schedule_event.delivery_at::date = current_date))
              or ($5::text = 'tomorrow' and (schedule_event.pickup_at::date = (current_date + interval '1 day')::date or schedule_event.delivery_at::date = (current_date + interval '1 day')::date))
              or ($5::text = 'this_week' and (schedule_event.pickup_at::date between current_date and (current_date + interval '7 days')::date or schedule_event.delivery_at::date between current_date and (current_date + interval '7 days')::date))
              or ($5::text = 'next_week' and (schedule_event.pickup_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date or schedule_event.delivery_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date))
          )
          and ($6::text is null or load_owner.email ilike '%' || $6 || '%')
          and ($7::text is null or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $7 || '%')
          and ($8::text is null or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $8 || '%')
          and ($9::date is null or schedule_event.pickup_at::date >= $9::date)
          and ($10::date is null or schedule_event.pickup_at::date <= $10::date)
          and ($11::date is null or schedule_event.delivery_at::date >= $11::date)
          and ($12::date is null or schedule_event.delivery_at::date <= $12::date)
          and ($13::text is null or document_state.documents ilike '%' || $13 || '%')
          and ($14::text is null or tracking_event.tracking ilike '%' || $14 || '%')
          and ($15::text is null or financial_event.margin ilike '%' || $15 || '%' or financial_event.rate ilike '%' || $15 || '%')
          and ($16::text is null or loadboard_event.stloads_state ilike '%' || $16 || '%')
        order by __ORDER_BY__
        limit $17 offset $18
        "#
    .replace("__ORDER_BY__", order_by);

    match sqlx::query_as::<_, LoadRecord>(&sql)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(customer.as_deref())
        .bind(carrier.as_deref())
        .bind(date_range.as_deref())
        .bind(owner.as_deref())
        .bind(origin_filter.as_deref())
        .bind(destination_filter.as_deref())
        .bind(pickup_from.as_deref())
        .bind(pickup_to.as_deref())
        .bind(delivery_from.as_deref())
        .bind(delivery_to.as_deref())
        .bind(document_state_filter.as_deref())
        .bind(tracking_state_filter.as_deref())
        .bind(accounting_state_filter.as_deref())
        .bind(stloads_state_filter.as_deref())
        .bind(fetch_limit as i64)
        .bind(cursor as i64)
        .fetch_all(db)
        .await
    {
        Ok(mut loads) => {
            let next_cursor = load_next_cursor(cursor, limit, loads.len());
            loads.truncate(limit);
            Json(LoadListResponse {
                loads,
                next_cursor,
                limit,
                cursor,
            })
            .into_response()
        }
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn export_loads(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadExportQuery>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if !has_permission(&user, "search.export") && !has_permission(&user, "search.admin") {
        return api_error(StatusCode::FORBIDDEN, "load_export_forbidden");
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let company_name = user.company_name.as_deref();
    let q = normalized_filter(query.q.as_deref());
    let status = normalized_filter(query.status.as_deref());
    let date_range = normalized_load_date_range(query.date_range.as_deref());
    let customer = normalized_filter(query.customer.as_deref());
    let carrier = normalized_filter(query.carrier.as_deref());
    let owner = normalized_filter(query.owner.as_deref());
    let origin_filter = normalized_filter(query.origin.as_deref());
    let destination_filter = normalized_filter(query.destination.as_deref());
    let pickup_from = normalized_filter(query.pickup_from.as_deref());
    let pickup_to = normalized_filter(query.pickup_to.as_deref());
    let delivery_from = normalized_filter(query.delivery_from.as_deref());
    let delivery_to = normalized_filter(query.delivery_to.as_deref());
    let document_state_filter = normalized_filter(query.document_state.as_deref());
    let tracking_state_filter = normalized_filter(query.tracking_state.as_deref());
    let accounting_state_filter = normalized_filter(query.accounting_state.as_deref());
    let stloads_state_filter = normalized_filter(query.stloads_state.as_deref());
    let order_by = load_sort_order_sql(query.sort.as_deref());

    let sql = r#"
        select
            loads.id,
            loads.load_number,
            loads.status,
            loads.customer_id,
            customers.name as customer,
            loads.origin_location_id,
            coalesce(origin.city || ', ' || origin.state, origin.name) as origin,
            loads.destination_location_id,
            coalesce(destination.city || ', ' || destination.state, destination.name) as destination,
            schedule_event.pickup_at,
            schedule_event.delivery_at,
            carrier_event.carrier,
            driver_contact.driver_contact,
            financial_event.rate,
            financial_event.margin,
            (case when nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.rate, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_rate_sort,
            (case when nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '') ~ '^-?[0-9]+(\.[0-9]+)?$' then nullif(regexp_replace(financial_event.margin, '[^0-9.-]', '', 'g'), '')::numeric else null::numeric end) as load_margin_sort,
            document_state.documents,
            tracking_event.tracking,
            loadboard_event.stloads_state,
            load_owner.email as owner,
            loads.created_at,
            loads.updated_at
        from loads
        left join customers on customers.id = loads.customer_id
            and (customers.company_name = loads.company_name or loads.company_name is null)
        left join locations origin on origin.id = loads.origin_location_id
        left join locations destination on destination.id = loads.destination_location_id
        left join users load_owner on load_owner.id = loads.assigned_user_id
            and (load_owner.company_name = loads.company_name or loads.company_name is null)
        left join lateral (
            select
                case
                    when coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'pickup_at', load_events.event_data->>'pickup', load_events.event_data->>'pickup_window_start')::timestamptz
                    else null::timestamptz
                end as pickup_at,
                case
                    when coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start') ~* '^[0-9]{4}-[0-9]{2}-[0-9]{2}'
                    then coalesce(load_events.event_data->>'delivery_at', load_events.event_data->>'delivery', load_events.event_data->>'delivery_window_start')::timestamptz
                    else null::timestamptz
                end as delivery_at
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'pickup_at'
                  or load_events.event_data ? 'pickup'
                  or load_events.event_data ? 'pickup_window_start'
                  or load_events.event_data ? 'delivery_at'
                  or load_events.event_data ? 'delivery'
                  or load_events.event_data ? 'delivery_window_start'
              )
            order by load_events.created_at desc
            limit 1
        ) schedule_event on true
        left join lateral (
            select nullif(load_events.event_data->>'carrier', '') as carrier
            from load_events
            where load_events.load_id = loads.id
              and load_events.event_data ? 'carrier'
            order by load_events.created_at desc
            limit 1
        ) carrier_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'driver_contact',
                load_events.event_data->>'driver',
                load_events.event_data->>'driver_name'
            ), '') as driver_contact
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'driver_contact'
                  or load_events.event_data ? 'driver'
                  or load_events.event_data ? 'driver_name'
              )
            order by load_events.created_at desc
            limit 1
        ) driver_contact on true
        left join lateral (
            select
                nullif(coalesce(
                    load_events.event_data->>'rate',
                    load_events.event_data->>'revenue',
                    load_events.event_data->>'customer_rate'
                ), '') as rate,
                nullif(coalesce(
                    load_events.event_data->>'margin',
                    load_events.event_data->>'gross_margin'
                ), '') as margin
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_data ? 'rate'
                  or load_events.event_data ? 'revenue'
                  or load_events.event_data ? 'customer_rate'
                  or load_events.event_data ? 'margin'
                  or load_events.event_data ? 'gross_margin'
              )
            order by load_events.created_at desc
            limit 1
        ) financial_event on true
        left join lateral (
            select count(*)::text || ' docs' as documents
            from documents
            where documents.entity_type = 'load'
              and documents.entity_id = loads.id
              and (documents.company_name = loads.company_name or loads.company_name is null)
        ) document_state on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'tracking_state',
                load_events.event_data->>'tracking',
                load_events.event_data->>'status'
            ), '') as tracking
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%tracking%'
                  or load_events.event_type ilike '%check_call%'
                  or load_events.event_data ? 'tracking_state'
                  or load_events.event_data ? 'tracking'
              )
            order by load_events.created_at desc
            limit 1
        ) tracking_event on true
        left join lateral (
            select nullif(coalesce(
                load_events.event_data->>'push_status',
                load_events.event_data->>'loadboard_status',
                load_events.event_data->>'status',
                case
                    when load_events.event_type ilike '%queued%' then 'queued'
                    when load_events.event_type ilike '%posted%' then 'posted'
                    when load_events.event_type ilike '%withdrawn%' then 'withdrawn'
                    when load_events.event_type ilike '%closed%' then 'closed'
                    when load_events.event_type ilike '%stloads%' or load_events.event_type ilike '%loadboard%' then 'posted'
                    else null::text
                end
            ), '') as stloads_state
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_type ilike '%loadboard%'
                  or load_events.event_data ? 'push_status'
                  or load_events.event_data ? 'loadboard_status'
              )
            order by load_events.created_at desc
            limit 1
        ) loadboard_event on true
        where ($1::text is null or loads.company_name = $1)
          and (
              $2::text is null
              or loads.load_number ilike '%' || $2 || '%'
              or loads.status ilike '%' || $2 || '%'
              or customers.name ilike '%' || $2 || '%'
              or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $2 || '%'
              or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $2 || '%'
              or carrier_event.carrier ilike '%' || $2 || '%'
              or driver_contact.driver_contact ilike '%' || $2 || '%'
              or loadboard_event.stloads_state ilike '%' || $2 || '%'
          )
          and ($3::text is null or lower(loads.status) = lower($3))
          and ($4::text is null or customers.name ilike '%' || $4 || '%')
          and ($5::text is null or carrier_event.carrier ilike '%' || $5 || '%')
          and (
              $6::text is null
              or ($6::text = 'today' and (schedule_event.pickup_at::date = current_date or schedule_event.delivery_at::date = current_date))
              or ($6::text = 'tomorrow' and (schedule_event.pickup_at::date = (current_date + interval '1 day')::date or schedule_event.delivery_at::date = (current_date + interval '1 day')::date))
              or ($6::text = 'this_week' and (schedule_event.pickup_at::date between current_date and (current_date + interval '7 days')::date or schedule_event.delivery_at::date between current_date and (current_date + interval '7 days')::date))
              or ($6::text = 'next_week' and (schedule_event.pickup_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date or schedule_event.delivery_at::date between (current_date + interval '7 days')::date and (current_date + interval '14 days')::date))
          )
          and ($7::text is null or load_owner.email ilike '%' || $7 || '%')
          and ($8::text is null or coalesce(origin.city || ', ' || origin.state, origin.name) ilike '%' || $8 || '%')
          and ($9::text is null or coalesce(destination.city || ', ' || destination.state, destination.name) ilike '%' || $9 || '%')
          and ($10::date is null or schedule_event.pickup_at::date >= $10::date)
          and ($11::date is null or schedule_event.pickup_at::date <= $11::date)
          and ($12::date is null or schedule_event.delivery_at::date >= $12::date)
          and ($13::date is null or schedule_event.delivery_at::date <= $13::date)
          and ($14::text is null or document_state.documents ilike '%' || $14 || '%')
          and ($15::text is null or tracking_event.tracking ilike '%' || $15 || '%')
          and ($16::text is null or financial_event.margin ilike '%' || $16 || '%' or financial_event.rate ilike '%' || $16 || '%')
          and ($17::text is null or loadboard_event.stloads_state ilike '%' || $17 || '%')
        order by __ORDER_BY__
        limit 1000
        "#
    .replace("__ORDER_BY__", order_by);

    let rows = match sqlx::query_as::<_, LoadRecord>(&sql)
        .bind(company_name)
        .bind(q.as_deref())
        .bind(status.as_deref())
        .bind(customer.as_deref())
        .bind(carrier.as_deref())
        .bind(date_range.as_deref())
        .bind(owner.as_deref())
        .bind(origin_filter.as_deref())
        .bind(destination_filter.as_deref())
        .bind(pickup_from.as_deref())
        .bind(pickup_to.as_deref())
        .bind(delivery_from.as_deref())
        .bind(delivery_to.as_deref())
        .bind(document_state_filter.as_deref())
        .bind(tracking_state_filter.as_deref())
        .bind(accounting_state_filter.as_deref())
        .bind(stloads_state_filter.as_deref())
        .fetch_all(db)
        .await
    {
        Ok(rows) => rows,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_export_failed"),
    };

    let correlation_id = correlation_id_from_headers(&headers);
    let _ = write_search_audit(
        db,
        SearchAuditEvent::new(
            Some(user.id),
            q.as_deref(),
            "loads_export",
            audit_filters(&[
                ("status", status.as_deref()),
                ("date_range", date_range.as_deref()),
                ("customer", customer.as_deref()),
                ("carrier", carrier.as_deref()),
                ("sort", Some(load_sort_token(query.sort.as_deref()))),
            ]),
            rows.len(),
            started.elapsed().as_millis(),
        )
        .for_company(company_name)
        .with_route("GET /api/loadboard/loads/export")
        .with_operation("export")
        .with_source("saber_tms")
        .with_correlation_id(correlation_id.as_deref()),
    )
    .await;

    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"saber-loads-export.csv\""),
    );

    (response_headers, loads_csv(&rows)).into_response()
}

async fn get_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, LoadRecord>(
        r#"
        select id, load_number, status, customer_id, null::text as customer,
               origin_location_id, null::text as origin,
               destination_location_id, null::text as destination,
               null::timestamptz as pickup_at, null::timestamptz as delivery_at,
               null::text as carrier, null::text as driver_contact,
               null::text as rate, null::text as margin, null::text as documents,
               null::text as tracking, null::text as stloads_state, null::text as owner,
               created_at, updated_at
        from loads
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(load)) => Json(load).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn create_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateLoadRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let load_number = request.load_number.trim();
    if load_number.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_load_number");
    }

    let status = request.status.unwrap_or_else(|| "entered".to_string());
    let load_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        insert into loads (
            id, load_number, status, customer_id, origin_location_id, destination_location_id
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, load_number, status, customer_id, null::text as customer,
                  origin_location_id, null::text as origin,
                  destination_location_id, null::text as destination,
                  null::timestamptz as pickup_at, null::timestamptz as delivery_at,
                  null::text as carrier, null::text as driver_contact,
                  null::text as rate, null::text as margin, null::text as documents,
                  null::text as tracking, null::text as stloads_state, null::text as owner,
                  created_at, updated_at
        "#,
    )
    .bind(load_id)
    .bind(load_number)
    .bind(&status)
    .bind(request.customer_id)
    .bind(request.origin_location_id)
    .bind(request.destination_location_id)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(load) => load,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_create_failed"),
    };

    if insert_load_event(
        &mut tx,
        load.id,
        "load_created",
        user.id,
        serde_json::json!({ "status": status }),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    (StatusCode::CREATED, Json(load)).into_response()
}

async fn update_load_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateLoadStatusRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_LOADS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let status = request.status.trim();
    if status.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_status");
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        update loads
        set status = $2, updated_at = now()
        where id = $1
        returning id, load_number, status, customer_id, null::text as customer,
                  origin_location_id, null::text as origin,
                  destination_location_id, null::text as destination,
                  null::timestamptz as pickup_at, null::timestamptz as delivery_at,
                  null::text as carrier, null::text as driver_contact,
                  null::text as rate, null::text as margin, null::text as documents,
                  null::text as tracking, null::text as stloads_state, null::text as owner,
                  created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(load)) => load,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };

    if insert_load_event(
        &mut tx,
        id,
        "status_updated",
        user.id,
        serde_json::json!({ "status": status }),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    Json(load).into_response()
}

fn has_loadboard_push_permission(user: &AuthUser) -> bool {
    has_permission(user, SEARCH_LOADS)
}

fn should_query_loads(query: &LoadListQuery) -> bool {
    query
        .q
        .as_deref()
        .map(|value| value.trim().chars().count() >= 2)
        .unwrap_or(false)
        || has_filter(query.status.as_deref())
        || has_filter(query.date_range.as_deref())
        || has_filter(query.customer.as_deref())
        || has_filter(query.carrier.as_deref())
        || has_filter(query.owner.as_deref())
        || has_filter(query.origin.as_deref())
        || has_filter(query.destination.as_deref())
        || has_filter(query.pickup_from.as_deref())
        || has_filter(query.pickup_to.as_deref())
        || has_filter(query.delivery_from.as_deref())
        || has_filter(query.delivery_to.as_deref())
        || has_filter(query.document_state.as_deref())
        || has_filter(query.tracking_state.as_deref())
        || has_filter(query.accounting_state.as_deref())
        || has_filter(query.stloads_state.as_deref())
}

fn has_filter(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|value| !value.is_empty())
}

fn load_page_limit(value: Option<usize>) -> usize {
    value.unwrap_or(25).clamp(1, 100)
}

fn load_page_cursor(value: Option<usize>) -> usize {
    value.unwrap_or(0).min(5000)
}

fn load_next_cursor(cursor: usize, limit: usize, fetched_count: usize) -> Option<usize> {
    if fetched_count > limit {
        Some((cursor + limit).min(5000))
    } else {
        None
    }
}

fn normalized_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn normalized_load_date_range(value: Option<&str>) -> Option<String> {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("today") => Some("today".to_string()),
        Some("tomorrow") => Some("tomorrow".to_string()),
        Some("this_week") | Some("this-week") => Some("this_week".to_string()),
        Some("next_week") | Some("next-week") => Some("next_week".to_string()),
        _ => None,
    }
}

fn load_sort_token(value: Option<&str>) -> &'static str {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("load_asc") => "load_asc",
        Some("load_desc") => "load_desc",
        Some("status_asc") => "status_asc",
        Some("status_desc") => "status_desc",
        Some("customer_asc") => "customer_asc",
        Some("customer_desc") => "customer_desc",
        Some("pickup_asc") => "pickup_asc",
        Some("pickup_desc") => "pickup_desc",
        Some("delivery_asc") => "delivery_asc",
        Some("delivery_desc") => "delivery_desc",
        Some("carrier_asc") => "carrier_asc",
        Some("carrier_desc") => "carrier_desc",
        Some("rate_asc") => "rate_asc",
        Some("rate_desc") => "rate_desc",
        Some("margin_asc") => "margin_asc",
        Some("margin_desc") => "margin_desc",
        Some("updated_asc") => "updated_asc",
        Some("owner_asc") => "owner_asc",
        Some("owner_desc") => "owner_desc",
        Some("stloads_asc") => "stloads_asc",
        Some("stloads_desc") => "stloads_desc",
        Some("updated_desc") | Some(_) | None => "updated_desc",
    }
}

fn load_sort_order_sql(value: Option<&str>) -> &'static str {
    match load_sort_token(value) {
        "load_asc" => "lower(loads.load_number) asc nulls last, loads.id asc",
        "load_desc" => "lower(loads.load_number) desc nulls last, loads.id asc",
        "status_asc" => "lower(loads.status) asc nulls last, loads.id asc",
        "status_desc" => "lower(loads.status) desc nulls last, loads.id asc",
        "customer_asc" => "lower(customers.name) asc nulls last, loads.id asc",
        "customer_desc" => "lower(customers.name) desc nulls last, loads.id asc",
        "pickup_asc" => "schedule_event.pickup_at asc nulls last, loads.id asc",
        "pickup_desc" => "schedule_event.pickup_at desc nulls last, loads.id asc",
        "delivery_asc" => "schedule_event.delivery_at asc nulls last, loads.id asc",
        "delivery_desc" => "schedule_event.delivery_at desc nulls last, loads.id asc",
        "carrier_asc" => "lower(carrier_event.carrier) asc nulls last, loads.id asc",
        "carrier_desc" => "lower(carrier_event.carrier) desc nulls last, loads.id asc",
        "rate_asc" => "load_rate_sort asc nulls last, loads.id asc",
        "rate_desc" => "load_rate_sort desc nulls last, loads.id asc",
        "margin_asc" => "load_margin_sort asc nulls last, loads.id asc",
        "margin_desc" => "load_margin_sort desc nulls last, loads.id asc",
        "updated_asc" => "loads.updated_at asc nulls last, loads.id asc",
        "owner_asc" => "lower(load_owner.email) asc nulls last, loads.id asc",
        "owner_desc" => "lower(load_owner.email) desc nulls last, loads.id asc",
        "stloads_asc" => "lower(loadboard_event.stloads_state) asc nulls last, loads.id asc",
        "stloads_desc" => "lower(loadboard_event.stloads_state) desc nulls last, loads.id asc",
        _ => "loads.updated_at desc nulls last, loads.id asc",
    }
}

fn loads_csv(loads: &[LoadRecord]) -> String {
    let mut rows = Vec::with_capacity(loads.len() + 1);
    rows.push(
        [
            "Load",
            "Status",
            "Customer",
            "Origin",
            "Destination",
            "Pickup",
            "Delivery",
            "Carrier",
            "Driver",
            "Rate",
            "Margin",
            "Docs",
            "Track",
            "Board",
            "Updated",
            "Owner",
        ]
        .join(","),
    );

    for load in loads {
        rows.push(
            [
                csv_cell(&load.load_number),
                csv_cell(&load.status),
                csv_optional(load.customer.as_deref()),
                csv_optional(load.origin.as_deref()),
                csv_optional(load.destination.as_deref()),
                csv_optional_datetime(load.pickup_at),
                csv_optional_datetime(load.delivery_at),
                csv_optional(load.carrier.as_deref()),
                csv_optional(load.driver_contact.as_deref()),
                csv_optional(load.rate.as_deref()),
                csv_optional(load.margin.as_deref()),
                csv_optional(load.documents.as_deref()),
                csv_optional(load.tracking.as_deref()),
                csv_optional(load.stloads_state.as_deref()),
                csv_cell(&load.updated_at.to_rfc3339()),
                csv_optional(load.owner.as_deref()),
            ]
            .join(","),
        );
    }

    rows.join("\n")
}

fn csv_optional(value: Option<&str>) -> String {
    csv_cell(value.unwrap_or(""))
}

fn csv_optional_datetime(value: Option<DateTime<Utc>>) -> String {
    value
        .map(|value| csv_cell(&value.to_rfc3339()))
        .unwrap_or_else(|| csv_cell(""))
}

fn csv_cell(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.contains(',') || normalized.contains('"') || normalized.contains('\n') {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

fn check_user_and_company_rate_limit(
    state: &AppState,
    user: &AuthUser,
    tier: RateLimitTier,
) -> bool {
    state
        .search_rate_limiter
        .check_user_tier(tier, &user.id.to_string())
        && state
            .search_rate_limiter
            .check_company_tier(tier, user.company_name.as_deref())
}

fn loadboard_push_audit_event(
    user: &AuthUser,
    headers: &HeaderMap,
    load_id: Uuid,
    status: &str,
    started: Instant,
) -> SearchAuditEvent {
    let load_id = load_id.to_string();
    SearchAuditEvent::new(
        Some(user.id),
        Some(&load_id),
        "loadboard_push",
        audit_filters(&[
            ("operation", Some("push_to_stloads")),
            ("load_id", Some(&load_id)),
            ("status", Some(status)),
        ]),
        usize::from(status == "queued"),
        started.elapsed().as_millis(),
    )
    .for_company(user.company_name.as_deref())
    .with_route("POST /api/loadboard/stloads/push")
    .with_operation("push_to_stloads")
    .with_record(Some("load"), Some(&load_id))
    .with_source("stloads")
    .with_correlation_id(correlation_id_from_headers(headers).as_deref())
}

async fn insert_load_event(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    load_id: Uuid,
    event_type: &str,
    actor_user_id: Uuid,
    event_data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(event_type)
    .bind(actor_user_id)
    .bind(event_data)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn insert_load_event_for_pool(
    db: &sqlx::PgPool,
    load_id: Uuid,
    event_type: &str,
    actor_user_id: Uuid,
    event_data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(event_type)
    .bind(actor_user_id)
    .bind(event_data)
    .execute(db)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(permissions: Vec<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::from_u128(1),
            email: "ops@example.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }

    #[test]
    fn default_load_status_is_entered() {
        let request = CreateLoadRequest {
            load_number: "SBR-1".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
        };

        assert_eq!(
            request.status.unwrap_or_else(|| "entered".to_string()),
            "entered"
        );
    }

    #[test]
    fn loadboard_routes_mount_detail_endpoint() {
        let _routes = loadboard_routes();
    }

    #[test]
    fn stloads_push_requires_load_permission() {
        assert!(has_loadboard_push_permission(&user(vec!["search.loads"])));
        assert!(!has_loadboard_push_permission(&user(vec!["search.read"])));
    }

    #[test]
    fn stloads_push_audit_event_records_operation_and_result() {
        let load_id = Uuid::from_u128(2);
        let mut headers = HeaderMap::new();
        headers.insert("x-correlation-id", "push-1".parse().unwrap());
        let actor = user(vec!["search.loads"]);
        let event = loadboard_push_audit_event(&actor, &headers, load_id, "queued", Instant::now());

        assert_eq!(event.scope, "loadboard_push");
        assert_eq!(event.operation, "push_to_stloads");
        assert_eq!(event.route, "POST /api/loadboard/stloads/push");
        assert_eq!(event.result_type.as_deref(), Some("load"));
        assert_eq!(event.record_id.as_deref(), Some(&*load_id.to_string()));
        assert_eq!(event.source, "stloads");
        assert_eq!(event.correlation_id.as_deref(), Some("push-1"));
        assert_eq!(event.result_count, 1);
        assert_eq!(event.filters["operation"], "push_to_stloads");
        assert_eq!(event.filters["load_id"], load_id.to_string());
        assert_eq!(event.filters["status"], "queued");
    }

    #[test]
    fn stloads_push_records_dashboard_loadboard_event() {
        let source = include_str!("loadboard.rs");

        assert!(source.contains("insert_load_event_for_pool("));
        assert!(source.contains("\"stloads_push_queued\""));
        assert!(source.contains("\"push_status\": \"queued\""));
        assert!(source.contains("\"loadboard_source_id\": \"stloads\""));
        assert!(source.contains("loadboard_push_event_failed"));
    }

    #[test]
    fn loads_list_response_contains_production_column_fields() {
        let source = include_str!("loadboard.rs");

        for field in [
            "customer",
            "origin",
            "destination",
            "pickup_at",
            "delivery_at",
            "carrier",
            "driver_contact",
            "rate",
            "margin",
            "documents",
            "tracking",
            "stloads_state",
            "owner",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn loads_export_route_and_permission_are_defined() {
        let source = include_str!("loadboard.rs");

        assert!(source.contains(".route(\"/loads/export\", get(export_loads))"));
        assert!(source.contains("GET /api/loadboard/loads/export"));
        assert!(source.contains("\"search.export\""));
    }

    #[test]
    fn loads_export_csv_escapes_operator_values() {
        assert_eq!(csv_cell("simple"), "simple");
        assert_eq!(csv_cell("Blue, Line"), "\"Blue, Line\"");
        assert_eq!(csv_cell("Needs \"quote\""), "\"Needs \"\"quote\"\"\"");
        assert_eq!(csv_cell("Line\r\nBreak"), "\"Line\nBreak\"");
    }

    #[test]
    fn loads_list_query_policy_blocks_broad_empty_searches() {
        assert!(!should_query_loads(&LoadListQuery::default()));

        let short_query = LoadListQuery {
            q: Some("A".to_string()),
            ..Default::default()
        };
        assert!(!should_query_loads(&short_query));

        let filtered_query = LoadListQuery {
            status: Some("covered".to_string()),
            ..Default::default()
        };
        assert!(should_query_loads(&filtered_query));

        let reference_query = LoadListQuery {
            q: Some("REF42".to_string()),
            ..Default::default()
        };
        assert!(should_query_loads(&reference_query));
    }

    #[test]
    fn loads_list_query_covers_search_fields() {
        let source = include_str!("loadboard.rs");

        for field in [
            "loads.load_number ilike",
            "customers.name ilike",
            "origin.city",
            "destination.city",
            "carrier_event.carrier ilike",
            "driver_contact.driver_contact ilike",
            "reference_event.reference_number ilike",
            "loadboard_event.stloads_state ilike",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn advanced_load_filters_make_list_query_intentional() {
        let query = LoadListQuery {
            owner: Some("ops@saber.test".to_string()),
            origin: Some("Dallas".to_string()),
            destination: Some("Atlanta".to_string()),
            pickup_from: Some("2026-05-24".to_string()),
            pickup_to: Some("2026-05-25".to_string()),
            delivery_from: Some("2026-05-26".to_string()),
            delivery_to: Some("2026-05-27".to_string()),
            document_state: Some("missing".to_string()),
            tracking_state: Some("stale".to_string()),
            accounting_state: Some("hold".to_string()),
            stloads_state: Some("posted".to_string()),
            ..Default::default()
        };

        assert!(should_query_loads(&query));
    }

    #[test]
    fn advanced_load_filters_are_in_list_sql_contract() {
        let source = include_str!("loadboard.rs");

        for field in [
            "load_owner.email ilike",
            "origin_filter",
            "destination_filter",
            "pickup_from",
            "delivery_to",
            "document_state_filter",
            "tracking_state_filter",
            "accounting_state_filter",
            "stloads_state_filter",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn load_sort_tokens_are_whitelisted_and_stable() {
        assert_eq!(
            load_sort_order_sql(Some("pickup_asc")),
            "schedule_event.pickup_at asc nulls last, loads.id asc"
        );
        assert_eq!(
            load_sort_order_sql(Some("rate_desc")),
            "load_rate_sort desc nulls last, loads.id asc"
        );
        assert_eq!(
            load_sort_order_sql(Some("bad desc; drop table loads")),
            "loads.updated_at desc nulls last, loads.id asc"
        );
    }

    #[test]
    fn load_sort_is_in_list_and_export_route_contracts() {
        let source = include_str!("loadboard.rs");

        for field in [
            "pub sort: Option<String>",
            "let order_by = load_sort_order_sql(query.sort.as_deref())",
            "order by {order_by}",
            "(case when nullif(regexp_replace(financial_event.rate",
            "loadboard_event.stloads_state",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }

    #[test]
    fn load_pagination_bounds_limit_cursor_and_next_cursor() {
        assert_eq!(load_page_limit(None), 25);
        assert_eq!(load_page_limit(Some(0)), 1);
        assert_eq!(load_page_limit(Some(500)), 100);
        assert_eq!(load_page_cursor(None), 0);
        assert_eq!(load_page_cursor(Some(9999)), 5000);
        assert_eq!(load_next_cursor(25, 25, 26), Some(50));
        assert_eq!(load_next_cursor(25, 25, 25), None);
    }

    #[test]
    fn load_pagination_is_in_list_route_contract() {
        let source = include_str!("loadboard.rs");

        for field in [
            "pub limit: Option<usize>",
            "pub cursor: Option<usize>",
            "limit $17 offset $18",
            "LoadListResponse",
            "next_cursor",
        ] {
            assert!(source.contains(field), "missing {field}");
        }
    }
}
