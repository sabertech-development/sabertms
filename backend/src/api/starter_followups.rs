use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        starter_billing::{require_starter_tms_entitlement, StarterTmsPremiumAction},
    },
    state::AppState,
};

const STARTER_FOLLOWUPS_SOURCE: &str = "starter_tms";
const STARTER_FOLLOWUPS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_FOLLOWUPS_LOAD_SOURCE_LABEL: &str = "Starter TMS /tms";
const STARTER_FOLLOWUPS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_FOLLOWUPS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_FOLLOWUPS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_FOLLOWUPS_AUDIT_EVIDENCE: &str = "company_scoped_starter_follow_up_event";
const STARTER_FOLLOWUPS_DEFAULT_LIMIT: i64 = 25;
const STARTER_FOLLOWUPS_MAX_LIMIT: i64 = 50;

const STARTER_FOLLOWUPS_SQL: &str = r#"
    select
        loads.id as load_id,
        loads.load_number,
        loads.status,
        coalesce(reference_event.customer_reference, nullif(loads.load_number, '')) as customer_reference,
        coalesce(document_event.required_document_count, 0)::int as required_document_count,
        coalesce(upload_event.uploaded_document_count, 0)::int as uploaded_document_count,
        coalesce(tracking_event.tracking_event_count, 0)::int as tracking_event_count,
        coalesce(push_event.push_failed, false) as push_failed,
        coalesce(carrier_event.carrier_follow_up, false) as carrier_follow_up,
        loads.updated_at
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
        select jsonb_array_length(
            case
                when jsonb_typeof(coalesce(
                    create_event.event_data->'after'->'required_documents',
                    create_event.event_data->'required_documents',
                    '[]'::jsonb
                )) = 'array'
                then coalesce(
                    create_event.event_data->'after'->'required_documents',
                    create_event.event_data->'required_documents',
                    '[]'::jsonb
                )
                else '[]'::jsonb
            end
        ) as required_document_count
    ) document_event on true
    left join lateral (
        select count(*) as uploaded_document_count
        from starter_tms_documents
        where starter_tms_documents.load_id = loads.id
          and lower(starter_tms_documents.company_name) = lower(loads.company_name)
    ) upload_event on true
    left join lateral (
        select count(*) as tracking_event_count
        from load_events
        where load_events.load_id = loads.id
          and (
              load_events.event_type ilike '%tracking%'
              or load_events.event_type ilike '%check_call%'
              or load_events.event_type ilike '%eta%'
              or load_events.event_data ? 'customer_eta'
              or load_events.event_data ? 'check_call_note'
          )
    ) tracking_event on true
    left join lateral (
        select exists(
            select 1
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%stloads%'
                  or load_events.event_data ? 'push_status'
                  or load_events.event_data ? 'stloads_state'
              )
              and lower(coalesce(
                  load_events.event_data->>'customer_lifecycle',
                  load_events.event_data->>'push_status',
                  load_events.event_data->>'stloads_state',
                  load_events.event_data->>'status',
                  load_events.event_type
              )) like '%fail%'
        ) as push_failed
    ) push_event on true
    left join lateral (
        select exists(
            select 1
            from load_events
            where load_events.load_id = loads.id
              and (
                  load_events.event_type ilike '%carrier%'
                  or load_events.event_data->>'carrier_workflow_state' = 'broker_review_required'
                  or load_events.event_data ? 'carrier_follow_up'
              )
        ) as carrier_follow_up
    ) carrier_event on true
    where lower(loads.company_name) = lower($1)
    order by loads.updated_at desc, loads.id desc
    limit $3
"#;

pub fn starter_followups_routes() -> Router<AppState> {
    Router::new()
        .route("/follow-ups", get(get_starter_followups))
        .route(
            "/follow-ups/:follow_up_id/complete",
            post(complete_starter_followup),
        )
        .route(
            "/follow-ups/:follow_up_id/dismiss",
            post(dismiss_starter_followup),
        )
}

#[derive(Debug, Deserialize)]
struct StarterFollowUpsQuery {
    limit: Option<i64>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterFollowUpsResponse {
    source: &'static str,
    customer_route: &'static str,
    empty: bool,
    follow_ups: Vec<StarterFollowUpItem>,
    supported_types: Vec<StarterFollowUpType>,
    mutation_allowed: bool,
    stable_errors: Vec<&'static str>,
    audit_evidence: &'static str,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct StarterFollowUpActionResponse {
    source: &'static str,
    customer_route: &'static str,
    replayed: bool,
    follow_up: StarterFollowUpItem,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterFollowUpType {
    key: &'static str,
    label: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterFollowUpItem {
    follow_up_id: String,
    load_id: Uuid,
    load_number: String,
    customer_reference: String,
    follow_up_type: &'static str,
    label: &'static str,
    evidence_label: &'static str,
    status: String,
    action_available: bool,
    allowed_actions: Vec<&'static str>,
    next_action: &'static str,
    audit_evidence: &'static str,
}

#[derive(Debug, FromRow)]
struct StarterFollowUpLoadRow {
    load_id: Uuid,
    load_number: String,
    status: String,
    customer_reference: Option<String>,
    required_document_count: i32,
    uploaded_document_count: i32,
    tracking_event_count: i32,
    push_failed: bool,
    carrier_follow_up: bool,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct StarterFollowUpActionRow {
    follow_up_key: String,
    action: String,
    status_label: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct StarterFollowUpReplayRow {
    follow_up_key: String,
    action: String,
    status_label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StarterFollowUpAction {
    Complete,
    Dismiss,
}

impl StarterFollowUpAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Dismiss => "dismiss",
        }
    }

    fn status_label(self) -> &'static str {
        match self {
            Self::Complete => "Completed",
            Self::Dismiss => "Dismissed",
        }
    }

    fn event_type(self) -> &'static str {
        match self {
            Self::Complete => "starter_follow_up_completed",
            Self::Dismiss => "starter_follow_up_dismissed",
        }
    }
}

async fn get_starter_followups(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StarterFollowUpsQuery>,
) -> Response {
    let user = match starter_followups_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let limit = query
        .limit
        .unwrap_or(STARTER_FOLLOWUPS_DEFAULT_LIMIT)
        .clamp(1, STARTER_FOLLOWUPS_MAX_LIMIT);
    let rows = match starter_followup_load_rows(db, &company_name, limit).await {
        Ok(rows) => rows,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_followups_query_failed",
            )
        }
    };
    let actions = match starter_followup_actions_for_company(db, &company_name).await {
        Ok(actions) => actions,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_followups_query_failed",
            )
        }
    };
    let follow_ups = starter_followups_from_rows(rows, &actions);

    Json(StarterFollowUpsResponse {
        source: STARTER_FOLLOWUPS_SOURCE,
        customer_route: STARTER_FOLLOWUPS_CUSTOMER_ROUTE,
        empty: follow_ups.is_empty(),
        follow_ups,
        supported_types: starter_followup_types(),
        mutation_allowed: true,
        stable_errors: starter_followup_stable_errors(),
        audit_evidence: STARTER_FOLLOWUPS_AUDIT_EVIDENCE,
    })
    .into_response()
}

async fn complete_starter_followup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(follow_up_id): Path<String>,
) -> Response {
    mutate_starter_followup(
        state,
        headers,
        follow_up_id,
        StarterFollowUpAction::Complete,
    )
    .await
}

async fn dismiss_starter_followup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(follow_up_id): Path<String>,
) -> Response {
    mutate_starter_followup(state, headers, follow_up_id, StarterFollowUpAction::Dismiss).await
}

async fn mutate_starter_followup(
    state: AppState,
    headers: HeaderMap,
    follow_up_id: String,
    action: StarterFollowUpAction,
) -> Response {
    let user = match starter_followups_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = starter_followups_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_followups_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let parsed = match parse_starter_followup_id(&follow_up_id) {
        Some(parsed) => parsed,
        None => return api_error(StatusCode::BAD_REQUEST, "starter_tms_followup_invalid_id"),
    };

    if let Ok(Some(row)) = starter_followup_replay_row(db, &company_name, &idempotency_key).await {
        if let Ok(Some(follow_up)) =
            generated_starter_followup_by_key(db, &company_name, &row.follow_up_key).await
        {
            return Json(StarterFollowUpActionResponse {
                source: STARTER_FOLLOWUPS_SOURCE,
                customer_route: STARTER_FOLLOWUPS_CUSTOMER_ROUTE,
                replayed: true,
                follow_up: apply_starter_followup_action(follow_up, &row.action, &row.status_label),
                audit_evidence: STARTER_FOLLOWUPS_AUDIT_EVIDENCE,
            })
            .into_response();
        }
    }

    let Some(follow_up) =
        (match generated_starter_followup_by_key(db, &company_name, &follow_up_id).await {
            Ok(follow_up) => follow_up,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "starter_tms_followups_query_failed",
                )
            }
        })
    else {
        return api_error(StatusCode::NOT_FOUND, "starter_tms_followup_not_found");
    };
    if follow_up.load_id != parsed.0 || follow_up.follow_up_type != parsed.1 {
        return api_error(StatusCode::BAD_REQUEST, "starter_tms_followup_invalid_id");
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_followup_action_failed",
            )
        }
    };
    if insert_starter_followup_action(
        &mut tx,
        &company_name,
        &follow_up,
        action,
        user.id,
        &idempotency_key,
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_followup_action_failed",
        );
    }
    if insert_starter_followup_audit_event(&mut tx, &company_name, &follow_up, action, user.id)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_followup_audit_failed",
        );
    }
    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_followup_action_failed",
        );
    }

    Json(StarterFollowUpActionResponse {
        source: STARTER_FOLLOWUPS_SOURCE,
        customer_route: STARTER_FOLLOWUPS_CUSTOMER_ROUTE,
        replayed: false,
        follow_up: apply_starter_followup_action(follow_up, action.as_str(), action.status_label()),
        audit_evidence: STARTER_FOLLOWUPS_AUDIT_EVIDENCE,
    })
    .into_response()
}

async fn starter_followups_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    let user = require_user(state, headers).await?;
    require_starter_tms_entitlement(state, &user, StarterTmsPremiumAction::FollowUpsLite).await?;
    Ok(user)
}

async fn starter_followup_load_rows(
    db: &PgPool,
    company_name: &str,
    limit: i64,
) -> Result<Vec<StarterFollowUpLoadRow>, sqlx::Error> {
    sqlx::query_as::<_, StarterFollowUpLoadRow>(STARTER_FOLLOWUPS_SQL)
        .bind(company_name)
        .bind(STARTER_FOLLOWUPS_LOAD_SOURCE_LABEL)
        .bind(limit)
        .fetch_all(db)
        .await
}

async fn starter_followup_actions_for_company(
    db: &PgPool,
    company_name: &str,
) -> Result<HashMap<String, StarterFollowUpActionRow>, sqlx::Error> {
    let rows = sqlx::query_as::<_, StarterFollowUpActionRow>(
        r#"
        select distinct on (follow_up_key)
            follow_up_key, action, status_label, created_at
        from starter_tms_follow_up_actions
        where lower(company_name) = lower($1)
        order by follow_up_key, created_at desc, id desc
        "#,
    )
    .bind(company_name)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| (row.follow_up_key.clone(), row))
        .collect())
}

async fn generated_starter_followup_by_key(
    db: &PgPool,
    company_name: &str,
    follow_up_key: &str,
) -> Result<Option<StarterFollowUpItem>, sqlx::Error> {
    let rows = starter_followup_load_rows(db, company_name, STARTER_FOLLOWUPS_MAX_LIMIT).await?;
    let actions = starter_followup_actions_for_company(db, company_name).await?;
    Ok(starter_followups_from_rows(rows, &actions)
        .into_iter()
        .find(|follow_up| follow_up.follow_up_id == follow_up_key))
}

async fn starter_followup_replay_row(
    db: &PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<Option<StarterFollowUpReplayRow>, sqlx::Error> {
    sqlx::query_as::<_, StarterFollowUpReplayRow>(
        r#"
        select follow_up_key, action, status_label
        from starter_tms_follow_up_actions
        where lower(company_name) = lower($1)
          and idempotency_key = $2
        order by created_at desc, id desc
        limit 1
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_optional(db)
    .await
}

async fn insert_starter_followup_action(
    tx: &mut Transaction<'_, Postgres>,
    company_name: &str,
    follow_up: &StarterFollowUpItem,
    action: StarterFollowUpAction,
    user_id: Uuid,
    idempotency_key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into starter_tms_follow_up_actions (
            id, company_name, load_id, follow_up_key, follow_up_type, action,
            status_label, acted_by_user_id, idempotency_key
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(follow_up.load_id)
    .bind(&follow_up.follow_up_id)
    .bind(follow_up.follow_up_type)
    .bind(action.as_str())
    .bind(action.status_label())
    .bind(user_id)
    .bind(idempotency_key)
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

async fn insert_starter_followup_audit_event(
    tx: &mut Transaction<'_, Postgres>,
    company_name: &str,
    follow_up: &StarterFollowUpItem,
    action: StarterFollowUpAction,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5::jsonb)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(follow_up.load_id)
    .bind(action.event_type())
    .bind(user_id)
    .bind(
        json!({
            "company_scope": "session_company_only",
            "company_name_present": !company_name.trim().is_empty(),
            "route": "POST /api/starter-tms/follow-ups/:follow_up_id/action",
            "customer_route": STARTER_FOLLOWUPS_CUSTOMER_ROUTE,
            "follow_up_id": follow_up.follow_up_id,
            "follow_up_type": follow_up.follow_up_type,
            "action": action.as_str(),
            "status_label": action.status_label(),
            "audit_evidence": STARTER_FOLLOWUPS_AUDIT_EVIDENCE
        })
        .to_string(),
    )
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

fn starter_followups_from_rows(
    rows: Vec<StarterFollowUpLoadRow>,
    actions: &HashMap<String, StarterFollowUpActionRow>,
) -> Vec<StarterFollowUpItem> {
    rows.into_iter()
        .flat_map(|row| starter_followups_from_row(row, actions))
        .collect()
}

fn starter_followups_from_row(
    row: StarterFollowUpLoadRow,
    actions: &HashMap<String, StarterFollowUpActionRow>,
) -> Vec<StarterFollowUpItem> {
    let mut follow_ups = Vec::new();
    if row.required_document_count > row.uploaded_document_count {
        follow_ups.push(starter_followup_item(
            &row,
            "missing_document",
            "Missing document",
            "Starter document checklist",
            "Upload or attach the missing Starter document.",
        ));
    }
    if row.tracking_event_count == 0 && !starter_followup_status_delivered(&row.status) {
        follow_ups.push(starter_followup_item(
            &row,
            "check_call",
            "Check call",
            "Tracking Lite needs an update",
            "Check the shipment status or contact support.",
        ));
    }
    if row.push_failed {
        follow_ups.push(starter_followup_item(
            &row,
            "push_failed",
            "Push failed",
            "STLoads push evidence",
            "Retry or queue the STLoads action from the Push panel.",
        ));
    }
    if !starter_followup_status_delivered(&row.status) {
        follow_ups.push(starter_followup_item(
            &row,
            "customer_update",
            "Customer update",
            "Starter load status",
            "Share the current customer-safe status.",
        ));
    }
    if row.carrier_follow_up {
        follow_ups.push(starter_followup_item(
            &row,
            "carrier_follow_up",
            "Carrier follow-up",
            "Broker carrier review evidence",
            "Review carrier interest before dispatch.",
        ));
    }

    follow_ups
        .into_iter()
        .map(|follow_up| {
            actions
                .get(&follow_up.follow_up_id)
                .map(|action| {
                    apply_starter_followup_action(
                        follow_up.clone(),
                        &action.action,
                        &action.status_label,
                    )
                })
                .unwrap_or(follow_up)
        })
        .collect()
}

fn starter_followup_item(
    row: &StarterFollowUpLoadRow,
    follow_up_type: &'static str,
    label: &'static str,
    evidence_label: &'static str,
    next_action: &'static str,
) -> StarterFollowUpItem {
    StarterFollowUpItem {
        follow_up_id: starter_followup_key(row.load_id, follow_up_type),
        load_id: row.load_id,
        load_number: safe_followup_text(Some(&row.load_number), "Starter load"),
        customer_reference: safe_followup_text(
            row.customer_reference.as_deref(),
            "Reference pending",
        ),
        follow_up_type,
        label,
        evidence_label,
        status: "Open".to_string(),
        action_available: true,
        allowed_actions: vec!["complete", "dismiss"],
        next_action,
        audit_evidence: STARTER_FOLLOWUPS_AUDIT_EVIDENCE,
    }
}

fn apply_starter_followup_action(
    mut follow_up: StarterFollowUpItem,
    action: &str,
    status_label: &str,
) -> StarterFollowUpItem {
    follow_up.status = match action {
        "complete" => "Completed".to_string(),
        "dismiss" => "Dismissed".to_string(),
        _ => safe_followup_text(Some(status_label), "Open"),
    };
    follow_up.action_available = false;
    follow_up.allowed_actions.clear();
    follow_up.next_action = "No further action is needed in Starter.";
    follow_up
}

fn starter_followup_key(load_id: Uuid, follow_up_type: &str) -> String {
    format!(
        "starter-follow-up-{}-{}",
        load_id.simple(),
        follow_up_type.replace('_', "-")
    )
}

fn parse_starter_followup_id(value: &str) -> Option<(Uuid, &'static str)> {
    let value = value.trim();
    let remainder = value.strip_prefix("starter-follow-up-")?;
    let (id_part, type_part) = remainder.split_once('-')?;
    if id_part.len() != 32 {
        return None;
    }
    let load_id = Uuid::parse_str(id_part).ok()?;
    let follow_up_type = match type_part {
        "missing-document" => "missing_document",
        "check-call" => "check_call",
        "push-failed" => "push_failed",
        "customer-update" => "customer_update",
        "carrier-follow-up" => "carrier_follow_up",
        _ => return None,
    };
    Some((load_id, follow_up_type))
}

fn starter_followup_status_delivered(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "delivered" | "closed" | "complete" | "completed" | "cancelled" | "canceled"
    )
}

fn starter_followup_types() -> Vec<StarterFollowUpType> {
    vec![
        StarterFollowUpType {
            key: "missing_document",
            label: "Missing document",
        },
        StarterFollowUpType {
            key: "check_call",
            label: "Check call",
        },
        StarterFollowUpType {
            key: "push_failed",
            label: "Push failed",
        },
        StarterFollowUpType {
            key: "customer_update",
            label: "Customer update",
        },
        StarterFollowUpType {
            key: "carrier_follow_up",
            label: "Carrier follow-up",
        },
    ]
}

fn starter_followup_stable_errors() -> Vec<&'static str> {
    vec![
        "authentication_required",
        "starter_tms_company_scope_required",
        "database_unconfigured",
        "starter_tms_followups_query_failed",
        "starter_tms_followup_invalid_id",
        "starter_tms_followup_not_found",
        "starter_tms_followup_csrf_required",
        "starter_tms_followup_idempotency_required",
        "starter_tms_followup_idempotency_invalid",
        "starter_tms_followup_action_failed",
        "starter_tms_followup_audit_failed",
    ]
}

fn starter_followups_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    let valid = headers
        .get(STARTER_FOLLOWUPS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(|value| value == STARTER_FOLLOWUPS_CSRF_TOKEN)
        .unwrap_or(false);
    if valid {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "starter_tms_followup_csrf_required",
        ))
    }
}

fn starter_followups_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let Some(value) = headers
        .get(STARTER_FOLLOWUPS_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_followup_idempotency_required",
        ));
    };
    if value.len() > 120 || value.chars().any(|ch| ch.is_control()) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_followup_idempotency_invalid",
        ));
    }
    Ok(value.to_string())
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .map(str::to_string)
}

fn safe_followup_text(value: Option<&str>, fallback: &str) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{header, Request, StatusCode},
    };
    use tower::ServiceExt;

    use crate::{
        config::AppConfig, loadboard::client::LoadboardClient, middleware::rate_limit::RateLimiter,
        state::AppState,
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

    fn followup_row() -> StarterFollowUpLoadRow {
        StarterFollowUpLoadRow {
            load_id: Uuid::from_u128(0x11111111111111111111111111111111),
            load_number: "SL-100".to_string(),
            status: "entered".to_string(),
            customer_reference: Some("REF-100".to_string()),
            required_document_count: 2,
            uploaded_document_count: 1,
            tracking_event_count: 0,
            push_failed: true,
            carrier_follow_up: true,
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn starter_followups_generate_only_lite_types_from_safe_evidence() {
        let follow_ups = starter_followups_from_row(followup_row(), &HashMap::new());
        let labels = follow_ups
            .iter()
            .map(|follow_up| follow_up.label)
            .collect::<Vec<_>>();

        assert_eq!(
            labels,
            vec![
                "Missing document",
                "Check call",
                "Push failed",
                "Customer update",
                "Carrier follow-up",
            ]
        );
        assert!(follow_ups
            .iter()
            .all(|follow_up| follow_up.action_available));
        assert!(follow_ups
            .iter()
            .all(|follow_up| follow_up.allowed_actions == vec!["complete", "dismiss"]));
    }

    #[test]
    fn starter_followup_complete_or_dismiss_makes_action_read_only() {
        let follow_up = starter_followups_from_row(followup_row(), &HashMap::new())
            .into_iter()
            .find(|follow_up| follow_up.follow_up_type == "missing_document")
            .expect("missing document follow-up");
        let completed = apply_starter_followup_action(follow_up.clone(), "complete", "Completed");
        let dismissed = apply_starter_followup_action(follow_up, "dismiss", "Dismissed");

        assert_eq!(completed.status, "Completed");
        assert_eq!(dismissed.status, "Dismissed");
        assert!(!completed.action_available);
        assert!(completed.allowed_actions.is_empty());
        assert_eq!(
            completed.next_action,
            "No further action is needed in Starter."
        );
    }

    #[test]
    fn starter_followup_id_is_safe_and_parseable() {
        let load_id = Uuid::from_u128(0x11111111111111111111111111111111);
        let key = starter_followup_key(load_id, "carrier_follow_up");

        assert_eq!(
            key,
            "starter-follow-up-11111111111111111111111111111111-carrier-follow-up"
        );
        assert_eq!(
            parse_starter_followup_id(&key),
            Some((load_id, "carrier_follow_up"))
        );
        assert!(parse_starter_followup_id("/tasks/1").is_none());
    }

    #[test]
    fn starter_followups_contract_is_customer_safe_and_logged() {
        let routes = include_str!("../../../apiroutes.md");
        let response = StarterFollowUpsResponse {
            source: STARTER_FOLLOWUPS_SOURCE,
            customer_route: STARTER_FOLLOWUPS_CUSTOMER_ROUTE,
            empty: false,
            follow_ups: starter_followups_from_row(followup_row(), &HashMap::new()),
            supported_types: starter_followup_types(),
            mutation_allowed: true,
            stable_errors: starter_followup_stable_errors(),
            audit_evidence: STARTER_FOLLOWUPS_AUDIT_EVIDENCE,
        };
        let payload = serde_json::to_string(&response).expect("followups json");

        assert!(routes.contains("Starter Tasks Lite route contract"));
        assert!(routes.contains("GET /api/starter-tms/follow-ups"));
        assert!(routes.contains("POST /api/starter-tms/follow-ups/:follow_up_id/complete"));
        assert!(response
            .supported_types
            .iter()
            .any(|kind| kind.label == "Carrier follow-up"));
        assert!(response
            .stable_errors
            .contains(&"starter_tms_followup_csrf_required"));

        for forbidden in [
            "/tasks",
            "task_queue",
            "automation",
            "sla_policy",
            "provider_payload",
            "private_note",
            "Feature Library",
            "SQL",
            "stack",
            "margin",
            "cost",
            "company_name",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter Follow-ups Lite leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_followups_sql_is_company_and_starter_source_scoped() {
        assert!(STARTER_FOLLOWUPS_SQL.contains("where lower(loads.company_name) = lower($1)"));
        assert!(STARTER_FOLLOWUPS_SQL.contains("load_events.event_type = 'load_created'"));
        assert!(STARTER_FOLLOWUPS_SQL.contains("source_label"));
        assert_eq!(STARTER_FOLLOWUPS_LOAD_SOURCE_LABEL, "Starter TMS /tms");
    }

    #[tokio::test]
    async fn starter_followups_route_requires_authenticated_session() {
        let app = starter_followups_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/follow-ups")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&header::HeaderValue::from_static("application/json"))
        );
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(body.to_vec()).expect("utf8");
        assert!(body.contains("authentication_required"));
    }
}
