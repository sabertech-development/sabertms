use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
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

pub fn shipper_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_shippers).post(create_shipper))
        .route("/:id", patch(update_shipper))
        .route(
            "/:id/locations",
            get(list_shipper_pickup_locations).post(create_shipper_pickup_location),
        )
        .route(
            "/:id/locations/:location_id",
            patch(update_shipper_pickup_location),
        )
        .route(
            "/:id/pickup-rules",
            get(get_shipper_pickup_rules).put(put_shipper_pickup_rules),
        )
        .route(
            "/:id/appointment-rules",
            get(get_shipper_appointment_rules).put(put_shipper_appointment_rules),
        )
        .route(
            "/:id/access-rules",
            get(get_shipper_access_rules).put(put_shipper_access_rules),
        )
        .route(
            "/:id/contacts",
            get(list_shipper_contacts).post(create_shipper_contact),
        )
        .route("/:id/contacts/:contact_id", patch(update_shipper_contact))
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub status: Option<String>,
    pub linked_customer: Option<String>,
    pub pickup_location: Option<String>,
    pub appointment_required: Option<String>,
    pub flag: Option<String>,
    pub commodity_profile: Option<String>,
    pub detention_risk: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperRecord {
    pub id: String,
    pub name: String,
    pub status: String,
    pub status_reason: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub primary_contact: Option<String>,
    pub linked_customer: Option<String>,
    pub linked_customer_ids: Option<String>,
    pub linked_customer_rule_profiles: Option<String>,
    pub open_pickup_loads: Option<i64>,
    pub appointment_required: Option<bool>,
    pub pickup_hours_status: Option<String>,
    pub dock_restrictions: Option<String>,
    pub commodity_profile: Option<String>,
    pub document_requirements: Option<String>,
    pub last_pickup: Option<String>,
    pub missed_pickup_rate: Option<String>,
    pub detention_risk: Option<String>,
    pub risk_flags: Option<String>,
    pub owner: Option<String>,
    pub updated_at: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub shipper_type: Option<String>,
    pub shipper_type_label: Option<String>,
    pub pickup_rule_profile: Option<String>,
    pub access_rule_profile: Option<String>,
    pub document_requirement_profile: Option<String>,
    pub linked_customers: Option<String>,
    pub default_pickup_locations: Option<String>,
    pub after_hours_contact: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub internal_notes: Option<String>,
    pub contacts: Option<String>,
    pub locations: Option<String>,
    pub notes: Option<String>,
    pub audit_summary: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperListResponse {
    pub shippers: Vec<ShipperRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperCreateRequest {
    pub name: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub shipper_type: Option<String>,
    pub owner: Option<String>,
    pub primary_contact: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub pickup_location: Option<String>,
    #[serde(default)]
    pub approved_pending_setup: bool,
    pub linked_customer: Option<String>,
    pub linked_customers: Option<String>,
    pub after_hours_contact: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub internal_notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperCreateResponse {
    pub shipper: ShipperRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperUpdateRequest {
    pub name: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub shipper_type: Option<String>,
    pub owner: Option<String>,
    pub linked_customer: Option<String>,
    pub linked_customers: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub pickup_location: Option<String>,
    pub default_pickup_locations: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub primary_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub contacts: Option<String>,
    pub locations: Option<String>,
    pub notes: Option<String>,
    pub internal_notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperUpdateResponse {
    pub shipper: ShipperRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperPickupLocationRecord {
    pub id: String,
    pub shipper_id: String,
    pub location_id: Option<String>,
    pub facility_name: String,
    pub location_role: String,
    pub default_pickup: bool,
    pub active: bool,
    pub address: Option<String>,
    pub yard_spot_instructions: Option<String>,
    pub appointment_required: bool,
    pub appointment_state: String,
    pub geofence_state: String,
    pub data_quality_state: String,
    pub pickup_instructions: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLocationListResponse {
    pub locations: Vec<ShipperPickupLocationRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupLocationCreateRequest {
    pub location_id: Option<Uuid>,
    pub facility_name: Option<String>,
    pub location_role: Option<String>,
    #[serde(default)]
    pub default_pickup: bool,
    pub active: Option<bool>,
    pub address: Option<String>,
    pub yard_spot_instructions: Option<String>,
    #[serde(default)]
    pub appointment_required: bool,
    pub appointment_state: Option<String>,
    pub geofence_state: Option<String>,
    pub data_quality_state: Option<String>,
    pub pickup_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLocationCreateResponse {
    pub location: ShipperPickupLocationRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupLocationUpdateRequest {
    pub location_id: Option<Uuid>,
    pub facility_name: Option<String>,
    pub location_role: Option<String>,
    pub default_pickup: Option<bool>,
    pub active: Option<bool>,
    pub address: Option<String>,
    pub yard_spot_instructions: Option<String>,
    pub appointment_required: Option<bool>,
    pub appointment_state: Option<String>,
    pub geofence_state: Option<String>,
    pub data_quality_state: Option<String>,
    pub pickup_instructions: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupLocationUpdateResponse {
    pub location: ShipperPickupLocationRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperPickupRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub appointment_required: bool,
    pub fcfs_allowed: bool,
    pub pickup_window_start: Option<String>,
    pub pickup_window_end: Option<String>,
    pub early_pickup_allowed: bool,
    pub late_pickup_handling: Option<String>,
    pub reschedule_rule: Option<String>,
    pub cutoff_time: Option<String>,
    pub check_in_requirements: Option<String>,
    pub pickup_number_required: bool,
    pub po_reference_required: bool,
    pub driver_id_required: bool,
    pub seal_required: bool,
    pub seal_requirements: Option<String>,
    pub scale_required: bool,
    pub scale_requirements: Option<String>,
    pub lumper_required: bool,
    pub lumper_rules: Option<String>,
    pub pallet_exchange_required: bool,
    pub pallet_rules: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupRulesGetResponse {
    pub pickup_rules: Option<ShipperPickupRulesRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperPickupRulesUpdateResponse {
    pub pickup_rules: ShipperPickupRulesRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperPickupRulesUpdateRequest {
    pub appointment_required: Option<bool>,
    pub fcfs_allowed: Option<bool>,
    pub pickup_window_start: Option<String>,
    pub pickup_window_end: Option<String>,
    pub early_pickup_allowed: Option<bool>,
    pub late_pickup_handling: Option<String>,
    pub reschedule_rule: Option<String>,
    pub cutoff_time: Option<String>,
    pub check_in_requirements: Option<String>,
    pub pickup_number_required: Option<bool>,
    pub po_reference_required: Option<bool>,
    pub driver_id_required: Option<bool>,
    pub seal_required: Option<bool>,
    pub seal_requirements: Option<String>,
    pub scale_required: Option<bool>,
    pub scale_requirements: Option<String>,
    pub lumper_required: Option<bool>,
    pub lumper_rules: Option<String>,
    pub pallet_exchange_required: Option<bool>,
    pub pallet_rules: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperAppointmentRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub appointment_method: Option<String>,
    pub appointment_contact: Option<String>,
    pub appointment_contact_id: Option<String>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub confirmation_number_required: bool,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub appointment_failure_handling: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAppointmentRulesGetResponse {
    pub appointment_rules: Option<ShipperAppointmentRulesRecord>,
    pub setup_blockers: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAppointmentRulesUpdateResponse {
    pub appointment_rules: ShipperAppointmentRulesRecord,
    pub setup_blockers: Vec<&'static str>,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperAppointmentRulesUpdateRequest {
    pub appointment_method: Option<String>,
    pub appointment_contact: Option<String>,
    pub appointment_contact_id: Option<Uuid>,
    pub scheduling_lead_time_hours: Option<i32>,
    pub confirmation_number_required: Option<bool>,
    pub scheduling_portal_url: Option<String>,
    pub credentials_reference: Option<String>,
    pub appointment_failure_handling: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperAccessRulesRecord {
    pub id: String,
    pub shipper_id: String,
    pub dock_count: Option<i32>,
    pub dock_hours: Option<String>,
    pub trailer_drop_allowed: bool,
    pub overnight_parking_allowed: bool,
    pub ppe_required: bool,
    pub ppe_requirements: Option<String>,
    pub gate_security_instructions: Option<String>,
    pub truck_entrance: Option<String>,
    pub no_idling_rules: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: bool,
    pub reefer_plugin_instructions: Option<String>,
    pub load_securement_requirements: Option<String>,
    pub driver_amenities: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAccessRulesGetResponse {
    pub access_rules: Option<ShipperAccessRulesRecord>,
}

#[derive(Debug, Serialize)]
pub struct ShipperAccessRulesUpdateResponse {
    pub access_rules: ShipperAccessRulesRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperAccessRulesUpdateRequest {
    pub dock_count: Option<i32>,
    pub dock_hours: Option<String>,
    pub trailer_drop_allowed: Option<bool>,
    pub overnight_parking_allowed: Option<bool>,
    pub ppe_required: Option<bool>,
    pub ppe_requirements: Option<String>,
    pub gate_security_instructions: Option<String>,
    pub truck_entrance: Option<String>,
    pub no_idling_rules: Option<String>,
    pub hazmat_restrictions: Option<String>,
    pub reefer_plugin_available: Option<bool>,
    pub reefer_plugin_instructions: Option<String>,
    pub load_securement_requirements: Option<String>,
    pub driver_amenities: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipperContactRecord {
    pub id: String,
    pub shipper_id: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: String,
    pub preferred_communication_method: Option<String>,
    pub active: bool,
    pub do_not_contact: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperContactListResponse {
    pub contacts: Vec<ShipperContactRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperContactCreateRequest {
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
pub struct ShipperContactCreateResponse {
    pub contact: ShipperContactRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperContactUpdateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub active: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ShipperContactUpdateResponse {
    pub contact: ShipperContactRecord,
    pub changed_fields: Vec<&'static str>,
}

async fn list_shippers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ShipperListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(_company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let _filters = ShipperDirectoryFilters::from_query(query);

    Json(ShipperListResponse {
        shippers: Vec::new(),
    })
    .into_response()
}

async fn create_shipper(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ShipperCreateRequest>,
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

    let values = match normalize_shipper_create_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    match shipper_duplicate_name_exists(db, company_name, &values.name).await {
        Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_shipper_name"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_duplicate_check_failed",
            )
        }
    }

    let customer_links =
        match fetch_shipper_customer_links(db, company_name, &values.linked_customer_links).await {
            Ok(links) => links,
            Err(ShipperCustomerLinkError::Missing) => {
                return api_error(StatusCode::BAD_REQUEST, "linked_customer_not_found")
            }
            Err(ShipperCustomerLinkError::Query) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_customer_lookup_failed",
                )
            }
        };

    let shipper_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperRecord>(
        r#"
        insert into shippers (
            id, company_name, name, legal_name, dba_name, status, shipper_type, owner,
            status_reason, primary_contact, primary_pickup_location, approved_pending_setup,
            linked_customer, linked_customers, after_hours_contact, pickup_instructions,
            driver_facing_instructions, internal_notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $18, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        returning id::text as id,
            name,
            status,
            status_reason,
            primary_pickup_location,
            primary_contact,
            linked_customer,
            null::text as linked_customer_ids,
            null::text as linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            null::boolean as appointment_required,
            null::text as pickup_hours_status,
            null::text as dock_restrictions,
            null::text as commodity_profile,
            null::text as document_requirements,
            null::text as last_pickup,
            null::text as missed_pickup_rate,
            null::text as detention_risk,
            null::text as risk_flags,
            owner,
            updated_at::text as updated_at,
            legal_name,
            dba_name,
            shipper_type,
            case shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(
                (
                    select string_agg(scl.customer_name, ', ' order by scl.customer_name)
                    from shipper_customer_links scl
                    where scl.company_name = shippers.company_name
                      and scl.shipper_id = shippers.id
                      and scl.active
                ),
                linked_customers,
                linked_customer
            ) as linked_customers,
            primary_pickup_location as default_pickup_locations,
            after_hours_contact,
            pickup_instructions,
            driver_facing_instructions,
            internal_notes,
            null::text as contacts,
            null::text as locations,
            null::text as notes,
            ('Created ' || created_at::text) as audit_summary
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.status)
    .bind(&values.shipper_type)
    .bind(&values.owner)
    .bind(&values.primary_contact)
    .bind(&values.primary_pickup_location)
    .bind(values.approved_pending_setup)
    .bind(&values.linked_customer)
    .bind(&values.linked_customers)
    .bind(&values.after_hours_contact)
    .bind(&values.pickup_instructions)
    .bind(&values.driver_facing_instructions)
    .bind(&values.internal_notes)
    .bind(&values.status_reason)
    .fetch_one(db)
    .await;

    let _inserted_shipper = match inserted {
        Ok(shipper) => shipper,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_create_failed"),
    };

    if sync_shipper_customer_links(db, company_name, shipper_id, &customer_links)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_customer_link_sync_failed",
        );
    }

    let shipper = match fetch_shipper_record(db, company_name, shipper_id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_lookup_failed"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_lookup_failed"),
    };

    if write_shipper_create_audit(
        db,
        &user,
        company_name,
        &shipper,
        values.approved_pending_setup,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_create_audit_failed",
        );
    }

    (StatusCode::CREATED, Json(ShipperCreateResponse { shipper })).into_response()
}

async fn update_shipper(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperUpdateRequest>,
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

    let values = match normalize_shipper_update_request(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_lookup_failed"),
    };

    if let Some(name) = values.name.as_deref() {
        match shipper_update_duplicate_name_exists(db, company_name, id, name).await {
            Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_shipper_name"),
            Ok(false) => {}
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_duplicate_check_failed",
                )
            }
        }
    }

    let customer_links =
        match fetch_shipper_customer_links(db, company_name, &values.linked_customer_links).await {
            Ok(links) => links,
            Err(ShipperCustomerLinkError::Missing) => {
                return api_error(StatusCode::BAD_REQUEST, "linked_customer_not_found")
            }
            Err(ShipperCustomerLinkError::Query) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_customer_lookup_failed",
                )
            }
        };

    let updated = sqlx::query_as::<_, ShipperRecord>(
        r#"
        update shippers
        set name = coalesce($3, name),
            legal_name = coalesce($4, legal_name),
            dba_name = coalesce($5, dba_name),
            status = coalesce($6, status),
            status_reason = coalesce($7, status_reason),
            shipper_type = coalesce($8, shipper_type),
            owner = coalesce($9, owner),
            linked_customer = coalesce($10, linked_customer),
            linked_customers = coalesce($11, linked_customers),
            primary_pickup_location = coalesce($12, primary_pickup_location),
            default_pickup_locations = coalesce($13, default_pickup_locations),
            pickup_instructions = coalesce($14, pickup_instructions),
            driver_facing_instructions = coalesce($15, driver_facing_instructions),
            primary_contact = coalesce($16, primary_contact),
            after_hours_contact = coalesce($17, after_hours_contact),
            contacts = coalesce($18, contacts),
            locations = coalesce($19, locations),
            notes = coalesce($20, notes),
            internal_notes = coalesce($21, internal_notes),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id,
            name,
            status,
            status_reason,
            primary_pickup_location,
            primary_contact,
            linked_customer,
            null::text as linked_customer_ids,
            null::text as linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            null::boolean as appointment_required,
            null::text as pickup_hours_status,
            null::text as dock_restrictions,
            null::text as commodity_profile,
            null::text as document_requirements,
            null::text as last_pickup,
            null::text as missed_pickup_rate,
            null::text as detention_risk,
            null::text as risk_flags,
            owner,
            updated_at::text as updated_at,
            legal_name,
            dba_name,
            shipper_type,
            case shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(linked_customers, linked_customer) as linked_customers,
            coalesce(default_pickup_locations, primary_pickup_location) as default_pickup_locations,
            after_hours_contact,
            pickup_instructions,
            driver_facing_instructions,
            internal_notes,
            contacts,
            locations,
            notes,
            ('Updated ' || updated_at::text) as audit_summary
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&values.name)
    .bind(&values.legal_name)
    .bind(&values.dba_name)
    .bind(&values.status)
    .bind(&values.status_reason)
    .bind(&values.shipper_type)
    .bind(&values.owner)
    .bind(&values.linked_customer)
    .bind(&values.linked_customers)
    .bind(&values.primary_pickup_location)
    .bind(&values.default_pickup_locations)
    .bind(&values.pickup_instructions)
    .bind(&values.driver_facing_instructions)
    .bind(&values.primary_contact)
    .bind(&values.after_hours_contact)
    .bind(&values.contacts)
    .bind(&values.locations)
    .bind(&values.notes)
    .bind(&values.internal_notes)
    .fetch_one(db)
    .await;

    let _updated_shipper = match updated {
        Ok(shipper) => shipper,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_update_failed"),
    };

    if request.linked_customer.is_some() || request.linked_customers.is_some() {
        if sync_shipper_customer_links(db, company_name, id, &customer_links)
            .await
            .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_customer_link_sync_failed",
            );
        }
    }

    let shipper = match fetch_shipper_record(db, company_name, id).await {
        Ok(Some(shipper)) => shipper,
        Ok(None) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_lookup_failed"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_lookup_failed"),
    };

    let changes = shipper_update_changes(&before, &shipper);
    if write_shipper_update_audit(
        db,
        &user,
        company_name,
        &before,
        &shipper,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_update_audit_failed",
        );
    }

    Json(ShipperUpdateResponse {
        shipper,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_pickup_locations(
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_pickup_locations(db, company_name, id).await {
        Ok(locations) => Json(ShipperPickupLocationListResponse { locations }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_locations_query_failed",
        ),
    }
}

async fn create_shipper_pickup_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperPickupLocationCreateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_pickup_location_create(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Some(location_id) = values.location_id {
        match shipper_linked_location_exists(db, company_name, location_id).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "linked_location_not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_location_lookup_failed",
                )
            }
        }
    }

    if values.default_pickup {
        if clear_default_shipper_pickup_locations(db, company_name, id)
            .await
            .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_default_update_failed",
            );
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        insert into shipper_pickup_locations (
            id, company_name, shipper_id, location_id, facility_name, location_role,
            default_pickup, active, address, yard_spot_instructions,
            appointment_required, appointment_state, geofence_state,
            data_quality_state, pickup_instructions
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        returning id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(id)
    .bind(values.location_id)
    .bind(&values.facility_name)
    .bind(&values.location_role)
    .bind(values.default_pickup)
    .bind(values.active)
    .bind(&values.address)
    .bind(&values.yard_spot_instructions)
    .bind(values.appointment_required)
    .bind(&values.appointment_state)
    .bind(&values.geofence_state)
    .bind(&values.data_quality_state)
    .bind(&values.pickup_instructions)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_create_failed",
            )
        }
    };

    if write_shipper_pickup_location_create_audit(
        db,
        &user,
        company_name,
        &location,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_location_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(ShipperPickupLocationCreateResponse { location }),
    )
        .into_response()
}

async fn update_shipper_pickup_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, location_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ShipperPickupLocationUpdateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_pickup_location_update(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_pickup_location_record(db, company_name, id, location_id).await
    {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_lookup_failed",
            )
        }
    };

    if let Some(linked_location_id) = values.location_id {
        match shipper_linked_location_exists(db, company_name, linked_location_id).await {
            Ok(true) => {}
            Ok(false) => return api_error(StatusCode::BAD_REQUEST, "linked_location_not_found"),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_location_lookup_failed",
                )
            }
        }
    }

    if values.default_pickup == Some(true) {
        if clear_default_shipper_pickup_locations_except(db, company_name, id, location_id)
            .await
            .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_default_update_failed",
            );
        }
    }

    let updated = sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        update shipper_pickup_locations
        set location_id = coalesce($4, location_id),
            facility_name = coalesce($5, facility_name),
            location_role = coalesce($6, location_role),
            default_pickup = coalesce($7, default_pickup),
            active = coalesce($8, active),
            address = coalesce($9, address),
            yard_spot_instructions = coalesce($10, yard_spot_instructions),
            appointment_required = coalesce($11, appointment_required),
            appointment_state = coalesce($12, appointment_state),
            geofence_state = coalesce($13, geofence_state),
            data_quality_state = coalesce($14, data_quality_state),
            pickup_instructions = coalesce($15, pickup_instructions),
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id = $3
        returning id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(location_id)
    .bind(values.location_id)
    .bind(&values.facility_name)
    .bind(&values.location_role)
    .bind(values.default_pickup)
    .bind(values.active)
    .bind(&values.address)
    .bind(&values.yard_spot_instructions)
    .bind(values.appointment_required)
    .bind(&values.appointment_state)
    .bind(&values.geofence_state)
    .bind(&values.data_quality_state)
    .bind(&values.pickup_instructions)
    .fetch_one(db)
    .await;

    let location = match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_location_update_failed",
            )
        }
    };

    let changes = shipper_pickup_location_changes(&before, &location);
    if write_shipper_pickup_location_update_audit(
        db,
        &user,
        company_name,
        &before,
        &location,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_location_update_audit_failed",
        );
    }

    Json(ShipperPickupLocationUpdateResponse {
        location,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_pickup_rules(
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_pickup_rules(db, company_name, id).await {
        Ok(pickup_rules) => Json(ShipperPickupRulesGetResponse { pickup_rules }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_pickup_rules_query_failed",
        ),
    }
}

async fn put_shipper_pickup_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperPickupRulesUpdateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_pickup_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_shipper_pickup_rules(db, company_name, id).await {
        Ok(pickup_rules) => pickup_rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_pickup_rules_query_failed",
            )
        }
    };

    let pickup_rules = match upsert_shipper_pickup_rules(db, company_name, id, &values).await {
        Ok(pickup_rules) => pickup_rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_pickup_rules_update_failed",
            )
        }
    };

    let changes = shipper_pickup_rules_changes(before.as_ref(), &pickup_rules);
    if write_shipper_pickup_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &pickup_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_pickup_rules_audit_failed",
        );
    }

    Json(ShipperPickupRulesUpdateResponse {
        pickup_rules,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_appointment_rules(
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_appointment_rules(db, company_name, id).await {
        Ok(appointment_rules) => {
            let setup_blockers = appointment_rules
                .as_ref()
                .map(shipper_appointment_setup_blockers)
                .unwrap_or_else(|| vec!["missing_appointment_rules"]);
            Json(ShipperAppointmentRulesGetResponse {
                appointment_rules,
                setup_blockers,
            })
            .into_response()
        }
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_appointment_rules_query_failed",
        ),
    }
}

async fn put_shipper_appointment_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperAppointmentRulesUpdateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_appointment_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if let Some(contact_id) = values.appointment_contact_id {
        match shipper_contact_id_exists(db, company_name, id, contact_id).await {
            Ok(true) => {}
            Ok(false) => {
                return api_error(
                    StatusCode::BAD_REQUEST,
                    "linked_appointment_contact_not_found",
                )
            }
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "linked_appointment_contact_lookup_failed",
                )
            }
        }
    }

    let before = match fetch_shipper_appointment_rules(db, company_name, id).await {
        Ok(appointment_rules) => appointment_rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_appointment_rules_query_failed",
            )
        }
    };

    let appointment_rules =
        match upsert_shipper_appointment_rules(db, company_name, id, &values).await {
            Ok(appointment_rules) => appointment_rules,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "shipper_appointment_rules_update_failed",
                )
            }
        };

    let changes = shipper_appointment_rules_changes(before.as_ref(), &appointment_rules);
    if write_shipper_appointment_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &appointment_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_appointment_rules_audit_failed",
        );
    }

    let setup_blockers = shipper_appointment_setup_blockers(&appointment_rules);
    Json(ShipperAppointmentRulesUpdateResponse {
        appointment_rules,
        setup_blockers,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn get_shipper_access_rules(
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_access_rules(db, company_name, id).await {
        Ok(access_rules) => Json(ShipperAccessRulesGetResponse { access_rules }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_access_rules_query_failed",
        ),
    }
}

async fn put_shipper_access_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperAccessRulesUpdateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_access_rules_update(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    let before = match fetch_shipper_access_rules(db, company_name, id).await {
        Ok(access_rules) => access_rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_access_rules_query_failed",
            )
        }
    };
    let access_rules = match upsert_shipper_access_rules(db, company_name, id, &values).await {
        Ok(access_rules) => access_rules,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_access_rules_update_failed",
            )
        }
    };

    let changes = shipper_access_rules_changes(before.as_ref(), &access_rules);
    if write_shipper_access_rules_audit(
        db,
        &user,
        company_name,
        before.as_ref(),
        &access_rules,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_access_rules_audit_failed",
        );
    }

    Json(ShipperAccessRulesUpdateResponse {
        access_rules,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

async fn list_shipper_contacts(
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    match fetch_shipper_contacts(db, company_name, id).await {
        Ok(contacts) => Json(ShipperContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_contacts_query_failed",
        ),
    }
}

async fn create_shipper_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<ShipperContactCreateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let values = match normalize_shipper_contact_create(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let contact_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'shipper', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(contact_id)
    .bind(company_name)
    .bind(id)
    .bind(&values.name)
    .bind(&values.email)
    .bind(&values.phone)
    .bind(&values.role)
    .bind(&values.preferred_communication_method)
    .bind(values.active)
    .bind(values.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_contact_create_failed",
            )
        }
    };

    if write_shipper_contact_create_audit(
        db,
        &user,
        company_name,
        &contact,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(ShipperContactCreateResponse { contact }),
    )
        .into_response()
}

async fn update_shipper_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, contact_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<ShipperContactUpdateRequest>,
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

    if let Err(response) = require_shipper_exists(db, company_name, id).await {
        return response;
    }

    let before = match fetch_shipper_contact_record(db, company_name, id, contact_id).await {
        Ok(Some(contact)) => contact,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_contact_query_failed",
            )
        }
    };

    let values = match normalize_shipper_contact_update(&request) {
        Ok(values) => values,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    if (request.email.is_some() || request.phone.is_some())
        && !shipper_contact_sensitive_allowed(&user)
    {
        return api_error(StatusCode::FORBIDDEN, "shipper_contact_sensitive_forbidden");
    }

    if !shipper_contact_update_has_reachable_channel(&before, &values) {
        return api_error(StatusCode::BAD_REQUEST, "shipper_contact_channel_required");
    }

    let updated = sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        update contacts
        set name = coalesce($4, name),
            email = coalesce($5, email),
            phone = coalesce($6, phone),
            role = coalesce($7, role),
            preferred_communication_method = coalesce($8, preferred_communication_method),
            active = coalesce($9, active),
            do_not_contact = coalesce($10, do_not_contact),
            updated_at = now()
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
          and id = $3
        returning id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(company_name)
    .bind(id)
    .bind(contact_id)
    .bind(&values.name)
    .bind(&values.email)
    .bind(&values.phone)
    .bind(&values.role)
    .bind(&values.preferred_communication_method)
    .bind(values.active)
    .bind(values.do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match updated {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "shipper_contact_update_failed",
            )
        }
    };

    let changes = shipper_contact_changes(&before, &contact);
    if changes.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "shipper_contact_update_no_changes");
    }

    if write_shipper_contact_update_audit(
        db,
        &user,
        company_name,
        &before,
        &contact,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_contact_update_audit_failed",
        );
    }

    Json(ShipperContactUpdateResponse {
        contact,
        changed_fields: changes.iter().map(|change| change.field).collect(),
    })
    .into_response()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperCreate {
    name: String,
    legal_name: Option<String>,
    dba_name: Option<String>,
    status: String,
    status_reason: Option<String>,
    shipper_type: String,
    owner: String,
    primary_contact: String,
    primary_pickup_location: Option<String>,
    approved_pending_setup: bool,
    linked_customer: Option<String>,
    linked_customers: Option<String>,
    linked_customer_links: Vec<String>,
    after_hours_contact: Option<String>,
    pickup_instructions: Option<String>,
    driver_facing_instructions: Option<String>,
    internal_notes: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct NormalizedShipperUpdate {
    name: Option<String>,
    legal_name: Option<String>,
    dba_name: Option<String>,
    status: Option<String>,
    status_reason: Option<String>,
    shipper_type: Option<String>,
    owner: Option<String>,
    linked_customer: Option<String>,
    linked_customers: Option<String>,
    linked_customer_links: Vec<String>,
    primary_pickup_location: Option<String>,
    default_pickup_locations: Option<String>,
    pickup_instructions: Option<String>,
    driver_facing_instructions: Option<String>,
    primary_contact: Option<String>,
    after_hours_contact: Option<String>,
    contacts: Option<String>,
    locations: Option<String>,
    notes: Option<String>,
    internal_notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct ShipperFieldChange {
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ShipperTypeClassification {
    token: &'static str,
    label: &'static str,
    pickup_rule_profile: &'static str,
    access_rule_profile: &'static str,
    document_requirement_profile: &'static str,
}

#[derive(Clone, Debug, Eq, FromRow, PartialEq)]
struct ShipperCustomerLink {
    customer_id: Uuid,
    customer_name: String,
    customer_external_ref: Option<String>,
    rule_profile: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperPickupLocationCreate {
    location_id: Option<Uuid>,
    facility_name: String,
    location_role: String,
    default_pickup: bool,
    active: bool,
    address: Option<String>,
    yard_spot_instructions: Option<String>,
    appointment_required: bool,
    appointment_state: String,
    geofence_state: String,
    data_quality_state: String,
    pickup_instructions: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct NormalizedShipperPickupLocationUpdate {
    location_id: Option<Uuid>,
    facility_name: Option<String>,
    location_role: Option<String>,
    default_pickup: Option<bool>,
    active: Option<bool>,
    address: Option<String>,
    yard_spot_instructions: Option<String>,
    appointment_required: Option<bool>,
    appointment_state: Option<String>,
    geofence_state: Option<String>,
    data_quality_state: Option<String>,
    pickup_instructions: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperPickupRulesUpdate {
    appointment_required: bool,
    fcfs_allowed: bool,
    pickup_window_start: Option<String>,
    pickup_window_end: Option<String>,
    early_pickup_allowed: bool,
    late_pickup_handling: Option<String>,
    reschedule_rule: Option<String>,
    cutoff_time: Option<String>,
    check_in_requirements: Option<String>,
    pickup_number_required: bool,
    po_reference_required: bool,
    driver_id_required: bool,
    seal_required: bool,
    seal_requirements: Option<String>,
    scale_required: bool,
    scale_requirements: Option<String>,
    lumper_required: bool,
    lumper_rules: Option<String>,
    pallet_exchange_required: bool,
    pallet_rules: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperAppointmentRulesUpdate {
    appointment_method: Option<String>,
    appointment_contact: Option<String>,
    appointment_contact_id: Option<Uuid>,
    scheduling_lead_time_hours: Option<i32>,
    confirmation_number_required: bool,
    scheduling_portal_url: Option<String>,
    credentials_reference: Option<String>,
    appointment_failure_handling: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperAccessRulesUpdate {
    dock_count: Option<i32>,
    dock_hours: Option<String>,
    trailer_drop_allowed: bool,
    overnight_parking_allowed: bool,
    ppe_required: bool,
    ppe_requirements: Option<String>,
    gate_security_instructions: Option<String>,
    truck_entrance: Option<String>,
    no_idling_rules: Option<String>,
    hazmat_restrictions: Option<String>,
    reefer_plugin_available: bool,
    reefer_plugin_instructions: Option<String>,
    load_securement_requirements: Option<String>,
    driver_amenities: Option<String>,
    notes: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperContactCreate {
    name: String,
    email: Option<String>,
    phone: Option<String>,
    role: String,
    preferred_communication_method: Option<String>,
    active: bool,
    do_not_contact: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct NormalizedShipperContactUpdate {
    name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    role: Option<String>,
    preferred_communication_method: Option<String>,
    active: Option<bool>,
    do_not_contact: Option<bool>,
}

fn normalize_shipper_create_request(
    request: &ShipperCreateRequest,
) -> Result<NormalizedShipperCreate, &'static str> {
    validate_shipper_create_request(request)?;

    let name = normalize_shipper_text(request.name.as_deref()).unwrap_or_default();
    let legal_name = normalize_shipper_text(request.legal_name.as_deref()).or(Some(name.clone()));
    let pickup_location = normalize_shipper_text(request.primary_pickup_location.as_deref())
        .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()));
    let linked_customer_links = normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;

    Ok(NormalizedShipperCreate {
        name,
        legal_name,
        dba_name: normalize_shipper_text(request.dba_name.as_deref()),
        status: normalize_shipper_status(request.status.as_deref()).unwrap_or_default(),
        status_reason: normalize_shipper_text(request.status_reason.as_deref()),
        shipper_type: normalize_shipper_type(request.shipper_type.as_deref()).unwrap_or_default(),
        owner: normalize_shipper_text(request.owner.as_deref()).unwrap_or_default(),
        primary_contact: normalize_shipper_text(request.primary_contact.as_deref())
            .unwrap_or_default(),
        primary_pickup_location: pickup_location,
        approved_pending_setup: request.approved_pending_setup,
        linked_customer: normalize_shipper_text(request.linked_customer.as_deref()),
        linked_customers: shipper_customer_links_text(&linked_customer_links),
        linked_customer_links,
        after_hours_contact: normalize_shipper_text(request.after_hours_contact.as_deref()),
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        driver_facing_instructions: normalize_shipper_text(
            request.driver_facing_instructions.as_deref(),
        ),
        internal_notes: normalize_shipper_text(request.internal_notes.as_deref()),
    })
}

fn validate_shipper_create_request(request: &ShipperCreateRequest) -> Result<(), &'static str> {
    if normalize_shipper_text(request.name.as_deref()).is_none() {
        return Err("missing_shipper_name");
    }
    if normalize_shipper_status(request.status.as_deref()).is_none() {
        return Err("invalid_shipper_status");
    }
    if let Some(status) = normalize_shipper_status(request.status.as_deref()) {
        if shipper_status_requires_reason(&status)
            && normalize_shipper_text(request.status_reason.as_deref()).is_none()
        {
            return Err("missing_shipper_status_reason");
        }
    }
    if normalize_shipper_type(request.shipper_type.as_deref()).is_none() {
        return Err("invalid_shipper_type");
    }
    if normalize_shipper_text(request.owner.as_deref()).is_none() {
        return Err("missing_shipper_owner");
    }
    if normalize_shipper_text(request.primary_contact.as_deref()).is_none() {
        return Err("missing_shipper_primary_contact");
    }

    let has_pickup_location = normalize_shipper_text(request.primary_pickup_location.as_deref())
        .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()))
        .is_some();
    if !has_pickup_location && !request.approved_pending_setup {
        return Err("missing_shipper_pickup_location");
    }
    normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;

    Ok(())
}

fn normalize_shipper_update_request(
    request: &ShipperUpdateRequest,
) -> Result<NormalizedShipperUpdate, &'static str> {
    validate_shipper_update_request(request)?;

    let linked_customer = normalize_shipper_text(request.linked_customer.as_deref());
    let linked_customer_links = normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;
    let linked_customers = shipper_customer_links_text(&linked_customer_links);
    let primary_pickup_location =
        normalize_shipper_text(request.primary_pickup_location.as_deref())
            .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()));
    let default_pickup_locations =
        normalize_shipper_text(request.default_pickup_locations.as_deref())
            .or_else(|| primary_pickup_location.clone());

    Ok(NormalizedShipperUpdate {
        name: normalize_shipper_text(request.name.as_deref()),
        legal_name: normalize_shipper_text(request.legal_name.as_deref()),
        dba_name: normalize_shipper_text(request.dba_name.as_deref()),
        status: request
            .status
            .as_deref()
            .map(|_| normalize_shipper_status(request.status.as_deref()).unwrap_or_default()),
        status_reason: normalize_shipper_text(request.status_reason.as_deref()),
        shipper_type: request
            .shipper_type
            .as_deref()
            .map(|_| normalize_shipper_type(request.shipper_type.as_deref()).unwrap_or_default()),
        owner: normalize_shipper_text(request.owner.as_deref()),
        linked_customer,
        linked_customers,
        linked_customer_links,
        primary_pickup_location,
        default_pickup_locations,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        driver_facing_instructions: normalize_shipper_text(
            request.driver_facing_instructions.as_deref(),
        ),
        primary_contact: normalize_shipper_text(request.primary_contact.as_deref()),
        after_hours_contact: normalize_shipper_text(request.after_hours_contact.as_deref()),
        contacts: normalize_shipper_text(request.contacts.as_deref()),
        locations: normalize_shipper_text(request.locations.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
        internal_notes: normalize_shipper_text(request.internal_notes.as_deref()),
    })
}

fn validate_shipper_update_request(request: &ShipperUpdateRequest) -> Result<(), &'static str> {
    let has_controlled_update = [
        request.name.as_deref(),
        request.legal_name.as_deref(),
        request.dba_name.as_deref(),
        request.status.as_deref(),
        request.status_reason.as_deref(),
        request.shipper_type.as_deref(),
        request.owner.as_deref(),
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
        request.primary_pickup_location.as_deref(),
        request.pickup_location.as_deref(),
        request.default_pickup_locations.as_deref(),
        request.pickup_instructions.as_deref(),
        request.driver_facing_instructions.as_deref(),
        request.primary_contact.as_deref(),
        request.after_hours_contact.as_deref(),
        request.contacts.as_deref(),
        request.locations.as_deref(),
        request.notes.as_deref(),
        request.internal_notes.as_deref(),
    ]
    .into_iter()
    .any(|value| normalize_shipper_text(value).is_some());

    if !has_controlled_update {
        return Err("missing_shipper_update_fields");
    }
    if request.status.is_some() && normalize_shipper_status(request.status.as_deref()).is_none() {
        return Err("invalid_shipper_status");
    }
    if let Some(status) = normalize_shipper_status(request.status.as_deref()) {
        if shipper_status_requires_reason(&status)
            && normalize_shipper_text(request.status_reason.as_deref()).is_none()
        {
            return Err("missing_shipper_status_reason");
        }
    }
    if request.shipper_type.is_some()
        && normalize_shipper_type(request.shipper_type.as_deref()).is_none()
    {
        return Err("invalid_shipper_type");
    }
    normalize_shipper_customer_links(
        request.linked_customer.as_deref(),
        request.linked_customers.as_deref(),
    )?;

    Ok(())
}

fn normalize_shipper_customer_links(
    linked_customer: Option<&str>,
    linked_customers: Option<&str>,
) -> Result<Vec<String>, &'static str> {
    let mut links = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for value in [linked_customer, linked_customers].into_iter().flatten() {
        for token in value.split([',', ';', '\n']) {
            let Some(link) = normalize_shipper_text(Some(token)) else {
                continue;
            };
            if link.chars().count() > 120 {
                return Err("invalid_linked_customer");
            }
            let key = link.to_ascii_lowercase();
            if seen.insert(key) {
                links.push(link);
            }
        }
    }

    if links.len() > 20 {
        return Err("too_many_linked_customers");
    }

    Ok(links)
}

fn normalize_shipper_pickup_location_create(
    request: &ShipperPickupLocationCreateRequest,
) -> Result<NormalizedShipperPickupLocationCreate, &'static str> {
    let facility_name = normalize_shipper_text(request.facility_name.as_deref())
        .ok_or("shipper_location_facility_name_required")?;
    let location_role = normalize_shipper_pickup_location_role(request.location_role.as_deref())
        .ok_or("invalid_shipper_location_role")?;
    let appointment_state =
        normalize_shipper_pickup_appointment_state(request.appointment_state.as_deref())
            .ok_or("invalid_shipper_location_appointment_state")?;
    let geofence_state = normalize_shipper_pickup_geofence_state(request.geofence_state.as_deref())
        .ok_or("invalid_shipper_location_geofence_state")?;
    let data_quality_state =
        normalize_shipper_pickup_data_quality_state(request.data_quality_state.as_deref())
            .ok_or("invalid_shipper_location_data_quality_state")?;

    Ok(NormalizedShipperPickupLocationCreate {
        location_id: request.location_id,
        facility_name,
        default_pickup: request.default_pickup || location_role == "default_pickup",
        active: request.active.unwrap_or(true),
        address: normalize_shipper_text(request.address.as_deref()),
        yard_spot_instructions: normalize_shipper_text(request.yard_spot_instructions.as_deref()),
        appointment_required: request.appointment_required,
        appointment_state,
        geofence_state,
        data_quality_state,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
        location_role,
    })
}

fn normalize_shipper_pickup_location_update(
    request: &ShipperPickupLocationUpdateRequest,
) -> Result<NormalizedShipperPickupLocationUpdate, &'static str> {
    let has_update = request.location_id.is_some()
        || request
            .facility_name
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.location_role.is_some()
        || request.default_pickup.is_some()
        || request.active.is_some()
        || request
            .address
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .yard_spot_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.appointment_required.is_some()
        || request.appointment_state.is_some()
        || request.geofence_state.is_some()
        || request.data_quality_state.is_some()
        || request
            .pickup_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_location_update_fields");
    }

    let location_role = match request.location_role.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_location_role(request.location_role.as_deref())
                .ok_or("invalid_shipper_location_role")?,
        ),
        None => None,
    };
    let appointment_state = match request.appointment_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_appointment_state(request.appointment_state.as_deref())
                .ok_or("invalid_shipper_location_appointment_state")?,
        ),
        None => None,
    };
    let geofence_state = match request.geofence_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_geofence_state(request.geofence_state.as_deref())
                .ok_or("invalid_shipper_location_geofence_state")?,
        ),
        None => None,
    };
    let data_quality_state = match request.data_quality_state.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_data_quality_state(request.data_quality_state.as_deref())
                .ok_or("invalid_shipper_location_data_quality_state")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperPickupLocationUpdate {
        location_id: request.location_id,
        facility_name: normalize_shipper_text(request.facility_name.as_deref()),
        location_role,
        default_pickup: request.default_pickup,
        active: request.active,
        address: normalize_shipper_text(request.address.as_deref()),
        yard_spot_instructions: normalize_shipper_text(request.yard_spot_instructions.as_deref()),
        appointment_required: request.appointment_required,
        appointment_state,
        geofence_state,
        data_quality_state,
        pickup_instructions: normalize_shipper_text(request.pickup_instructions.as_deref()),
    })
}

fn normalize_shipper_pickup_rules_update(
    request: &ShipperPickupRulesUpdateRequest,
) -> Result<NormalizedShipperPickupRulesUpdate, &'static str> {
    let has_update = request.appointment_required.is_some()
        || request.fcfs_allowed.is_some()
        || request
            .pickup_window_start
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .pickup_window_end
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.early_pickup_allowed.is_some()
        || request.late_pickup_handling.is_some()
        || request.reschedule_rule.is_some()
        || request
            .cutoff_time
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .check_in_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.pickup_number_required.is_some()
        || request.po_reference_required.is_some()
        || request.driver_id_required.is_some()
        || request.seal_required.is_some()
        || request
            .seal_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.scale_required.is_some()
        || request
            .scale_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.lumper_required.is_some()
        || request
            .lumper_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.pallet_exchange_required.is_some()
        || request
            .pallet_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_pickup_rules_update_fields");
    }

    let pickup_window_start = normalize_shipper_rule_time(request.pickup_window_start.as_deref())?;
    let pickup_window_end = normalize_shipper_rule_time(request.pickup_window_end.as_deref())?;
    if let (Some(start), Some(end)) = (&pickup_window_start, &pickup_window_end) {
        if shipper_rule_minutes(start) >= shipper_rule_minutes(end) {
            return Err("invalid_shipper_pickup_rule_window");
        }
    }
    let cutoff_time = normalize_shipper_rule_time(request.cutoff_time.as_deref())?;
    let late_pickup_handling = match request.late_pickup_handling.as_deref() {
        Some(_) => Some(
            normalize_shipper_late_pickup_handling(request.late_pickup_handling.as_deref())
                .ok_or("invalid_shipper_late_pickup_handling")?,
        ),
        None => None,
    };
    let reschedule_rule = match request.reschedule_rule.as_deref() {
        Some(_) => Some(
            normalize_shipper_pickup_reschedule_rule(request.reschedule_rule.as_deref())
                .ok_or("invalid_shipper_pickup_reschedule_rule")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperPickupRulesUpdate {
        appointment_required: request.appointment_required.unwrap_or(false),
        fcfs_allowed: request.fcfs_allowed.unwrap_or(false),
        pickup_window_start,
        pickup_window_end,
        early_pickup_allowed: request.early_pickup_allowed.unwrap_or(false),
        late_pickup_handling,
        reschedule_rule,
        cutoff_time,
        check_in_requirements: normalize_shipper_text(request.check_in_requirements.as_deref()),
        pickup_number_required: request.pickup_number_required.unwrap_or(false),
        po_reference_required: request.po_reference_required.unwrap_or(false),
        driver_id_required: request.driver_id_required.unwrap_or(false),
        seal_required: request.seal_required.unwrap_or(false),
        seal_requirements: normalize_shipper_text(request.seal_requirements.as_deref()),
        scale_required: request.scale_required.unwrap_or(false),
        scale_requirements: normalize_shipper_text(request.scale_requirements.as_deref()),
        lumper_required: request.lumper_required.unwrap_or(false),
        lumper_rules: normalize_shipper_text(request.lumper_rules.as_deref()),
        pallet_exchange_required: request.pallet_exchange_required.unwrap_or(false),
        pallet_rules: normalize_shipper_text(request.pallet_rules.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_appointment_rules_update(
    request: &ShipperAppointmentRulesUpdateRequest,
) -> Result<NormalizedShipperAppointmentRulesUpdate, &'static str> {
    let has_update = request.appointment_method.is_some()
        || request
            .appointment_contact
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.appointment_contact_id.is_some()
        || request.scheduling_lead_time_hours.is_some()
        || request.confirmation_number_required.is_some()
        || request
            .scheduling_portal_url
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.credentials_reference.is_some()
        || request.appointment_failure_handling.is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_appointment_rules_update_fields");
    }

    let appointment_method = match request.appointment_method.as_deref() {
        Some(_) => Some(
            normalize_shipper_appointment_method(request.appointment_method.as_deref())
                .ok_or("invalid_shipper_appointment_method")?,
        ),
        None => None,
    };
    let appointment_failure_handling = match request.appointment_failure_handling.as_deref() {
        Some(_) => Some(
            normalize_shipper_appointment_failure_handling(
                request.appointment_failure_handling.as_deref(),
            )
            .ok_or("invalid_shipper_appointment_failure_handling")?,
        ),
        None => None,
    };
    let scheduling_lead_time_hours = match request.scheduling_lead_time_hours {
        Some(value) if (0..=720).contains(&value) => Some(value),
        Some(_) => return Err("invalid_shipper_appointment_lead_time"),
        None => None,
    };
    let scheduling_portal_url =
        normalize_shipper_appointment_portal_url(request.scheduling_portal_url.as_deref())?;
    let credentials_reference =
        normalize_shipper_credentials_reference(request.credentials_reference.as_deref())?;

    Ok(NormalizedShipperAppointmentRulesUpdate {
        appointment_method,
        appointment_contact: normalize_shipper_text(request.appointment_contact.as_deref()),
        appointment_contact_id: request.appointment_contact_id,
        scheduling_lead_time_hours,
        confirmation_number_required: request.confirmation_number_required.unwrap_or(false),
        scheduling_portal_url,
        credentials_reference,
        appointment_failure_handling,
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_access_rules_update(
    request: &ShipperAccessRulesUpdateRequest,
) -> Result<NormalizedShipperAccessRulesUpdate, &'static str> {
    let has_update = request.dock_count.is_some()
        || request
            .dock_hours
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.trailer_drop_allowed.is_some()
        || request.overnight_parking_allowed.is_some()
        || request.ppe_required.is_some()
        || request
            .ppe_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .gate_security_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .truck_entrance
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .no_idling_rules
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .hazmat_restrictions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request.reefer_plugin_available.is_some()
        || request
            .reefer_plugin_instructions
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .load_securement_requirements
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .driver_amenities
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some()
        || request
            .notes
            .as_deref()
            .and_then(|value| normalize_shipper_text(Some(value)))
            .is_some();

    if !has_update {
        return Err("missing_shipper_access_rules_update_fields");
    }
    if let Some(dock_count) = request.dock_count {
        if !(0..=999).contains(&dock_count) {
            return Err("invalid_shipper_access_dock_count");
        }
    }

    Ok(NormalizedShipperAccessRulesUpdate {
        dock_count: request.dock_count,
        dock_hours: normalize_shipper_text(request.dock_hours.as_deref()),
        trailer_drop_allowed: request.trailer_drop_allowed.unwrap_or(false),
        overnight_parking_allowed: request.overnight_parking_allowed.unwrap_or(false),
        ppe_required: request.ppe_required.unwrap_or(false),
        ppe_requirements: normalize_shipper_text(request.ppe_requirements.as_deref()),
        gate_security_instructions: normalize_shipper_text(
            request.gate_security_instructions.as_deref(),
        ),
        truck_entrance: normalize_shipper_text(request.truck_entrance.as_deref()),
        no_idling_rules: normalize_shipper_text(request.no_idling_rules.as_deref()),
        hazmat_restrictions: normalize_shipper_text(request.hazmat_restrictions.as_deref()),
        reefer_plugin_available: request.reefer_plugin_available.unwrap_or(false),
        reefer_plugin_instructions: normalize_shipper_text(
            request.reefer_plugin_instructions.as_deref(),
        ),
        load_securement_requirements: normalize_shipper_text(
            request.load_securement_requirements.as_deref(),
        ),
        driver_amenities: normalize_shipper_text(request.driver_amenities.as_deref()),
        notes: normalize_shipper_text(request.notes.as_deref()),
    })
}

fn normalize_shipper_contact_create(
    request: &ShipperContactCreateRequest,
) -> Result<NormalizedShipperContactCreate, &'static str> {
    let name =
        normalize_shipper_text(request.name.as_deref()).ok_or("shipper_contact_name_required")?;
    let role = normalize_shipper_contact_role(request.role.as_deref())
        .ok_or("shipper_contact_role_required")?;
    let preferred_communication_method = match request.preferred_communication_method.as_deref() {
        Some(_) => Some(
            normalize_shipper_contact_method(request.preferred_communication_method.as_deref())
                .ok_or("invalid_shipper_contact_method")?,
        ),
        None => None,
    };
    let email = normalize_shipper_email(request.email.as_deref())
        .map_err(|_| "invalid_shipper_contact_email")?;
    let phone = normalize_shipper_phone(request.phone.as_deref())
        .map_err(|_| "invalid_shipper_contact_phone")?;

    if !request.do_not_contact && email.is_none() && phone.is_none() {
        return Err("shipper_contact_channel_required");
    }

    Ok(NormalizedShipperContactCreate {
        name,
        email,
        phone,
        role,
        preferred_communication_method,
        active: !request.inactive,
        do_not_contact: request.do_not_contact,
    })
}

fn normalize_shipper_contact_update(
    request: &ShipperContactUpdateRequest,
) -> Result<NormalizedShipperContactUpdate, &'static str> {
    let has_update = request
        .name
        .as_deref()
        .and_then(|value| normalize_shipper_text(Some(value)))
        .is_some()
        || request.email.is_some()
        || request.phone.is_some()
        || request.role.is_some()
        || request.preferred_communication_method.is_some()
        || request.active.is_some()
        || request.do_not_contact.is_some();

    if !has_update {
        return Err("shipper_contact_update_no_changes");
    }

    let role = match request.role.as_deref() {
        Some(_) => Some(
            normalize_shipper_contact_role(request.role.as_deref())
                .ok_or("shipper_contact_role_required")?,
        ),
        None => None,
    };
    let preferred_communication_method = match request.preferred_communication_method.as_deref() {
        Some(_) => Some(
            normalize_shipper_contact_method(request.preferred_communication_method.as_deref())
                .ok_or("invalid_shipper_contact_method")?,
        ),
        None => None,
    };

    Ok(NormalizedShipperContactUpdate {
        name: normalize_shipper_text(request.name.as_deref()),
        email: normalize_shipper_email(request.email.as_deref())
            .map_err(|_| "invalid_shipper_contact_email")?,
        phone: normalize_shipper_phone(request.phone.as_deref())
            .map_err(|_| "invalid_shipper_contact_phone")?,
        role,
        preferred_communication_method,
        active: request.active,
        do_not_contact: request.do_not_contact,
    })
}

fn shipper_contact_sensitive_allowed(user: &AuthUser) -> bool {
    has_permission(user, "shippers.contacts.sensitive")
        || has_permission(user, "shippers.admin")
        || has_permission(user, "search.admin")
}

fn shipper_contact_update_has_reachable_channel(
    before: &ShipperContactRecord,
    values: &NormalizedShipperContactUpdate,
) -> bool {
    if values.do_not_contact == Some(true) {
        return true;
    }

    let email = values.email.as_ref().or(before.email.as_ref());
    let phone = values.phone.as_ref().or(before.phone.as_ref());
    email.is_some() || phone.is_some()
}

fn normalize_shipper_contact_role(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "shipping_office"
        | "appointment_desk"
        | "warehouse_supervisor"
        | "guard_shack"
        | "after_hours"
        | "escalation"
        | "billing_admin" => Some(normalized),
        "shipping" => Some("shipping_office".to_string()),
        "warehouse" | "dock_supervisor" => Some("warehouse_supervisor".to_string()),
        "billing" | "admin" => Some("billing_admin".to_string()),
        _ => None,
    }
}

fn normalize_shipper_contact_method(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "email" | "phone" | "sms" | "portal" | "none" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_email(value: Option<&str>) -> Result<Option<String>, ()> {
    let Some(email) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    if email.contains('@') && email.contains('.') && !email.contains(' ') {
        Ok(Some(email.to_ascii_lowercase()))
    } else {
        Err(())
    }
}

fn normalize_shipper_phone(value: Option<&str>) -> Result<Option<String>, ()> {
    let Some(phone) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let digit_count = phone.chars().filter(|ch| ch.is_ascii_digit()).count();
    if digit_count >= 7 {
        Ok(Some(phone))
    } else {
        Err(())
    }
}

fn normalize_shipper_pickup_location_role(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "default_pickup" | "alternate_pickup" | "yard" | "spot" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_pickup_appointment_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "not_required".to_string());
    match normalized.as_str() {
        "required" | "not_required" | "scheduled" | "pending" | "confirmed" | "not_supported" => {
            Some(normalized)
        }
        _ => None,
    }
}

fn normalize_shipper_pickup_geofence_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "not_configured".to_string());
    match normalized.as_str() {
        "configured" | "not_configured" | "missing" | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_pickup_data_quality_state(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value).unwrap_or_else(|| "complete".to_string());
    match normalized.as_str() {
        "complete" | "missing_address" | "missing_geofence" | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_late_pickup_handling(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "call_ahead" | "reschedule" | "work_in" | "reject" | "after_hours_only" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_pickup_reschedule_rule(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "same_day_allowed"
        | "next_day_required"
        | "appointment_team_required"
        | "customer_approval_required" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_appointment_method(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "phone" | "email" | "portal" | "edi" | "customer_managed" | "shipper_managed"
        | "not_required" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_appointment_failure_handling(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "hold_pickup"
        | "call_shipper"
        | "escalate_to_customer"
        | "reschedule"
        | "mark_setup_blocked" => Some(normalized),
        _ => None,
    }
}

fn normalize_shipper_appointment_portal_url(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(url) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let lower = url.to_ascii_lowercase();
    if (lower.starts_with("https://") || lower.starts_with("http://")) && !url.contains(' ') {
        Ok(Some(url))
    } else {
        Err("invalid_shipper_appointment_portal_url")
    }
}

fn normalize_shipper_credentials_reference(
    value: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let Some(reference) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let lower = reference.to_ascii_lowercase();
    let raw_markers = [
        "password=",
        "passwd=",
        "token=",
        "api_key=",
        "apikey=",
        "client_secret=",
        "username:",
        "login:",
    ];
    if reference.contains(char::is_whitespace)
        || raw_markers.iter().any(|marker| lower.contains(marker))
    {
        return Err("invalid_shipper_appointment_credentials_reference");
    }
    Ok(Some(reference))
}

fn normalize_shipper_rule_time(value: Option<&str>) -> Result<Option<String>, &'static str> {
    let Some(value) = normalize_shipper_text(value) else {
        return Ok(None);
    };
    let parts = value.split(':').collect::<Vec<_>>();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return Err("invalid_shipper_pickup_rule_time");
    }
    let Ok(hour) = parts[0].parse::<u32>() else {
        return Err("invalid_shipper_pickup_rule_time");
    };
    let Ok(minute) = parts[1].parse::<u32>() else {
        return Err("invalid_shipper_pickup_rule_time");
    };
    if hour > 23 || minute > 59 {
        return Err("invalid_shipper_pickup_rule_time");
    }
    Ok(Some(format!("{hour:02}:{minute:02}")))
}

fn shipper_rule_minutes(value: &str) -> u32 {
    let mut parts = value.split(':');
    let hour = parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    let minute = parts
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(0);
    hour * 60 + minute
}

fn shipper_customer_links_text(links: &[String]) -> Option<String> {
    if links.is_empty() {
        None
    } else {
        Some(links.join(", "))
    }
}

fn normalize_shipper_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty() && value.chars().count() <= 200)
        .map(ToOwned::to_owned)
}

fn normalize_shipper_status(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "active" | "inactive" | "blocked" | "onboarding" | "needs_review" | "archived"
        | "restored" => Some(normalized),
        _ => None,
    }
}

fn shipper_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "needs_review" | "archived")
}

fn shipper_status_blocks_new_pickup(status: &str) -> bool {
    matches!(
        status.trim().to_ascii_lowercase().as_str(),
        "blocked" | "archived"
    )
}

fn shipper_operational_use_state(shipper: &ShipperRecord) -> &'static str {
    if shipper_status_blocks_new_pickup(&shipper.status) {
        "new_pickup_blocked"
    } else {
        "new_pickup_allowed"
    }
}

fn normalize_shipper_type(value: Option<&str>) -> Option<String> {
    shipper_type_classification(value?).map(|classification| classification.token.to_string())
}

fn shipper_type_classification(value: &str) -> Option<ShipperTypeClassification> {
    let normalized = normalize_shipper_token(Some(value))?;
    match normalized.as_str() {
        "customer_shipper" => Some(ShipperTypeClassification {
            token: "customer_shipper",
            label: "Customer shipper",
            pickup_rule_profile: "customer_pickup_rules",
            access_rule_profile: "standard_facility_access",
            document_requirement_profile: "customer_pickup_documents",
        }),
        "third_party_shipper" => Some(ShipperTypeClassification {
            token: "third_party_shipper",
            label: "Third-party shipper",
            pickup_rule_profile: "third_party_pickup_rules",
            access_rule_profile: "appointment_verified_access",
            document_requirement_profile: "third_party_pickup_documents",
        }),
        "warehouse" => Some(ShipperTypeClassification {
            token: "warehouse",
            label: "Warehouse",
            pickup_rule_profile: "warehouse_pickup_rules",
            access_rule_profile: "warehouse_dock_access",
            document_requirement_profile: "warehouse_pickup_documents",
        }),
        "manufacturer" => Some(ShipperTypeClassification {
            token: "manufacturer",
            label: "Manufacturer",
            pickup_rule_profile: "manufacturing_pickup_rules",
            access_rule_profile: "plant_access",
            document_requirement_profile: "manufacturing_pickup_documents",
        }),
        "distributor" => Some(ShipperTypeClassification {
            token: "distributor",
            label: "Distributor",
            pickup_rule_profile: "distribution_pickup_rules",
            access_rule_profile: "distribution_access",
            document_requirement_profile: "distribution_pickup_documents",
        }),
        "port_terminal_shipper" => Some(ShipperTypeClassification {
            token: "port_terminal_shipper",
            label: "Port/terminal shipper",
            pickup_rule_profile: "port_terminal_pickup_rules",
            access_rule_profile: "port_terminal_access",
            document_requirement_profile: "port_terminal_documents",
        }),
        "cross_dock_shipper" => Some(ShipperTypeClassification {
            token: "cross_dock_shipper",
            label: "Cross-dock shipper",
            pickup_rule_profile: "cross_dock_pickup_rules",
            access_rule_profile: "cross_dock_access",
            document_requirement_profile: "cross_dock_documents",
        }),
        "other" => Some(ShipperTypeClassification {
            token: "other",
            label: "Other",
            pickup_rule_profile: "standard_pickup_rules",
            access_rule_profile: "standard_facility_access",
            document_requirement_profile: "standard_pickup_documents",
        }),
        _ => None,
    }
}

fn normalize_shipper_token(value: Option<&str>) -> Option<String> {
    normalize_shipper_text(value).map(|value| {
        value
            .to_ascii_lowercase()
            .replace([' ', '-', '/'], "_")
            .replace("__", "_")
    })
}

async fn shipper_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from shippers
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
        )
        "#,
    )
    .bind(company_name)
    .bind(name)
    .fetch_one(db)
    .await
}

async fn shipper_update_duplicate_name_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    name: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from shippers
            where company_name = $1
              and id <> $2
              and lower(trim(name)) = lower(trim($3))
        )
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(name)
    .fetch_one(db)
    .await
}

async fn require_shipper_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<(), Response> {
    match sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from shippers
            where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .fetch_one(db)
    .await
    {
        Ok(true) => Ok(()),
        Ok(false) => Err(api_error(StatusCode::NOT_FOUND, "not_found")),
        Err(_) => Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "shipper_lookup_failed",
        )),
    }
}

async fn shipper_linked_location_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from locations
            where id = $1 and company_name = $2
        )
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_pickup_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperPickupLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_pickup_locations
        where company_name = $1
          and shipper_id = $2
          and active
        order by default_pickup desc, lower(facility_name), created_at desc
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_pickup_location_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    location_id: Uuid,
) -> Result<Option<ShipperPickupLocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupLocationRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            location_id::text as location_id,
            facility_name,
            location_role,
            default_pickup,
            active,
            address,
            yard_spot_instructions,
            appointment_required,
            appointment_state,
            geofence_state,
            data_quality_state,
            pickup_instructions,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_pickup_locations
        where company_name = $1
          and shipper_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(location_id)
    .fetch_optional(db)
    .await
}

async fn fetch_shipper_pickup_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperPickupRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            appointment_required,
            fcfs_allowed,
            pickup_window_start,
            pickup_window_end,
            early_pickup_allowed,
            late_pickup_handling,
            reschedule_rule,
            cutoff_time,
            check_in_requirements,
            pickup_number_required,
            po_reference_required,
            driver_id_required,
            seal_required,
            seal_requirements,
            scale_required,
            scale_requirements,
            lumper_required,
            lumper_rules,
            pallet_exchange_required,
            pallet_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_pickup_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_pickup_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperPickupRulesUpdate,
) -> Result<ShipperPickupRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperPickupRulesRecord>(
        r#"
        insert into shipper_pickup_rules (
            id, company_name, shipper_id, appointment_required, fcfs_allowed,
            pickup_window_start, pickup_window_end, early_pickup_allowed,
            late_pickup_handling, reschedule_rule, cutoff_time, check_in_requirements,
            pickup_number_required, po_reference_required, driver_id_required,
            seal_required, seal_requirements, scale_required, scale_requirements,
            lumper_required, lumper_rules, pallet_exchange_required, pallet_rules, notes
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
            $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24
        )
        on conflict (company_name, shipper_id)
        do update set appointment_required = excluded.appointment_required,
            fcfs_allowed = excluded.fcfs_allowed,
            pickup_window_start = excluded.pickup_window_start,
            pickup_window_end = excluded.pickup_window_end,
            early_pickup_allowed = excluded.early_pickup_allowed,
            late_pickup_handling = excluded.late_pickup_handling,
            reschedule_rule = excluded.reschedule_rule,
            cutoff_time = excluded.cutoff_time,
            check_in_requirements = excluded.check_in_requirements,
            pickup_number_required = excluded.pickup_number_required,
            po_reference_required = excluded.po_reference_required,
            driver_id_required = excluded.driver_id_required,
            seal_required = excluded.seal_required,
            seal_requirements = excluded.seal_requirements,
            scale_required = excluded.scale_required,
            scale_requirements = excluded.scale_requirements,
            lumper_required = excluded.lumper_required,
            lumper_rules = excluded.lumper_rules,
            pallet_exchange_required = excluded.pallet_exchange_required,
            pallet_rules = excluded.pallet_rules,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            appointment_required,
            fcfs_allowed,
            pickup_window_start,
            pickup_window_end,
            early_pickup_allowed,
            late_pickup_handling,
            reschedule_rule,
            cutoff_time,
            check_in_requirements,
            pickup_number_required,
            po_reference_required,
            driver_id_required,
            seal_required,
            seal_requirements,
            scale_required,
            scale_requirements,
            lumper_required,
            lumper_rules,
            pallet_exchange_required,
            pallet_rules,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(values.appointment_required)
    .bind(values.fcfs_allowed)
    .bind(&values.pickup_window_start)
    .bind(&values.pickup_window_end)
    .bind(values.early_pickup_allowed)
    .bind(&values.late_pickup_handling)
    .bind(&values.reschedule_rule)
    .bind(&values.cutoff_time)
    .bind(&values.check_in_requirements)
    .bind(values.pickup_number_required)
    .bind(values.po_reference_required)
    .bind(values.driver_id_required)
    .bind(values.seal_required)
    .bind(&values.seal_requirements)
    .bind(values.scale_required)
    .bind(&values.scale_requirements)
    .bind(values.lumper_required)
    .bind(&values.lumper_rules)
    .bind(values.pallet_exchange_required)
    .bind(&values.pallet_rules)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_appointment_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperAppointmentRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperAppointmentRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            appointment_method,
            appointment_contact,
            appointment_contact_id::text as appointment_contact_id,
            scheduling_lead_time_hours,
            confirmation_number_required,
            scheduling_portal_url,
            credentials_reference,
            appointment_failure_handling,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_appointment_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_appointment_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperAppointmentRulesUpdate,
) -> Result<ShipperAppointmentRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperAppointmentRulesRecord>(
        r#"
        insert into shipper_appointment_rules (
            id, company_name, shipper_id, appointment_method, appointment_contact,
            appointment_contact_id, scheduling_lead_time_hours, confirmation_number_required,
            scheduling_portal_url, credentials_reference, appointment_failure_handling, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        on conflict (company_name, shipper_id)
        do update set appointment_method = excluded.appointment_method,
            appointment_contact = excluded.appointment_contact,
            appointment_contact_id = excluded.appointment_contact_id,
            scheduling_lead_time_hours = excluded.scheduling_lead_time_hours,
            confirmation_number_required = excluded.confirmation_number_required,
            scheduling_portal_url = excluded.scheduling_portal_url,
            credentials_reference = excluded.credentials_reference,
            appointment_failure_handling = excluded.appointment_failure_handling,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            appointment_method,
            appointment_contact,
            appointment_contact_id::text as appointment_contact_id,
            scheduling_lead_time_hours,
            confirmation_number_required,
            scheduling_portal_url,
            credentials_reference,
            appointment_failure_handling,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(&values.appointment_method)
    .bind(&values.appointment_contact)
    .bind(values.appointment_contact_id)
    .bind(values.scheduling_lead_time_hours)
    .bind(values.confirmation_number_required)
    .bind(&values.scheduling_portal_url)
    .bind(&values.credentials_reference)
    .bind(&values.appointment_failure_handling)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_access_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperAccessRulesRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperAccessRulesRecord>(
        r#"
        select id::text as id,
            shipper_id::text as shipper_id,
            dock_count,
            dock_hours,
            trailer_drop_allowed,
            overnight_parking_allowed,
            ppe_required,
            ppe_requirements,
            gate_security_instructions,
            truck_entrance,
            no_idling_rules,
            hazmat_restrictions,
            reefer_plugin_available,
            reefer_plugin_instructions,
            load_securement_requirements,
            driver_amenities,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        from shipper_access_rules
        where company_name = $1
          and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_optional(db)
    .await
}

async fn upsert_shipper_access_rules(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    values: &NormalizedShipperAccessRulesUpdate,
) -> Result<ShipperAccessRulesRecord, sqlx::Error> {
    sqlx::query_as::<_, ShipperAccessRulesRecord>(
        r#"
        insert into shipper_access_rules (
            id, company_name, shipper_id, dock_count, dock_hours,
            trailer_drop_allowed, overnight_parking_allowed, ppe_required,
            ppe_requirements, gate_security_instructions, truck_entrance,
            no_idling_rules, hazmat_restrictions, reefer_plugin_available,
            reefer_plugin_instructions, load_securement_requirements,
            driver_amenities, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
        on conflict (company_name, shipper_id)
        do update set dock_count = excluded.dock_count,
            dock_hours = excluded.dock_hours,
            trailer_drop_allowed = excluded.trailer_drop_allowed,
            overnight_parking_allowed = excluded.overnight_parking_allowed,
            ppe_required = excluded.ppe_required,
            ppe_requirements = excluded.ppe_requirements,
            gate_security_instructions = excluded.gate_security_instructions,
            truck_entrance = excluded.truck_entrance,
            no_idling_rules = excluded.no_idling_rules,
            hazmat_restrictions = excluded.hazmat_restrictions,
            reefer_plugin_available = excluded.reefer_plugin_available,
            reefer_plugin_instructions = excluded.reefer_plugin_instructions,
            load_securement_requirements = excluded.load_securement_requirements,
            driver_amenities = excluded.driver_amenities,
            notes = excluded.notes,
            updated_at = now()
        returning id::text as id,
            shipper_id::text as shipper_id,
            dock_count,
            dock_hours,
            trailer_drop_allowed,
            overnight_parking_allowed,
            ppe_required,
            ppe_requirements,
            gate_security_instructions,
            truck_entrance,
            no_idling_rules,
            hazmat_restrictions,
            reefer_plugin_available,
            reefer_plugin_instructions,
            load_securement_requirements,
            driver_amenities,
            notes,
            created_at::text as created_at,
            updated_at::text as updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(shipper_id)
    .bind(values.dock_count)
    .bind(&values.dock_hours)
    .bind(values.trailer_drop_allowed)
    .bind(values.overnight_parking_allowed)
    .bind(values.ppe_required)
    .bind(&values.ppe_requirements)
    .bind(&values.gate_security_instructions)
    .bind(&values.truck_entrance)
    .bind(&values.no_idling_rules)
    .bind(&values.hazmat_restrictions)
    .bind(values.reefer_plugin_available)
    .bind(&values.reefer_plugin_instructions)
    .bind(&values.load_securement_requirements)
    .bind(&values.driver_amenities)
    .bind(&values.notes)
    .fetch_one(db)
    .await
}

async fn fetch_shipper_contacts(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Vec<ShipperContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        select id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        from contacts
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
        order by active desc,
            do_not_contact asc,
            lower(role),
            lower(name),
            created_at desc
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .fetch_all(db)
    .await
}

async fn fetch_shipper_contact_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    contact_id: Uuid,
) -> Result<Option<ShipperContactRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperContactRecord>(
        r#"
        select id::text as id,
            entity_id::text as shipper_id,
            name,
            email,
            phone,
            role,
            preferred_communication_method,
            active,
            do_not_contact,
            created_at::text as created_at,
            updated_at::text as updated_at
        from contacts
        where company_name = $1
          and entity_type = 'shipper'
          and entity_id = $2
          and id = $3
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(contact_id)
    .fetch_optional(db)
    .await
}

async fn shipper_contact_id_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    contact_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists (
            select 1
            from contacts
            where company_name = $1
              and entity_type = 'shipper'
              and entity_id = $2
              and id = $3
        )
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(contact_id)
    .fetch_one(db)
    .await
}

async fn clear_default_shipper_pickup_locations(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_pickup_locations
        set default_pickup = false,
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and active
          and default_pickup
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(db)
    .await?;

    Ok(())
}

async fn clear_default_shipper_pickup_locations_except(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    location_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_pickup_locations
        set default_pickup = false,
            updated_at = now()
        where company_name = $1
          and shipper_id = $2
          and id <> $3
          and active
          and default_pickup
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .bind(location_id)
    .execute(db)
    .await?;

    Ok(())
}

#[derive(Debug, Eq, PartialEq)]
enum ShipperCustomerLinkError {
    Missing,
    Query,
}

async fn fetch_shipper_customer_links(
    db: &sqlx::PgPool,
    company_name: &str,
    requested_links: &[String],
) -> Result<Vec<ShipperCustomerLink>, ShipperCustomerLinkError> {
    if requested_links.is_empty() {
        return Ok(Vec::new());
    }

    let requested_ids = requested_links
        .iter()
        .filter(|link| Uuid::parse_str(link).is_ok())
        .cloned()
        .collect::<Vec<_>>();
    let requested_keys = requested_links
        .iter()
        .map(|link| link.trim().to_ascii_lowercase())
        .collect::<Vec<_>>();

    let links = sqlx::query_as::<_, ShipperCustomerLink>(
        r#"
        select id as customer_id,
               name as customer_name,
               external_ref as customer_external_ref,
               ('customer_specific_shipper_rules:' || id::text) as rule_profile
        from customers
        where company_name = $1
          and (
              id::text = any($2)
              or lower(trim(name)) = any($3)
              or lower(trim(coalesce(external_ref, ''))) = any($3)
          )
        order by lower(trim(name)), id
        "#,
    )
    .bind(company_name)
    .bind(&requested_ids)
    .bind(&requested_keys)
    .fetch_all(db)
    .await
    .map_err(|_| ShipperCustomerLinkError::Query)?;

    if !shipper_customer_links_cover_requested(&links, requested_links) {
        return Err(ShipperCustomerLinkError::Missing);
    }

    Ok(links)
}

fn shipper_customer_links_cover_requested(
    resolved_links: &[ShipperCustomerLink],
    requested_links: &[String],
) -> bool {
    requested_links.iter().all(|requested| {
        let requested_key = requested.trim().to_ascii_lowercase();
        resolved_links.iter().any(|link| {
            link.customer_id.to_string() == requested_key
                || link.customer_name.trim().eq_ignore_ascii_case(requested)
                || link
                    .customer_external_ref
                    .as_deref()
                    .is_some_and(|external_ref| external_ref.trim().eq_ignore_ascii_case(requested))
        })
    })
}

async fn sync_shipper_customer_links(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
    customer_links: &[ShipperCustomerLink],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        update shipper_customer_links
        set active = false,
            updated_at = now()
        where company_name = $1 and shipper_id = $2
        "#,
    )
    .bind(company_name)
    .bind(shipper_id)
    .execute(db)
    .await?;

    for link in customer_links {
        sqlx::query(
            r#"
            insert into shipper_customer_links (
                id, company_name, shipper_id, customer_id, customer_name,
                customer_rule_profile, active
            )
            values ($1, $2, $3, $4, $5, $6, true)
            on conflict (company_name, shipper_id, customer_id)
            do update set customer_name = excluded.customer_name,
                          customer_rule_profile = excluded.customer_rule_profile,
                          active = true,
                          updated_at = now()
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(company_name)
        .bind(shipper_id)
        .bind(link.customer_id)
        .bind(&link.customer_name)
        .bind(&link.rule_profile)
        .execute(db)
        .await?;
    }

    Ok(())
}

async fn fetch_shipper_record(
    db: &sqlx::PgPool,
    company_name: &str,
    shipper_id: Uuid,
) -> Result<Option<ShipperRecord>, sqlx::Error> {
    sqlx::query_as::<_, ShipperRecord>(
        r#"
        select id::text as id,
            name,
            status,
            status_reason,
            primary_pickup_location,
            primary_contact,
            linked_customer,
            (
                select string_agg(scl.customer_id::text, ', ' order by scl.customer_name)
                from shipper_customer_links scl
                where scl.company_name = shippers.company_name
                  and scl.shipper_id = shippers.id
                  and scl.active
            ) as linked_customer_ids,
            (
                select string_agg(scl.customer_rule_profile, ', ' order by scl.customer_name)
                from shipper_customer_links scl
                where scl.company_name = shippers.company_name
                  and scl.shipper_id = shippers.id
                  and scl.active
            ) as linked_customer_rule_profiles,
            null::bigint as open_pickup_loads,
            null::boolean as appointment_required,
            null::text as pickup_hours_status,
            null::text as dock_restrictions,
            null::text as commodity_profile,
            null::text as document_requirements,
            null::text as last_pickup,
            null::text as missed_pickup_rate,
            null::text as detention_risk,
            null::text as risk_flags,
            owner,
            updated_at::text as updated_at,
            legal_name,
            dba_name,
            shipper_type,
            case shipper_type
                when 'customer_shipper' then 'Customer shipper'
                when 'third_party_shipper' then 'Third-party shipper'
                when 'warehouse' then 'Warehouse'
                when 'manufacturer' then 'Manufacturer'
                when 'distributor' then 'Distributor'
                when 'port_terminal_shipper' then 'Port/terminal shipper'
                when 'cross_dock_shipper' then 'Cross-dock shipper'
                when 'other' then 'Other'
            end as shipper_type_label,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_rules'
                when 'third_party_shipper' then 'third_party_pickup_rules'
                when 'warehouse' then 'warehouse_pickup_rules'
                when 'manufacturer' then 'manufacturing_pickup_rules'
                when 'distributor' then 'distribution_pickup_rules'
                when 'port_terminal_shipper' then 'port_terminal_pickup_rules'
                when 'cross_dock_shipper' then 'cross_dock_pickup_rules'
                when 'other' then 'standard_pickup_rules'
            end as pickup_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'standard_facility_access'
                when 'third_party_shipper' then 'appointment_verified_access'
                when 'warehouse' then 'warehouse_dock_access'
                when 'manufacturer' then 'plant_access'
                when 'distributor' then 'distribution_access'
                when 'port_terminal_shipper' then 'port_terminal_access'
                when 'cross_dock_shipper' then 'cross_dock_access'
                when 'other' then 'standard_facility_access'
            end as access_rule_profile,
            case shipper_type
                when 'customer_shipper' then 'customer_pickup_documents'
                when 'third_party_shipper' then 'third_party_pickup_documents'
                when 'warehouse' then 'warehouse_pickup_documents'
                when 'manufacturer' then 'manufacturing_pickup_documents'
                when 'distributor' then 'distribution_pickup_documents'
                when 'port_terminal_shipper' then 'port_terminal_documents'
                when 'cross_dock_shipper' then 'cross_dock_documents'
                when 'other' then 'standard_pickup_documents'
            end as document_requirement_profile,
            coalesce(linked_customers, linked_customer) as linked_customers,
            coalesce(default_pickup_locations, primary_pickup_location) as default_pickup_locations,
            after_hours_contact,
            pickup_instructions,
            driver_facing_instructions,
            internal_notes,
            contacts,
            locations,
            notes,
            ('Updated ' || updated_at::text) as audit_summary
        from shippers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(shipper_id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn write_shipper_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    shipper: &ShipperRecord,
    approved_pending_setup: bool,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_create_audit_event(
            actor,
            company_name,
            shipper,
            approved_pending_setup,
            correlation_id,
        ),
    )
    .await
}

fn shipper_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    shipper: &ShipperRecord,
    approved_pending_setup: bool,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "created_fields": [
            "name",
            "status",
            "status_reason",
            "shipper_type",
            "owner",
            "primary_contact",
            "primary_pickup_location",
            "linked_customers",
            "linked_customer_ids",
            "linked_customer_rule_profiles",
            "approved_pending_setup"
        ],
        "after": {
            "name": shipper.name,
            "status": shipper.status,
            "status_reason": shipper.status_reason,
            "shipper_type": shipper.shipper_type,
            "owner": shipper.owner,
            "primary_contact": shipper.primary_contact,
            "primary_pickup_location": shipper.primary_pickup_location,
            "linked_customer": shipper.linked_customer,
            "linked_customers": shipper.linked_customers,
            "linked_customer_ids": shipper.linked_customer_ids,
            "linked_customer_rule_profiles": shipper.linked_customer_rule_profiles,
            "approved_pending_setup": approved_pending_setup,
            "operational_use_state": shipper_operational_use_state(shipper)
        }
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&shipper.name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers")
    .with_operation("create_shipper")
    .with_record(Some("shipper"), Some(&shipper.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

async fn write_shipper_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

async fn write_shipper_pickup_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &ShipperPickupLocationRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_pickup_location_create_audit_event(actor, company_name, location, correlation_id),
    )
    .await
}

async fn write_shipper_pickup_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperPickupLocationRecord,
    after: &ShipperPickupLocationRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_pickup_location_update_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_pickup_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperPickupRulesRecord>,
    after: &ShipperPickupRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_pickup_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_appointment_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAppointmentRulesRecord>,
    after: &ShipperAppointmentRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_appointment_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_access_rules_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAccessRulesRecord>,
    after: &ShipperAccessRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_access_rules_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

async fn write_shipper_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    contact: &ShipperContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_contact_create_audit_event(actor, company_name, contact, correlation_id),
    )
    .await
}

async fn write_shipper_contact_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperContactRecord,
    after: &ShipperContactRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        shipper_contact_update_audit_event(
            actor,
            company_name,
            before,
            after,
            changes,
            correlation_id,
        ),
    )
    .await
}

fn shipper_pickup_location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &ShipperPickupLocationRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": location.shipper_id,
        "location_id": location.location_id,
        "created_fields": [
            "facility_name",
            "location_role",
            "default_pickup",
            "active",
            "address",
            "yard_spot_instructions",
            "appointment_required",
            "appointment_state",
            "geofence_state",
            "data_quality_state",
            "pickup_instructions"
        ],
        "after": {
            "facility_name": location.facility_name,
            "location_role": location.location_role,
            "default_pickup": location.default_pickup,
            "active": location.active,
            "address": location.address,
            "yard_spot_instructions": location.yard_spot_instructions,
            "appointment_required": location.appointment_required,
            "appointment_state": location.appointment_state,
            "geofence_state": location.geofence_state,
            "data_quality_state": location.data_quality_state,
            "pickup_instructions_present": location.pickup_instructions.is_some()
        }
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&location.facility_name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/:id/locations")
    .with_operation("create_shipper_pickup_location")
    .with_record(Some("shipper_pickup_location"), Some(&location.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_pickup_location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperPickupLocationRecord,
    after: &ShipperPickupLocationRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "location_id": after.location_id,
        "before": shipper_pickup_location_audit_snapshot(before),
        "after": shipper_pickup_location_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&after.facility_name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/shippers/:id/locations/:location_id")
    .with_operation("update_shipper_pickup_location")
    .with_record(Some("shipper_pickup_location"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_pickup_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperPickupRulesRecord>,
    after: &ShipperPickupRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_pickup_rules_audit_snapshot),
        "after": shipper_pickup_rules_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("pickup_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/pickup-rules")
    .with_operation("update_shipper_pickup_rules")
    .with_record(Some("shipper_pickup_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_appointment_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAppointmentRulesRecord>,
    after: &ShipperAppointmentRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let mut change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let before_credentials_present = before
        .and_then(|rules| rules.credentials_reference.as_ref())
        .is_some();
    let after_credentials_present = after.credentials_reference.is_some();
    if before_credentials_present != after_credentials_present {
        change_map.insert(
            "setup_reference_presence".to_string(),
            json!({
                "before": before_credentials_present.then_some("present"),
                "after": after_credentials_present.then_some("present"),
            }),
        );
    }
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_appointment_rules_audit_snapshot),
        "after": shipper_appointment_rules_audit_snapshot(after),
        "setup_blockers": shipper_appointment_setup_blockers(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("appointment_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/appointment-rules")
    .with_operation("update_shipper_appointment_rules")
    .with_record(Some("shipper_appointment_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_access_rules_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: Option<&ShipperAccessRulesRecord>,
    after: &ShipperAccessRulesRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": before.map(shipper_access_rules_audit_snapshot),
        "after": shipper_access_rules_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some("access_rules"),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PUT /api/shippers/:id/access-rules")
    .with_operation("update_shipper_access_rules")
    .with_record(Some("shipper_access_rules"), Some(&after.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    contact: &ShipperContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let filters = json!({
        "actor": actor.email,
        "shipper_id": contact.shipper_id,
        "created_fields": [
            "name",
            "email",
            "phone",
            "role",
            "preferred_communication_method",
            "active",
            "do_not_contact"
        ],
        "after": {
            "name": contact.name,
            "role": contact.role,
            "preferred_communication_method": contact.preferred_communication_method,
            "active": contact.active,
            "do_not_contact": contact.do_not_contact,
            "email_present": contact.email.is_some(),
            "phone_present": contact.phone.is_some()
        }
    });

    SearchAuditEvent::new(
        Some(actor.id),
        Some(&contact.name),
        "shippers",
        filters,
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/shippers/:id/contacts")
    .with_operation("create_shipper_contact")
    .with_record(Some("shipper_contact"), Some(&contact.id))
    .with_source("saber_tms")
    .with_correlation_id(correlation_id)
}

fn shipper_contact_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperContactRecord,
    after: &ShipperContactRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "shipper_id": after.shipper_id,
        "before": shipper_contact_audit_snapshot(before),
        "after": shipper_contact_audit_snapshot(after),
        "changed_fields": changed_fields,
        "changes": change_map,
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("PATCH /api/shippers/:id/contacts/:contact_id")
        .with_operation("update_shipper_contact")
        .with_record(Some("shipper_contact"), Some(&after.id))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_contact_changes(
    before: &ShipperContactRecord,
    after: &ShipperContactRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(&mut changes, "name", json!(before.name), json!(after.name));
    push_shipper_change(
        &mut changes,
        "email",
        json!(before.email.as_ref().map(|_| "present")),
        json!(after.email.as_ref().map(|_| "present")),
    );
    push_shipper_change(
        &mut changes,
        "phone",
        json!(before.phone.as_ref().map(|_| "present")),
        json!(after.phone.as_ref().map(|_| "present")),
    );
    push_shipper_change(&mut changes, "role", json!(before.role), json!(after.role));
    push_shipper_change(
        &mut changes,
        "preferred_communication_method",
        json!(before.preferred_communication_method),
        json!(after.preferred_communication_method),
    );
    push_shipper_change(
        &mut changes,
        "active",
        json!(before.active),
        json!(after.active),
    );
    push_shipper_change(
        &mut changes,
        "do_not_contact",
        json!(before.do_not_contact),
        json!(after.do_not_contact),
    );
    changes
}

fn shipper_contact_audit_snapshot(contact: &ShipperContactRecord) -> serde_json::Value {
    json!({
        "name": contact.name,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
        "email_present": contact.email.is_some(),
        "phone_present": contact.phone.is_some(),
    })
}

fn shipper_pickup_rules_changes(
    before: Option<&ShipperPickupRulesRecord>,
    after: &ShipperPickupRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "appointment_required",
                before: serde_json::Value::Null,
                after: json!(after.appointment_required),
            },
            ShipperFieldChange {
                field: "fcfs_allowed",
                before: serde_json::Value::Null,
                after: json!(after.fcfs_allowed),
            },
            ShipperFieldChange {
                field: "pickup_window_start",
                before: serde_json::Value::Null,
                after: json!(after.pickup_window_start),
            },
            ShipperFieldChange {
                field: "pickup_window_end",
                before: serde_json::Value::Null,
                after: json!(after.pickup_window_end),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "appointment_required",
        json!(before.appointment_required),
        json!(after.appointment_required),
    );
    push_shipper_change(
        &mut changes,
        "fcfs_allowed",
        json!(before.fcfs_allowed),
        json!(after.fcfs_allowed),
    );
    push_shipper_change(
        &mut changes,
        "pickup_window_start",
        json!(before.pickup_window_start),
        json!(after.pickup_window_start),
    );
    push_shipper_change(
        &mut changes,
        "pickup_window_end",
        json!(before.pickup_window_end),
        json!(after.pickup_window_end),
    );
    push_shipper_change(
        &mut changes,
        "early_pickup_allowed",
        json!(before.early_pickup_allowed),
        json!(after.early_pickup_allowed),
    );
    push_shipper_change(
        &mut changes,
        "late_pickup_handling",
        json!(before.late_pickup_handling),
        json!(after.late_pickup_handling),
    );
    push_shipper_change(
        &mut changes,
        "reschedule_rule",
        json!(before.reschedule_rule),
        json!(after.reschedule_rule),
    );
    push_shipper_change(
        &mut changes,
        "cutoff_time",
        json!(before.cutoff_time),
        json!(after.cutoff_time),
    );
    push_shipper_change(
        &mut changes,
        "check_in_requirements",
        json!(before.check_in_requirements),
        json!(after.check_in_requirements),
    );
    push_shipper_change(
        &mut changes,
        "pickup_number_required",
        json!(before.pickup_number_required),
        json!(after.pickup_number_required),
    );
    push_shipper_change(
        &mut changes,
        "po_reference_required",
        json!(before.po_reference_required),
        json!(after.po_reference_required),
    );
    push_shipper_change(
        &mut changes,
        "driver_id_required",
        json!(before.driver_id_required),
        json!(after.driver_id_required),
    );
    push_shipper_change(
        &mut changes,
        "seal_required",
        json!(before.seal_required),
        json!(after.seal_required),
    );
    push_shipper_change(
        &mut changes,
        "seal_requirements",
        json!(before.seal_requirements),
        json!(after.seal_requirements),
    );
    push_shipper_change(
        &mut changes,
        "scale_required",
        json!(before.scale_required),
        json!(after.scale_required),
    );
    push_shipper_change(
        &mut changes,
        "scale_requirements",
        json!(before.scale_requirements),
        json!(after.scale_requirements),
    );
    push_shipper_change(
        &mut changes,
        "lumper_required",
        json!(before.lumper_required),
        json!(after.lumper_required),
    );
    push_shipper_change(
        &mut changes,
        "lumper_rules",
        json!(before.lumper_rules),
        json!(after.lumper_rules),
    );
    push_shipper_change(
        &mut changes,
        "pallet_exchange_required",
        json!(before.pallet_exchange_required),
        json!(after.pallet_exchange_required),
    );
    push_shipper_change(
        &mut changes,
        "pallet_rules",
        json!(before.pallet_rules),
        json!(after.pallet_rules),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_pickup_rules_audit_snapshot(rules: &ShipperPickupRulesRecord) -> serde_json::Value {
    json!({
        "appointment_required": rules.appointment_required,
        "fcfs_allowed": rules.fcfs_allowed,
        "pickup_window_start": rules.pickup_window_start,
        "pickup_window_end": rules.pickup_window_end,
        "early_pickup_allowed": rules.early_pickup_allowed,
        "late_pickup_handling": rules.late_pickup_handling,
        "reschedule_rule": rules.reschedule_rule,
        "cutoff_time": rules.cutoff_time,
        "check_in_requirements_present": rules.check_in_requirements.is_some(),
        "pickup_number_required": rules.pickup_number_required,
        "po_reference_required": rules.po_reference_required,
        "driver_id_required": rules.driver_id_required,
        "seal_required": rules.seal_required,
        "seal_requirements_present": rules.seal_requirements.is_some(),
        "scale_required": rules.scale_required,
        "scale_requirements_present": rules.scale_requirements.is_some(),
        "lumper_required": rules.lumper_required,
        "lumper_rules_present": rules.lumper_rules.is_some(),
        "pallet_exchange_required": rules.pallet_exchange_required,
        "pallet_rules_present": rules.pallet_rules.is_some(),
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_appointment_rules_changes(
    before: Option<&ShipperAppointmentRulesRecord>,
    after: &ShipperAppointmentRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "appointment_method",
                before: serde_json::Value::Null,
                after: json!(after.appointment_method),
            },
            ShipperFieldChange {
                field: "appointment_contact",
                before: serde_json::Value::Null,
                after: json!(after.appointment_contact),
            },
            ShipperFieldChange {
                field: "scheduling_lead_time_hours",
                before: serde_json::Value::Null,
                after: json!(after.scheduling_lead_time_hours),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "appointment_method",
        json!(before.appointment_method),
        json!(after.appointment_method),
    );
    push_shipper_change(
        &mut changes,
        "appointment_contact",
        json!(before.appointment_contact),
        json!(after.appointment_contact),
    );
    push_shipper_change(
        &mut changes,
        "appointment_contact_id",
        json!(before.appointment_contact_id),
        json!(after.appointment_contact_id),
    );
    push_shipper_change(
        &mut changes,
        "scheduling_lead_time_hours",
        json!(before.scheduling_lead_time_hours),
        json!(after.scheduling_lead_time_hours),
    );
    push_shipper_change(
        &mut changes,
        "confirmation_number_required",
        json!(before.confirmation_number_required),
        json!(after.confirmation_number_required),
    );
    push_shipper_change(
        &mut changes,
        "scheduling_portal_url",
        json!(before.scheduling_portal_url),
        json!(after.scheduling_portal_url),
    );
    push_shipper_change(
        &mut changes,
        "credentials_reference",
        json!(before.credentials_reference.as_ref().map(|_| "present")),
        json!(after.credentials_reference.as_ref().map(|_| "present")),
    );
    push_shipper_change(
        &mut changes,
        "appointment_failure_handling",
        json!(before.appointment_failure_handling),
        json!(after.appointment_failure_handling),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_appointment_rules_audit_snapshot(
    rules: &ShipperAppointmentRulesRecord,
) -> serde_json::Value {
    json!({
        "appointment_method": rules.appointment_method,
        "appointment_contact_present": rules.appointment_contact.is_some(),
        "appointment_contact_id": rules.appointment_contact_id,
        "scheduling_lead_time_hours": rules.scheduling_lead_time_hours,
        "confirmation_number_required": rules.confirmation_number_required,
        "scheduling_portal_url_present": rules.scheduling_portal_url.is_some(),
        "setup_reference_present": rules.credentials_reference.is_some(),
        "appointment_failure_handling": rules.appointment_failure_handling,
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_appointment_setup_blockers(rules: &ShipperAppointmentRulesRecord) -> Vec<&'static str> {
    if rules.appointment_method.as_deref() == Some("not_required") {
        return Vec::new();
    }

    let mut blockers = Vec::new();
    if rules.appointment_method.is_none() {
        blockers.push("missing_appointment_method");
    }
    if rules.appointment_contact.is_none() && rules.appointment_contact_id.is_none() {
        blockers.push("missing_appointment_contact");
    }
    if rules.scheduling_lead_time_hours.is_none() {
        blockers.push("missing_scheduling_lead_time");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.scheduling_portal_url.is_none()
    {
        blockers.push("missing_scheduling_portal_url");
    }
    if rules.appointment_method.as_deref() == Some("portal")
        && rules.credentials_reference.is_none()
    {
        blockers.push("missing_credentials_reference");
    }
    if rules.appointment_failure_handling.is_none() {
        blockers.push("missing_appointment_failure_handling");
    }
    blockers
}

fn shipper_access_rules_changes(
    before: Option<&ShipperAccessRulesRecord>,
    after: &ShipperAccessRulesRecord,
) -> Vec<ShipperFieldChange> {
    let Some(before) = before else {
        return vec![
            ShipperFieldChange {
                field: "dock_count",
                before: serde_json::Value::Null,
                after: json!(after.dock_count),
            },
            ShipperFieldChange {
                field: "dock_hours",
                before: serde_json::Value::Null,
                after: json!(after.dock_hours),
            },
            ShipperFieldChange {
                field: "trailer_drop_allowed",
                before: serde_json::Value::Null,
                after: json!(after.trailer_drop_allowed),
            },
        ];
    };

    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "dock_count",
        json!(before.dock_count),
        json!(after.dock_count),
    );
    push_shipper_change(
        &mut changes,
        "dock_hours",
        json!(before.dock_hours),
        json!(after.dock_hours),
    );
    push_shipper_change(
        &mut changes,
        "trailer_drop_allowed",
        json!(before.trailer_drop_allowed),
        json!(after.trailer_drop_allowed),
    );
    push_shipper_change(
        &mut changes,
        "overnight_parking_allowed",
        json!(before.overnight_parking_allowed),
        json!(after.overnight_parking_allowed),
    );
    push_shipper_change(
        &mut changes,
        "ppe_required",
        json!(before.ppe_required),
        json!(after.ppe_required),
    );
    push_shipper_change(
        &mut changes,
        "ppe_requirements",
        json!(before.ppe_requirements),
        json!(after.ppe_requirements),
    );
    push_shipper_change(
        &mut changes,
        "gate_security_instructions",
        json!(before.gate_security_instructions),
        json!(after.gate_security_instructions),
    );
    push_shipper_change(
        &mut changes,
        "truck_entrance",
        json!(before.truck_entrance),
        json!(after.truck_entrance),
    );
    push_shipper_change(
        &mut changes,
        "no_idling_rules",
        json!(before.no_idling_rules),
        json!(after.no_idling_rules),
    );
    push_shipper_change(
        &mut changes,
        "hazmat_restrictions",
        json!(before.hazmat_restrictions),
        json!(after.hazmat_restrictions),
    );
    push_shipper_change(
        &mut changes,
        "reefer_plugin_available",
        json!(before.reefer_plugin_available),
        json!(after.reefer_plugin_available),
    );
    push_shipper_change(
        &mut changes,
        "reefer_plugin_instructions",
        json!(before.reefer_plugin_instructions),
        json!(after.reefer_plugin_instructions),
    );
    push_shipper_change(
        &mut changes,
        "load_securement_requirements",
        json!(before.load_securement_requirements),
        json!(after.load_securement_requirements),
    );
    push_shipper_change(
        &mut changes,
        "driver_amenities",
        json!(before.driver_amenities),
        json!(after.driver_amenities),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    changes
}

fn shipper_access_rules_audit_snapshot(rules: &ShipperAccessRulesRecord) -> serde_json::Value {
    json!({
        "dock_count": rules.dock_count,
        "dock_hours": rules.dock_hours,
        "trailer_drop_allowed": rules.trailer_drop_allowed,
        "overnight_parking_allowed": rules.overnight_parking_allowed,
        "ppe_required": rules.ppe_required,
        "ppe_requirements_present": rules.ppe_requirements.is_some(),
        "gate_security_instructions_present": rules.gate_security_instructions.is_some(),
        "truck_entrance_present": rules.truck_entrance.is_some(),
        "no_idling_rules_present": rules.no_idling_rules.is_some(),
        "hazmat_restrictions_present": rules.hazmat_restrictions.is_some(),
        "reefer_plugin_available": rules.reefer_plugin_available,
        "reefer_plugin_instructions_present": rules.reefer_plugin_instructions.is_some(),
        "load_securement_requirements_present": rules.load_securement_requirements.is_some(),
        "driver_amenities_present": rules.driver_amenities.is_some(),
        "notes_present": rules.notes.is_some(),
    })
}

fn shipper_pickup_location_changes(
    before: &ShipperPickupLocationRecord,
    after: &ShipperPickupLocationRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(
        &mut changes,
        "location_id",
        json!(before.location_id),
        json!(after.location_id),
    );
    push_shipper_change(
        &mut changes,
        "facility_name",
        json!(before.facility_name),
        json!(after.facility_name),
    );
    push_shipper_change(
        &mut changes,
        "location_role",
        json!(before.location_role),
        json!(after.location_role),
    );
    push_shipper_change(
        &mut changes,
        "default_pickup",
        json!(before.default_pickup),
        json!(after.default_pickup),
    );
    push_shipper_change(
        &mut changes,
        "active",
        json!(before.active),
        json!(after.active),
    );
    push_shipper_change(
        &mut changes,
        "address",
        json!(before.address),
        json!(after.address),
    );
    push_shipper_change(
        &mut changes,
        "yard_spot_instructions",
        json!(before.yard_spot_instructions),
        json!(after.yard_spot_instructions),
    );
    push_shipper_change(
        &mut changes,
        "appointment_required",
        json!(before.appointment_required),
        json!(after.appointment_required),
    );
    push_shipper_change(
        &mut changes,
        "appointment_state",
        json!(before.appointment_state),
        json!(after.appointment_state),
    );
    push_shipper_change(
        &mut changes,
        "geofence_state",
        json!(before.geofence_state),
        json!(after.geofence_state),
    );
    push_shipper_change(
        &mut changes,
        "data_quality_state",
        json!(before.data_quality_state),
        json!(after.data_quality_state),
    );
    push_shipper_change(
        &mut changes,
        "pickup_instructions",
        json!(before.pickup_instructions),
        json!(after.pickup_instructions),
    );
    changes
}

fn shipper_pickup_location_audit_snapshot(
    location: &ShipperPickupLocationRecord,
) -> serde_json::Value {
    json!({
        "facility_name": location.facility_name,
        "location_role": location.location_role,
        "default_pickup": location.default_pickup,
        "active": location.active,
        "address": location.address,
        "yard_spot_instructions": location.yard_spot_instructions,
        "appointment_required": location.appointment_required,
        "appointment_state": location.appointment_state,
        "geofence_state": location.geofence_state,
        "data_quality_state": location.data_quality_state,
        "pickup_instructions_present": location.pickup_instructions.is_some(),
    })
}

fn shipper_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &ShipperRecord,
    after: &ShipperRecord,
    changes: &[ShipperFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    let change_map = changes
        .iter()
        .map(|change| {
            (
                change.field.to_string(),
                json!({
                    "before": change.before,
                    "after": change.after,
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    let changed_fields = changes
        .iter()
        .map(|change| change.field)
        .collect::<Vec<_>>();

    let filters = json!({
        "actor": actor.email,
        "before": {
            "name": before.name,
            "status": before.status,
            "status_reason": before.status_reason,
            "owner": before.owner,
            "linked_customers": before.linked_customers,
            "linked_customer_ids": before.linked_customer_ids,
            "linked_customer_rule_profiles": before.linked_customer_rule_profiles,
        },
        "after": {
            "name": after.name,
            "status": after.status,
            "status_reason": after.status_reason,
            "owner": after.owner,
            "linked_customers": after.linked_customers,
            "linked_customer_ids": after.linked_customer_ids,
            "linked_customer_rule_profiles": after.linked_customer_rule_profiles,
        },
        "changed_fields": changed_fields,
        "changes": change_map,
        "status_change": shipper_status_change_audit(before, after),
        "customer_links": shipper_customer_links_audit(before, after),
    });

    SearchAuditEvent::new(Some(actor.id), Some(&after.name), "shippers", filters, 1, 0)
        .for_company(Some(company_name))
        .with_route("PATCH /api/shippers/:id")
        .with_operation("update_shipper")
        .with_record(Some("shipper"), Some(&after.id))
        .with_source("saber_tms")
        .with_correlation_id(correlation_id)
}

fn shipper_update_changes(
    before: &ShipperRecord,
    after: &ShipperRecord,
) -> Vec<ShipperFieldChange> {
    let mut changes = Vec::new();
    push_shipper_change(&mut changes, "name", json!(before.name), json!(after.name));
    push_shipper_change(
        &mut changes,
        "legal_name",
        json!(before.legal_name),
        json!(after.legal_name),
    );
    push_shipper_change(
        &mut changes,
        "dba_name",
        json!(before.dba_name),
        json!(after.dba_name),
    );
    push_shipper_change(
        &mut changes,
        "status",
        json!(before.status),
        json!(after.status),
    );
    push_shipper_change(
        &mut changes,
        "status_reason",
        json!(before.status_reason),
        json!(after.status_reason),
    );
    push_shipper_change(
        &mut changes,
        "shipper_type",
        json!(before.shipper_type),
        json!(after.shipper_type),
    );
    push_shipper_change(
        &mut changes,
        "owner",
        json!(before.owner),
        json!(after.owner),
    );
    push_shipper_change(
        &mut changes,
        "linked_customer",
        json!(before.linked_customer),
        json!(after.linked_customer),
    );
    push_shipper_change(
        &mut changes,
        "linked_customers",
        json!(before.linked_customers),
        json!(after.linked_customers),
    );
    push_shipper_change(
        &mut changes,
        "linked_customer_ids",
        json!(before.linked_customer_ids),
        json!(after.linked_customer_ids),
    );
    push_shipper_change(
        &mut changes,
        "linked_customer_rule_profiles",
        json!(before.linked_customer_rule_profiles),
        json!(after.linked_customer_rule_profiles),
    );
    push_shipper_change(
        &mut changes,
        "primary_pickup_location",
        json!(before.primary_pickup_location),
        json!(after.primary_pickup_location),
    );
    push_shipper_change(
        &mut changes,
        "default_pickup_locations",
        json!(before.default_pickup_locations),
        json!(after.default_pickup_locations),
    );
    push_shipper_change(
        &mut changes,
        "pickup_instructions",
        json!(before.pickup_instructions),
        json!(after.pickup_instructions),
    );
    push_shipper_change(
        &mut changes,
        "driver_facing_instructions",
        json!(before.driver_facing_instructions),
        json!(after.driver_facing_instructions),
    );
    push_shipper_change(
        &mut changes,
        "primary_contact",
        json!(before.primary_contact),
        json!(after.primary_contact),
    );
    push_shipper_change(
        &mut changes,
        "after_hours_contact",
        json!(before.after_hours_contact),
        json!(after.after_hours_contact),
    );
    push_shipper_change(
        &mut changes,
        "contacts",
        json!(before.contacts),
        json!(after.contacts),
    );
    push_shipper_change(
        &mut changes,
        "locations",
        json!(before.locations),
        json!(after.locations),
    );
    push_shipper_change(
        &mut changes,
        "notes",
        json!(before.notes),
        json!(after.notes),
    );
    push_shipper_change(
        &mut changes,
        "internal_notes",
        json!(before.internal_notes),
        json!(after.internal_notes),
    );
    changes
}

fn shipper_status_change_audit(before: &ShipperRecord, after: &ShipperRecord) -> serde_json::Value {
    if before.status == after.status && before.status_reason == after.status_reason {
        return serde_json::Value::Null;
    }

    json!({
        "before": before.status,
        "after": after.status,
        "reason": after.status_reason,
        "operational_use_state": shipper_operational_use_state(after),
    })
}

fn shipper_customer_links_audit(
    before: &ShipperRecord,
    after: &ShipperRecord,
) -> serde_json::Value {
    if before.linked_customers == after.linked_customers
        && before.linked_customer_ids == after.linked_customer_ids
        && before.linked_customer_rule_profiles == after.linked_customer_rule_profiles
    {
        return serde_json::Value::Null;
    }

    json!({
        "before": {
            "linked_customers": before.linked_customers,
            "linked_customer_ids": before.linked_customer_ids,
            "linked_customer_rule_profiles": before.linked_customer_rule_profiles,
        },
        "after": {
            "linked_customers": after.linked_customers,
            "linked_customer_ids": after.linked_customer_ids,
            "linked_customer_rule_profiles": after.linked_customer_rule_profiles,
        }
    })
}

fn push_shipper_change(
    changes: &mut Vec<ShipperFieldChange>,
    field: &'static str,
    before: serde_json::Value,
    after: serde_json::Value,
) {
    if before != after {
        changes.push(ShipperFieldChange {
            field,
            before,
            after,
        });
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
struct ShipperDirectoryFilters {
    status: Option<String>,
    linked_customer: Option<String>,
    pickup_location: Option<String>,
    appointment_required: Option<String>,
    flag: Option<String>,
    commodity_profile: Option<String>,
    detention_risk: Option<String>,
    owner: Option<String>,
    sort: String,
    limit: i64,
    cursor: i64,
}

impl ShipperDirectoryFilters {
    fn from_query(query: ShipperListQuery) -> Self {
        Self {
            status: shipper_filter_text(query.status),
            linked_customer: shipper_filter_text(query.linked_customer),
            pickup_location: shipper_filter_text(query.pickup_location),
            appointment_required: shipper_appointment_filter(query.appointment_required),
            flag: shipper_flag_filter(query.flag),
            commodity_profile: shipper_filter_text(query.commodity_profile),
            detention_risk: shipper_filter_text(query.detention_risk),
            owner: shipper_filter_text(query.owner),
            sort: shipper_sort_token(query.sort),
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
        }
    }
}

fn shipper_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn shipper_appointment_filter(value: Option<String>) -> Option<String> {
    match shipper_filter_text(value)?.as_str() {
        "required" => Some("required".to_string()),
        "not_required" => Some("not_required".to_string()),
        _ => None,
    }
}

fn shipper_flag_filter(value: Option<String>) -> Option<String> {
    let normalized = shipper_filter_text(value)?;
    match normalized.as_str() {
        "missing_hours" | "dock_restrictions" | "missing_documents" | "blocked" | "onboarding"
        | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn shipper_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "name_asc" | "name_desc" | "status_asc" | "status_desc" | "customer_asc"
        | "customer_desc" | "open_pickups_asc" | "open_pickups_desc" | "appointment_asc"
        | "appointment_desc" | "last_pickup_asc" | "last_pickup_desc" | "missed_pickup_asc"
        | "missed_pickup_desc" | "detention_asc" | "detention_desc" | "owner_asc"
        | "owner_desc" | "updated_asc" | "updated_desc" => value.trim().to_string(),
        _ => "name_asc".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::api::auth::AuthUser;

    #[test]
    fn shipper_shell_route_is_auth_scoped_and_empty_until_storage_exists() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/\", get(list_shippers).post(create_shipper))"));
        assert!(source.contains("require_user"));
        assert!(source.contains("SEARCH_NETWORK"));
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("shippers: Vec::new()"));
    }

    #[test]
    fn shipper_list_query_bounds_page_size() {
        let source = include_str!("shippers.rs");

        assert!(source.contains("unwrap_or(25).clamp(1, 100)"));
    }

    #[test]
    fn shipper_list_contract_exposes_directory_table_fields() {
        let source = include_str!("shippers.rs");

        for field in [
            "open_pickup_loads",
            "appointment_required",
            "pickup_hours_status",
            "dock_restrictions",
            "commodity_profile",
            "document_requirements",
            "last_pickup",
            "missed_pickup_rate",
            "detention_risk",
            "risk_flags",
            "owner",
            "legal_name",
            "dba_name",
            "shipper_type",
            "shipper_type_label",
            "pickup_rule_profile",
            "access_rule_profile",
            "document_requirement_profile",
            "linked_customer_ids",
            "linked_customer_rule_profiles",
            "linked_customers",
            "default_pickup_locations",
            "after_hours_contact",
            "pickup_instructions",
            "driver_facing_instructions",
            "internal_notes",
            "audit_summary",
        ] {
            assert!(source.contains(field), "missing shipper field {field}");
        }
    }

    #[test]
    fn shipper_directory_filters_accept_supported_contract_fields() {
        let filters = super::ShipperDirectoryFilters::from_query(super::ShipperListQuery {
            limit: Some(25),
            cursor: Some(50),
            sort: Some("updated_desc".to_string()),
            status: Some("active".to_string()),
            linked_customer: Some("Acme".to_string()),
            pickup_location: Some("Dallas".to_string()),
            appointment_required: Some("required".to_string()),
            flag: Some("missing_documents".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            detention_risk: Some("High".to_string()),
            owner: Some("ops@saber.test".to_string()),
        });

        assert_eq!(filters.status.as_deref(), Some("active"));
        assert_eq!(filters.linked_customer.as_deref(), Some("Acme"));
        assert_eq!(filters.pickup_location.as_deref(), Some("Dallas"));
        assert_eq!(filters.appointment_required.as_deref(), Some("required"));
        assert_eq!(filters.flag.as_deref(), Some("missing_documents"));
        assert_eq!(filters.commodity_profile.as_deref(), Some("Frozen"));
        assert_eq!(filters.detention_risk.as_deref(), Some("High"));
        assert_eq!(filters.owner.as_deref(), Some("ops@saber.test"));
        assert_eq!(filters.sort, "updated_desc");
        assert_eq!(filters.limit, 25);
        assert_eq!(filters.cursor, 50);
    }

    #[test]
    fn shipper_directory_filters_reject_unsupported_tokens() {
        let filters = super::ShipperDirectoryFilters::from_query(super::ShipperListQuery {
            limit: Some(500),
            cursor: Some(-5),
            sort: Some("unsafe".to_string()),
            status: None,
            linked_customer: None,
            pickup_location: None,
            appointment_required: Some("sometimes".to_string()),
            flag: Some("unsafe".to_string()),
            commodity_profile: None,
            detention_risk: None,
            owner: None,
        });

        assert_eq!(filters.appointment_required, None);
        assert_eq!(filters.flag, None);
        assert_eq!(filters.sort, "name_asc");
        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 0);
    }

    #[test]
    fn shipper_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/\", get(list_shippers).post(create_shipper))"));
        assert!(source.contains("ShipperCreateRequest"));
        assert!(source.contains("validate_shipper_create_request"));
        assert!(source.contains("shipper_duplicate_name_exists"));
        assert!(source.contains("duplicate_shipper_name"));
        assert!(source.contains("fetch_shipper_customer_links"));
        assert!(source.contains("sync_shipper_customer_links"));
        assert!(source.contains("linked_customer_not_found"));
        assert!(source.contains("write_shipper_create_audit"));
        assert!(source.contains("shipper_create_audit_failed"));
        assert!(source.contains("approved_pending_setup"));
    }

    #[test]
    fn shipper_create_validation_requires_profile_setup_and_pickup_state() {
        let missing = super::ShipperCreateRequest::default();
        assert_eq!(
            super::validate_shipper_create_request(&missing).unwrap_err(),
            "missing_shipper_name"
        );

        let no_pickup = super::ShipperCreateRequest {
            name: Some("Acme Foods".to_string()),
            status: Some("onboarding".to_string()),
            shipper_type: Some("customer_shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_shipper_create_request(&no_pickup).unwrap_err(),
            "missing_shipper_pickup_location"
        );

        let pending_setup = super::ShipperCreateRequest {
            approved_pending_setup: true,
            ..no_pickup
        };
        assert!(super::validate_shipper_create_request(&pending_setup).is_ok());
    }

    #[test]
    fn shipper_create_validation_normalizes_status_and_type_labels() {
        let request = super::ShipperCreateRequest {
            name: Some(" Acme Foods ".to_string()),
            status: Some("Needs Review".to_string()),
            status_reason: Some("Initial setup review".to_string()),
            shipper_type: Some("Port/Terminal Shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            pickup_location: Some("Dallas Dock".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_create_request(&request).unwrap();

        assert_eq!(values.name, "Acme Foods");
        assert_eq!(values.status, "needs_review");
        assert_eq!(values.shipper_type, "port_terminal_shipper");
        assert_eq!(
            values.primary_pickup_location.as_deref(),
            Some("Dallas Dock")
        );
    }

    #[test]
    fn shipper_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(9001),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let shipper = super::ShipperRecord {
            id: Uuid::from_u128(9002).to_string(),
            name: "Acme Foods".to_string(),
            status: "onboarding".to_string(),
            status_reason: None,
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            linked_customer: None,
            linked_customer_ids: None,
            linked_customer_rule_profiles: None,
            open_pickup_loads: None,
            appointment_required: None,
            pickup_hours_status: None,
            dock_restrictions: None,
            commodity_profile: None,
            document_requirements: None,
            last_pickup: None,
            missed_pickup_rate: None,
            detention_risk: None,
            risk_flags: None,
            owner: Some("Ops".to_string()),
            updated_at: None,
            legal_name: Some("Acme Foods".to_string()),
            dba_name: None,
            shipper_type: Some("customer_shipper".to_string()),
            shipper_type_label: Some("Customer shipper".to_string()),
            pickup_rule_profile: Some("customer_pickup_rules".to_string()),
            access_rule_profile: Some("standard_facility_access".to_string()),
            document_requirement_profile: Some("customer_pickup_documents".to_string()),
            linked_customers: None,
            default_pickup_locations: Some("Dallas Dock".to_string()),
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            contacts: None,
            locations: None,
            notes: None,
            audit_summary: None,
        };

        let event = super::shipper_create_audit_event(
            &actor,
            "Saber Logistics",
            &shipper,
            false,
            Some("corr-shipper-1"),
        );

        assert_eq!(event.route, "POST /api/shippers");
        assert_eq!(event.operation, "create_shipper");
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.result_type.as_deref(), Some("shipper"));
        assert_eq!(event.record_id.as_deref(), Some(shipper.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-shipper-1"));
        assert_eq!(event.filters["actor"], "ops@saber.test");
        assert_eq!(event.filters["after"]["name"], "Acme Foods");
        assert_eq!(
            event.filters["after"]["primary_pickup_location"],
            "Dallas Dock"
        );
        assert_eq!(event.filters["after"]["approved_pending_setup"], false);
    }

    #[test]
    fn shipper_linked_customer_support_normalizes_multiple_customer_links() {
        let request = super::ShipperCreateRequest {
            name: Some("Acme Foods".to_string()),
            status: Some("active".to_string()),
            shipper_type: Some("customer_shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            linked_customer: Some(" Acme ".to_string()),
            linked_customers: Some("Beta; acme\nGamma".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_create_request(&request).unwrap();

        assert_eq!(
            values.linked_customer_links,
            vec!["Acme".to_string(), "Beta".to_string(), "Gamma".to_string()]
        );
        assert_eq!(
            values.linked_customers.as_deref(),
            Some("Acme, Beta, Gamma")
        );
    }

    #[test]
    fn shipper_linked_customer_validation_limits_link_shape() {
        let too_many = (0..21)
            .map(|index| format!("Customer {index}"))
            .collect::<Vec<_>>()
            .join(", ");

        assert_eq!(
            super::normalize_shipper_customer_links(None, Some(&too_many)).unwrap_err(),
            "too_many_linked_customers"
        );
        assert_eq!(
            super::normalize_shipper_customer_links(None, Some(&"x".repeat(121))).unwrap_err(),
            "invalid_linked_customer"
        );
    }

    #[test]
    fn shipper_linked_customer_contract_is_company_scoped_and_rule_profiled() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "create table if not exists shipper_customer_links",
            "customer_id uuid not null references customers(id)",
            "customer_rule_profile text not null",
            "shipper_customer_links_company_shipper_customer_uidx",
            "shipper_customer_links_company_customer_active_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing shipper customer link migration token {required}"
            );
        }

        for required in [
            "from customers",
            "where company_name = $1",
            "id::text = any($2)",
            "lower(trim(name)) = any($3)",
            "lower(trim(coalesce(external_ref, ''))) = any($3)",
            "customer_specific_shipper_rules:",
            "linked_customer_lookup_failed",
            "shipper_customer_link_sync_failed",
        ] {
            assert!(
                source.contains(required),
                "missing linked customer contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_linked_customer_resolution_requires_every_requested_customer() {
        let customer_id = Uuid::from_u128(9031);
        let resolved = vec![super::ShipperCustomerLink {
            customer_id,
            customer_name: "Acme Foods".to_string(),
            customer_external_ref: Some("ACME-001".to_string()),
            rule_profile: format!("customer_specific_shipper_rules:{customer_id}"),
        }];

        assert!(super::shipper_customer_links_cover_requested(
            &resolved,
            &["Acme Foods".to_string(), "ACME-001".to_string()]
        ));
        assert!(!super::shipper_customer_links_cover_requested(
            &resolved,
            &["Other Company".to_string()]
        ));
    }

    #[test]
    fn shipper_pickup_locations_routes_are_company_scoped_and_durable() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/locations\"",
            "get(list_shipper_pickup_locations).post(create_shipper_pickup_location)",
            "require_shipper_exists",
            "fetch_shipper_pickup_locations",
            "shipper_linked_location_exists",
            "where id = $1 and company_name = $2",
            "where company_name = $1",
            "linked_location_not_found",
            "shipper_locations_query_failed",
            "shipper_location_create_failed",
            "shipper_location_create_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing pickup location route contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_pickup_locations",
            "shipper_id uuid not null references shippers(id)",
            "location_id uuid references locations(id)",
            "yard_spot_instructions text",
            "appointment_state text not null",
            "geofence_state text not null",
            "data_quality_state text not null",
            "shipper_pickup_locations_one_default_uidx",
            "shipper_pickup_locations_company_shipper_active_idx",
        ] {
            assert!(
                migration.contains(required),
                "missing pickup location migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_location_create_validation_covers_required_states() {
        let missing = super::ShipperPickupLocationCreateRequest::default();
        assert_eq!(
            super::normalize_shipper_pickup_location_create(&missing).unwrap_err(),
            "shipper_location_facility_name_required"
        );

        let request = super::ShipperPickupLocationCreateRequest {
            facility_name: Some(" Dallas Dock ".to_string()),
            location_role: Some("Default Pickup".to_string()),
            default_pickup: false,
            active: None,
            address: Some("100 Dock Rd".to_string()),
            yard_spot_instructions: Some("Use yard spot A12".to_string()),
            appointment_required: true,
            appointment_state: Some("Confirmed".to_string()),
            geofence_state: Some("Configured".to_string()),
            data_quality_state: Some("Complete".to_string()),
            pickup_instructions: Some("Check in at guard shack".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_pickup_location_create(&request).unwrap();

        assert_eq!(values.facility_name, "Dallas Dock");
        assert_eq!(values.location_role, "default_pickup");
        assert!(values.default_pickup);
        assert!(values.active);
        assert!(values.appointment_required);
        assert_eq!(values.appointment_state, "confirmed");
        assert_eq!(values.geofence_state, "configured");
        assert_eq!(values.data_quality_state, "complete");
        assert_eq!(
            values.yard_spot_instructions.as_deref(),
            Some("Use yard spot A12")
        );
    }

    #[test]
    fn shipper_pickup_location_create_rejects_unknown_states() {
        let invalid_role = super::ShipperPickupLocationCreateRequest {
            facility_name: Some("Dallas Dock".to_string()),
            location_role: Some("receiver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_create(&invalid_role).unwrap_err(),
            "invalid_shipper_location_role"
        );

        let invalid_state = super::ShipperPickupLocationCreateRequest {
            facility_name: Some("Dallas Dock".to_string()),
            location_role: Some("alternate_pickup".to_string()),
            appointment_state: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_create(&invalid_state).unwrap_err(),
            "invalid_shipper_location_appointment_state"
        );
    }

    #[test]
    fn shipper_pickup_location_create_audit_records_route_and_operational_states() {
        let actor = AuthUser {
            id: Uuid::from_u128(9041),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let location = super::ShipperPickupLocationRecord {
            id: Uuid::from_u128(9042).to_string(),
            shipper_id: Uuid::from_u128(9043).to_string(),
            location_id: Some(Uuid::from_u128(9044).to_string()),
            facility_name: "Dallas Dock".to_string(),
            location_role: "default_pickup".to_string(),
            default_pickup: true,
            active: true,
            address: Some("100 Dock Rd".to_string()),
            yard_spot_instructions: Some("Use yard spot A12".to_string()),
            appointment_required: true,
            appointment_state: "confirmed".to_string(),
            geofence_state: "configured".to_string(),
            data_quality_state: "complete".to_string(),
            pickup_instructions: Some("Check in at guard shack".to_string()),
            created_at: None,
            updated_at: None,
        };

        let event = super::shipper_pickup_location_create_audit_event(
            &actor,
            "Saber Logistics",
            &location,
            Some("corr-location"),
        );

        assert_eq!(event.route, "POST /api/shippers/:id/locations");
        assert_eq!(event.operation, "create_shipper_pickup_location");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_pickup_location")
        );
        assert_eq!(event.record_id.as_deref(), Some(location.id.as_str()));
        assert_eq!(event.filters["shipper_id"], location.shipper_id);
        assert_eq!(event.filters["after"]["facility_name"], "Dallas Dock");
        assert_eq!(event.filters["after"]["location_role"], "default_pickup");
        assert_eq!(event.filters["after"]["appointment_state"], "confirmed");
        assert_eq!(event.filters["after"]["geofence_state"], "configured");
        assert_eq!(event.filters["after"]["data_quality_state"], "complete");
    }

    #[test]
    fn shipper_pickup_location_edit_route_contract_scopes_validates_defaults_and_audits() {
        let source = include_str!("shippers.rs");

        for required in [
            "\"/:id/locations/:location_id\"",
            "patch(update_shipper_pickup_location)",
            "ShipperPickupLocationUpdateRequest",
            "normalize_shipper_pickup_location_update",
            "fetch_shipper_pickup_location_record",
            "where company_name = $1",
            "and shipper_id = $2",
            "and id = $3",
            "clear_default_shipper_pickup_locations_except",
            "write_shipper_pickup_location_update_audit",
            "shipper_location_update_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing pickup location edit contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_location_update_validation_requires_controlled_fields() {
        let empty = super::ShipperPickupLocationUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_pickup_location_update(&empty).unwrap_err(),
            "missing_shipper_location_update_fields"
        );

        let request = super::ShipperPickupLocationUpdateRequest {
            facility_name: Some(" Fort Worth Yard ".to_string()),
            location_role: Some("Yard".to_string()),
            default_pickup: Some(false),
            active: Some(true),
            appointment_required: Some(true),
            appointment_state: Some("Scheduled".to_string()),
            geofence_state: Some("Needs Review".to_string()),
            data_quality_state: Some("Missing Geofence".to_string()),
            yard_spot_instructions: Some("Use spot B7".to_string()),
            pickup_instructions: Some("Call yard before arrival".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_pickup_location_update(&request).unwrap();

        assert_eq!(values.facility_name.as_deref(), Some("Fort Worth Yard"));
        assert_eq!(values.location_role.as_deref(), Some("yard"));
        assert_eq!(values.default_pickup, Some(false));
        assert_eq!(values.active, Some(true));
        assert_eq!(values.appointment_required, Some(true));
        assert_eq!(values.appointment_state.as_deref(), Some("scheduled"));
        assert_eq!(values.geofence_state.as_deref(), Some("needs_review"));
        assert_eq!(
            values.data_quality_state.as_deref(),
            Some("missing_geofence")
        );
        assert_eq!(
            values.yard_spot_instructions.as_deref(),
            Some("Use spot B7")
        );
    }

    #[test]
    fn shipper_pickup_location_update_rejects_invalid_states() {
        let invalid_role = super::ShipperPickupLocationUpdateRequest {
            location_role: Some("receiver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_update(&invalid_role).unwrap_err(),
            "invalid_shipper_location_role"
        );

        let invalid_appointment = super::ShipperPickupLocationUpdateRequest {
            appointment_state: Some("sometimes".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_location_update(&invalid_appointment).unwrap_err(),
            "invalid_shipper_location_appointment_state"
        );
    }

    #[test]
    fn shipper_pickup_location_update_audit_records_changed_fields() {
        let actor = AuthUser {
            id: Uuid::from_u128(9051),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_pickup_location_record();
        let mut after = test_shipper_pickup_location_record();
        after.default_pickup = true;
        after.appointment_state = "scheduled".to_string();
        after.geofence_state = "needs_review".to_string();
        after.pickup_instructions = Some("Use west gate".to_string());
        let changes = super::shipper_pickup_location_changes(&before, &after);

        let event = super::shipper_pickup_location_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-pickup-edit"),
        );

        assert_eq!(
            event.route,
            "PATCH /api/shippers/:id/locations/:location_id"
        );
        assert_eq!(event.operation, "update_shipper_pickup_location");
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["changed_fields"][0], "default_pickup");
        assert_eq!(
            event.filters["changes"]["appointment_state"]["after"],
            "scheduled"
        );
        assert_eq!(
            event.filters["changes"]["pickup_instructions"]["after"],
            "Use west gate"
        );
    }

    #[test]
    fn shipper_contacts_routes_are_company_scoped_and_use_shared_contacts_table() {
        let source = include_str!("shippers.rs");

        for required in [
            "\"/:id/contacts\"",
            "get(list_shipper_contacts).post(create_shipper_contact)",
            "ShipperContactCreateRequest",
            "fetch_shipper_contacts",
            "from contacts",
            "entity_type = 'shipper'",
            "entity_id = $2",
            "shipper_contacts_query_failed",
            "shipper_contact_create_failed",
            "shipper_contact_create_audit_failed",
            "POST /api/shippers/:id/contacts",
        ] {
            assert!(
                source.contains(required),
                "missing shipper contact route contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/pickup-rules\"",
            "get(get_shipper_pickup_rules).put(put_shipper_pickup_rules)",
            "ShipperPickupRulesUpdateRequest",
            "fetch_shipper_pickup_rules",
            "upsert_shipper_pickup_rules",
            "require_shipper_exists",
            "where company_name = $1",
            "and shipper_id = $2",
            "shipper_pickup_rules_query_failed",
            "shipper_pickup_rules_update_failed",
            "write_shipper_pickup_rules_audit",
            "PUT /api/shippers/:id/pickup-rules",
        ] {
            assert!(
                source.contains(required),
                "missing pickup rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_pickup_rules",
            "appointment_required boolean not null default false",
            "fcfs_allowed boolean not null default false",
            "pickup_window_start text",
            "pickup_window_end text",
            "late_pickup_handling text",
            "reschedule_rule text",
            "cutoff_time text",
            "check_in_requirements text",
            "pickup_number_required boolean not null default false",
            "po_reference_required boolean not null default false",
            "driver_id_required boolean not null default false",
            "seal_required boolean not null default false",
            "scale_required boolean not null default false",
            "lumper_required boolean not null default false",
            "pallet_exchange_required boolean not null default false",
            "shipper_pickup_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing pickup rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_pickup_rules_validation_supports_all_controlled_fields() {
        let empty = super::ShipperPickupRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&empty).unwrap_err(),
            "missing_shipper_pickup_rules_update_fields"
        );

        let request = super::ShipperPickupRulesUpdateRequest {
            appointment_required: Some(true),
            fcfs_allowed: Some(true),
            pickup_window_start: Some(" 08:00 ".to_string()),
            pickup_window_end: Some("17:30".to_string()),
            early_pickup_allowed: Some(true),
            late_pickup_handling: Some("Work In".to_string()),
            reschedule_rule: Some("Appointment Team Required".to_string()),
            cutoff_time: Some("15:00".to_string()),
            check_in_requirements: Some("Check in at guard shack".to_string()),
            pickup_number_required: Some(true),
            po_reference_required: Some(true),
            driver_id_required: Some(true),
            seal_required: Some(true),
            seal_requirements: Some("Seal must match BOL".to_string()),
            scale_required: Some(true),
            scale_requirements: Some("Scale out before departure".to_string()),
            lumper_required: Some(true),
            lumper_rules: Some("Lumper receipt required".to_string()),
            pallet_exchange_required: Some(true),
            pallet_rules: Some("48x40 white wood only".to_string()),
            notes: Some("Ops verified".to_string()),
        };

        let values = super::normalize_shipper_pickup_rules_update(&request).unwrap();

        assert!(values.appointment_required);
        assert!(values.fcfs_allowed);
        assert_eq!(values.pickup_window_start.as_deref(), Some("08:00"));
        assert_eq!(values.pickup_window_end.as_deref(), Some("17:30"));
        assert!(values.early_pickup_allowed);
        assert_eq!(values.late_pickup_handling.as_deref(), Some("work_in"));
        assert_eq!(
            values.reschedule_rule.as_deref(),
            Some("appointment_team_required")
        );
        assert_eq!(values.cutoff_time.as_deref(), Some("15:00"));
        assert!(values.pickup_number_required);
        assert!(values.po_reference_required);
        assert!(values.driver_id_required);
        assert!(values.seal_required);
        assert!(values.scale_required);
        assert!(values.lumper_required);
        assert!(values.pallet_exchange_required);
        assert_eq!(values.notes.as_deref(), Some("Ops verified"));
    }

    #[test]
    fn shipper_pickup_rules_validation_rejects_bad_times_and_states() {
        let invalid_time = super::ShipperPickupRulesUpdateRequest {
            pickup_window_start: Some("25:00".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&invalid_time).unwrap_err(),
            "invalid_shipper_pickup_rule_time"
        );

        let reversed_window = super::ShipperPickupRulesUpdateRequest {
            pickup_window_start: Some("17:00".to_string()),
            pickup_window_end: Some("08:00".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&reversed_window).unwrap_err(),
            "invalid_shipper_pickup_rule_window"
        );

        let invalid_late = super::ShipperPickupRulesUpdateRequest {
            late_pickup_handling: Some("wing it".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&invalid_late).unwrap_err(),
            "invalid_shipper_late_pickup_handling"
        );

        let invalid_reschedule = super::ShipperPickupRulesUpdateRequest {
            reschedule_rule: Some("never".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_pickup_rules_update(&invalid_reschedule).unwrap_err(),
            "invalid_shipper_pickup_reschedule_rule"
        );
    }

    #[test]
    fn shipper_pickup_rules_audit_records_safe_rule_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9091),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_pickup_rules_record();
        let mut after = test_shipper_pickup_rules_record();
        after.appointment_required = true;
        after.pickup_window_start = Some("08:00".to_string());
        after.pickup_window_end = Some("17:00".to_string());
        after.late_pickup_handling = Some("work_in".to_string());
        after.check_in_requirements = Some("Check in at guard shack".to_string());
        after.pallet_exchange_required = true;
        let changes = super::shipper_pickup_rules_changes(Some(&before), &after);

        let event = super::shipper_pickup_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-pickup-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/pickup-rules");
        assert_eq!(event.operation, "update_shipper_pickup_rules");
        assert_eq!(event.result_type.as_deref(), Some("shipper_pickup_rules"));
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["shipper_id"], after.shipper_id);
        assert_eq!(event.filters["changed_fields"][0], "appointment_required");
        assert_eq!(
            event.filters["changes"]["late_pickup_handling"]["after"],
            "work_in"
        );
        assert_eq!(
            event.filters["after"]["check_in_requirements_present"],
            true
        );
    }

    #[test]
    fn shipper_appointment_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/appointment-rules\"",
            "get(get_shipper_appointment_rules).put(put_shipper_appointment_rules)",
            "ShipperAppointmentRulesUpdateRequest",
            "fetch_shipper_appointment_rules",
            "upsert_shipper_appointment_rules",
            "require_shipper_exists",
            "where company_name = $1",
            "and shipper_id = $2",
            "shipper_appointment_rules_query_failed",
            "shipper_appointment_rules_update_failed",
            "write_shipper_appointment_rules_audit",
            "PUT /api/shippers/:id/appointment-rules",
        ] {
            assert!(
                source.contains(required),
                "missing appointment rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_appointment_rules",
            "appointment_method text",
            "appointment_contact text",
            "appointment_contact_id uuid",
            "scheduling_lead_time_hours integer",
            "confirmation_number_required boolean not null default false",
            "scheduling_portal_url text",
            "credentials_reference text",
            "appointment_failure_handling text",
            "shipper_appointment_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing appointment rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_appointment_rules_validation_supports_setup_fields_and_blockers() {
        let empty = super::ShipperAppointmentRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&empty).unwrap_err(),
            "missing_shipper_appointment_rules_update_fields"
        );

        let request = super::ShipperAppointmentRulesUpdateRequest {
            appointment_method: Some("Portal".to_string()),
            appointment_contact: Some(" Appointment Desk ".to_string()),
            scheduling_lead_time_hours: Some(48),
            confirmation_number_required: Some(true),
            scheduling_portal_url: Some("https://shipper.test/schedule".to_string()),
            credentials_reference: Some("vault://shippers/acme/appointment".to_string()),
            appointment_failure_handling: Some("Escalate To Customer".to_string()),
            notes: Some("Use portal before calling".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_appointment_rules_update(&request).unwrap();

        assert_eq!(values.appointment_method.as_deref(), Some("portal"));
        assert_eq!(
            values.appointment_contact.as_deref(),
            Some("Appointment Desk")
        );
        assert_eq!(values.scheduling_lead_time_hours, Some(48));
        assert!(values.confirmation_number_required);
        assert_eq!(
            values.scheduling_portal_url.as_deref(),
            Some("https://shipper.test/schedule")
        );
        assert_eq!(
            values.credentials_reference.as_deref(),
            Some("vault://shippers/acme/appointment")
        );
        assert_eq!(
            values.appointment_failure_handling.as_deref(),
            Some("escalate_to_customer")
        );

        let record = super::ShipperAppointmentRulesRecord {
            id: Uuid::from_u128(9101).to_string(),
            shipper_id: Uuid::from_u128(9102).to_string(),
            appointment_method: Some("portal".to_string()),
            appointment_contact: None,
            appointment_contact_id: None,
            scheduling_lead_time_hours: None,
            confirmation_number_required: true,
            scheduling_portal_url: None,
            credentials_reference: None,
            appointment_failure_handling: None,
            notes: None,
            created_at: None,
            updated_at: None,
        };
        assert_eq!(
            super::shipper_appointment_setup_blockers(&record),
            vec![
                "missing_appointment_contact",
                "missing_scheduling_lead_time",
                "missing_scheduling_portal_url",
                "missing_credentials_reference",
                "missing_appointment_failure_handling"
            ]
        );
    }

    #[test]
    fn shipper_appointment_rules_validation_rejects_raw_credentials_and_bad_inputs() {
        let raw_password = super::ShipperAppointmentRulesUpdateRequest {
            credentials_reference: Some("password=secret123".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&raw_password).unwrap_err(),
            "invalid_shipper_appointment_credentials_reference"
        );

        let invalid_method = super::ShipperAppointmentRulesUpdateRequest {
            appointment_method: Some("unsupported".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&invalid_method).unwrap_err(),
            "invalid_shipper_appointment_method"
        );

        let invalid_url = super::ShipperAppointmentRulesUpdateRequest {
            scheduling_portal_url: Some("ftp://shipper.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&invalid_url).unwrap_err(),
            "invalid_shipper_appointment_portal_url"
        );

        let invalid_lead_time = super::ShipperAppointmentRulesUpdateRequest {
            scheduling_lead_time_hours: Some(721),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_appointment_rules_update(&invalid_lead_time).unwrap_err(),
            "invalid_shipper_appointment_lead_time"
        );
    }

    #[test]
    fn shipper_appointment_rules_audit_records_safe_setup_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9103),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_appointment_rules_record();
        let mut after = test_shipper_appointment_rules_record();
        after.appointment_method = Some("portal".to_string());
        after.scheduling_portal_url = Some("https://shipper.test/schedule".to_string());
        after.credentials_reference = Some("vault://shippers/acme/appointment".to_string());
        after.appointment_failure_handling = Some("reschedule".to_string());
        let changes = super::shipper_appointment_rules_changes(Some(&before), &after);

        let event = super::shipper_appointment_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-appointment-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/appointment-rules");
        assert_eq!(event.operation, "update_shipper_appointment_rules");
        assert_eq!(
            event.result_type.as_deref(),
            Some("shipper_appointment_rules")
        );
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(
            event.filters["changes"]["setup_reference_presence"]["after"],
            "present"
        );
        assert_eq!(event.filters["after"]["setup_reference_present"], true);
    }

    #[test]
    fn shipper_access_rules_routes_are_company_scoped_durable_and_audited() {
        let source = include_str!("shippers.rs");
        let migration =
            include_str!("../../../backend/migrations/0198_shipper_operational_extensions.sql");

        for required in [
            "\"/:id/access-rules\"",
            "get(get_shipper_access_rules).put(put_shipper_access_rules)",
            "ShipperAccessRulesUpdateRequest",
            "fetch_shipper_access_rules",
            "upsert_shipper_access_rules",
            "require_shipper_exists",
            "where company_name = $1",
            "and shipper_id = $2",
            "shipper_access_rules_query_failed",
            "shipper_access_rules_update_failed",
            "write_shipper_access_rules_audit",
            "PUT /api/shippers/:id/access-rules",
        ] {
            assert!(
                source.contains(required),
                "missing access rules contract token {required}"
            );
        }

        for required in [
            "create table if not exists shipper_access_rules",
            "dock_count integer",
            "dock_hours text",
            "trailer_drop_allowed boolean not null default false",
            "overnight_parking_allowed boolean not null default false",
            "ppe_required boolean not null default false",
            "gate_security_instructions text",
            "truck_entrance text",
            "no_idling_rules text",
            "hazmat_restrictions text",
            "reefer_plugin_available boolean not null default false",
            "load_securement_requirements text",
            "driver_amenities text",
            "shipper_access_rules_company_shipper_uidx",
        ] {
            assert!(
                migration.contains(required),
                "missing access rules migration token {required}"
            );
        }
    }

    #[test]
    fn shipper_access_rules_validation_supports_all_controlled_fields() {
        let empty = super::ShipperAccessRulesUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_access_rules_update(&empty).unwrap_err(),
            "missing_shipper_access_rules_update_fields"
        );

        let request = super::ShipperAccessRulesUpdateRequest {
            dock_count: Some(6),
            dock_hours: Some(" 06:00-18:00 Mon-Fri ".to_string()),
            trailer_drop_allowed: Some(true),
            overnight_parking_allowed: Some(true),
            ppe_required: Some(true),
            ppe_requirements: Some("Vest, hard hat, safety glasses".to_string()),
            gate_security_instructions: Some("Check in with guard".to_string()),
            truck_entrance: Some("Use north truck gate".to_string()),
            no_idling_rules: Some("No idling over 5 minutes".to_string()),
            hazmat_restrictions: Some("No class 1 explosives".to_string()),
            reefer_plugin_available: Some(true),
            reefer_plugin_instructions: Some("Use pedestal 4".to_string()),
            load_securement_requirements: Some("Two straps per pallet row".to_string()),
            driver_amenities: Some("Restroom and vending".to_string()),
            notes: Some("Ops verified".to_string()),
        };

        let values = super::normalize_shipper_access_rules_update(&request).unwrap();

        assert_eq!(values.dock_count, Some(6));
        assert_eq!(values.dock_hours.as_deref(), Some("06:00-18:00 Mon-Fri"));
        assert!(values.trailer_drop_allowed);
        assert!(values.overnight_parking_allowed);
        assert!(values.ppe_required);
        assert_eq!(
            values.ppe_requirements.as_deref(),
            Some("Vest, hard hat, safety glasses")
        );
        assert_eq!(
            values.gate_security_instructions.as_deref(),
            Some("Check in with guard")
        );
        assert_eq!(
            values.truck_entrance.as_deref(),
            Some("Use north truck gate")
        );
        assert!(values.reefer_plugin_available);
        assert_eq!(
            values.load_securement_requirements.as_deref(),
            Some("Two straps per pallet row")
        );
    }

    #[test]
    fn shipper_access_rules_validation_rejects_bad_dock_count_and_empty_rules() {
        let invalid_negative = super::ShipperAccessRulesUpdateRequest {
            dock_count: Some(-1),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_access_rules_update(&invalid_negative).unwrap_err(),
            "invalid_shipper_access_dock_count"
        );

        let invalid_large = super::ShipperAccessRulesUpdateRequest {
            dock_count: Some(1000),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_access_rules_update(&invalid_large).unwrap_err(),
            "invalid_shipper_access_dock_count"
        );
    }

    #[test]
    fn shipper_access_rules_audit_records_safe_access_changes() {
        let actor = AuthUser {
            id: Uuid::from_u128(9111),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_access_rules_record();
        let mut after = test_shipper_access_rules_record();
        after.dock_count = Some(8);
        after.trailer_drop_allowed = true;
        after.overnight_parking_allowed = true;
        after.gate_security_instructions = Some("Check in with guard".to_string());
        after.reefer_plugin_available = true;
        after.driver_amenities = Some("Restroom".to_string());
        let changes = super::shipper_access_rules_changes(Some(&before), &after);

        let event = super::shipper_access_rules_audit_event(
            &actor,
            "Saber Logistics",
            Some(&before),
            &after,
            &changes,
            Some("corr-access-rules"),
        );

        assert_eq!(event.route, "PUT /api/shippers/:id/access-rules");
        assert_eq!(event.operation, "update_shipper_access_rules");
        assert_eq!(event.result_type.as_deref(), Some("shipper_access_rules"));
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["changes"]["dock_count"]["after"], 8);
        assert_eq!(
            event.filters["after"]["gate_security_instructions_present"],
            true
        );
        assert_eq!(event.filters["after"]["driver_amenities_present"], true);
    }

    #[test]
    fn shipper_contact_create_validation_supports_roles_methods_and_flags() {
        let request = super::ShipperContactCreateRequest {
            name: Some(" Dock Desk ".to_string()),
            email: Some("DOCK@SABER.TEST".to_string()),
            phone: Some("555-0100".to_string()),
            role: Some("Appointment Desk".to_string()),
            preferred_communication_method: Some("Email".to_string()),
            inactive: true,
            do_not_contact: false,
        };

        let values = super::normalize_shipper_contact_create(&request).unwrap();

        assert_eq!(values.name, "Dock Desk");
        assert_eq!(values.email.as_deref(), Some("dock@saber.test"));
        assert_eq!(values.phone.as_deref(), Some("555-0100"));
        assert_eq!(values.role, "appointment_desk");
        assert_eq!(
            values.preferred_communication_method.as_deref(),
            Some("email")
        );
        assert!(!values.active);
        assert!(!values.do_not_contact);

        let do_not_contact = super::ShipperContactCreateRequest {
            name: Some("Escalation Only".to_string()),
            role: Some("Escalation".to_string()),
            do_not_contact: true,
            ..Default::default()
        };
        assert!(super::normalize_shipper_contact_create(&do_not_contact).is_ok());
    }

    #[test]
    fn shipper_contact_create_validation_rejects_invalid_contact_inputs() {
        let missing = super::ShipperContactCreateRequest::default();
        assert_eq!(
            super::normalize_shipper_contact_create(&missing).unwrap_err(),
            "shipper_contact_name_required"
        );

        let missing_channel = super::ShipperContactCreateRequest {
            name: Some("Dock Desk".to_string()),
            role: Some("Shipping Office".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_create(&missing_channel).unwrap_err(),
            "shipper_contact_channel_required"
        );

        let invalid_role = super::ShipperContactCreateRequest {
            name: Some("Dock Desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("dock@saber.test".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_create(&invalid_role).unwrap_err(),
            "shipper_contact_role_required"
        );

        let invalid_method = super::ShipperContactCreateRequest {
            name: Some("Dock Desk".to_string()),
            role: Some("Guard Shack".to_string()),
            email: Some("dock@saber.test".to_string()),
            preferred_communication_method: Some("fax".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_create(&invalid_method).unwrap_err(),
            "invalid_shipper_contact_method"
        );
    }

    #[test]
    fn shipper_contact_create_audit_records_route_and_safe_contact_flags() {
        let actor = AuthUser {
            id: Uuid::from_u128(9071),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let contact = test_shipper_contact_record();

        let event = super::shipper_contact_create_audit_event(
            &actor,
            "Saber Logistics",
            &contact,
            Some("corr-contact"),
        );

        assert_eq!(event.route, "POST /api/shippers/:id/contacts");
        assert_eq!(event.operation, "create_shipper_contact");
        assert_eq!(event.result_type.as_deref(), Some("shipper_contact"));
        assert_eq!(event.record_id.as_deref(), Some(contact.id.as_str()));
        assert_eq!(event.filters["shipper_id"], contact.shipper_id);
        assert_eq!(event.filters["after"]["role"], "appointment_desk");
        assert_eq!(event.filters["after"]["email_present"], true);
        assert_eq!(event.filters["after"]["phone_present"], true);
    }

    #[test]
    fn shipper_contact_edit_route_contract_scopes_permissions_and_audits() {
        let source = include_str!("shippers.rs");

        for required in [
            "\"/:id/contacts/:contact_id\"",
            "patch(update_shipper_contact)",
            "ShipperContactUpdateRequest",
            "fetch_shipper_contact_record",
            "entity_type = 'shipper'",
            "entity_id = $2",
            "shipper_contact_sensitive_allowed",
            "shipper_contact_sensitive_forbidden",
            "write_shipper_contact_update_audit",
            "PATCH /api/shippers/:id/contacts/:contact_id",
            "shipper_contact_update_audit_failed",
        ] {
            assert!(
                source.contains(required),
                "missing shipper contact edit contract token {required}"
            );
        }
    }

    #[test]
    fn shipper_contact_update_validation_covers_fields_and_states() {
        let empty = super::ShipperContactUpdateRequest::default();
        assert_eq!(
            super::normalize_shipper_contact_update(&empty).unwrap_err(),
            "shipper_contact_update_no_changes"
        );

        let request = super::ShipperContactUpdateRequest {
            name: Some(" New Dock Desk ".to_string()),
            role: Some("Warehouse Supervisor".to_string()),
            preferred_communication_method: Some("Phone".to_string()),
            active: Some(false),
            do_not_contact: Some(true),
            ..Default::default()
        };

        let values = super::normalize_shipper_contact_update(&request).unwrap();

        assert_eq!(values.name.as_deref(), Some("New Dock Desk"));
        assert_eq!(values.role.as_deref(), Some("warehouse_supervisor"));
        assert_eq!(
            values.preferred_communication_method.as_deref(),
            Some("phone")
        );
        assert_eq!(values.active, Some(false));
        assert_eq!(values.do_not_contact, Some(true));
    }

    #[test]
    fn shipper_contact_update_validation_rejects_invalid_sensitive_fields() {
        let invalid_email = super::ShipperContactUpdateRequest {
            email: Some("not-an-email".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_update(&invalid_email).unwrap_err(),
            "invalid_shipper_contact_email"
        );

        let invalid_phone = super::ShipperContactUpdateRequest {
            phone: Some("12".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_update(&invalid_phone).unwrap_err(),
            "invalid_shipper_contact_phone"
        );

        let invalid_role = super::ShipperContactUpdateRequest {
            role: Some("driver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::normalize_shipper_contact_update(&invalid_role).unwrap_err(),
            "shipper_contact_role_required"
        );
    }

    #[test]
    fn shipper_contact_sensitive_permission_supports_admin_paths() {
        let restricted = AuthUser {
            id: Uuid::from_u128(9081),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let permitted = AuthUser {
            permissions: vec!["shippers.contacts.sensitive".to_string()],
            ..restricted.clone()
        };
        let admin = AuthUser {
            permissions: vec!["search.admin".to_string()],
            ..restricted.clone()
        };

        assert!(!super::shipper_contact_sensitive_allowed(&restricted));
        assert!(super::shipper_contact_sensitive_allowed(&permitted));
        assert!(super::shipper_contact_sensitive_allowed(&admin));
    }

    #[test]
    fn shipper_contact_update_audit_records_changed_fields_without_contact_values() {
        let actor = AuthUser {
            id: Uuid::from_u128(9082),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_contact_record();
        let mut after = test_shipper_contact_record();
        after.role = "warehouse_supervisor".to_string();
        after.preferred_communication_method = Some("phone".to_string());
        after.active = false;
        after.do_not_contact = true;
        let changes = super::shipper_contact_changes(&before, &after);

        let event = super::shipper_contact_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-contact-edit"),
        );

        assert_eq!(event.route, "PATCH /api/shippers/:id/contacts/:contact_id");
        assert_eq!(event.operation, "update_shipper_contact");
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.filters["changed_fields"][0], "role");
        assert_eq!(
            event.filters["changes"]["preferred_communication_method"]["after"],
            "phone"
        );
        assert_eq!(event.filters["after"]["email_present"], true);
        assert_eq!(event.filters["after"]["phone_present"], true);
    }

    #[test]
    fn shipper_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/:id\", patch(update_shipper))"));
        assert!(source.contains("ShipperUpdateRequest"));
        assert!(source.contains("validate_shipper_update_request"));
        assert!(source.contains("fetch_shipper_record"));
        assert!(source.contains("shipper_update_duplicate_name_exists"));
        assert!(source.contains("update shippers"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("write_shipper_update_audit"));
        assert!(source.contains("shipper_update_audit_failed"));

        for field in [
            "legal_name",
            "dba_name",
            "status",
            "shipper_type",
            "owner",
            "linked_customers",
            "pickup_instructions",
            "primary_contact",
            "contacts",
            "locations",
            "notes",
        ] {
            assert!(
                source.contains(field),
                "missing controlled update field {field}"
            );
        }
    }

    #[test]
    fn shipper_update_validation_requires_controlled_fields_and_normalizes_values() {
        let empty = super::ShipperUpdateRequest::default();
        assert_eq!(
            super::validate_shipper_update_request(&empty).unwrap_err(),
            "missing_shipper_update_fields"
        );

        let invalid_status = super::ShipperUpdateRequest {
            status: Some("unknown".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_shipper_update_request(&invalid_status).unwrap_err(),
            "invalid_shipper_status"
        );

        let request = super::ShipperUpdateRequest {
            name: Some(" Updated Foods ".to_string()),
            status: Some("Needs Review".to_string()),
            status_reason: Some("Pickup rules review".to_string()),
            shipper_type: Some("Cross-Dock Shipper".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("shipping@saber.test".to_string()),
            linked_customers: Some("Acme, Beta".to_string()),
            locations: Some("Dallas Dock; Fort Worth Yard".to_string()),
            notes: Some("Confirm pickup window".to_string()),
            ..Default::default()
        };

        let values = super::normalize_shipper_update_request(&request).unwrap();

        assert_eq!(values.name.as_deref(), Some("Updated Foods"));
        assert_eq!(values.status.as_deref(), Some("needs_review"));
        assert_eq!(values.shipper_type.as_deref(), Some("cross_dock_shipper"));
        assert_eq!(values.linked_customers.as_deref(), Some("Acme, Beta"));
        assert_eq!(
            values.locations.as_deref(),
            Some("Dallas Dock; Fort Worth Yard")
        );
        assert_eq!(values.notes.as_deref(), Some("Confirm pickup window"));
    }

    #[test]
    fn shipper_update_change_detection_records_every_changed_field() {
        let before = test_shipper_record();
        let mut after = test_shipper_record();
        after.status = "needs_review".to_string();
        after.owner = Some("Risk".to_string());
        after.linked_customers = Some("Acme, Beta".to_string());
        after.linked_customer_ids = Some(
            "00000000-0000-0000-0000-000000002347, 00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        after.linked_customer_rule_profiles = Some(
            "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347, customer_specific_shipper_rules:00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        after.pickup_instructions = Some("Use north gate".to_string());
        after.contacts = Some("Dock desk".to_string());
        after.locations = Some("Dallas Dock".to_string());
        after.notes = Some("Review quarterly".to_string());

        let changes = super::shipper_update_changes(&before, &after);
        let fields = changes
            .iter()
            .map(|change| change.field)
            .collect::<Vec<_>>();

        assert!(fields.contains(&"status"));
        assert!(fields.contains(&"owner"));
        assert!(fields.contains(&"linked_customers"));
        assert!(fields.contains(&"linked_customer_ids"));
        assert!(fields.contains(&"linked_customer_rule_profiles"));
        assert!(fields.contains(&"pickup_instructions"));
        assert!(fields.contains(&"contacts"));
        assert!(fields.contains(&"locations"));
        assert!(fields.contains(&"notes"));
    }

    #[test]
    fn shipper_update_audit_event_records_every_changed_field() {
        let actor = AuthUser {
            id: Uuid::from_u128(9011),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_record();
        let mut after = test_shipper_record();
        after.status = "needs_review".to_string();
        after.owner = Some("Risk".to_string());
        after.notes = Some("Review quarterly".to_string());
        after.linked_customers = Some("Acme, Beta".to_string());
        after.linked_customer_ids = Some(
            "00000000-0000-0000-0000-000000002347, 00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        after.linked_customer_rule_profiles = Some(
            "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347, customer_specific_shipper_rules:00000000-0000-0000-0000-000000002348"
                .to_string(),
        );
        let changes = super::shipper_update_changes(&before, &after);

        let event = super::shipper_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-shipper-update"),
        );

        assert_eq!(event.route, "PATCH /api/shippers/:id");
        assert_eq!(event.operation, "update_shipper");
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.record_id.as_deref(), Some(after.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-shipper-update"));
        assert_eq!(event.filters["actor"], "ops@saber.test");
        assert_eq!(event.filters["changed_fields"][0], "status");
        assert_eq!(event.filters["changes"]["status"]["before"], "onboarding");
        assert_eq!(event.filters["changes"]["status"]["after"], "needs_review");
        assert_eq!(
            event.filters["changes"]["notes"]["after"],
            "Review quarterly"
        );
        assert_eq!(
            event.filters["customer_links"]["after"]["linked_customers"],
            "Acme, Beta"
        );
        assert_eq!(
            event.filters["customer_links"]["after"]["linked_customer_rule_profiles"],
            "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347, customer_specific_shipper_rules:00000000-0000-0000-0000-000000002348"
        );
    }

    #[test]
    fn shipper_status_controls_require_reason_for_blocking_review_and_archive_states() {
        for status in ["blocked", "needs_review", "archived"] {
            let request = super::ShipperUpdateRequest {
                status: Some(status.to_string()),
                ..Default::default()
            };

            assert_eq!(
                super::validate_shipper_update_request(&request).unwrap_err(),
                "missing_shipper_status_reason",
                "{status}"
            );
        }

        let create = super::ShipperCreateRequest {
            name: Some("Acme Foods".to_string()),
            status: Some("blocked".to_string()),
            shipper_type: Some("warehouse".to_string()),
            owner: Some("Ops".to_string()),
            primary_contact: Some("dock@saber.test".to_string()),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_shipper_create_request(&create).unwrap_err(),
            "missing_shipper_status_reason"
        );

        let request = super::ShipperUpdateRequest {
            status: Some("blocked".to_string()),
            status_reason: Some("Security hold".to_string()),
            ..Default::default()
        };
        let values = super::normalize_shipper_update_request(&request).unwrap();

        assert_eq!(values.status.as_deref(), Some("blocked"));
        assert_eq!(values.status_reason.as_deref(), Some("Security hold"));
    }

    #[test]
    fn shipper_status_controls_mark_blocked_shippers_unavailable_for_new_pickups() {
        assert!(super::shipper_status_blocks_new_pickup("blocked"));
        assert!(super::shipper_status_blocks_new_pickup("archived"));
        assert!(!super::shipper_status_blocks_new_pickup("active"));
        assert!(!super::shipper_status_blocks_new_pickup("needs_review"));

        let mut shipper = test_shipper_record();
        shipper.status = "blocked".to_string();
        shipper.status_reason = Some("Security hold".to_string());

        assert_eq!(
            super::shipper_operational_use_state(&shipper),
            "new_pickup_blocked"
        );
    }

    #[test]
    fn shipper_status_audit_records_reason_and_new_pickup_blocked_state() {
        let actor = AuthUser {
            id: Uuid::from_u128(9021),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = test_shipper_record();
        let mut after = test_shipper_record();
        after.status = "blocked".to_string();
        after.status_reason = Some("Security hold".to_string());
        let changes = super::shipper_update_changes(&before, &after);

        let event = super::shipper_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-status"),
        );

        assert_eq!(event.filters["status_change"]["before"], "onboarding");
        assert_eq!(event.filters["status_change"]["after"], "blocked");
        assert_eq!(event.filters["status_change"]["reason"], "Security hold");
        assert_eq!(
            event.filters["status_change"]["operational_use_state"],
            "new_pickup_blocked"
        );
    }

    #[test]
    fn shipper_type_classification_supports_required_labels_and_rule_profiles() {
        let cases = [
            (
                "customer shipper",
                "customer_shipper",
                "Customer shipper",
                "customer_pickup_rules",
                "standard_facility_access",
                "customer_pickup_documents",
            ),
            (
                "third-party shipper",
                "third_party_shipper",
                "Third-party shipper",
                "third_party_pickup_rules",
                "appointment_verified_access",
                "third_party_pickup_documents",
            ),
            (
                "warehouse",
                "warehouse",
                "Warehouse",
                "warehouse_pickup_rules",
                "warehouse_dock_access",
                "warehouse_pickup_documents",
            ),
            (
                "manufacturer",
                "manufacturer",
                "Manufacturer",
                "manufacturing_pickup_rules",
                "plant_access",
                "manufacturing_pickup_documents",
            ),
            (
                "distributor",
                "distributor",
                "Distributor",
                "distribution_pickup_rules",
                "distribution_access",
                "distribution_pickup_documents",
            ),
            (
                "port/terminal shipper",
                "port_terminal_shipper",
                "Port/terminal shipper",
                "port_terminal_pickup_rules",
                "port_terminal_access",
                "port_terminal_documents",
            ),
            (
                "cross-dock shipper",
                "cross_dock_shipper",
                "Cross-dock shipper",
                "cross_dock_pickup_rules",
                "cross_dock_access",
                "cross_dock_documents",
            ),
            (
                "other",
                "other",
                "Other",
                "standard_pickup_rules",
                "standard_facility_access",
                "standard_pickup_documents",
            ),
        ];

        for (
            input,
            token,
            label,
            pickup_rule_profile,
            access_rule_profile,
            document_requirement_profile,
        ) in cases
        {
            let classification =
                super::shipper_type_classification(input).expect("shipper type classification");

            assert_eq!(classification.token, token);
            assert_eq!(classification.label, label);
            assert_eq!(classification.pickup_rule_profile, pickup_rule_profile);
            assert_eq!(classification.access_rule_profile, access_rule_profile);
            assert_eq!(
                classification.document_requirement_profile,
                document_requirement_profile
            );
            assert_eq!(
                super::normalize_shipper_type(Some(input)).as_deref(),
                Some(token)
            );
        }
    }

    #[test]
    fn shipper_type_classification_rejects_unknown_types() {
        assert!(super::shipper_type_classification("rail ramp").is_none());
        assert_eq!(super::normalize_shipper_type(Some("rail ramp")), None);
    }

    fn test_shipper_record() -> super::ShipperRecord {
        super::ShipperRecord {
            id: Uuid::from_u128(9012).to_string(),
            name: "Acme Foods".to_string(),
            status: "onboarding".to_string(),
            status_reason: None,
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            linked_customer: Some("Acme".to_string()),
            linked_customer_ids: Some("00000000-0000-0000-0000-000000002347".to_string()),
            linked_customer_rule_profiles: Some(
                "customer_specific_shipper_rules:00000000-0000-0000-0000-000000002347".to_string(),
            ),
            open_pickup_loads: None,
            appointment_required: None,
            pickup_hours_status: None,
            dock_restrictions: None,
            commodity_profile: None,
            document_requirements: None,
            last_pickup: None,
            missed_pickup_rate: None,
            detention_risk: None,
            risk_flags: None,
            owner: Some("Ops".to_string()),
            updated_at: None,
            legal_name: Some("Acme Foods".to_string()),
            dba_name: None,
            shipper_type: Some("customer_shipper".to_string()),
            shipper_type_label: Some("Customer shipper".to_string()),
            pickup_rule_profile: Some("customer_pickup_rules".to_string()),
            access_rule_profile: Some("standard_facility_access".to_string()),
            document_requirement_profile: Some("customer_pickup_documents".to_string()),
            linked_customers: Some("Acme".to_string()),
            default_pickup_locations: Some("Dallas Dock".to_string()),
            after_hours_contact: None,
            pickup_instructions: None,
            driver_facing_instructions: None,
            internal_notes: None,
            contacts: None,
            locations: None,
            notes: None,
            audit_summary: None,
        }
    }

    fn test_shipper_pickup_location_record() -> super::ShipperPickupLocationRecord {
        super::ShipperPickupLocationRecord {
            id: Uuid::from_u128(9061).to_string(),
            shipper_id: Uuid::from_u128(9062).to_string(),
            location_id: Some(Uuid::from_u128(9063).to_string()),
            facility_name: "Dallas Dock".to_string(),
            location_role: "alternate_pickup".to_string(),
            default_pickup: false,
            active: true,
            address: Some("100 Dock Rd".to_string()),
            yard_spot_instructions: Some("Use spot A12".to_string()),
            appointment_required: true,
            appointment_state: "confirmed".to_string(),
            geofence_state: "configured".to_string(),
            data_quality_state: "complete".to_string(),
            pickup_instructions: Some("Check in at guard shack".to_string()),
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_pickup_rules_record() -> super::ShipperPickupRulesRecord {
        super::ShipperPickupRulesRecord {
            id: Uuid::from_u128(9092).to_string(),
            shipper_id: Uuid::from_u128(9093).to_string(),
            appointment_required: false,
            fcfs_allowed: true,
            pickup_window_start: Some("09:00".to_string()),
            pickup_window_end: Some("16:00".to_string()),
            early_pickup_allowed: false,
            late_pickup_handling: Some("call_ahead".to_string()),
            reschedule_rule: Some("same_day_allowed".to_string()),
            cutoff_time: Some("14:00".to_string()),
            check_in_requirements: None,
            pickup_number_required: true,
            po_reference_required: true,
            driver_id_required: true,
            seal_required: false,
            seal_requirements: None,
            scale_required: false,
            scale_requirements: None,
            lumper_required: false,
            lumper_rules: None,
            pallet_exchange_required: false,
            pallet_rules: None,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_appointment_rules_record() -> super::ShipperAppointmentRulesRecord {
        super::ShipperAppointmentRulesRecord {
            id: Uuid::from_u128(9104).to_string(),
            shipper_id: Uuid::from_u128(9105).to_string(),
            appointment_method: Some("phone".to_string()),
            appointment_contact: Some("Appointment Desk".to_string()),
            appointment_contact_id: None,
            scheduling_lead_time_hours: Some(24),
            confirmation_number_required: true,
            scheduling_portal_url: None,
            credentials_reference: None,
            appointment_failure_handling: Some("call_shipper".to_string()),
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_access_rules_record() -> super::ShipperAccessRulesRecord {
        super::ShipperAccessRulesRecord {
            id: Uuid::from_u128(9112).to_string(),
            shipper_id: Uuid::from_u128(9113).to_string(),
            dock_count: Some(4),
            dock_hours: Some("07:00-15:00 Mon-Fri".to_string()),
            trailer_drop_allowed: false,
            overnight_parking_allowed: false,
            ppe_required: true,
            ppe_requirements: Some("Vest required".to_string()),
            gate_security_instructions: None,
            truck_entrance: Some("South truck entrance".to_string()),
            no_idling_rules: Some("No idling".to_string()),
            hazmat_restrictions: None,
            reefer_plugin_available: false,
            reefer_plugin_instructions: None,
            load_securement_requirements: Some("Straps required".to_string()),
            driver_amenities: None,
            notes: None,
            created_at: None,
            updated_at: None,
        }
    }

    fn test_shipper_contact_record() -> super::ShipperContactRecord {
        super::ShipperContactRecord {
            id: Uuid::from_u128(9072).to_string(),
            shipper_id: Uuid::from_u128(9073).to_string(),
            name: "Dock Desk".to_string(),
            email: Some("dock@saber.test".to_string()),
            phone: Some("555-0100".to_string()),
            role: "appointment_desk".to_string(),
            preferred_communication_method: Some("email".to_string()),
            active: true,
            do_not_contact: false,
            created_at: None,
            updated_at: None,
        }
    }
}
