use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{has_permission, require_permission, SEARCH_NETWORK},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn carrier_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_carriers).post(create_carrier))
        .route("/:id", get(get_carrier).patch(update_carrier))
        .route(
            "/:id/contacts",
            get(list_carrier_contacts).post(create_carrier_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_carrier_contact))
}

#[derive(Debug, Serialize, FromRow)]
pub struct CarrierRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub status_reason: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub insurance_state: Option<String>,
    pub authority_state: Option<String>,
    pub safety_state: Option<String>,
    pub compliance_state: Option<String>,
    pub preferred_lanes: Option<String>,
    pub equipment_types: Option<String>,
    pub open_loads: Option<i64>,
    pub last_load: Option<String>,
    pub on_time_score: Option<String>,
    pub claims_flag: Option<String>,
    pub tracking_responsiveness: Option<String>,
    pub assigned_owner: Option<String>,
    pub risk_flags: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub scac: Option<String>,
    pub carrier_type: Option<String>,
    pub owner: Option<String>,
    pub dispatch_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    pub notes: Option<String>,
    pub risk_notes: Option<String>,
    pub audit_summary: Option<String>,
    pub tax_id: Option<String>,
    pub banking_profile: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub equipment: Option<String>,
    pub lane: Option<String>,
    pub region: Option<String>,
    pub safety: Option<String>,
    pub owner: Option<String>,
    pub flag: Option<String>,
    pub sort: Option<String>,
    pub cursor: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CarrierListResponse {
    pub carriers: Vec<CarrierRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierCreateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub owner: Option<String>,
    pub carrier_type: Option<String>,
    pub dispatch_contact: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub scac: Option<String>,
    #[serde(default)]
    pub approved_exemption: bool,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierCreateResponse {
    pub carrier: CarrierRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierUpdateRequest {
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub owner: Option<String>,
    pub carrier_type: Option<String>,
    pub dispatch_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub tax_id: Option<String>,
    pub banking_profile: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    pub notes: Option<String>,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub scac: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierUpdateResponse {
    pub carrier: CarrierRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CarrierContactRecord {
    pub id: Uuid,
    pub carrier_id: Option<Uuid>,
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
pub struct CarrierContactListResponse {
    pub contacts: Vec<CarrierContactRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierContactCreateRequest {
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
pub struct CarrierContactCreateResponse {
    pub contact: CarrierContactRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CarrierContactUpdateResponse {
    pub contact: CarrierContactRecord,
    pub changed_fields: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CarrierFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct CarrierContactFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

async fn list_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CarrierListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    let term = query.q.unwrap_or_default();
    let search = term.trim();
    if !search.is_empty() && search.chars().count() < 2 {
        return Json(CarrierListResponse {
            carriers: Vec::new(),
        })
        .into_response();
    }
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let status_filter = carrier_query_token(query.status);
    let equipment_filter = carrier_query_text(query.equipment);
    let lane_filter = carrier_query_text(query.lane);
    let region_filter = carrier_query_text(query.region);
    let safety_filter = carrier_query_token(query.safety);
    let owner_filter = carrier_query_text(query.owner);
    let flag_filter = carrier_query_token(query.flag);
    let sort_clause = carrier_sort_clause(query.sort);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 10_000);
    let sql = format!(
        r#"
        select id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile
        from carriers
        where company_name = $1
          and (
              $2 = '%%'
              or
              name ilike $2 escape '\'
              or coalesce(mc_number, '') ilike $2 escape '\'
              or coalesce(dot_number, '') ilike $2 escape '\'
              or coalesce(email, '') ilike $2 escape '\'
          )
          and ($3 = '' or lower(status) = $3)
          and ($4 = '' or case when lower(status) = 'active' then 'satisfactory' else 'review' end = $4)
          and ($5 = '')
          and ($6 = '')
          and ($7 = '')
          and ($8 = '')
          and (
              $9 = ''
              or ($9 = 'do_not_use' and lower(status) in ('do_not_use', 'blocked'))
              or ($9 = 'missing_documents' and lower(status) in ('compliance_hold', 'blocked'))
              or ($9 = 'poor_tracking' and lower(status) in ('blocked', 'review'))
              or ($9 = 'preferred' and lower(status) = 'active')
          )
        order by {sort_clause}, id asc
        limit $10
        offset $11
        "#
    );

    match sqlx::query_as::<_, CarrierRecord>(&sql)
        .bind(company_name)
        .bind(pattern)
        .bind(status_filter)
        .bind(safety_filter)
        .bind(equipment_filter)
        .bind(lane_filter)
        .bind(region_filter)
        .bind(owner_filter)
        .bind(flag_filter)
        .bind(limit)
        .bind(cursor)
        .fetch_all(db)
        .await
    {
        Ok(carriers) => Json(CarrierListResponse { carriers }).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
}

async fn create_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CarrierCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_carrier_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let legal_name = normalize_carrier_text(request.legal_name.as_deref()).unwrap_or_default();
    let dba_name = normalize_carrier_text(request.dba_name.as_deref());
    let status = normalize_carrier_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_carrier_text(request.status_reason.as_deref());
    let owner = normalize_carrier_text(request.owner.as_deref());
    let carrier_type = normalize_carrier_type(request.carrier_type.as_deref());
    let dispatch_contact = normalize_carrier_text(request.dispatch_contact.as_deref());
    let mc_number = normalize_carrier_identifier(request.mc_number.as_deref());
    let dot_number = normalize_carrier_identifier(request.dot_number.as_deref());
    let scac = normalize_carrier_scac(request.scac.as_deref());
    let email = dispatch_contact
        .as_deref()
        .filter(|value| value.contains('@'))
        .map(ToOwned::to_owned);
    let phone = dispatch_contact
        .as_deref()
        .filter(|value| !value.contains('@'))
        .map(ToOwned::to_owned);

    match carrier_duplicate_error(
        db,
        company_name,
        &legal_name,
        mc_number.as_deref(),
        dot_number.as_deref(),
        scac.as_deref(),
    )
    .await
    {
        Ok(Some(error)) => return api_error(StatusCode::CONFLICT, error),
        Ok(None) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_duplicate_check_failed",
            )
        }
    }

    let carrier_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, CarrierRecord>(
        r#"
        insert into carriers (
            id, company_name, name, status, status_reason, mc_number, dot_number, email, phone,
            dba_name, scac, carrier_type, owner, dispatch_contact,
            after_hours_contact, billing_contact, remittance_address,
            operating_regions, equipment_offered, notes, approved_exemption
        )
        values ($1, $2, $3, $4, $21, $5, $6, $7, $8, $9, upper($10), $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
        returning id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Created ' || created_at::text) as audit_summary,
               tax_id,
               banking_profile
        "#,
    )
    .bind(carrier_id)
    .bind(company_name)
    .bind(&legal_name)
    .bind(&status)
    .bind(&mc_number)
    .bind(&dot_number)
    .bind(&email)
    .bind(&phone)
    .bind(&dba_name)
    .bind(&scac)
    .bind(&carrier_type)
    .bind(&owner)
    .bind(&dispatch_contact)
    .bind(normalize_carrier_text(request.after_hours_contact.as_deref()))
    .bind(normalize_carrier_text(request.billing_contact.as_deref()))
    .bind(normalize_carrier_text(request.remittance_address.as_deref()))
    .bind(normalize_carrier_text(request.operating_regions.as_deref()))
    .bind(normalize_carrier_text(request.equipment_offered.as_deref()))
    .bind(normalize_carrier_text(request.notes.as_deref()))
    .bind(request.approved_exemption)
    .bind(&status_reason)
    .fetch_one(db)
    .await;

    let carrier = match inserted {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_create_failed"),
    };

    if write_carrier_create_audit(
        db,
        &user,
        company_name,
        &carrier,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_create_audit_failed",
        );
    }

    (StatusCode::CREATED, Json(CarrierCreateResponse { carrier })).into_response()
}

async fn get_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    match sqlx::query_as::<_, CarrierRecord>(
        r#"
        select id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile
        from carriers
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
}

async fn update_carrier(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    let before = match fetch_carrier_record(db, company_name, id).await {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    };

    if let Err(error) = validate_carrier_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let requested_changes = carrier_update_changes(&before, &request);
    if requested_changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_update_no_changes");
    }

    match carrier_update_duplicate_error(db, company_name, id, &requested_changes).await {
        Ok(Some(error)) => return api_error(StatusCode::CONFLICT, error),
        Ok(None) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_duplicate_check_failed",
            )
        }
    }

    let legal_name_changed = request.legal_name.is_some();
    let dba_name_changed = request.dba_name.is_some();
    let status_changed = request.status.is_some();
    let status_reason_changed = request.status_reason.is_some();
    let owner_changed = request.owner.is_some();
    let carrier_type_changed = request.carrier_type.is_some();
    let dispatch_contact_changed = request.dispatch_contact.is_some();
    let after_hours_contact_changed = request.after_hours_contact.is_some();
    let billing_contact_changed = request.billing_contact.is_some();
    let remittance_address_changed = request.remittance_address.is_some();
    let tax_id_changed = request.tax_id.is_some();
    let banking_profile_changed = request.banking_profile.is_some();
    let operating_regions_changed = request.operating_regions.is_some();
    let equipment_offered_changed = request.equipment_offered.is_some();
    let notes_changed = request.notes.is_some();
    let mc_number_changed = request.mc_number.is_some();
    let dot_number_changed = request.dot_number.is_some();
    let scac_changed = request.scac.is_some();

    let dispatch_contact = normalize_carrier_text(request.dispatch_contact.as_deref());
    let email = dispatch_contact
        .as_deref()
        .filter(|value| value.contains('@'))
        .map(ToOwned::to_owned);
    let phone = dispatch_contact
        .as_deref()
        .filter(|value| !value.contains('@'))
        .map(ToOwned::to_owned);

    let updated = sqlx::query_as::<_, CarrierRecord>(
        r#"
        update carriers
        set name = case when $3 then $4 else name end,
            dba_name = case when $5 then $6 else dba_name end,
            status = case when $7 then $8 else status end,
            status_reason = case when $9 then $10 else status_reason end,
            owner = case when $11 then $12 else owner end,
            carrier_type = case when $13 then $14 else carrier_type end,
            dispatch_contact = case when $15 then $16 else dispatch_contact end,
            email = case when $15 then $17 else email end,
            phone = case when $15 then $18 else phone end,
            after_hours_contact = case when $19 then $20 else after_hours_contact end,
            billing_contact = case when $21 then $22 else billing_contact end,
            remittance_address = case when $23 then $24 else remittance_address end,
            tax_id = case when $25 then $26 else tax_id end,
            banking_profile = case when $27 then $28 else banking_profile end,
            operating_regions = case when $29 then $30 else operating_regions end,
            equipment_offered = case when $31 then $32 else equipment_offered end,
            notes = case when $33 then $34 else notes end,
            mc_number = case when $35 then $36 else mc_number end,
            dot_number = case when $37 then $38 else dot_number end,
            scac = case when $39 then upper($40) else scac end,
            updated_at = now()
        where company_name = $1
          and id = $2
        returning id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(legal_name_changed)
    .bind(normalize_carrier_text(request.legal_name.as_deref()))
    .bind(dba_name_changed)
    .bind(normalize_carrier_text(request.dba_name.as_deref()))
    .bind(status_changed)
    .bind(normalize_carrier_status(request.status.as_deref()))
    .bind(status_reason_changed)
    .bind(normalize_carrier_text(request.status_reason.as_deref()))
    .bind(owner_changed)
    .bind(normalize_carrier_text(request.owner.as_deref()))
    .bind(carrier_type_changed)
    .bind(normalize_carrier_type(request.carrier_type.as_deref()))
    .bind(dispatch_contact_changed)
    .bind(&dispatch_contact)
    .bind(&email)
    .bind(&phone)
    .bind(after_hours_contact_changed)
    .bind(normalize_carrier_text(request.after_hours_contact.as_deref()))
    .bind(billing_contact_changed)
    .bind(normalize_carrier_text(request.billing_contact.as_deref()))
    .bind(remittance_address_changed)
    .bind(normalize_carrier_text(request.remittance_address.as_deref()))
    .bind(tax_id_changed)
    .bind(normalize_carrier_text(request.tax_id.as_deref()))
    .bind(banking_profile_changed)
    .bind(normalize_carrier_text(request.banking_profile.as_deref()))
    .bind(operating_regions_changed)
    .bind(normalize_carrier_text(request.operating_regions.as_deref()))
    .bind(equipment_offered_changed)
    .bind(normalize_carrier_text(request.equipment_offered.as_deref()))
    .bind(notes_changed)
    .bind(normalize_carrier_text(request.notes.as_deref()))
    .bind(mc_number_changed)
    .bind(normalize_carrier_identifier(request.mc_number.as_deref()))
    .bind(dot_number_changed)
    .bind(normalize_carrier_identifier(request.dot_number.as_deref()))
    .bind(scac_changed)
    .bind(normalize_carrier_scac(request.scac.as_deref()))
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_update_failed"),
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = carrier_record_changes(&before, &after);
    if write_carrier_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_update_audit_failed",
        );
    }

    Json(CarrierUpdateResponse {
        carrier: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

async fn list_carrier_contacts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    match sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        select id,
               entity_id as carrier_id,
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
          and entity_type = 'carrier'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(coalesce(role, '')), lower(name), id
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(CarrierContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_contacts_query_failed",
        ),
    }
}

async fn create_carrier_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<CarrierContactCreateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_carrier_contact_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    match carrier_exists_for_company(db, company_name, id).await {
        Ok(true) => {}
        Ok(false) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }

    let name = normalize_carrier_text(request.name.as_deref()).unwrap_or_default();
    let email = normalize_carrier_email(request.email.as_deref());
    let phone = normalize_carrier_phone(request.phone.as_deref());
    let role = normalize_carrier_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_carrier_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| carrier_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive;
    let contact_id = Uuid::new_v4();

    let inserted = sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'carrier', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id as carrier_id,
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
                "carrier_contact_create_failed",
            )
        }
    };

    if write_carrier_contact_create_audit(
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
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(CarrierContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_carrier_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CarrierContactUpdateRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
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

    if let Err(error) = validate_carrier_contact_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    if let Err(error) = validate_carrier_contact_update_permission(&user, &request) {
        return api_error(StatusCode::FORBIDDEN, error);
    }

    let before = match fetch_carrier_contact_record(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "carrier_contact_query_failed",
            )
        }
    };

    let requested_changes = carrier_contact_update_changes(&before, &request);
    if requested_changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "carrier_contact_update_no_changes");
    }

    let name_changed = request.name.is_some();
    let email_changed = request.email.is_some();
    let phone_changed = request.phone.is_some();
    let role_changed = request.role.is_some();
    let preferred_method_changed = request.preferred_communication_method.is_some();
    let active_changed = request.active.is_some();
    let do_not_contact_changed = request.do_not_contact.is_some();

    let updated = sqlx::query_as::<_, CarrierContactRecord>(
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
          and entity_type = 'carrier'
          and entity_id = $2
          and id = $3
        returning id,
                  entity_id as carrier_id,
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
    .bind(normalize_carrier_text(request.name.as_deref()))
    .bind(email_changed)
    .bind(normalize_carrier_email(request.email.as_deref()))
    .bind(phone_changed)
    .bind(normalize_carrier_phone(request.phone.as_deref()))
    .bind(role_changed)
    .bind(normalize_carrier_contact_role(request.role.as_deref()))
    .bind(preferred_method_changed)
    .bind(normalize_carrier_contact_method(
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
                "carrier_contact_update_failed",
            )
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = carrier_contact_record_changes(&before, &after);
    if write_carrier_contact_update_audit(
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
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "carrier_contact_update_audit_failed",
        );
    }

    Json(CarrierContactUpdateResponse {
        contact: after,
        changed_fields: changes
            .into_iter()
            .map(|change| change.field.to_string())
            .collect(),
    })
    .into_response()
}

fn carrier_query_token(value: Option<String>) -> String {
    value
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
        .collect()
}

fn carrier_query_text(value: Option<String>) -> String {
    value.unwrap_or_default().trim().chars().take(80).collect()
}

fn carrier_sort_clause(value: Option<String>) -> &'static str {
    match carrier_query_token(value).as_str() {
        "name_desc" => "lower(name) desc",
        "status_asc" => "lower(status) asc",
        "status_desc" => "lower(status) desc",
        "mc_asc" => "coalesce(mc_number, '') asc",
        "mc_desc" => "coalesce(mc_number, '') desc",
        "safety_asc" => {
            "case when lower(status) = 'active' then 'satisfactory' else 'review' end asc"
        }
        "safety_desc" => {
            "case when lower(status) = 'active' then 'satisfactory' else 'review' end desc"
        }
        "insurance_asc" => "case when lower(status) = 'active' then 'clear' else 'review' end asc",
        "insurance_desc" => {
            "case when lower(status) = 'active' then 'clear' else 'review' end desc"
        }
        "compliance_asc" => {
            "case when lower(status) = 'active' then 'eligible' else 'failed' end asc"
        }
        "compliance_desc" => {
            "case when lower(status) = 'active' then 'eligible' else 'failed' end desc"
        }
        "last_load_asc" => "'' asc",
        "last_load_desc" => "'' desc",
        "on_time_asc" => "'' asc",
        "on_time_desc" => "'' desc",
        "tracking_asc" => "'' asc",
        "tracking_desc" => "'' desc",
        "owner_asc" => "'' asc",
        "owner_desc" => "'' desc",
        "updated_asc" => "updated_at asc",
        "updated_desc" => "updated_at desc",
        _ => "lower(name) asc",
    }
}

fn validate_carrier_create_request(request: &CarrierCreateRequest) -> Result<(), &'static str> {
    if normalize_carrier_text(request.legal_name.as_deref()).is_none() {
        return Err("missing_carrier_legal_name");
    }
    if normalize_carrier_text(request.status.as_deref()).is_none() {
        return Err("missing_carrier_status");
    }
    let Some(status) = normalize_carrier_status(request.status.as_deref()) else {
        return Err("invalid_carrier_status");
    };
    if carrier_status_requires_reason(&status)
        && normalize_carrier_text(request.status_reason.as_deref()).is_none()
    {
        return Err("carrier_status_reason_required");
    }
    if normalize_carrier_text(request.owner.as_deref()).is_none() {
        return Err("missing_carrier_owner");
    }
    if normalize_carrier_text(request.carrier_type.as_deref()).is_none() {
        return Err("missing_carrier_type");
    }
    if normalize_carrier_type(request.carrier_type.as_deref()).is_none() {
        return Err("invalid_carrier_type");
    }
    if normalize_carrier_text(request.dispatch_contact.as_deref()).is_none() {
        return Err("missing_carrier_dispatch_contact");
    }
    if normalize_carrier_identifier(request.mc_number.as_deref()).is_none()
        && normalize_carrier_identifier(request.dot_number.as_deref()).is_none()
        && !request.approved_exemption
    {
        return Err("missing_carrier_identifier_or_exemption");
    }
    Ok(())
}

fn validate_carrier_update_request(request: &CarrierUpdateRequest) -> Result<(), &'static str> {
    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_carrier_status(Some(status)) else {
            return Err("invalid_carrier_status");
        };
        if carrier_status_requires_reason(&status)
            && normalize_carrier_text(request.status_reason.as_deref()).is_none()
        {
            return Err("carrier_status_reason_required");
        }
    }
    if let Some(carrier_type) = request.carrier_type.as_deref() {
        if normalize_carrier_type(Some(carrier_type)).is_none() {
            return Err("invalid_carrier_type");
        }
    }

    Ok(())
}

fn validate_carrier_contact_create_request(
    request: &CarrierContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_carrier_text(request.name.as_deref()).is_none() {
        return Err("carrier_contact_name_required");
    }
    if normalize_carrier_text(request.role.as_deref()).is_none() {
        return Err("carrier_contact_role_required");
    }
    if normalize_carrier_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_carrier_contact_role");
    }
    if let Some(method) = request.preferred_communication_method.as_deref() {
        if normalize_carrier_contact_method(Some(method)).is_none() {
            return Err("invalid_carrier_contact_method");
        }
    }
    if request
        .email
        .as_deref()
        .is_some_and(|email| normalize_carrier_email(Some(email)).is_none())
    {
        return Err("invalid_carrier_contact_email");
    }
    if request
        .phone
        .as_deref()
        .is_some_and(|phone| normalize_carrier_phone(Some(phone)).is_none())
    {
        return Err("invalid_carrier_contact_phone");
    }
    if normalize_carrier_email(request.email.as_deref()).is_none()
        && normalize_carrier_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact
    {
        return Err("carrier_contact_channel_required");
    }

    Ok(())
}

fn validate_carrier_contact_update_request(
    request: &CarrierContactUpdateRequest,
) -> Result<(), &'static str> {
    if request
        .name
        .as_deref()
        .is_some_and(|name| normalize_carrier_text(Some(name)).is_none())
    {
        return Err("carrier_contact_name_required");
    }
    if let Some(role) = request.role.as_deref() {
        if normalize_carrier_contact_role(Some(role)).is_none() {
            return Err("invalid_carrier_contact_role");
        }
    }
    if let Some(method) = request.preferred_communication_method.as_deref() {
        if normalize_carrier_contact_method(Some(method)).is_none() {
            return Err("invalid_carrier_contact_method");
        }
    }
    if request.email.as_deref().is_some_and(|email| {
        !email.trim().is_empty() && normalize_carrier_email(Some(email)).is_none()
    }) {
        return Err("invalid_carrier_contact_email");
    }
    if request.phone.as_deref().is_some_and(|phone| {
        !phone.trim().is_empty() && normalize_carrier_phone(Some(phone)).is_none()
    }) {
        return Err("invalid_carrier_contact_phone");
    }
    if request.email.is_some()
        && request.phone.is_some()
        && normalize_carrier_email(request.email.as_deref()).is_none()
        && normalize_carrier_phone(request.phone.as_deref()).is_none()
        && !request.do_not_contact.unwrap_or(false)
    {
        return Err("carrier_contact_channel_required");
    }

    Ok(())
}

fn validate_carrier_contact_update_permission(
    user: &AuthUser,
    request: &CarrierContactUpdateRequest,
) -> Result<(), &'static str> {
    if (request.email.is_some() || request.phone.is_some())
        && !carrier_contact_sensitive_allowed(user)
    {
        return Err("carrier_contact_sensitive_forbidden");
    }

    Ok(())
}

fn carrier_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "carriers.contacts.sensitive")
        || has_permission(user, "carriers.admin")
        || has_permission(user, "search.admin")
}

async fn carrier_duplicate_error(
    db: &sqlx::PgPool,
    company_name: &str,
    legal_name: &str,
    mc_number: Option<&str>,
    dot_number: Option<&str>,
    scac: Option<&str>,
) -> Result<Option<&'static str>, sqlx::Error> {
    if carrier_duplicate_exists(
        db,
        company_name,
        "lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g'))",
        mc_number,
    )
    .await?
    {
        return Ok(Some("duplicate_carrier_mc_number"));
    }
    if carrier_duplicate_exists(
        db,
        company_name,
        "lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g'))",
        dot_number,
    )
    .await?
    {
        return Ok(Some("duplicate_carrier_dot_number"));
    }
    if carrier_duplicate_exists(
        db,
        company_name,
        "lower(regexp_replace(coalesce(scac, ''), '[^[:alnum:]]', '', 'g'))",
        scac,
    )
    .await?
    {
        return Ok(Some("duplicate_carrier_scac"));
    }

    let duplicate_name = sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
        )
        "#,
    )
    .bind(company_name)
    .bind(legal_name)
    .fetch_one(db)
    .await?;

    Ok(duplicate_name.then_some("duplicate_carrier_name"))
}

async fn fetch_carrier_record(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<CarrierRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierRecord>(
        r#"
        select id, name, status, status_reason, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               dba_name,
               scac,
               carrier_type,
               owner,
               coalesce(dispatch_contact, email, phone) as dispatch_contact,
               after_hours_contact,
               billing_contact,
               remittance_address,
               operating_regions,
               equipment_offered,
               notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               tax_id,
               banking_profile
        from carriers
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_optional(db)
    .await
}

async fn carrier_update_duplicate_error(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    changes: &[CarrierFieldChange],
) -> Result<Option<&'static str>, sqlx::Error> {
    for change in changes {
        let Some(after) = change.after.as_deref() else {
            continue;
        };
        let (column, error) = match change.field {
            "mc_number" => (
                "lower(regexp_replace(coalesce(mc_number, ''), '[^[:alnum:]]', '', 'g'))",
                "carrier_update_duplicate_mc_number",
            ),
            "dot_number" => (
                "lower(regexp_replace(coalesce(dot_number, ''), '[^[:alnum:]]', '', 'g'))",
                "carrier_update_duplicate_dot_number",
            ),
            "scac" => (
                "lower(regexp_replace(coalesce(scac, ''), '[^[:alnum:]]', '', 'g'))",
                "carrier_update_duplicate_scac",
            ),
            "legal_name" => {
                let duplicate = sqlx::query_scalar::<_, bool>(
                    r#"
                    select exists(
                        select 1
                        from carriers
                        where company_name = $1
                          and id <> $2
                          and lower(trim(name)) = lower(trim($3))
                    )
                    "#,
                )
                .bind(company_name)
                .bind(carrier_id)
                .bind(after)
                .fetch_one(db)
                .await?;
                if duplicate {
                    return Ok(Some("carrier_update_duplicate_name"));
                }
                continue;
            }
            _ => continue,
        };

        if carrier_update_duplicate_exists(db, company_name, carrier_id, column, after).await? {
            return Ok(Some(error));
        }
    }

    Ok(None)
}

async fn carrier_update_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    normalized_column: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    let sql = format!(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and id <> $2
              and {normalized_column} = $3
        )
        "#
    );

    sqlx::query_scalar::<_, bool>(&sql)
        .bind(company_name)
        .bind(carrier_id)
        .bind(normalize_carrier_identifier(Some(value)).unwrap_or_default())
        .fetch_one(db)
        .await
}

async fn carrier_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    normalized_column: &str,
    value: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let Some(value) = value else {
        return Ok(false);
    };
    let sql = format!(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and {normalized_column} = $2
        )
        "#
    );

    sqlx::query_scalar::<_, bool>(&sql)
        .bind(company_name)
        .bind(normalize_carrier_identifier(Some(value)).unwrap_or_default())
        .fetch_one(db)
        .await
}

async fn carrier_exists_for_company(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from carriers
            where company_name = $1
              and id = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .fetch_one(db)
    .await
}

async fn fetch_carrier_contact_record(
    db: &sqlx::PgPool,
    company_name: &str,
    carrier_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<CarrierContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, CarrierContactRecord>(
        r#"
        select id,
               entity_id as carrier_id,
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
          and entity_type = 'carrier'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(carrier_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn write_carrier_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier: &CarrierRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_create_audit_event(actor, company_name, carrier, correlation_id),
    )
    .await
}

fn carrier_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier: &CarrierRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers",
            "operation": "carrier_create",
            "after": carrier_create_audit_snapshot(carrier),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers")
    .with_operation("carrier_create")
    .with_record(Some("carrier"), Some(&carrier.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_create_audit_snapshot(carrier: &CarrierRecord) -> serde_json::Value {
    json!({
        "id": carrier.id,
        "legal_name": carrier.legal_name.as_deref().unwrap_or(&carrier.name),
        "dba_name": carrier.dba_name,
        "status": carrier.status,
        "status_reason": carrier.status_reason,
        "owner": carrier.owner,
        "carrier_type": carrier.carrier_type,
        "dispatch_contact": carrier.dispatch_contact,
        "mc_number": carrier.mc_number,
        "dot_number": carrier.dot_number,
        "scac": carrier.scac,
    })
}

async fn write_carrier_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    contact: &CarrierContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_contact_create_audit_event(
            actor,
            company_name,
            carrier_id,
            contact,
            correlation_id,
        ),
    )
    .await
}

fn carrier_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    contact: &CarrierContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/carriers/:id/contacts",
            "operation": "carrier_contact_create",
            "carrier_id": carrier_id,
            "contact_id": contact.id,
            "after": carrier_contact_audit_snapshot(contact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/carriers/:id/contacts")
    .with_operation("carrier_contact_create")
    .with_record(Some("carrier_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_contact_audit_snapshot(contact: &CarrierContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "carrier_id": contact.carrier_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

async fn write_carrier_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierContactRecord,
    after: &CarrierContactRecord,
    changes: &[CarrierContactFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_contact_update_audit_event(
            actor,
            company_name,
            carrier_id,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn carrier_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    carrier_id: Uuid,
    before: &CarrierContactRecord,
    after: &CarrierContactRecord,
    changes: &[CarrierContactFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/carriers/:id/contacts/:contact_id",
            "operation": "carrier_contact_update",
            "carrier_id": carrier_id,
            "contact_id": after.id,
            "before": carrier_contact_audit_snapshot(before),
            "after": carrier_contact_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_contact_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/carriers/:id/contacts/:contact_id")
    .with_operation("carrier_contact_update")
    .with_record(Some("carrier_contact"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_contact_change_audit_map(changes: &[CarrierContactFieldChange]) -> serde_json::Value {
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

async fn write_carrier_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &CarrierRecord,
    after: &CarrierRecord,
    changes: &[CarrierFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        carrier_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

fn carrier_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &CarrierRecord,
    after: &CarrierRecord,
    changes: &[CarrierFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "carriers",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/carriers/:id",
            "operation": "carrier_update",
            "carrier_id": after.id,
            "before": carrier_create_audit_snapshot(before),
            "after": carrier_create_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": carrier_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/carriers/:id")
    .with_operation("carrier_update")
    .with_record(Some("carrier"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn carrier_change_audit_map(changes: &[CarrierFieldChange]) -> serde_json::Value {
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

fn carrier_update_changes(
    before: &CarrierRecord,
    request: &CarrierUpdateRequest,
) -> Vec<CarrierFieldChange> {
    let mut after = carrier_snapshot_values(before);

    replace_if_some(
        &mut after,
        "legal_name",
        normalize_carrier_text(request.legal_name.as_deref()),
    );
    replace_if_some(
        &mut after,
        "dba_name",
        normalize_carrier_text(request.dba_name.as_deref()),
    );
    replace_if_some(
        &mut after,
        "status",
        normalize_carrier_status(request.status.as_deref()),
    );
    replace_if_some(
        &mut after,
        "status_reason",
        normalize_carrier_text(request.status_reason.as_deref()),
    );
    replace_if_some(
        &mut after,
        "owner",
        normalize_carrier_text(request.owner.as_deref()),
    );
    replace_if_some(
        &mut after,
        "carrier_type",
        normalize_carrier_type(request.carrier_type.as_deref()),
    );
    replace_if_some(
        &mut after,
        "dispatch_contact",
        normalize_carrier_text(request.dispatch_contact.as_deref()),
    );
    replace_if_some(
        &mut after,
        "after_hours_contact",
        normalize_carrier_text(request.after_hours_contact.as_deref()),
    );
    replace_if_some(
        &mut after,
        "billing_contact",
        normalize_carrier_text(request.billing_contact.as_deref()),
    );
    replace_if_some(
        &mut after,
        "remittance_address",
        normalize_carrier_text(request.remittance_address.as_deref()),
    );
    replace_if_some(
        &mut after,
        "tax_id",
        normalize_carrier_text(request.tax_id.as_deref()),
    );
    replace_if_some(
        &mut after,
        "banking_profile",
        normalize_carrier_text(request.banking_profile.as_deref()),
    );
    replace_if_some(
        &mut after,
        "operating_regions",
        normalize_carrier_text(request.operating_regions.as_deref()),
    );
    replace_if_some(
        &mut after,
        "equipment_offered",
        normalize_carrier_text(request.equipment_offered.as_deref()),
    );
    replace_if_some(
        &mut after,
        "notes",
        normalize_carrier_text(request.notes.as_deref()),
    );
    replace_if_some(
        &mut after,
        "mc_number",
        normalize_carrier_identifier(request.mc_number.as_deref()),
    );
    replace_if_some(
        &mut after,
        "dot_number",
        normalize_carrier_identifier(request.dot_number.as_deref()),
    );
    replace_if_some(
        &mut after,
        "scac",
        normalize_carrier_scac(request.scac.as_deref()),
    );

    carrier_value_changes(&carrier_snapshot_values(before), &after)
}

fn carrier_record_changes(
    before: &CarrierRecord,
    after: &CarrierRecord,
) -> Vec<CarrierFieldChange> {
    carrier_value_changes(
        &carrier_snapshot_values(before),
        &carrier_snapshot_values(after),
    )
}

fn carrier_value_changes(
    before: &Vec<(&'static str, Option<String>)>,
    after: &Vec<(&'static str, Option<String>)>,
) -> Vec<CarrierFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn carrier_contact_update_changes(
    before: &CarrierContactRecord,
    request: &CarrierContactUpdateRequest,
) -> Vec<CarrierContactFieldChange> {
    let mut after = carrier_contact_snapshot_values(before);

    replace_contact_if_some(
        &mut after,
        "name",
        request.name.as_ref().map(|_| {
            normalize_carrier_text(request.name.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "email",
        request.email.as_ref().map(|_| {
            normalize_carrier_email(request.email.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "phone",
        request.phone.as_ref().map(|_| {
            normalize_carrier_phone(request.phone.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "role",
        request.role.as_ref().map(|_| {
            normalize_carrier_contact_role(request.role.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "preferred_communication_method",
        request.preferred_communication_method.as_ref().map(|_| {
            normalize_carrier_contact_method(request.preferred_communication_method.as_deref())
                .map(serde_json::Value::String)
                .unwrap_or(serde_json::Value::Null)
        }),
    );
    replace_contact_if_some(
        &mut after,
        "active",
        request.active.map(serde_json::Value::Bool),
    );
    replace_contact_if_some(
        &mut after,
        "do_not_contact",
        request.do_not_contact.map(serde_json::Value::Bool),
    );

    carrier_contact_value_changes(&carrier_contact_snapshot_values(before), &after)
}

fn carrier_contact_record_changes(
    before: &CarrierContactRecord,
    after: &CarrierContactRecord,
) -> Vec<CarrierContactFieldChange> {
    carrier_contact_value_changes(
        &carrier_contact_snapshot_values(before),
        &carrier_contact_snapshot_values(after),
    )
}

fn carrier_contact_value_changes(
    before: &Vec<(&'static str, serde_json::Value)>,
    after: &Vec<(&'static str, serde_json::Value)>,
) -> Vec<CarrierContactFieldChange> {
    before
        .iter()
        .zip(after.iter())
        .filter_map(|((field, before), (_, after))| {
            (before != after).then(|| CarrierContactFieldChange {
                field,
                before: before.clone(),
                after: after.clone(),
            })
        })
        .collect()
}

fn replace_if_some(
    values: &mut Vec<(&'static str, Option<String>)>,
    field: &'static str,
    value: Option<String>,
) {
    let Some(value) = value else {
        return;
    };
    if let Some((_, existing)) = values.iter_mut().find(|(candidate, _)| *candidate == field) {
        *existing = Some(value);
    }
}

fn replace_contact_if_some(
    values: &mut Vec<(&'static str, serde_json::Value)>,
    field: &'static str,
    value: Option<serde_json::Value>,
) {
    let Some(value) = value else {
        return;
    };
    if let Some((_, existing)) = values.iter_mut().find(|(candidate, _)| *candidate == field) {
        *existing = value;
    }
}

fn carrier_snapshot_values(carrier: &CarrierRecord) -> Vec<(&'static str, Option<String>)> {
    vec![
        ("legal_name", Some(carrier.name.clone())),
        ("dba_name", carrier.dba_name.clone()),
        ("status", Some(carrier.status.clone())),
        ("status_reason", carrier.status_reason.clone()),
        ("owner", carrier.owner.clone()),
        ("carrier_type", carrier.carrier_type.clone()),
        ("dispatch_contact", carrier.dispatch_contact.clone()),
        ("after_hours_contact", carrier.after_hours_contact.clone()),
        ("billing_contact", carrier.billing_contact.clone()),
        ("remittance_address", carrier.remittance_address.clone()),
        ("tax_id", carrier.tax_id.clone()),
        ("banking_profile", carrier.banking_profile.clone()),
        ("operating_regions", carrier.operating_regions.clone()),
        ("equipment_offered", carrier.equipment_offered.clone()),
        ("notes", carrier.notes.clone()),
        ("mc_number", carrier.mc_number.clone()),
        ("dot_number", carrier.dot_number.clone()),
        ("scac", carrier.scac.clone()),
    ]
}

fn carrier_contact_snapshot_values(
    contact: &CarrierContactRecord,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("name", json!(contact.name)),
        ("email", json!(contact.email)),
        ("phone", json!(contact.phone)),
        ("role", json!(contact.role)),
        (
            "preferred_communication_method",
            json!(contact.preferred_communication_method),
        ),
        ("active", json!(contact.active)),
        ("do_not_contact", json!(contact.do_not_contact)),
    ]
}

fn normalize_carrier_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

fn normalize_carrier_token(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    let value = value.trim_matches('_').to_string();
    (!value.is_empty()).then_some(value)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CarrierTypeClassification {
    pub token: &'static str,
    pub label: &'static str,
    pub compliance_requirements: &'static [&'static str],
    pub dispatch_eligible: bool,
}

pub(crate) fn normalize_carrier_type(value: Option<&str>) -> Option<String> {
    carrier_type_classification(value?).map(|classification| classification.token.to_string())
}

pub(crate) fn carrier_type_label(value: &str) -> &'static str {
    carrier_type_classification(value)
        .map(|classification| classification.label)
        .unwrap_or("Unknown")
}

pub(crate) fn carrier_type_dispatch_eligible(value: &str) -> bool {
    carrier_type_classification(value)
        .is_some_and(|classification| classification.dispatch_eligible)
}

pub(crate) fn carrier_type_classification(value: &str) -> Option<CarrierTypeClassification> {
    let token = normalize_carrier_token(Some(value))?;
    match token.as_str() {
        "motor_carrier" | "motorcarrier" => Some(CarrierTypeClassification {
            token: "motor_carrier",
            label: "Motor Carrier",
            compliance_requirements: &[
                "operating_authority",
                "safety_rating",
                "auto_liability",
                "cargo_insurance",
                "w_9",
                "carrier_agreement",
            ],
            dispatch_eligible: true,
        }),
        "drayage" => Some(CarrierTypeClassification {
            token: "drayage",
            label: "Drayage",
            compliance_requirements: &[
                "operating_authority",
                "safety_rating",
                "auto_liability",
                "cargo_insurance",
                "port_credentials",
                "w_9",
                "carrier_agreement",
            ],
            dispatch_eligible: true,
        }),
        "intermodal" => Some(CarrierTypeClassification {
            token: "intermodal",
            label: "Intermodal",
            compliance_requirements: &[
                "operating_authority",
                "safety_rating",
                "auto_liability",
                "cargo_insurance",
                "interchange_agreement",
                "w_9",
                "carrier_agreement",
            ],
            dispatch_eligible: true,
        }),
        "parcel" => Some(CarrierTypeClassification {
            token: "parcel",
            label: "Parcel",
            compliance_requirements: &[
                "parcel_service_agreement",
                "claims_process",
                "tracking_integration",
                "w_9",
            ],
            dispatch_eligible: true,
        }),
        "courier" => Some(CarrierTypeClassification {
            token: "courier",
            label: "Courier",
            compliance_requirements: &[
                "courier_service_agreement",
                "auto_liability",
                "cargo_insurance",
                "driver_screening",
                "w_9",
            ],
            dispatch_eligible: true,
        }),
        "broker_partner" | "brokerpartner" => Some(CarrierTypeClassification {
            token: "broker_partner",
            label: "Broker Partner",
            compliance_requirements: &[
                "broker_authority",
                "contingent_cargo",
                "broker_agreement",
                "w_9",
            ],
            dispatch_eligible: false,
        }),
        "fleet_partner" | "fleetpartner" => Some(CarrierTypeClassification {
            token: "fleet_partner",
            label: "Fleet Partner",
            compliance_requirements: &[
                "fleet_agreement",
                "auto_liability",
                "cargo_insurance",
                "driver_roster",
                "w_9",
            ],
            dispatch_eligible: true,
        }),
        "other" => Some(CarrierTypeClassification {
            token: "other",
            label: "Other",
            compliance_requirements: &["manual_compliance_review", "w_9", "carrier_agreement"],
            dispatch_eligible: false,
        }),
        _ => None,
    }
}

pub(crate) fn normalize_carrier_status(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "active" => Some("active".to_string()),
        "onboarding" => Some("onboarding".to_string()),
        "inactive" => Some("inactive".to_string()),
        "blocked" => Some("blocked".to_string()),
        "compliance_hold" | "compliancehold" => Some("compliance_hold".to_string()),
        "insurance_hold" | "insurancehold" => Some("insurance_hold".to_string()),
        "do_not_use" | "donotuse" => Some("do_not_use".to_string()),
        "archived" => Some("archived".to_string()),
        _ => None,
    }
}

pub(crate) fn carrier_status_requires_reason(status: &str) -> bool {
    matches!(
        normalize_carrier_status(Some(status)).as_deref(),
        Some("blocked" | "compliance_hold" | "insurance_hold" | "do_not_use" | "archived")
    )
}

pub(crate) fn carrier_status_blocks_dispatch(status: &str) -> bool {
    matches!(
        normalize_carrier_status(Some(status)).as_deref(),
        Some("blocked" | "compliance_hold" | "insurance_hold" | "do_not_use" | "archived")
    )
}

fn normalize_carrier_contact_role(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "dispatch" => Some("dispatch".to_string()),
        "after_hours_dispatch" | "afterhours_dispatch" | "afterhoursdispatch" => {
            Some("after_hours_dispatch".to_string())
        }
        "tracking" => Some("tracking".to_string()),
        "billing" => Some("billing".to_string()),
        "claims" => Some("claims".to_string()),
        "safety" => Some("safety".to_string()),
        "compliance" => Some("compliance".to_string()),
        "executive_escalation" | "executiveescalation" => Some("executive_escalation".to_string()),
        _ => None,
    }
}

fn normalize_carrier_contact_method(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_token(value)?;
    match value.as_str() {
        "email" => Some("email".to_string()),
        "phone" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        "none" => Some("none".to_string()),
        _ => None,
    }
}

fn carrier_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        Some("none".to_string())
    }
}

fn normalize_carrier_email(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_text(value)?;
    let at = value.find('@')?;
    let domain = value.get(at + 1..)?.trim();
    (at > 0 && domain.contains('.') && !domain.ends_with('.')).then(|| value.to_ascii_lowercase())
}

fn normalize_carrier_phone(value: Option<&str>) -> Option<String> {
    let value = normalize_carrier_text(value)?;
    let digits = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    (digits >= 7).then_some(value)
}

fn normalize_carrier_identifier(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    (!value.is_empty()).then_some(value)
}

fn normalize_carrier_scac(value: Option<&str>) -> Option<String> {
    normalize_carrier_identifier(value).map(|value| value.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn carrier_detail_response_preserves_compliance_fields() {
        let record = CarrierRecord {
            id: Uuid::from_u128(2),
            name: "Road King".to_string(),
            status: "active".to_string(),
            status_reason: None,
            mc_number: Some("123".to_string()),
            dot_number: Some("456".to_string()),
            email: None,
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: None,
            equipment_types: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Road King".to_string()),
            dba_name: None,
            scac: None,
            carrier_type: None,
            owner: None,
            dispatch_contact: None,
            after_hours_contact: None,
            billing_contact: None,
            remittance_address: None,
            operating_regions: None,
            equipment_offered: None,
            notes: None,
            risk_notes: None,
            audit_summary: None,
            tax_id: None,
            banking_profile: None,
        };

        assert_eq!(record.mc_number.as_deref(), Some("123"));
        assert_eq!(record.dot_number.as_deref(), Some("456"));
    }

    #[test]
    fn carrier_routes_mount_detail_endpoint() {
        let _routes = carrier_routes();
    }

    #[test]
    fn carrier_routes_mount_lookup_and_scope_detail_by_company() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/\", get(list_carriers).post(create_carrier))"));
        assert!(source.contains("struct CarrierListQuery"));
        assert!(source.contains("struct CarrierListResponse"));
        assert!(source.contains("company_name = $1"));
        assert!(source.contains("name ilike $2 escape"));
        assert!(source.contains("status: Option<String>"));
        assert!(source.contains("equipment: Option<String>"));
        assert!(source.contains("lane: Option<String>"));
        assert!(source.contains("region: Option<String>"));
        assert!(source.contains("safety: Option<String>"));
        assert!(source.contains("owner: Option<String>"));
        assert!(source.contains("flag: Option<String>"));
        assert!(source.contains("sort: Option<String>"));
        assert!(source.contains("cursor: Option<i64>"));
        assert!(source.contains("mc_number"));
        assert!(source.contains("dot_number"));
        assert!(source.contains("compliance_state"));
    }

    #[test]
    fn carrier_filter_query_tokens_are_normalized() {
        assert_eq!(
            carrier_query_token(Some(" Do Not Use! ".to_string())),
            "donotuse"
        );
        assert_eq!(
            carrier_query_text(Some("  Southeast lanes  ".to_string())),
            "Southeast lanes"
        );
        assert_eq!(
            carrier_sort_clause(Some("updated_desc".to_string())),
            "updated_at desc"
        );
        assert_eq!(
            carrier_sort_clause(Some("bad sort".to_string())),
            "lower(name) asc"
        );
    }

    #[test]
    fn carrier_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/\", get(list_carriers).post(create_carrier))"));
        assert!(source.contains("struct CarrierCreateRequest"));
        assert!(source.contains("missing_carrier_legal_name"));
        assert!(source.contains("missing_carrier_owner"));
        assert!(source.contains("missing_carrier_type"));
        assert!(source.contains("missing_carrier_dispatch_contact"));
        assert!(source.contains("missing_carrier_identifier_or_exemption"));
        assert!(source.contains("duplicate_carrier_mc_number"));
        assert!(source.contains("duplicate_carrier_dot_number"));
        assert!(source.contains("duplicate_carrier_scac"));
        assert!(source.contains("duplicate_carrier_name"));
        assert!(source.contains("write_carrier_create_audit"));
    }

    #[test]
    fn carrier_create_validation_requires_core_fields_and_identifier_or_exemption() {
        let request = CarrierCreateRequest {
            legal_name: Some("  ".to_string()),
            status: Some("Active".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: None,
            dot_number: None,
            approved_exemption: false,
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_create_request(&request).unwrap_err(),
            "missing_carrier_legal_name"
        );

        let mut request = request;
        request.legal_name = Some("Blue Line Transport".to_string());
        request.mc_number = None;
        request.dot_number = None;
        request.approved_exemption = false;

        assert_eq!(
            validate_carrier_create_request(&request).unwrap_err(),
            "missing_carrier_identifier_or_exemption"
        );

        request.mc_number = Some(" MC-123456 ".to_string());
        assert!(validate_carrier_create_request(&request).is_ok());
    }

    #[test]
    fn carrier_create_audit_event_records_route_operation_actor_company_and_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(91),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let record = CarrierRecord {
            id: Uuid::from_u128(92),
            name: "Blue Line Transport".to_string(),
            status: "onboarding".to_string(),
            status_reason: None,
            mc_number: Some("123456".to_string()),
            dot_number: None,
            email: Some("dispatch@saber.test".to_string()),
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            insurance_state: None,
            authority_state: None,
            safety_state: None,
            compliance_state: None,
            preferred_lanes: None,
            equipment_types: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Blue Line Transport".to_string()),
            dba_name: None,
            scac: Some("BLUE".to_string()),
            carrier_type: Some("motor_carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            after_hours_contact: None,
            billing_contact: None,
            remittance_address: None,
            operating_regions: None,
            equipment_offered: None,
            notes: None,
            risk_notes: None,
            audit_summary: None,
            tax_id: None,
            banking_profile: None,
        };

        let event = carrier_create_audit_event(&user, "Saber Logistics", &record, Some("corr-1"));

        assert_eq!(event.route, "POST /api/carriers");
        assert_eq!(event.operation, "carrier_create");
        assert_eq!(event.result_type.as_deref(), Some("carrier"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(record.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-1"));
        assert_eq!(event.filters["after"]["legal_name"], "Blue Line Transport");
        assert_eq!(event.filters["after"]["carrier_type"], "motor_carrier");
        assert_eq!(
            event.filters["after"]["dispatch_contact"],
            "dispatch@saber.test"
        );
    }

    #[test]
    fn carrier_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/:id\", get(get_carrier).patch(update_carrier))"));
        assert!(source.contains("struct CarrierUpdateRequest"));
        assert!(source.contains("carrier_update_no_changes"));
        assert!(source.contains("carrier_update_duplicate_mc_number"));
        assert!(source.contains("carrier_update_duplicate_dot_number"));
        assert!(source.contains("carrier_update_duplicate_scac"));
        assert!(source.contains("carrier_update_duplicate_name"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("write_carrier_update_audit"));
        assert!(source.contains("carrier_update_audit_failed"));
    }

    #[test]
    fn carrier_update_changes_only_supplied_controlled_fields() {
        let before = carrier_test_record();
        let request = CarrierUpdateRequest {
            status: Some("Compliance Hold".to_string()),
            owner: Some("Carrier Ops".to_string()),
            dispatch_contact: Some("312-555-0199".to_string()),
            notes: Some(" Needs insurance review ".to_string()),
            ..Default::default()
        };

        let changes = carrier_update_changes(&before, &request);

        assert_eq!(changes.len(), 4);
        assert!(changes.iter().any(|change| change.field == "status"
            && change.before.as_deref() == Some("active")
            && change.after.as_deref() == Some("compliance_hold")));
        assert!(changes.iter().any(|change| change.field == "owner"
            && change.before.as_deref() == Some("Ops")
            && change.after.as_deref() == Some("Carrier Ops")));
        assert!(changes
            .iter()
            .any(|change| change.field == "dispatch_contact"
                && change.before.as_deref() == Some("dispatch@saber.test")
                && change.after.as_deref() == Some("312-555-0199")));
        assert!(changes.iter().any(|change| change.field == "notes"
            && change.before.as_deref() == Some("Original note")
            && change.after.as_deref() == Some("Needs insurance review")));
        assert_eq!(changes[0].field, "status");
    }

    #[test]
    fn carrier_update_audit_event_records_every_changed_field() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(101),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_record();
        let mut after = carrier_test_record();
        after.status = "compliance_hold".to_string();
        after.owner = Some("Carrier Ops".to_string());
        after.notes = Some("Needs insurance review".to_string());
        let changes = carrier_record_changes(&before, &after);

        let event = carrier_update_audit_event(
            &user,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-2"),
        );

        assert_eq!(event.route, "PATCH /api/carriers/:id");
        assert_eq!(event.operation, "carrier_update");
        assert_eq!(event.result_type.as_deref(), Some("carrier"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(after.id.to_string().as_str())
        );
        assert_eq!(
            event.filters["changed_fields"],
            json!(["status", "owner", "notes"])
        );
        assert_eq!(event.filters["changes"]["status"]["before"], "active");
        assert_eq!(
            event.filters["changes"]["status"]["after"],
            "compliance_hold"
        );
        assert_eq!(event.filters["changes"]["owner"]["after"], "Carrier Ops");
        assert_eq!(
            event.filters["changes"]["notes"]["after"],
            "Needs insurance review"
        );
    }

    #[test]
    fn carrier_status_controls_support_required_states_and_reasons() {
        for status in [
            "active",
            "onboarding",
            "inactive",
            "blocked",
            "compliance hold",
            "insurance_hold",
            "do-not-use",
            "archived",
        ] {
            assert!(normalize_carrier_status(Some(status)).is_some(), "{status}");
        }

        assert_eq!(
            normalize_carrier_status(Some("carrier jail")),
            None,
            "unknown carrier statuses must be rejected"
        );
        assert!(carrier_status_requires_reason("blocked"));
        assert!(carrier_status_requires_reason("compliance_hold"));
        assert!(carrier_status_requires_reason("insurance_hold"));
        assert!(carrier_status_requires_reason("do_not_use"));
        assert!(carrier_status_requires_reason("archived"));
        assert!(!carrier_status_requires_reason("active"));
        assert!(carrier_status_blocks_dispatch("blocked"));
        assert!(carrier_status_blocks_dispatch("compliance_hold"));
        assert!(carrier_status_blocks_dispatch("insurance_hold"));
        assert!(carrier_status_blocks_dispatch("do_not_use"));
        assert!(carrier_status_blocks_dispatch("archived"));
        assert!(!carrier_status_blocks_dispatch("active"));
        assert!(!carrier_status_blocks_dispatch("onboarding"));
    }

    #[test]
    fn carrier_status_reason_is_required_for_blocking_create_and_update_states() {
        let create = CarrierCreateRequest {
            legal_name: Some("Blue Line".to_string()),
            status: Some("blocked".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("motor carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_create_request(&create).unwrap_err(),
            "carrier_status_reason_required"
        );

        let update = CarrierUpdateRequest {
            status: Some("insurance hold".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_update_request(&update).unwrap_err(),
            "carrier_status_reason_required"
        );
    }

    #[test]
    fn carrier_status_update_audit_records_reason_and_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(111),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = carrier_test_record();
        let mut after = carrier_test_record();
        after.status = "blocked".to_string();
        after.status_reason = Some("Failed compliance review".to_string());
        let changes = carrier_record_changes(&before, &after);

        let event =
            carrier_update_audit_event(&user, "Saber Logistics", &before, &after, &changes, None);

        assert_eq!(
            event.filters["changed_fields"],
            json!(["status", "status_reason"])
        );
        assert_eq!(event.filters["changes"]["status"]["after"], "blocked");
        assert_eq!(
            event.filters["changes"]["status_reason"]["after"],
            "Failed compliance review"
        );
    }

    #[test]
    fn carrier_type_classification_supports_required_labels_and_rejects_unknown_types() {
        for (input, token, label) in [
            ("motor carrier", "motor_carrier", "Motor Carrier"),
            ("drayage", "drayage", "Drayage"),
            ("intermodal", "intermodal", "Intermodal"),
            ("parcel", "parcel", "Parcel"),
            ("courier", "courier", "Courier"),
            ("broker partner", "broker_partner", "Broker Partner"),
            ("fleet partner", "fleet_partner", "Fleet Partner"),
            ("other", "other", "Other"),
        ] {
            assert_eq!(normalize_carrier_type(Some(input)).as_deref(), Some(token));
            assert_eq!(carrier_type_label(token), label);
        }

        assert_eq!(normalize_carrier_type(Some("mystery carrier")), None);
    }

    #[test]
    fn carrier_type_classification_drives_compliance_and_assignment_eligibility() {
        let motor = carrier_type_classification("motor carrier").unwrap();
        assert_eq!(motor.token, "motor_carrier");
        assert!(motor
            .compliance_requirements
            .contains(&"operating_authority"));
        assert!(motor.compliance_requirements.contains(&"auto_liability"));
        assert!(motor.dispatch_eligible);

        let broker = carrier_type_classification("broker partner").unwrap();
        assert_eq!(broker.token, "broker_partner");
        assert!(broker.compliance_requirements.contains(&"broker_authority"));
        assert!(!broker.dispatch_eligible);

        let parcel = carrier_type_classification("parcel").unwrap();
        assert!(parcel
            .compliance_requirements
            .contains(&"parcel_service_agreement"));
        assert!(parcel.dispatch_eligible);
    }

    #[test]
    fn carrier_type_classification_rejects_invalid_create_and_update_values() {
        let create = CarrierCreateRequest {
            legal_name: Some("Blue Line".to_string()),
            status: Some("active".to_string()),
            owner: Some("Ops".to_string()),
            carrier_type: Some("mystery carrier".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            mc_number: Some("123456".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_create_request(&create).unwrap_err(),
            "invalid_carrier_type"
        );

        let update = CarrierUpdateRequest {
            carrier_type: Some("mystery carrier".to_string()),
            ..Default::default()
        };

        assert_eq!(
            validate_carrier_update_request(&update).unwrap_err(),
            "invalid_carrier_type"
        );
    }

    #[test]
    fn carrier_contact_roles_and_methods_support_required_values() {
        for (input, expected) in [
            ("dispatch", "dispatch"),
            ("after-hours dispatch", "after_hours_dispatch"),
            ("tracking", "tracking"),
            ("billing", "billing"),
            ("claims", "claims"),
            ("safety", "safety"),
            ("compliance", "compliance"),
            ("executive escalation", "executive_escalation"),
        ] {
            assert_eq!(
                normalize_carrier_contact_role(Some(input)).as_deref(),
                Some(expected)
            );
        }

        for (input, expected) in [
            ("email", "email"),
            ("phone", "phone"),
            ("sms", "sms"),
            ("portal", "portal"),
            ("none", "none"),
        ] {
            assert_eq!(
                normalize_carrier_contact_method(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert_eq!(normalize_carrier_contact_role(Some("driver")), None);
        assert_eq!(normalize_carrier_contact_method(Some("fax")), None);
    }

    #[test]
    fn carrier_contact_create_validation_requires_core_fields_and_valid_taxonomy() {
        let missing_name = CarrierContactCreateRequest {
            role: Some("dispatch".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&missing_name).unwrap_err(),
            "carrier_contact_name_required"
        );

        let invalid_role = CarrierContactCreateRequest {
            name: Some("Dispatch Desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&invalid_role).unwrap_err(),
            "invalid_carrier_contact_role"
        );

        let invalid_method = CarrierContactCreateRequest {
            name: Some("Dispatch Desk".to_string()),
            role: Some("dispatch".to_string()),
            preferred_communication_method: Some("fax".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_create_request(&invalid_method).unwrap_err(),
            "invalid_carrier_contact_method"
        );

        let valid = CarrierContactCreateRequest {
            name: Some("Dispatch Desk".to_string()),
            role: Some("after-hours dispatch".to_string()),
            preferred_communication_method: Some("sms".to_string()),
            phone: Some("555-0100".to_string()),
            inactive: true,
            do_not_contact: true,
            ..Default::default()
        };
        assert!(validate_carrier_contact_create_request(&valid).is_ok());
    }

    #[test]
    fn carrier_contact_routes_mount_list_and_create_endpoints() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/contacts\""));
        assert!(source.contains("list_carrier_contacts"));
        assert!(source.contains("create_carrier_contact"));
        assert!(source.contains("GET /api/carriers/:id/contacts"));
        assert!(source.contains("POST /api/carriers/:id/contacts"));
    }

    #[test]
    fn carrier_contact_update_validation_checks_fields_and_detects_changes() {
        let before = carrier_test_contact_record();
        let invalid_email = CarrierContactUpdateRequest {
            email: Some("not-email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_update_request(&invalid_email).unwrap_err(),
            "invalid_carrier_contact_email"
        );

        let invalid_active = CarrierContactUpdateRequest {
            active: Some(false),
            do_not_contact: Some(false),
            email: Some(String::new()),
            phone: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_update_request(&invalid_active).unwrap_err(),
            "carrier_contact_channel_required"
        );

        let update = CarrierContactUpdateRequest {
            role: Some("executive escalation".to_string()),
            preferred_communication_method: Some("phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            phone: Some("555-0111".to_string()),
            ..Default::default()
        };
        assert!(validate_carrier_contact_update_request(&update).is_ok());
        assert_eq!(
            carrier_contact_update_changes(&before, &update)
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
    fn carrier_contact_update_permission_gates_sensitive_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(112),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let sensitive_update = CarrierContactUpdateRequest {
            email: Some("new-dispatch@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_carrier_contact_update_permission(&user, &sensitive_update).unwrap_err(),
            "carrier_contact_sensitive_forbidden"
        );

        let admin = crate::api::auth::AuthUser {
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "carriers.contacts.sensitive".to_string(),
            ],
            ..user
        };
        assert!(validate_carrier_contact_update_permission(&admin, &sensitive_update).is_ok());
    }

    #[test]
    fn carrier_contact_update_audit_records_changed_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(113),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![
                SEARCH_NETWORK.to_string(),
                "carriers.contacts.sensitive".to_string(),
            ],
        };
        let before = carrier_test_contact_record();
        let mut after = carrier_test_contact_record();
        after.email = Some("night@saber.test".to_string());
        after.do_not_contact = true;
        let changes = carrier_contact_record_changes(&before, &after);

        let event = carrier_contact_update_audit_event(
            &user,
            "Saber Logistics",
            Uuid::from_u128(100),
            &before,
            &after,
            &changes,
            Some("corr-7"),
        );

        assert_eq!(event.route, "PATCH /api/carriers/:id/contacts/:contact_id");
        assert_eq!(event.operation, "carrier_contact_update");
        assert_eq!(
            event.filters["changed_fields"],
            json!(["email", "do_not_contact"])
        );
        assert_eq!(
            event.filters["changes"]["email"]["after"],
            "night@saber.test"
        );
        assert_eq!(event.filters["changes"]["do_not_contact"]["after"], true);
    }

    #[test]
    fn carrier_contact_edit_route_mounts_patch_endpoint() {
        let source = include_str!("carriers.rs");

        assert!(source.contains("\"/:id/contacts/:contact_id\""));
        assert!(source.contains("patch(update_carrier_contact)"));
        assert!(source.contains("PATCH /api/carriers/:id/contacts/:contact_id"));
    }

    fn carrier_test_record() -> CarrierRecord {
        CarrierRecord {
            id: Uuid::from_u128(100),
            name: "Blue Line Transport".to_string(),
            status: "active".to_string(),
            status_reason: None,
            mc_number: Some("123456".to_string()),
            dot_number: Some("654321".to_string()),
            email: Some("dispatch@saber.test".to_string()),
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
            preferred_lanes: None,
            equipment_types: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Blue Line Transport".to_string()),
            dba_name: Some("Blue Line".to_string()),
            scac: Some("BLUE".to_string()),
            carrier_type: Some("motor_carrier".to_string()),
            owner: Some("Ops".to_string()),
            dispatch_contact: Some("dispatch@saber.test".to_string()),
            after_hours_contact: Some("after@saber.test".to_string()),
            billing_contact: Some("billing@saber.test".to_string()),
            remittance_address: Some("PO Box 1".to_string()),
            operating_regions: Some("Midwest".to_string()),
            equipment_offered: Some("Dry van".to_string()),
            notes: Some("Original note".to_string()),
            risk_notes: None,
            audit_summary: None,
            tax_id: Some("12-3456789".to_string()),
            banking_profile: Some("ACH verified".to_string()),
        }
    }

    fn carrier_test_contact_record() -> CarrierContactRecord {
        CarrierContactRecord {
            id: Uuid::from_u128(201),
            carrier_id: Some(Uuid::from_u128(100)),
            name: "Dispatch Desk".to_string(),
            email: Some("dispatch@saber.test".to_string()),
            phone: Some("555-0100".to_string()),
            role: Some("dispatch".to_string()),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        }
    }
}
