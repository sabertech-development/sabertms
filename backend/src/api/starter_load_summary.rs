use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    state::AppState,
};

const STARTER_TMS_LOAD_SOURCE_LABEL: &str = "Starter TMS /tms";
const STARTER_TMS_SUMMARY_SOURCE: &str = "starter_tms";
const STARTER_TMS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_TMS_NEXT_ACTION: &str =
    "Continue from this Saber Launch shell while your load workspace is prepared.";
const STARTER_TMS_STATUS_MUTATION_STATE: &str = "read_only_deferred";
const STARTER_TMS_STATUS_AUDIT_EVIDENCE: &str = "company_scoped_starter_load_created_event";
const STARTER_TMS_HOME_SUMMARY_AUDIT_EVIDENCE: &str = "company_scoped_starter_home_summary";
const STARTER_TMS_HOME_SUMMARY_RECENT_LIMIT: i64 = 5;
const STARTER_TMS_HOME_SUMMARY_ACTION_LIMIT: i64 = 3;
const STARTER_TMS_LOAD_SUMMARY_DEFAULT_LIMIT: i64 = 10;
const STARTER_TMS_LOAD_SUMMARY_MAX_LIMIT: i64 = 25;

const STARTER_LOAD_SUMMARY_SQL: &str = r#"
    select
        loads.id,
        loads.load_number,
        loads.status,
        nullif(
            coalesce(
                create_event.event_data->'after'->>'origin',
                create_event.event_data->>'origin'
            ),
            ''
        ) as pickup_summary,
        nullif(
            coalesce(
                create_event.event_data->'after'->>'destination',
                create_event.event_data->>'destination'
            ),
            ''
        ) as dropoff_summary,
        coalesce(reference_event.customer_reference, nullif(loads.load_number, '')) as customer_reference,
        loads.created_at
    from loads
    join lateral (
        select load_events.event_data
        from load_events
        where load_events.load_id = loads.id
          and load_events.event_type = 'load_created'
          and lower(coalesce(
              load_events.event_data->'after'->>'source_label',
              load_events.event_data->>'source_label',
              ''
          )) = lower($2)
        order by load_events.created_at asc, load_events.id asc
        limit 1
    ) create_event on true
    left join lateral (
        select nullif(reference_value, '') as customer_reference
        from jsonb_array_elements_text(
            case
                when jsonb_typeof(coalesce(
                    create_event.event_data->'after'->'references',
                    create_event.event_data->'references',
                    '[]'::jsonb
                )) = 'array'
                then coalesce(
                    create_event.event_data->'after'->'references',
                    create_event.event_data->'references',
                    '[]'::jsonb
                )
                else '[]'::jsonb
            end
        ) as reference_values(reference_value)
        where nullif(reference_value, '') is not null
        limit 1
    ) reference_event on true
    where lower(loads.company_name) = lower($1)
    order by loads.created_at desc, loads.id desc
    limit $3
"#;

const STARTER_LOAD_STATUS_SQL: &str = r#"
    select
        loads.id,
        loads.load_number,
        loads.status,
        coalesce(reference_event.customer_reference, nullif(loads.load_number, '')) as customer_reference,
        loads.updated_at,
        loads.created_at
    from loads
    join lateral (
        select load_events.event_data
        from load_events
        where load_events.load_id = loads.id
          and load_events.event_type = 'load_created'
          and lower(coalesce(
              load_events.event_data->'after'->>'source_label',
              load_events.event_data->>'source_label',
              ''
          )) = lower($2)
        order by load_events.created_at asc, load_events.id asc
        limit 1
    ) create_event on true
    left join lateral (
        select nullif(reference_value, '') as customer_reference
        from jsonb_array_elements_text(
            case
                when jsonb_typeof(coalesce(
                    create_event.event_data->'after'->'references',
                    create_event.event_data->'references',
                    '[]'::jsonb
                )) = 'array'
                then coalesce(
                    create_event.event_data->'after'->'references',
                    create_event.event_data->'references',
                    '[]'::jsonb
                )
                else '[]'::jsonb
            end
        ) as reference_values(reference_value)
        where nullif(reference_value, '') is not null
        limit 1
    ) reference_event on true
    where lower(loads.company_name) = lower($1)
    order by loads.updated_at desc, loads.id desc
    limit $3
"#;

pub fn starter_load_summary_routes() -> Router<AppState> {
    Router::new()
        .route("/home-summary", get(get_starter_home_summary))
        .route("/load-summary", get(get_starter_load_summary))
        .route("/load-statuses", get(get_starter_load_statuses))
}

#[derive(Debug, Deserialize)]
struct StarterLoadSummaryQuery {
    limit: Option<i64>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct StarterLoadSummaryItem {
    pub id: Uuid,
    pub load_number: String,
    pub status: String,
    pub draft_status: String,
    pub pickup_summary: String,
    pub dropoff_summary: String,
    pub customer_reference: String,
    pub created_at: DateTime<Utc>,
    pub next_action: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterLoadSummaryResponse {
    source: &'static str,
    customer_route: &'static str,
    empty: bool,
    loads: Vec<StarterLoadSummaryItem>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct StarterLoadStatusItem {
    pub id: Uuid,
    pub load_number: String,
    pub customer_reference: String,
    pub lifecycle_state: &'static str,
    pub status: &'static str,
    pub read_only: bool,
    pub mutation_state: &'static str,
    pub next_action: &'static str,
    pub support_next_step: &'static str,
    pub audit_evidence: &'static str,
    pub updated_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterLoadStatusesResponse {
    source: &'static str,
    customer_route: &'static str,
    mutation_allowed: bool,
    mutation_state: &'static str,
    empty: bool,
    statuses: Vec<StarterLoadStatusItem>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterHomeSummaryResponse {
    source: &'static str,
    customer_route: &'static str,
    empty: bool,
    draft_count: i64,
    draft_state: &'static str,
    created_load_count: usize,
    recent_loads: Vec<StarterLoadSummaryItem>,
    open_actions: Vec<StarterHomeActionItem>,
    account: StarterHomeAccountSummary,
    billing: StarterHomeReadiness,
    mileage: StarterHomeReadiness,
    documents: StarterHomeReadiness,
    partial_failure: bool,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterHomeActionItem {
    key: String,
    label: String,
    detail: String,
    state: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterHomeAccountSummary {
    model: &'static str,
    label: String,
    state: &'static str,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
struct StarterHomeReadiness {
    state: &'static str,
    label: &'static str,
    detail: &'static str,
    available: bool,
}

#[derive(Debug, Clone, FromRow)]
struct StarterLoadSummaryRow {
    id: Uuid,
    load_number: String,
    status: String,
    pickup_summary: Option<String>,
    dropoff_summary: Option<String>,
    customer_reference: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
struct StarterLoadStatusRow {
    id: Uuid,
    load_number: String,
    status: String,
    customer_reference: Option<String>,
    updated_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StarterSafeLifecycleStatus {
    lifecycle_state: &'static str,
    label: &'static str,
    next_action: &'static str,
    support_next_step: &'static str,
}

async fn get_starter_load_summary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StarterLoadSummaryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let limit = starter_load_summary_limit(query.limit);
    let loads = match starter_load_summary_for_company(db, &company_name, limit).await {
        Ok(loads) => loads,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_load_summary_query_failed",
            )
        }
    };

    Json(starter_load_summary_response(loads)).into_response()
}

async fn get_starter_home_summary(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let recent_loads = match starter_load_summary_for_company(
        db,
        &company_name,
        STARTER_TMS_HOME_SUMMARY_RECENT_LIMIT,
    )
    .await
    {
        Ok(loads) => loads,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_home_summary_query_failed",
            )
        }
    };

    let (statuses, partial_failure) = match starter_load_statuses_for_company(
        db,
        &company_name,
        STARTER_TMS_HOME_SUMMARY_ACTION_LIMIT,
    )
    .await
    {
        Ok(statuses) => (statuses, false),
        Err(_) => (Vec::new(), true),
    };

    Json(starter_home_summary_response(
        recent_loads,
        statuses,
        starter_home_account_label(&user),
        partial_failure,
    ))
    .into_response()
}

async fn get_starter_load_statuses(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StarterLoadSummaryQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let limit = starter_load_summary_limit(query.limit);
    let statuses = match starter_load_statuses_for_company(db, &company_name, limit).await {
        Ok(statuses) => statuses,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_load_status_query_failed",
            )
        }
    };

    Json(starter_load_statuses_response(statuses)).into_response()
}

async fn starter_load_summary_for_company(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<StarterLoadSummaryItem>, sqlx::Error> {
    let rows = sqlx::query_as::<_, StarterLoadSummaryRow>(STARTER_LOAD_SUMMARY_SQL)
        .bind(company_name)
        .bind(STARTER_TMS_LOAD_SOURCE_LABEL)
        .bind(limit)
        .fetch_all(db)
        .await?;

    Ok(rows.into_iter().map(starter_load_summary_item).collect())
}

async fn starter_load_statuses_for_company(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<StarterLoadStatusItem>, sqlx::Error> {
    let rows = sqlx::query_as::<_, StarterLoadStatusRow>(STARTER_LOAD_STATUS_SQL)
        .bind(company_name)
        .bind(STARTER_TMS_LOAD_SOURCE_LABEL)
        .bind(limit)
        .fetch_all(db)
        .await?;

    Ok(rows.into_iter().map(starter_load_status_item).collect())
}

fn starter_load_summary_response(loads: Vec<StarterLoadSummaryItem>) -> StarterLoadSummaryResponse {
    StarterLoadSummaryResponse {
        source: STARTER_TMS_SUMMARY_SOURCE,
        customer_route: STARTER_TMS_CUSTOMER_ROUTE,
        empty: loads.is_empty(),
        loads,
    }
}

fn starter_load_statuses_response(
    statuses: Vec<StarterLoadStatusItem>,
) -> StarterLoadStatusesResponse {
    StarterLoadStatusesResponse {
        source: STARTER_TMS_SUMMARY_SOURCE,
        customer_route: STARTER_TMS_CUSTOMER_ROUTE,
        mutation_allowed: false,
        mutation_state: STARTER_TMS_STATUS_MUTATION_STATE,
        empty: statuses.is_empty(),
        statuses,
    }
}

fn starter_home_summary_response(
    recent_loads: Vec<StarterLoadSummaryItem>,
    statuses: Vec<StarterLoadStatusItem>,
    account_label: String,
    partial_failure: bool,
) -> StarterHomeSummaryResponse {
    let created_load_count = recent_loads.len();
    StarterHomeSummaryResponse {
        source: STARTER_TMS_SUMMARY_SOURCE,
        customer_route: STARTER_TMS_CUSTOMER_ROUTE,
        empty: recent_loads.is_empty(),
        draft_count: 0,
        draft_state: "server_drafts_not_enabled",
        created_load_count,
        open_actions: starter_home_open_actions(&recent_loads, statuses, partial_failure),
        recent_loads,
        account: StarterHomeAccountSummary {
            model: "single_user",
            label: safe_summary_text(Some(account_label.as_str()), "Signed in"),
            state: "active",
        },
        billing: StarterHomeReadiness {
            state: "plan_usage_available",
            label: "Plan usage",
            detail: "Plan usage is available in this shell.",
            available: true,
        },
        mileage: StarterHomeReadiness {
            state: "available",
            label: "Mileage",
            detail: "Mileage estimates are available from the Route step.",
            available: true,
        },
        documents: StarterHomeReadiness {
            state: "documents_lite",
            label: "Documents",
            detail:
                "Documents Lite supports checklist, upload-later, scan state, and packet export.",
            available: true,
        },
        partial_failure,
        audit_evidence: STARTER_TMS_HOME_SUMMARY_AUDIT_EVIDENCE,
    }
}

fn starter_home_open_actions(
    recent_loads: &[StarterLoadSummaryItem],
    statuses: Vec<StarterLoadStatusItem>,
    partial_failure: bool,
) -> Vec<StarterHomeActionItem> {
    if partial_failure {
        return vec![StarterHomeActionItem {
            key: "summary_degraded".to_string(),
            label: "Some actions are unavailable".to_string(),
            detail: "Recent loads are visible, but the action summary is temporarily unavailable."
                .to_string(),
            state: "degraded",
        }];
    }

    let actions: Vec<StarterHomeActionItem> = statuses
        .into_iter()
        .enumerate()
        .map(|(index, status)| StarterHomeActionItem {
            key: format!("load_status_{index}"),
            label: safe_summary_text(Some(status.status), "Load update"),
            detail: safe_summary_text(Some(status.next_action), STARTER_TMS_NEXT_ACTION),
            state: match status.lifecycle_state {
                "delivered" | "canceled" => "closed",
                _ => "open",
            },
        })
        .collect();

    if !actions.is_empty() {
        return actions;
    }

    if recent_loads.is_empty() {
        return vec![StarterHomeActionItem {
            key: "build_load".to_string(),
            label: "Build a new load".to_string(),
            detail: "Start a customer-safe load draft from this Saber Launch shell.".to_string(),
            state: "available",
        }];
    }

    recent_loads
        .iter()
        .take(3)
        .enumerate()
        .map(|(index, load)| StarterHomeActionItem {
            key: format!("recent_load_{index}"),
            label: safe_summary_text(Some(load.status.as_str()), "Created"),
            detail: safe_summary_text(Some(load.next_action), STARTER_TMS_NEXT_ACTION),
            state: "open",
        })
        .collect()
}

fn starter_load_summary_item(row: StarterLoadSummaryRow) -> StarterLoadSummaryItem {
    StarterLoadSummaryItem {
        id: row.id,
        load_number: safe_summary_text(Some(row.load_number.as_str()), "Created load"),
        status: starter_safe_customer_status(&row.status).to_string(),
        draft_status: starter_safe_draft_status(&row.status).to_string(),
        pickup_summary: safe_summary_text(row.pickup_summary.as_deref(), "Pickup not added"),
        dropoff_summary: safe_summary_text(row.dropoff_summary.as_deref(), "Drop-off not added"),
        customer_reference: safe_summary_text(
            row.customer_reference
                .as_deref()
                .or(Some(row.load_number.as_str())),
            "Created load",
        ),
        created_at: row.created_at,
        next_action: STARTER_TMS_NEXT_ACTION,
    }
}

fn starter_load_status_item(row: StarterLoadStatusRow) -> StarterLoadStatusItem {
    let lifecycle = starter_safe_lifecycle_status(&row.status);

    StarterLoadStatusItem {
        id: row.id,
        load_number: safe_summary_text(Some(row.load_number.as_str()), "Created load"),
        customer_reference: safe_summary_text(
            row.customer_reference
                .as_deref()
                .or(Some(row.load_number.as_str())),
            "Created load",
        ),
        lifecycle_state: lifecycle.lifecycle_state,
        status: lifecycle.label,
        read_only: true,
        mutation_state: STARTER_TMS_STATUS_MUTATION_STATE,
        next_action: lifecycle.next_action,
        support_next_step: lifecycle.support_next_step,
        audit_evidence: STARTER_TMS_STATUS_AUDIT_EVIDENCE,
        updated_at: row.updated_at,
        created_at: row.created_at,
    }
}

fn starter_load_summary_limit(limit: Option<i64>) -> i64 {
    limit
        .unwrap_or(STARTER_TMS_LOAD_SUMMARY_DEFAULT_LIMIT)
        .clamp(1, STARTER_TMS_LOAD_SUMMARY_MAX_LIMIT)
}

fn starter_safe_customer_status(status: &str) -> &'static str {
    starter_safe_lifecycle_status(status).label
}

fn starter_safe_lifecycle_status(status: &str) -> StarterSafeLifecycleStatus {
    match normalize_status(status).as_str() {
        "draft" => StarterSafeLifecycleStatus {
            lifecycle_state: "draft",
            label: "Draft",
            next_action: "Finish the required load details before creating the load.",
            support_next_step:
                "Create the load from this Saber Launch shell when the draft is ready.",
        },
        "submitted" | "queued" | "accepted" | "tendered" => StarterSafeLifecycleStatus {
            lifecycle_state: "submitted",
            label: "Submitted",
            next_action: "Saber TMS is reviewing the submitted load request.",
            support_next_step:
                "Contact support with the customer reference if the request needs attention.",
        },
        "booked" | "assigned" | "covered" => StarterSafeLifecycleStatus {
            lifecycle_state: "booked",
            label: "Booked",
            next_action: "Coverage is being coordinated for the shipment.",
            support_next_step:
                "Contact support with the customer reference for schedule questions.",
        },
        "in_progress" | "in_transit" | "picked_up" | "dispatched" | "en_route" | "loading" => {
            StarterSafeLifecycleStatus {
                lifecycle_state: "in_progress",
                label: "In progress",
                next_action: "The shipment is moving through the planned workflow.",
                support_next_step:
                    "Contact support with the customer reference for shipment updates.",
            }
        }
        "delivered" | "completed" | "closed" => StarterSafeLifecycleStatus {
            lifecycle_state: "delivered",
            label: "Delivered",
            next_action: "Delivery is recorded for this shipment.",
            support_next_step:
                "Contact support with the customer reference for document or billing questions.",
        },
        "canceled" | "cancelled" | "voided" => StarterSafeLifecycleStatus {
            lifecycle_state: "canceled",
            label: "Canceled",
            next_action: "No further movement is planned for this load.",
            support_next_step:
                "Contact support with the customer reference if this status is unexpected.",
        },
        _ => StarterSafeLifecycleStatus {
            lifecycle_state: "created",
            label: "Created",
            next_action: "Saber TMS is preparing the load workspace.",
            support_next_step:
                "Contact support with the customer reference if this load needs attention.",
        },
    }
}

fn starter_safe_draft_status(status: &str) -> &'static str {
    if normalize_status(status) == "draft" {
        "draft"
    } else {
        "created"
    }
}

fn normalize_status(status: &str) -> String {
    status.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

fn safe_summary_text(value: Option<&str>, fallback: &str) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .map(str::to_string)
}

fn starter_home_account_label(user: &AuthUser) -> String {
    let display_name = user.display_name.trim();
    if display_name.is_empty() {
        safe_summary_text(Some(user.email.as_str()), "Signed in")
    } else {
        display_name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    use crate::{
        config::AppConfig, loadboard::client::LoadboardClient, middleware::rate_limit::RateLimiter,
    };

    fn test_state() -> AppState {
        let mut config = AppConfig::from_env();
        config.database_url = None;

        AppState {
            config,
            db: None,
            search_rate_limiter: RateLimiter::default(),
            loadboard_client: LoadboardClient::new("https://stloads.example", None),
        }
    }

    fn sample_row(status: &str) -> StarterLoadSummaryRow {
        StarterLoadSummaryRow {
            id: Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap(),
            load_number: "PO-42".to_string(),
            status: status.to_string(),
            pickup_summary: Some("Dallas, TX, USA".to_string()),
            dropoff_summary: Some("Austin, TX, USA".to_string()),
            customer_reference: Some("REF-42".to_string()),
            created_at: DateTime::parse_from_rfc3339("2026-06-18T14:15:00Z")
                .unwrap()
                .with_timezone(&Utc),
        }
    }

    fn sample_status_row(status: &str) -> StarterLoadStatusRow {
        StarterLoadStatusRow {
            id: Uuid::parse_str("22222222-2222-2222-2222-222222222222").unwrap(),
            load_number: "PO-84".to_string(),
            status: status.to_string(),
            customer_reference: Some("REF-84".to_string()),
            updated_at: DateTime::parse_from_rfc3339("2026-06-18T15:30:00Z")
                .unwrap()
                .with_timezone(&Utc),
            created_at: DateTime::parse_from_rfc3339("2026-06-18T14:15:00Z")
                .unwrap()
                .with_timezone(&Utc),
        }
    }

    #[test]
    fn starter_load_summary_maps_created_load_to_customer_safe_fields() {
        let item = starter_load_summary_item(sample_row("entered"));
        let response = starter_load_summary_response(vec![item.clone()]);
        let payload = serde_json::to_string(&response).expect("summary json");

        assert_eq!(item.status, "Created");
        assert_eq!(item.draft_status, "created");
        assert_eq!(item.customer_reference, "REF-42");
        assert_eq!(item.pickup_summary, "Dallas, TX, USA");
        assert_eq!(item.dropoff_summary, "Austin, TX, USA");
        assert_eq!(response.customer_route, "/tms");
        assert!(!response.empty);

        for forbidden in [
            "/loads",
            "margin",
            "cost",
            "carrier",
            "provider_payload",
            "Feature Library",
            "SABERTECH_ADMIN_ACCESS",
            "source_label",
            "company_name",
        ] {
            assert!(
                !payload.contains(forbidden),
                "customer-safe summary leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_load_summary_empty_state_is_real_and_has_no_demo_rows() {
        let response = starter_load_summary_response(Vec::new());
        let payload = serde_json::to_string(&response).expect("summary json");

        assert!(response.empty);
        assert!(response.loads.is_empty());
        assert!(!payload.contains("demo"));
        assert!(!payload.contains("sample"));
        assert!(!payload.contains("/loads"));
    }

    #[test]
    fn starter_load_summary_status_mapping_uses_limited_customer_vocabulary() {
        let cases = [
            ("draft", "Draft", "draft"),
            ("entered", "Created", "created"),
            ("submitted", "Submitted", "created"),
            ("booked", "Booked", "created"),
            ("in-transit", "In progress", "created"),
            ("closed", "Delivered", "created"),
            ("cancelled", "Canceled", "created"),
            ("internal_dispatch_pending", "Created", "created"),
        ];

        for (input, status, draft_status) in cases {
            assert_eq!(starter_safe_customer_status(input), status);
            assert_eq!(starter_safe_draft_status(input), draft_status);
        }
    }

    #[test]
    fn starter_load_status_lifecycle_defers_mutation_and_hides_internal_states() {
        let item = starter_load_status_item(sample_status_row("dispatched"));
        let response = starter_load_statuses_response(vec![item.clone()]);
        let payload = serde_json::to_string(&response).expect("status json");

        assert_eq!(item.lifecycle_state, "in_progress");
        assert_eq!(item.status, "In progress");
        assert!(item.read_only);
        assert!(!response.mutation_allowed);
        assert_eq!(response.mutation_state, "read_only_deferred");
        assert_eq!(
            item.audit_evidence,
            "company_scoped_starter_load_created_event"
        );
        assert!(item.next_action.contains("planned workflow"));

        for forbidden in [
            "dispatched",
            "dispatch",
            "accounting",
            "carrier-only",
            "stloads",
            "STLoads",
            "/loads",
            "provider_payload",
            "source_label",
            "company_name",
            "margin",
            "cost",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter status payload leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_load_status_unknown_state_falls_back_to_created() {
        let item = starter_load_status_item(sample_status_row("internal_accounting_hold"));

        assert_eq!(item.lifecycle_state, "created");
        assert_eq!(item.status, "Created");
        assert!(item.read_only);
        assert!(!item.next_action.contains("accounting"));
        assert!(!item.support_next_step.contains("internal"));
    }

    #[test]
    fn starter_home_summary_uses_real_starter_rows_and_customer_safe_readiness() {
        let routes = include_str!("../../../apiroutes.md");
        let recent_load = starter_load_summary_item(sample_row("entered"));
        let status = starter_load_status_item(sample_status_row("booked"));
        let response = starter_home_summary_response(
            vec![recent_load.clone()],
            vec![status],
            "Operator One".to_string(),
            false,
        );
        let payload = serde_json::to_string(&response).expect("home summary json");

        assert_eq!(response.source, "starter_tms");
        assert_eq!(response.customer_route, "/tms");
        assert!(!response.empty);
        assert_eq!(response.draft_count, 0);
        assert_eq!(response.draft_state, "server_drafts_not_enabled");
        assert_eq!(response.created_load_count, 1);
        assert_eq!(response.recent_loads, vec![recent_load]);
        assert_eq!(response.account.model, "single_user");
        assert_eq!(response.account.label, "Operator One");
        assert_eq!(response.billing.state, "plan_usage_available");
        assert_eq!(response.mileage.state, "available");
        assert_eq!(response.documents.state, "documents_lite");
        assert!(!response.partial_failure);
        assert!(!response.open_actions.is_empty());
        assert_eq!(
            response.audit_evidence,
            "company_scoped_starter_home_summary"
        );
        assert!(routes.contains("Starter TMS Batch 15 route contract"));
        assert!(routes.contains("GET /api/starter-tms/home-summary"));

        for forbidden in [
            "/dashboard",
            "/loads",
            "demo",
            "sample",
            "margin",
            "cost",
            "carrier",
            "admin_exception",
            "provider_payload",
            "Feature Library",
            "company_name",
            "source_label",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter home summary leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_home_summary_empty_and_partial_states_are_explicit() {
        let empty = starter_home_summary_response(Vec::new(), Vec::new(), String::new(), false);
        let partial = starter_home_summary_response(
            vec![starter_load_summary_item(sample_row("entered"))],
            Vec::new(),
            "Operator One".to_string(),
            true,
        );

        assert!(empty.empty);
        assert_eq!(empty.created_load_count, 0);
        assert_eq!(empty.open_actions[0].key, "build_load");
        assert_eq!(empty.open_actions[0].state, "available");
        assert!(!empty.partial_failure);
        assert!(!serde_json::to_string(&empty).unwrap().contains("fake"));

        assert!(!partial.empty);
        assert!(partial.partial_failure);
        assert_eq!(partial.open_actions[0].key, "summary_degraded");
        assert_eq!(partial.open_actions[0].state, "degraded");
    }

    #[test]
    fn starter_load_summary_sql_is_company_and_starter_source_scoped() {
        assert!(STARTER_LOAD_SUMMARY_SQL.contains("where lower(loads.company_name) = lower($1)"));
        assert!(STARTER_LOAD_SUMMARY_SQL.contains("load_events.event_type = 'load_created'"));
        assert!(STARTER_LOAD_SUMMARY_SQL.contains("source_label"));
        assert!(STARTER_LOAD_SUMMARY_SQL.contains("limit $3"));
        assert!(STARTER_LOAD_STATUS_SQL.contains("where lower(loads.company_name) = lower($1)"));
        assert!(STARTER_LOAD_STATUS_SQL.contains("load_events.event_type = 'load_created'"));
        assert!(STARTER_LOAD_STATUS_SQL.contains("source_label"));
        assert_eq!(starter_load_summary_limit(None), 10);
        assert_eq!(starter_load_summary_limit(Some(0)), 1);
        assert_eq!(starter_load_summary_limit(Some(99)), 25);
    }

    #[test]
    fn starter_end_to_end_workflow_backend_contract_is_company_scoped_and_logged() {
        let routes = include_str!("../../../apiroutes.md");

        assert!(routes.contains("Starter End-To-End Workflow route map"));
        assert!(routes.contains("GET /api/starter-tms/home-summary"));
        assert!(routes.contains("GET /api/starter-tms/load-summary"));
        assert!(routes.contains("GET /api/starter-tms/load-statuses"));
        assert!(routes.contains("POST /api/starter-tms/load"));
        assert!(routes.contains("POST /api/starter-tms/stloads/push"));
        assert!(routes.contains("POST /api/starter-tms/documents"));
        assert!(routes.contains("POST /api/starter-tms/follow-ups/:follow_up_id/complete"));
        assert!(routes.contains("company scope"));
        assert!(routes.contains("Starter-created-load filtering"));
        assert!(routes.contains("full happy path"));
        assert!(routes.contains("blocked path"));
        assert!(routes.contains("retry path"));
        assert!(routes.contains("forbidden-internal path"));

        for sql in [STARTER_LOAD_SUMMARY_SQL, STARTER_LOAD_STATUS_SQL] {
            assert!(sql.contains("where lower(loads.company_name) = lower($1)"));
            assert!(sql.contains("load_events.event_type = 'load_created'"));
            assert!(sql.contains("source_label"));
            assert!(sql.contains("limit $3"));
            for forbidden in ["demo", "sample", "provider_payload", "margin", "cost"] {
                assert!(
                    !sql.contains(forbidden),
                    "Starter end-to-end SQL leaked {forbidden}"
                );
            }
        }
    }

    #[tokio::test]
    async fn starter_load_summary_requires_authenticated_session() {
        let app = starter_load_summary_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/load-summary")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn starter_load_statuses_require_authenticated_session() {
        let app = starter_load_summary_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/load-statuses")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn starter_home_summary_requires_authenticated_session() {
        let app = starter_load_summary_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/home-summary")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
