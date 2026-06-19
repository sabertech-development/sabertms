use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        starter_billing::{require_starter_tms_entitlement, StarterTmsPremiumAction},
    },
    state::AppState,
};

const STARTER_TRACKING_SOURCE: &str = "starter_tms";
const STARTER_TRACKING_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_TRACKING_LOAD_SOURCE_LABEL: &str = "Starter TMS /tms";
const STARTER_TRACKING_AUDIT_EVIDENCE: &str = "company_scoped_starter_tracking_lite_snapshot";
const STARTER_TRACKING_DEFAULT_LIMIT: i64 = 10;
const STARTER_TRACKING_MAX_LIMIT: i64 = 25;

const STARTER_TRACKING_SQL: &str = r#"
    select
        loads.id as load_id,
        loads.load_number,
        loads.status,
        coalesce(reference_event.customer_reference, nullif(loads.load_number, '')) as customer_reference,
        nullif(coalesce(tracking_event.eta, ''), '') as eta,
        nullif(coalesce(tracking_event.check_call_note, ''), '') as check_call_note,
        nullif(coalesce(tracking_event.tracking_state, ''), '') as tracking_state,
        nullif(coalesce(stloads_event.stloads_state, loads.stloads_state, ''), '') as stloads_state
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
    left join lateral (
        select
            nullif(coalesce(
                load_events.event_data->>'customer_eta',
                load_events.event_data->>'eta',
                load_events.event_data->>'eta_at',
                load_events.event_data->>'estimated_arrival',
                load_events.event_data->>'arrival_eta'
            ), '') as eta,
            nullif(coalesce(
                load_events.event_data->>'customer_check_call_note',
                load_events.event_data->>'check_call_note',
                load_events.event_data->>'customer_note',
                load_events.event_data->>'note'
            ), '') as check_call_note,
            nullif(coalesce(
                load_events.event_data->>'customer_lifecycle',
                load_events.event_data->>'tracking_state',
                load_events.event_data->>'lifecycle_state',
                load_events.event_data->>'status',
                load_events.event_type
            ), '') as tracking_state
        from load_events
        where load_events.load_id = loads.id
          and (
              load_events.event_type ilike '%tracking%'
              or load_events.event_type ilike '%check_call%'
              or load_events.event_type ilike '%eta%'
              or load_events.event_type ilike '%dispatch%'
              or load_events.event_type ilike '%delivery%'
              or load_events.event_type ilike '%delivered%'
              or load_events.event_data ? 'customer_eta'
              or load_events.event_data ? 'eta'
              or load_events.event_data ? 'eta_at'
              or load_events.event_data ? 'customer_check_call_note'
              or load_events.event_data ? 'check_call_note'
              or load_events.event_data ? 'tracking_state'
              or load_events.event_data ? 'customer_lifecycle'
          )
        order by load_events.created_at desc, load_events.id desc
        limit 1
    ) tracking_event on true
    left join lateral (
        select nullif(coalesce(
            load_events.event_data->>'customer_lifecycle',
            load_events.event_data->>'stloads_state',
            load_events.event_data->>'push_status',
            load_events.event_data->>'status',
            load_events.event_type
        ), '') as stloads_state
        from load_events
        where load_events.load_id = loads.id
          and (
              load_events.event_type ilike '%stloads%'
              or load_events.event_data ? 'stloads_state'
              or load_events.event_data ? 'push_status'
          )
        order by load_events.created_at desc, load_events.id desc
        limit 1
    ) stloads_event on true
    where lower(loads.company_name) = lower($1)
    order by loads.updated_at desc, loads.id desc
    limit $3
"#;

pub fn starter_tracking_routes() -> Router<AppState> {
    Router::new().route("/tracking", get(get_starter_tracking))
}

#[derive(Debug, Deserialize)]
struct StarterTrackingQuery {
    limit: Option<i64>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterTrackingResponse {
    source: &'static str,
    customer_route: &'static str,
    empty: bool,
    tracking: Vec<StarterTrackingItem>,
    stable_errors: Vec<&'static str>,
    audit_evidence: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterTrackingItem {
    load_id: Uuid,
    load_number: String,
    customer_reference: String,
    lifecycle_label: &'static str,
    eta: String,
    check_call_note: String,
    customer_safe_next_action: &'static str,
    evidence_state: &'static str,
    audit_evidence: &'static str,
}

#[derive(Debug, FromRow)]
struct StarterTrackingRow {
    load_id: Uuid,
    load_number: String,
    status: String,
    customer_reference: Option<String>,
    eta: Option<String>,
    check_call_note: Option<String>,
    tracking_state: Option<String>,
    stloads_state: Option<String>,
}

async fn get_starter_tracking(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StarterTrackingQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) =
        require_starter_tms_entitlement(&state, &user, StarterTmsPremiumAction::TrackingLite).await
    {
        return response;
    }
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let limit = query
        .limit
        .unwrap_or(STARTER_TRACKING_DEFAULT_LIMIT)
        .clamp(1, STARTER_TRACKING_MAX_LIMIT);
    let rows = match starter_tracking_rows(db, company_name, limit).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_tracking_query_failed",
            )
        }
    };
    let tracking = rows
        .into_iter()
        .map(starter_tracking_item)
        .collect::<Vec<_>>();

    Json(StarterTrackingResponse {
        source: STARTER_TRACKING_SOURCE,
        customer_route: STARTER_TRACKING_CUSTOMER_ROUTE,
        empty: tracking.is_empty(),
        tracking,
        stable_errors: vec![
            "authentication_required",
            "starter_tms_company_scope_required",
            "database_unconfigured",
            "starter_tms_tracking_query_failed",
        ],
        audit_evidence: STARTER_TRACKING_AUDIT_EVIDENCE,
    })
    .into_response()
}

async fn starter_tracking_rows(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<StarterTrackingRow>, sqlx::Error> {
    sqlx::query_as::<_, StarterTrackingRow>(STARTER_TRACKING_SQL)
        .bind(company_name)
        .bind(STARTER_TRACKING_LOAD_SOURCE_LABEL)
        .bind(limit)
        .fetch_all(db)
        .await
}

fn starter_tracking_item(row: StarterTrackingRow) -> StarterTrackingItem {
    let lifecycle = starter_tracking_lifecycle_label(&row);
    let evidence_state = starter_tracking_evidence_state(&row, lifecycle);

    StarterTrackingItem {
        load_id: row.load_id,
        load_number: starter_tracking_safe_text(Some(&row.load_number), "Load pending"),
        customer_reference: starter_tracking_safe_text(
            row.customer_reference.as_deref(),
            "Reference pending",
        ),
        lifecycle_label: if evidence_state == "partial" || evidence_state == "missing" {
            "Needs update"
        } else {
            lifecycle
        },
        eta: starter_tracking_safe_text(row.eta.as_deref(), "Needs update"),
        check_call_note: starter_tracking_safe_text(row.check_call_note.as_deref(), "Needs update"),
        customer_safe_next_action: starter_tracking_next_action(evidence_state, lifecycle),
        evidence_state,
        audit_evidence: STARTER_TRACKING_AUDIT_EVIDENCE,
    }
}

fn starter_tracking_lifecycle_label(row: &StarterTrackingRow) -> &'static str {
    let evidence = format!(
        "{} {} {}",
        row.status,
        row.tracking_state.as_deref().unwrap_or_default(),
        row.stloads_state.as_deref().unwrap_or_default()
    )
    .to_ascii_lowercase();

    if evidence.contains("delivered")
        || evidence.contains("delivery_complete")
        || evidence.contains("pod_received")
        || evidence.contains("closed")
    {
        "Delivered"
    } else if evidence.contains("in transit")
        || evidence.contains("in_transit")
        || evidence.contains("dispatched")
        || evidence.contains("picked")
        || evidence.contains("departed")
        || evidence.contains("enroute")
        || evidence.contains("in progress")
    {
        "In progress"
    } else if evidence.contains("booked")
        || evidence.contains("accepted")
        || evidence.contains("covered")
        || evidence.contains("posted")
    {
        "Booked"
    } else if evidence.contains("submitted")
        || evidence.contains("queued")
        || evidence.contains("waiting")
        || evidence.contains("pending")
    {
        "Submitted"
    } else if evidence.contains("created")
        || evidence.contains("draft")
        || evidence.contains("new")
        || evidence.contains("open")
    {
        "Created"
    } else {
        "Needs update"
    }
}

fn starter_tracking_evidence_state(row: &StarterTrackingRow, lifecycle: &str) -> &'static str {
    if lifecycle == "Delivered" {
        return "complete";
    }
    let eta_present = trimmed_or_none(row.eta.as_deref()).is_some();
    let note_present = row
        .check_call_note
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .is_some();
    let tracking_present = row
        .tracking_state
        .as_deref()
        .and_then(|value| trimmed_or_none(Some(value)))
        .is_some()
        || row
            .stloads_state
            .as_deref()
            .and_then(|value| trimmed_or_none(Some(value)))
            .is_some();

    if !tracking_present && lifecycle != "Created" {
        "missing"
    } else if matches!(lifecycle, "In progress" | "Booked" | "Submitted")
        && (!eta_present || !note_present)
    {
        "partial"
    } else {
        "complete"
    }
}

fn starter_tracking_next_action(evidence_state: &str, lifecycle: &str) -> &'static str {
    match (evidence_state, lifecycle) {
        ("complete", "Delivered") => "Review delivery documents.",
        ("complete", "Created") => "Submit the load when ready.",
        ("complete", "Submitted") => "Watch for booking confirmation.",
        ("complete", "Booked") => "Watch for dispatch and ETA.",
        ("complete", "In progress") => "Watch ETA and check-call updates.",
        ("partial", _) | ("missing", _) => "Contact support for a customer-safe update.",
        _ => "Contact support for a customer-safe update.",
    }
}

fn starter_tracking_safe_text(value: Option<&str>, fallback: &str) -> String {
    trimmed_or_none(value)
        .map(|value| value.chars().take(160).collect())
        .unwrap_or_else(|| fallback.to_string())
}

fn trimmed_or_none(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn starter_company_scope(user: &AuthUser) -> Option<&str> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracking_row(status: &str, tracking_state: Option<&str>) -> StarterTrackingRow {
        StarterTrackingRow {
            load_id: Uuid::from_u128(42),
            load_number: "SAB-42".to_string(),
            status: status.to_string(),
            customer_reference: Some("REF-42".to_string()),
            eta: Some("Today 17:00".to_string()),
            check_call_note: Some("Driver checked in.".to_string()),
            tracking_state: tracking_state.map(str::to_string),
            stloads_state: None,
        }
    }

    #[test]
    fn starter_tracking_maps_internal_evidence_to_safe_lifecycle_labels() {
        for (status, tracking_state, label) in [
            ("created", None, "Created"),
            ("submitted", Some("queued_for_stloads"), "Submitted"),
            ("open", Some("booked_on_stloads"), "Booked"),
            ("open", Some("dispatched_in_transit"), "In progress"),
            ("delivered", Some("pod_received"), "Delivered"),
            ("unknown_internal_state", None, "Needs update"),
        ] {
            let row = tracking_row(status, tracking_state);
            assert_eq!(starter_tracking_lifecycle_label(&row), label);
        }
    }

    #[test]
    fn starter_tracking_partial_or_missing_evidence_becomes_needs_update() {
        let mut row = tracking_row("open", Some("dispatched_in_transit"));
        row.eta = None;

        let item = starter_tracking_item(row);

        assert_eq!(item.lifecycle_label, "Needs update");
        assert_eq!(item.eta, "Needs update");
        assert_eq!(
            item.customer_safe_next_action,
            "Contact support for a customer-safe update."
        );
    }

    #[test]
    fn starter_tracking_route_contract_is_source_scoped_and_redacted() {
        let source = include_str!("starter_tracking.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            "load_events.event_type = 'load_created'",
            "STARTER_TRACKING_LOAD_SOURCE_LABEL",
            "require_starter_tms_entitlement",
            "StarterTmsPremiumAction::TrackingLite",
            "starter_tms_company_scope_required",
            "starter_tms_tracking_query_failed",
            "company_scoped_starter_tracking_lite_snapshot",
        ] {
            assert!(production_source.contains(required), "missing {required}");
        }

        for forbidden in [
            "provider_payload",
            "webhook_payload",
            "tracking_provider_id",
            "driver_contact",
            "carrier_private",
            "stack trace",
            "select *",
        ] {
            assert!(!production_source.contains(forbidden), "leaked {forbidden}");
        }

        for documented in [
            "GET /api/starter-tms/tracking",
            "company_scoped_starter_tracking_lite_snapshot",
            "Created",
            "Submitted",
            "Booked",
            "In progress",
            "Delivered",
            "Needs update",
        ] {
            assert!(route_docs.contains(documented), "missing docs {documented}");
        }
    }
}
