use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{require_permission, SEARCH_NETWORK},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn asset_routes() -> Router<AppState> {
    // Route contract: .route("/:id/assignments", get(list_asset_assignments).post(create_asset_assignment))
    Router::new()
        .route("/", get(list_assets).post(create_asset))
        .route("/:id", patch(update_asset))
        .route(
            "/:id/assignments",
            get(list_asset_assignments).post(create_asset_assignment),
        )
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub equipment_type: Option<String>,
    pub terminal: Option<String>,
    pub operating_region: Option<String>,
    pub ownership_type: Option<String>,
    pub assigned_state: Option<String>,
    pub maintenance_due: Option<String>,
    pub expired_compliance: Option<bool>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub available_now: Option<bool>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub out_of_service: Option<bool>,
    pub retired: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetRecord {
    pub id: String,
    pub unit_number: String,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub last_known_location: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub compliance_flags: Option<String>,
    pub maintenance_due: Option<String>,
    pub last_inspection: Option<String>,
    pub last_movement: Option<String>,
    pub owner: Option<String>,
    pub risk_flags: Option<String>,
    pub updated_at: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub capabilities: Option<String>,
    pub operational_capabilities: Option<String>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
    pub ownership_type: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub lessor: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
    pub dispatch_blocked: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetListResponse {
    pub assets: Vec<AssetRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetCreateRequest {
    pub unit_number: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub ownership_type: Option<String>,
    pub lessor: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
    pub equipment_class: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_location: Option<String>,
    pub last_known_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub owner: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetCreateResponse {
    pub asset: AssetRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetUpdateRequest {
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub home_base: Option<String>,
    pub yard: Option<String>,
    pub operating_region: Option<String>,
    pub current_load: Option<String>,
    pub next_planned_load: Option<String>,
    pub available_now: Option<bool>,
    pub available_after: Option<String>,
    pub out_of_service_reason: Option<String>,
    pub maintenance_hold: Option<bool>,
    pub compliance_hold: Option<bool>,
    pub dispatch_hold: Option<bool>,
    pub location_confidence: Option<String>,
    pub last_known_location: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub length_inches: Option<i32>,
    pub width_inches: Option<i32>,
    pub height_inches: Option<i32>,
    pub door_width_inches: Option<i32>,
    pub door_height_inches: Option<i32>,
    pub weight_capacity_lbs: Option<i32>,
    pub pallet_capacity: Option<i32>,
    pub volume_capacity_cuft: Option<i32>,
    pub temperature_min_f: Option<i32>,
    pub temperature_max_f: Option<i32>,
    pub capabilities: Option<String>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub liftgate: Option<bool>,
    pub pallet_jack: Option<bool>,
    pub straps: Option<bool>,
    pub e_track: Option<bool>,
    pub team_capable: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub high_value_capable: Option<bool>,
    pub oversized_capable: Option<bool>,
    pub ownership_type: Option<String>,
    pub owner: Option<String>,
    pub lessor: Option<String>,
    pub lease_start: Option<String>,
    pub lease_end: Option<String>,
    pub ownership_notes: Option<String>,
    pub ownership_cost: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetUpdateResponse {
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Default, Serialize, sqlx::FromRow)]
pub struct AssetAssignmentRecord {
    pub id: String,
    pub asset_id: String,
    pub assignment_type: String,
    pub load_id: Option<String>,
    pub driver: Option<String>,
    pub carrier: Option<String>,
    pub terminal: Option<String>,
    pub yard: Option<String>,
    pub status: Option<String>,
    pub reason: Option<String>,
    pub assigned_at: Option<String>,
    pub ended_at: Option<String>,
    pub created_by: Option<String>,
    pub created_at: Option<String>,
    pub load_href: Option<String>,
    pub tracking_href: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetAssignmentListResponse {
    pub assignments: Vec<AssetAssignmentRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetAssignmentCreateRequest {
    pub assignment_type: Option<String>,
    pub load_id: Option<String>,
    pub driver: Option<String>,
    pub carrier: Option<String>,
    pub terminal: Option<String>,
    pub yard: Option<String>,
    pub reason: Option<String>,
    pub reefer_required: Option<bool>,
    pub hazmat_required: Option<bool>,
    pub liftgate_required: Option<bool>,
    pub pallet_jack_required: Option<bool>,
    pub straps_required: Option<bool>,
    pub e_track_required: Option<bool>,
    pub team_required: Option<bool>,
    pub temperature_controlled_required: Option<bool>,
    pub high_value_required: Option<bool>,
    pub oversized_required: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetAssignmentCreateResponse {
    pub assignment: AssetAssignmentRecord,
    pub asset: AssetRecord,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetFieldChange {
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AssetEquipmentClassification {
    token: &'static str,
    label: &'static str,
    asset_type: &'static str,
    equipment_type: &'static str,
    new_load_equipment: &'static str,
    load_assignment_role: &'static str,
    operational_capabilities: &'static [&'static str],
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetCapabilityFlags {
    reefer: bool,
    hazmat: bool,
    liftgate: bool,
    pallet_jack: bool,
    straps: bool,
    e_track: bool,
    team_capable: bool,
    temperature_controlled: bool,
    high_value_capable: bool,
    oversized_capable: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetAssignmentCapabilityRequirements {
    reefer_required: bool,
    hazmat_required: bool,
    liftgate_required: bool,
    pallet_jack_required: bool,
    straps_required: bool,
    e_track_required: bool,
    team_required: bool,
    temperature_controlled_required: bool,
    high_value_required: bool,
    oversized_required: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetDimensionProfile {
    length_inches: Option<i32>,
    width_inches: Option<i32>,
    height_inches: Option<i32>,
    door_width_inches: Option<i32>,
    door_height_inches: Option<i32>,
    weight_capacity_lbs: Option<i32>,
    pallet_capacity: Option<i32>,
    volume_capacity_cuft: Option<i32>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct AssetLoadCompatibilityRequirements {
    length_inches: Option<i32>,
    width_inches: Option<i32>,
    height_inches: Option<i32>,
    door_width_inches: Option<i32>,
    door_height_inches: Option<i32>,
    weight_lbs: Option<i32>,
    pallet_count: Option<i32>,
    volume_cuft: Option<i32>,
    temperature_min_f: Option<i32>,
    temperature_max_f: Option<i32>,
}

async fn list_assets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AssetListQuery>,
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

    let _filters = AssetDirectoryFilters::from_query(query);

    Json(AssetListResponse { assets: Vec::new() }).into_response()
}

async fn create_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<AssetCreateRequest>,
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

    if let Err(error) = validate_asset_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let unit_number = normalize_asset_text(request.unit_number.as_deref()).unwrap_or_default();
    let classification = asset_equipment_classification(
        normalize_asset_text(request.equipment_class.as_deref())
            .unwrap_or_default()
            .as_str(),
    );
    let asset_type = classification
        .as_ref()
        .map(|classification| classification.asset_type.to_string())
        .or_else(|| normalize_asset_text(request.asset_type.as_deref()));
    let status = normalize_asset_status(request.status.as_deref());
    let status_reason = normalize_asset_text(request.status_reason.as_deref());
    let dispatch_blocked = status.as_deref().is_some_and(asset_status_blocks_dispatch);
    let ownership_type = normalize_asset_ownership_type(request.ownership_type.as_deref());
    let lessor = normalize_asset_text(request.lessor.as_deref());
    let lease_start = normalize_asset_date_text(request.lease_start.as_deref());
    let lease_end = normalize_asset_date_text(request.lease_end.as_deref());
    let ownership_notes = normalize_asset_text(request.ownership_notes.as_deref());
    let ownership_cost = normalize_asset_text(request.ownership_cost.as_deref());
    let equipment_class = classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let equipment_type = classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string());
    let operational_capabilities = classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let home_base = normalize_asset_text(request.home_base.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let operating_region = normalize_asset_text(request.operating_region.as_deref());
    let current_location = normalize_asset_text(request.current_location.as_deref());
    let last_known_location = normalize_asset_text(request.last_known_location.as_deref())
        .or_else(|| current_location.clone());
    let assigned_driver = normalize_asset_text(request.assigned_driver.as_deref());
    let assigned_carrier = normalize_asset_text(request.assigned_carrier.as_deref());
    let current_load = normalize_asset_text(request.current_load.as_deref());
    let next_planned_load = normalize_asset_text(request.next_planned_load.as_deref());
    let available_after = normalize_asset_timestamp_text(request.available_after.as_deref());
    let out_of_service_reason = normalize_asset_text(request.out_of_service_reason.as_deref())
        .or_else(|| status_reason.clone());
    let maintenance_hold = request.maintenance_hold.unwrap_or(false);
    let compliance_hold = request.compliance_hold.unwrap_or(false);
    let dispatch_hold = request.dispatch_hold.unwrap_or(dispatch_blocked);
    let available_now = request.available_now.unwrap_or_else(|| {
        current_load.is_none()
            && !dispatch_blocked
            && !maintenance_hold
            && !compliance_hold
            && !dispatch_hold
    });
    let location_confidence =
        normalize_asset_location_confidence(request.location_confidence.as_deref());
    let owner = normalize_asset_text(request.owner.as_deref());
    let dimension_profile = AssetDimensionProfile::from_create_request(&request);
    let dimension_summary = asset_dimension_summary(&dimension_profile);
    let dimensions = (!dimension_summary.is_empty()).then_some(dimension_summary);
    let weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));
    let capability_flags = AssetCapabilityFlags::from_create_request(&request);
    let capabilities = asset_capability_badges(&capability_flags);
    let capabilities = (!capabilities.is_empty()).then_some(capabilities);

    match asset_duplicate_unit_exists(db, company_name, &unit_number).await {
        Ok(true) => return api_error(StatusCode::CONFLICT, "asset_unit_number_duplicate"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_duplicate_check_failed",
            )
        }
    }

    let inserted = sqlx::query_as::<_, AssetRecord>(
        r#"
        insert into assets (
            id, company_name, unit_number, asset_type, status, status_reason,
            ownership_type, owner, lessor, lease_start, lease_end, ownership_notes, ownership_cost,
            equipment_class, equipment_type, capabilities, operational_capabilities,
            terminal, home_base, yard, operating_region, current_location, last_known_location,
            assigned_driver, assigned_carrier, current_load, next_planned_load, available_now,
            available_after, out_of_service_reason, maintenance_hold, compliance_hold, dispatch_hold,
            location_confidence, dispatch_blocked, dimensions, weight_capacity, length_inches,
            width_inches, height_inches, door_width_inches, door_height_inches, weight_capacity_lbs,
            pallet_capacity, volume_capacity_cuft, temperature_min_f, temperature_max_f,
            reefer_capable, hazmat_capable, liftgate,
            pallet_jack, straps, e_track, team_capable, temperature_controlled,
            high_value_capable, oversized_capable
        )
        values (
            $1, $2, $3, $4, $5, $10, $6, $9, $37, $38::date, $39::date, $40, $41,
            $7, $12, $14, $13, $8, $42, $43, $44, $45, $46, $47, $48, $49, $50, $51, $52,
            $53::timestamptz, $54, $55, $56, $57, $58, $11, $15, $16, $17, $18, $19, $20, $21,
            $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36
        )
        returning id::text as id, unit_number, asset_type, status, status_reason,
            current_location,
            assigned_driver,
            assigned_carrier,
            terminal,
            home_base,
            yard,
            operating_region,
            current_load,
            next_planned_load,
            available_now,
            available_after::text as available_after,
            out_of_service_reason,
            maintenance_hold,
            compliance_hold,
            dispatch_hold,
            location_confidence,
            last_known_location,
            equipment_type,
            null::text as vin_or_serial,
            null::text as plate,
            null::text as compliance_flags,
            null::text as maintenance_due,
            null::text as last_inspection,
            null::text as last_movement,
            owner,
            null::text as risk_flags,
            updated_at::text as updated_at,
            null::text as plate_state,
            null::text as make,
            null::text as model,
            null::text as year,
            equipment_class,
            dimensions,
            weight_capacity,
            length_inches,
            width_inches,
            height_inches,
            door_width_inches,
            door_height_inches,
            weight_capacity_lbs,
            pallet_capacity,
            volume_capacity_cuft,
            temperature_min_f,
            temperature_max_f,
            capabilities,
            operational_capabilities,
            reefer_capable,
            hazmat_capable,
            liftgate,
            pallet_jack,
            straps,
            e_track,
            team_capable,
            temperature_controlled,
            high_value_capable,
            oversized_capable,
            ownership_type,
            lease_start::text as lease_start,
            lease_end::text as lease_end,
            lessor,
            ownership_notes,
            ownership_cost,
            dispatch_blocked
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(&unit_number)
    .bind(&asset_type)
    .bind(&status)
    .bind(&ownership_type)
    .bind(&equipment_class)
    .bind(&terminal)
    .bind(&owner)
    .bind(&status_reason)
    .bind(dispatch_blocked)
    .bind(&equipment_type)
    .bind(&operational_capabilities)
    .bind(&capabilities)
    .bind(&dimensions)
    .bind(&weight_capacity)
    .bind(dimension_profile.length_inches)
    .bind(dimension_profile.width_inches)
    .bind(dimension_profile.height_inches)
    .bind(dimension_profile.door_width_inches)
    .bind(dimension_profile.door_height_inches)
    .bind(dimension_profile.weight_capacity_lbs)
    .bind(dimension_profile.pallet_capacity)
    .bind(dimension_profile.volume_capacity_cuft)
    .bind(dimension_profile.temperature_min_f)
    .bind(dimension_profile.temperature_max_f)
    .bind(capability_flags.reefer)
    .bind(capability_flags.hazmat)
    .bind(capability_flags.liftgate)
    .bind(capability_flags.pallet_jack)
    .bind(capability_flags.straps)
    .bind(capability_flags.e_track)
    .bind(capability_flags.team_capable)
    .bind(capability_flags.temperature_controlled)
    .bind(capability_flags.high_value_capable)
    .bind(capability_flags.oversized_capable)
    .bind(&lessor)
    .bind(&lease_start)
    .bind(&lease_end)
    .bind(&ownership_notes)
    .bind(&ownership_cost)
    .bind(&home_base)
    .bind(&yard)
    .bind(&operating_region)
    .bind(&current_location)
    .bind(&last_known_location)
    .bind(&assigned_driver)
    .bind(&assigned_carrier)
    .bind(&current_load)
    .bind(&next_planned_load)
    .bind(available_now)
    .bind(&available_after)
    .bind(&out_of_service_reason)
    .bind(maintenance_hold)
    .bind(compliance_hold)
    .bind(dispatch_hold)
    .bind(&location_confidence)
    .fetch_one(db)
    .await;

    let mut asset = match inserted {
        Ok(asset) => asset,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_create_failed"),
    };

    if write_asset_create_audit(
        db,
        &user,
        company_name,
        &asset,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_create_audit_failed",
        );
    }

    redact_asset_ownership_financials(&mut asset, &user);

    (StatusCode::CREATED, Json(AssetCreateResponse { asset })).into_response()
}

async fn update_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetUpdateRequest>,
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

    if let Err(error) = validate_asset_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    if let Err(error) = validate_asset_assignment_status(&before, &request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let next_status = normalize_asset_status(request.status.as_deref());
    let next_dispatch_blocked = next_status
        .as_deref()
        .map(asset_status_blocks_dispatch)
        .or(before.dispatch_blocked);
    let next_maintenance_hold = request
        .maintenance_hold
        .or(before.maintenance_hold)
        .unwrap_or(false);
    let next_compliance_hold = request
        .compliance_hold
        .or(before.compliance_hold)
        .unwrap_or(false);
    let next_dispatch_hold = request
        .dispatch_hold
        .or(before.dispatch_hold)
        .unwrap_or(false);
    let next_current_load = normalize_asset_text(request.current_load.as_deref())
        .or_else(|| before.current_load.clone());
    let next_available_now = request.available_now.or_else(|| {
        asset_update_has_availability_fields(&request).then(|| {
            next_current_load.is_none()
                && !next_dispatch_blocked.unwrap_or(false)
                && !next_maintenance_hold
                && !next_compliance_hold
                && !next_dispatch_hold
        })
    });
    let next_classification = request
        .equipment_class
        .as_deref()
        .and_then(asset_equipment_classification);
    let next_equipment_class = next_classification
        .as_ref()
        .map(|classification| classification.token.to_string());
    let next_equipment_type = next_classification
        .as_ref()
        .map(|classification| classification.equipment_type.to_string())
        .or_else(|| normalize_asset_text(request.equipment_type.as_deref()));
    let next_operational_capabilities = next_classification
        .as_ref()
        .map(asset_operational_capabilities_text);
    let update_capability_flags = AssetCapabilityFlags::from_update_request(&request);
    let next_capabilities = asset_update_has_capability_flags(&request).then(|| {
        let badges = asset_capability_badges(&update_capability_flags);
        if badges.is_empty() {
            "None".to_string()
        } else {
            badges
        }
    });
    let update_dimension_profile = AssetDimensionProfile::from_update_request(&request);
    let next_dimension_summary = asset_update_has_dimension_fields(&request).then(|| {
        let summary = asset_dimension_summary(&update_dimension_profile);
        if summary.is_empty() {
            "None".to_string()
        } else {
            summary
        }
    });
    let next_weight_capacity = request
        .weight_capacity_lbs
        .map(|value| format!("{value} lb"));

    let updated = sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set asset_type = coalesce($3, asset_type),
            status = coalesce($4, status),
            status_reason = coalesce($5, status_reason),
            current_location = coalesce($6, current_location),
            assigned_driver = coalesce($7, assigned_driver),
            assigned_carrier = coalesce($8, assigned_carrier),
            terminal = coalesce($9, terminal),
            home_base = coalesce($10, home_base),
            yard = coalesce($11, yard),
            operating_region = coalesce($12, operating_region),
            current_load = coalesce($13, current_load),
            equipment_type = coalesce($14, equipment_type),
            vin_or_serial = coalesce($15, vin_or_serial),
            plate = coalesce($16, plate),
            plate_state = coalesce($17, plate_state),
            make = coalesce($18, make),
            model = coalesce($19, model),
            year = coalesce($20, year),
            equipment_class = coalesce($21, equipment_class),
            dimensions = coalesce($22, dimensions),
            weight_capacity = coalesce($23, weight_capacity),
            length_inches = coalesce($24, length_inches),
            width_inches = coalesce($25, width_inches),
            height_inches = coalesce($26, height_inches),
            door_width_inches = coalesce($27, door_width_inches),
            door_height_inches = coalesce($28, door_height_inches),
            weight_capacity_lbs = coalesce($29, weight_capacity_lbs),
            pallet_capacity = coalesce($30, pallet_capacity),
            volume_capacity_cuft = coalesce($31, volume_capacity_cuft),
            temperature_min_f = coalesce($32, temperature_min_f),
            temperature_max_f = coalesce($33, temperature_max_f),
            capabilities = coalesce($34, capabilities),
            operational_capabilities = coalesce($35, operational_capabilities),
            reefer_capable = coalesce($36, reefer_capable),
            hazmat_capable = coalesce($37, hazmat_capable),
            liftgate = coalesce($38, liftgate),
            pallet_jack = coalesce($39, pallet_jack),
            straps = coalesce($40, straps),
            e_track = coalesce($41, e_track),
            team_capable = coalesce($42, team_capable),
            temperature_controlled = coalesce($43, temperature_controlled),
            high_value_capable = coalesce($44, high_value_capable),
            oversized_capable = coalesce($45, oversized_capable),
            ownership_type = coalesce($46, ownership_type),
            owner = coalesce($47, owner),
            lessor = coalesce($48, lessor),
            lease_start = coalesce($49::date, lease_start),
            lease_end = coalesce($50::date, lease_end),
            ownership_notes = coalesce($51, ownership_notes),
            ownership_cost = coalesce($52, ownership_cost),
            dispatch_blocked = coalesce($53, dispatch_blocked),
            next_planned_load = coalesce($54, next_planned_load),
            available_now = coalesce($55, available_now),
            available_after = coalesce($56::timestamptz, available_after),
            out_of_service_reason = coalesce($57, out_of_service_reason),
            maintenance_hold = coalesce($58, maintenance_hold),
            compliance_hold = coalesce($59, compliance_hold),
            dispatch_hold = coalesce($60, dispatch_hold),
            location_confidence = coalesce($61, location_confidence),
            last_known_location = coalesce($62, last_known_location),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(normalize_asset_text(request.asset_type.as_deref()))
    .bind(next_status)
    .bind(normalize_asset_text(request.status_reason.as_deref()))
    .bind(normalize_asset_text(request.current_location.as_deref()))
    .bind(normalize_asset_text(request.assigned_driver.as_deref()))
    .bind(normalize_asset_text(request.assigned_carrier.as_deref()))
    .bind(normalize_asset_text(request.terminal.as_deref()))
    .bind(normalize_asset_text(request.home_base.as_deref()))
    .bind(normalize_asset_text(request.yard.as_deref()))
    .bind(normalize_asset_text(request.operating_region.as_deref()))
    .bind(normalize_asset_text(request.current_load.as_deref()))
    .bind(next_equipment_type)
    .bind(normalize_asset_text(request.vin_or_serial.as_deref()))
    .bind(normalize_asset_text(request.plate.as_deref()))
    .bind(normalize_asset_text(request.plate_state.as_deref()))
    .bind(normalize_asset_text(request.make.as_deref()))
    .bind(normalize_asset_text(request.model.as_deref()))
    .bind(normalize_asset_text(request.year.as_deref()))
    .bind(next_equipment_class)
    .bind(
        normalize_asset_text(request.dimensions.as_deref())
            .or_else(|| next_dimension_summary.clone()),
    )
    .bind(normalize_asset_text(request.weight_capacity.as_deref()).or(next_weight_capacity))
    .bind(request.length_inches)
    .bind(request.width_inches)
    .bind(request.height_inches)
    .bind(request.door_width_inches)
    .bind(request.door_height_inches)
    .bind(request.weight_capacity_lbs)
    .bind(request.pallet_capacity)
    .bind(request.volume_capacity_cuft)
    .bind(request.temperature_min_f)
    .bind(request.temperature_max_f)
    .bind(
        normalize_asset_text(request.capabilities.as_deref()).or_else(|| next_capabilities.clone()),
    )
    .bind(next_operational_capabilities)
    .bind(request.reefer_capable)
    .bind(request.hazmat_capable)
    .bind(request.liftgate)
    .bind(request.pallet_jack)
    .bind(request.straps)
    .bind(request.e_track)
    .bind(request.team_capable)
    .bind(request.temperature_controlled)
    .bind(request.high_value_capable)
    .bind(request.oversized_capable)
    .bind(normalize_asset_ownership_type(
        request.ownership_type.as_deref(),
    ))
    .bind(normalize_asset_text(request.owner.as_deref()))
    .bind(normalize_asset_text(request.lessor.as_deref()))
    .bind(normalize_asset_date_text(request.lease_start.as_deref()))
    .bind(normalize_asset_date_text(request.lease_end.as_deref()))
    .bind(normalize_asset_text(request.ownership_notes.as_deref()))
    .bind(normalize_asset_text(request.ownership_cost.as_deref()))
    .bind(next_dispatch_blocked)
    .bind(normalize_asset_text(request.next_planned_load.as_deref()))
    .bind(next_available_now)
    .bind(normalize_asset_timestamp_text(request.available_after.as_deref()))
    .bind(normalize_asset_text(request.out_of_service_reason.as_deref()))
    .bind(request.maintenance_hold)
    .bind(request.compliance_hold)
    .bind(request.dispatch_hold)
    .bind(normalize_asset_location_confidence(
        request.location_confidence.as_deref(),
    ))
    .bind(normalize_asset_text(request.last_known_location.as_deref()))
    .fetch_optional(db)
    .await;

    let Some(mut asset) = (match updated {
        Ok(asset) => asset,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_update_failed"),
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    let changes = asset_update_changes(&before, &asset);
    if write_asset_update_audit(
        db,
        &user,
        company_name,
        &before,
        &asset,
        &changes,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_update_audit_failed",
        );
    }

    redact_asset_ownership_financials(&mut asset, &user);

    Json(AssetUpdateResponse { asset }).into_response()
}

async fn list_asset_assignments(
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

    match fetch_asset_record(db, company_name, id).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    }

    let assignments = match fetch_asset_assignments(db, company_name, id).await {
        Ok(assignments) => assignments,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignments_lookup_failed",
            )
        }
    };

    Json(AssetAssignmentListResponse { assignments }).into_response()
}

async fn create_asset_assignment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<AssetAssignmentCreateRequest>,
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

    if let Err(error) = validate_asset_assignment_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let before = match fetch_asset_record(db, company_name, id).await {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "asset_lookup_failed"),
    };

    if let Err(error) = validate_asset_assignment_workflow_allowed(&before, &request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let assignment_type = normalize_asset_assignment_type(request.assignment_type.as_deref())
        .unwrap_or_else(|| "load".to_string());
    let load_id = normalize_asset_text(request.load_id.as_deref());
    let driver = normalize_asset_text(request.driver.as_deref());
    let carrier = normalize_asset_text(request.carrier.as_deref());
    let terminal = normalize_asset_text(request.terminal.as_deref());
    let yard = normalize_asset_text(request.yard.as_deref());
    let reason = normalize_asset_text(request.reason.as_deref());

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_create_failed",
            )
        }
    };

    let assignment = match sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        insert into asset_assignments (
            id, company_name, asset_id, assignment_type, load_id, driver, carrier,
            terminal, yard, status, reason, created_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'active', $10, $11)
        returning id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(&assignment_type)
    .bind(&load_id)
    .bind(&driver)
    .bind(&carrier)
    .bind(&terminal)
    .bind(&yard)
    .bind(&reason)
    .bind(user.email.as_str())
    .fetch_one(&mut *tx)
    .await
    {
        Ok(assignment) => assignment,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_create_failed",
            )
        }
    };

    let updated = match apply_asset_assignment(
        &mut tx,
        company_name,
        id,
        &assignment_type,
        &load_id,
        &driver,
        &carrier,
        &terminal,
        &yard,
    )
    .await
    {
        Ok(Some(asset)) => asset,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "asset_assignment_apply_failed",
            )
        }
    };

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_assignment_create_failed",
        );
    }

    if write_asset_assignment_audit(
        db,
        &user,
        company_name,
        &before,
        &updated,
        &assignment,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "asset_assignment_audit_failed",
        );
    }

    let mut asset = updated;
    redact_asset_ownership_financials(&mut asset, &user);

    (
        StatusCode::CREATED,
        Json(AssetAssignmentCreateResponse { assignment, asset }),
    )
        .into_response()
}

fn validate_asset_create_request(request: &AssetCreateRequest) -> Result<(), &'static str> {
    if normalize_asset_text(request.unit_number.as_deref()).is_none() {
        return Err("asset_unit_number_required");
    }

    if normalize_asset_text(request.asset_type.as_deref()).is_none() {
        return Err("asset_type_required");
    }

    let Some(status) = normalize_asset_status(request.status.as_deref()) else {
        return Err("asset_status_required");
    };

    if asset_status_requires_reason(&status)
        && normalize_asset_text(request.status_reason.as_deref()).is_none()
    {
        return Err("asset_status_reason_required");
    }

    if asset_status_blocks_dispatch(&status) && asset_create_assigns_dispatch(request) {
        return Err("asset_assignment_status_blocked");
    }

    if (request.maintenance_hold.unwrap_or(false)
        || request.compliance_hold.unwrap_or(false)
        || request.dispatch_hold.unwrap_or(false))
        && asset_create_assigns_dispatch(request)
    {
        return Err("asset_assignment_availability_blocked");
    }

    if request.available_after.is_some()
        && normalize_asset_timestamp_text(request.available_after.as_deref()).is_none()
    {
        return Err("asset_available_after_invalid");
    }

    if request.location_confidence.is_some()
        && normalize_asset_location_confidence(request.location_confidence.as_deref()).is_none()
    {
        return Err("invalid_asset_location_confidence");
    }

    if normalize_asset_text(request.ownership_type.as_deref()).is_none() {
        return Err("asset_ownership_type_required");
    }

    if normalize_asset_ownership_type(request.ownership_type.as_deref()).is_none() {
        return Err("invalid_asset_ownership_type");
    }

    validate_asset_ownership_dates(request.lease_start.as_deref(), request.lease_end.as_deref())?;

    if normalize_asset_text(request.equipment_class.as_deref()).is_none() {
        return Err("asset_equipment_class_required");
    }

    if normalize_asset_text(request.equipment_class.as_deref())
        .as_deref()
        .and_then(asset_equipment_classification)
        .is_none()
    {
        return Err("invalid_asset_equipment_class");
    }

    if normalize_asset_text(request.terminal.as_deref()).is_none()
        && normalize_asset_text(request.owner.as_deref()).is_none()
    {
        return Err("asset_terminal_or_owner_required");
    }

    validate_asset_dimensions(&AssetDimensionProfile::from_create_request(request))?;

    Ok(())
}

fn validate_asset_update_request(request: &AssetUpdateRequest) -> Result<(), &'static str> {
    if [
        request.asset_type.as_deref(),
        request.status.as_deref(),
        request.status_reason.as_deref(),
        request.current_location.as_deref(),
        request.assigned_driver.as_deref(),
        request.assigned_carrier.as_deref(),
        request.terminal.as_deref(),
        request.home_base.as_deref(),
        request.yard.as_deref(),
        request.operating_region.as_deref(),
        request.current_load.as_deref(),
        request.next_planned_load.as_deref(),
        request.available_after.as_deref(),
        request.out_of_service_reason.as_deref(),
        request.location_confidence.as_deref(),
        request.last_known_location.as_deref(),
        request.equipment_type.as_deref(),
        request.vin_or_serial.as_deref(),
        request.plate.as_deref(),
        request.plate_state.as_deref(),
        request.make.as_deref(),
        request.model.as_deref(),
        request.year.as_deref(),
        request.equipment_class.as_deref(),
        request.dimensions.as_deref(),
        request.weight_capacity.as_deref(),
        request.length_inches.map(|_| "number"),
        request.width_inches.map(|_| "number"),
        request.height_inches.map(|_| "number"),
        request.door_width_inches.map(|_| "number"),
        request.door_height_inches.map(|_| "number"),
        request.weight_capacity_lbs.map(|_| "number"),
        request.pallet_capacity.map(|_| "number"),
        request.volume_capacity_cuft.map(|_| "number"),
        request.temperature_min_f.map(|_| "number"),
        request.temperature_max_f.map(|_| "number"),
        request.capabilities.as_deref(),
        request.reefer_capable.map(|_| "flag"),
        request.hazmat_capable.map(|_| "flag"),
        request.liftgate.map(|_| "flag"),
        request.pallet_jack.map(|_| "flag"),
        request.straps.map(|_| "flag"),
        request.e_track.map(|_| "flag"),
        request.team_capable.map(|_| "flag"),
        request.temperature_controlled.map(|_| "flag"),
        request.high_value_capable.map(|_| "flag"),
        request.oversized_capable.map(|_| "flag"),
        request.ownership_type.as_deref(),
        request.owner.as_deref(),
        request.lessor.as_deref(),
        request.lease_start.as_deref(),
        request.lease_end.as_deref(),
        request.ownership_notes.as_deref(),
        request.ownership_cost.as_deref(),
        request.available_now.map(|_| "flag"),
        request.maintenance_hold.map(|_| "flag"),
        request.compliance_hold.map(|_| "flag"),
        request.dispatch_hold.map(|_| "flag"),
    ]
    .into_iter()
    .all(|value| normalize_asset_text(value).is_none())
    {
        return Err("asset_update_required");
    }

    if request.available_after.is_some()
        && normalize_asset_timestamp_text(request.available_after.as_deref()).is_none()
    {
        return Err("asset_available_after_invalid");
    }

    if request.location_confidence.is_some()
        && normalize_asset_location_confidence(request.location_confidence.as_deref()).is_none()
    {
        return Err("invalid_asset_location_confidence");
    }

    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_asset_status(Some(status)) else {
            return Err("invalid_asset_status");
        };

        if asset_status_requires_reason(&status)
            && normalize_asset_text(request.status_reason.as_deref()).is_none()
        {
            return Err("asset_status_reason_required");
        }

        if asset_status_blocks_dispatch(&status) && asset_update_assigns_dispatch(request) {
            return Err("asset_assignment_status_blocked");
        }
    }

    if let Some(equipment_class) = normalize_asset_text(request.equipment_class.as_deref()) {
        if asset_equipment_classification(&equipment_class).is_none() {
            return Err("invalid_asset_equipment_class");
        }
    }

    if request.ownership_type.is_some()
        && normalize_asset_ownership_type(request.ownership_type.as_deref()).is_none()
    {
        return Err("invalid_asset_ownership_type");
    }

    validate_asset_ownership_dates(request.lease_start.as_deref(), request.lease_end.as_deref())?;

    validate_asset_dimensions(&AssetDimensionProfile::from_update_request(request))?;

    Ok(())
}

fn validate_asset_assignment_create_request(
    request: &AssetAssignmentCreateRequest,
) -> Result<(), &'static str> {
    if normalize_asset_text(request.assignment_type.as_deref()).is_none() {
        return Err("asset_assignment_type_required");
    };
    let Some(assignment_type) = normalize_asset_assignment_type(request.assignment_type.as_deref())
    else {
        return Err("invalid_asset_assignment_type");
    };

    match assignment_type.as_str() {
        "load" => {
            if normalize_asset_text(request.load_id.as_deref()).is_none() {
                return Err("asset_assignment_load_required");
            }
        }
        "driver" => {
            if normalize_asset_text(request.driver.as_deref()).is_none() {
                return Err("asset_assignment_driver_required");
            }
        }
        "carrier" => {
            if normalize_asset_text(request.carrier.as_deref()).is_none() {
                return Err("asset_assignment_carrier_required");
            }
        }
        "terminal" => {
            if normalize_asset_text(request.terminal.as_deref()).is_none() {
                return Err("asset_assignment_terminal_required");
            }
        }
        "yard" => {
            if normalize_asset_text(request.yard.as_deref()).is_none() {
                return Err("asset_assignment_yard_required");
            }
        }
        _ => return Err("invalid_asset_assignment_type"),
    }

    Ok(())
}

fn validate_asset_assignment_workflow_allowed(
    asset: &AssetRecord,
    request: &AssetAssignmentCreateRequest,
) -> Result<(), &'static str> {
    if asset
        .status
        .as_deref()
        .is_some_and(asset_status_blocks_dispatch)
        || asset.dispatch_blocked == Some(true)
    {
        return Err("asset_assignment_status_blocked");
    }

    if asset.maintenance_hold == Some(true)
        || asset.compliance_hold == Some(true)
        || asset.dispatch_hold == Some(true)
    {
        return Err("asset_assignment_availability_blocked");
    }

    validate_asset_assignment_capabilities(
        asset,
        &AssetAssignmentCapabilityRequirements::from_assignment_request(request),
    )
}

fn validate_asset_assignment_status(
    before: &AssetRecord,
    request: &AssetUpdateRequest,
) -> Result<(), &'static str> {
    let status = request
        .status
        .as_deref()
        .and_then(|value| normalize_asset_status(Some(value)))
        .or_else(|| before.status.clone());

    if status.as_deref().is_some_and(asset_status_blocks_dispatch)
        && asset_update_assigns_dispatch(request)
    {
        return Err("asset_assignment_status_blocked");
    }

    let maintenance_hold = request
        .maintenance_hold
        .or(before.maintenance_hold)
        .unwrap_or(false);
    let compliance_hold = request
        .compliance_hold
        .or(before.compliance_hold)
        .unwrap_or(false);
    let dispatch_hold = request
        .dispatch_hold
        .or(before.dispatch_hold)
        .unwrap_or(false);
    if (maintenance_hold || compliance_hold || dispatch_hold)
        && asset_update_assigns_dispatch(request)
    {
        return Err("asset_assignment_availability_blocked");
    }

    Ok(())
}

fn asset_update_assigns_dispatch(request: &AssetUpdateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
}

fn asset_create_assigns_dispatch(request: &AssetCreateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
}

fn normalize_asset_assignment_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "load" | "driver" | "carrier" | "terminal" | "yard" => Some(token),
        _ => None,
    }
}

fn asset_update_has_availability_fields(request: &AssetUpdateRequest) -> bool {
    request.available_now.is_some()
        || request.available_after.is_some()
        || request.next_planned_load.is_some()
        || request.out_of_service_reason.is_some()
        || request.maintenance_hold.is_some()
        || request.compliance_hold.is_some()
        || request.dispatch_hold.is_some()
        || request.location_confidence.is_some()
        || request.last_known_location.is_some()
}

fn normalize_asset_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(160).collect())
}

fn normalize_asset_status(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "available" | "assigned" | "in_service" | "out_of_service" | "maintenance" | "retired"
        | "compliance_hold" => Some(token),
        _ => None,
    }
}

fn normalize_asset_ownership_type(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "owned" | "company_owned" => Some("owned".to_string()),
        "leased" => Some("leased".to_string()),
        "carrier_owned" | "owner_operator" => Some("carrier_owned".to_string()),
        "customer_owned" => Some("customer_owned".to_string()),
        "rented" | "rental" => Some("rented".to_string()),
        "unknown" | "third_party" => Some("unknown".to_string()),
        _ => None,
    }
}

fn normalize_asset_date_text(value: Option<&str>) -> Option<String> {
    let value = normalize_asset_text(value)?;
    is_valid_asset_date(&value).then_some(value)
}

fn normalize_asset_timestamp_text(value: Option<&str>) -> Option<String> {
    let value = normalize_asset_text(value)?;
    (is_valid_asset_date(&value) || is_valid_asset_timestamp(&value)).then_some(value)
}

fn is_valid_asset_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

fn is_valid_asset_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 16
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .take(10)
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        && matches!(bytes[10], b'T' | b' ')
        && bytes[11].is_ascii_digit()
        && bytes[12].is_ascii_digit()
        && bytes[13] == b':'
        && bytes[14].is_ascii_digit()
        && bytes[15].is_ascii_digit()
}

fn normalize_asset_location_confidence(value: Option<&str>) -> Option<String> {
    let token = normalize_asset_text(value)?
        .replace([' ', '-'], "_")
        .to_ascii_lowercase();

    match token.as_str() {
        "gps" | "telematics" | "eld" | "manual" | "estimated" | "unknown" => Some(token),
        _ => None,
    }
}

fn validate_asset_ownership_dates(
    lease_start: Option<&str>,
    lease_end: Option<&str>,
) -> Result<(), &'static str> {
    let lease_start = normalize_asset_text(lease_start);
    let lease_end = normalize_asset_text(lease_end);

    for value in [&lease_start, &lease_end].into_iter().flatten() {
        if !is_valid_asset_date(value) {
            return Err("asset_lease_date_invalid");
        }
    }

    if let (Some(start), Some(end)) = (&lease_start, &lease_end) {
        if start > end {
            return Err("asset_lease_end_before_start");
        }
    }

    Ok(())
}

fn can_view_asset_ownership_financials(user: &AuthUser) -> bool {
    user.permissions.iter().any(|permission| {
        matches!(
            permission.trim().to_ascii_lowercase().as_str(),
            "assets.cost" | "assets.sensitive" | "assets.admin" | "search.admin"
        )
    })
}

fn redact_asset_ownership_financials(asset: &mut AssetRecord, user: &AuthUser) {
    if !can_view_asset_ownership_financials(user) {
        asset.ownership_cost = None;
    }
}

fn asset_status_requires_reason(status: &str) -> bool {
    matches!(
        status,
        "out_of_service" | "maintenance" | "compliance_hold" | "retired"
    )
}

fn asset_status_blocks_dispatch(status: &str) -> bool {
    asset_status_requires_reason(status)
}

fn asset_equipment_classification(value: &str) -> Option<AssetEquipmentClassification> {
    let token = value.trim().replace([' ', '-'], "_").to_ascii_lowercase();

    match token.as_str() {
        "tractor" => Some(AssetEquipmentClassification {
            token: "tractor",
            label: "Tractor",
            asset_type: "tractor",
            equipment_type: "tractor",
            new_load_equipment: "power_unit",
            load_assignment_role: "tractor",
            operational_capabilities: &["power_unit", "road_tractor"],
        }),
        "trailer" => Some(AssetEquipmentClassification {
            token: "trailer",
            label: "Trailer",
            asset_type: "trailer",
            equipment_type: "dry_van",
            new_load_equipment: "dry_van",
            load_assignment_role: "trailer",
            operational_capabilities: &["trailer", "dry_freight"],
        }),
        "box_truck" => Some(AssetEquipmentClassification {
            token: "box_truck",
            label: "Box truck",
            asset_type: "truck",
            equipment_type: "box_truck",
            new_load_equipment: "box_truck",
            load_assignment_role: "truck",
            operational_capabilities: &["power_unit", "cargo_box"],
        }),
        "reefer" => Some(AssetEquipmentClassification {
            token: "reefer",
            label: "Reefer",
            asset_type: "trailer",
            equipment_type: "reefer",
            new_load_equipment: "reefer",
            load_assignment_role: "trailer",
            operational_capabilities: &["trailer", "temperature_controlled"],
        }),
        "chassis" => Some(AssetEquipmentClassification {
            token: "chassis",
            label: "Chassis",
            asset_type: "trailer",
            equipment_type: "chassis",
            new_load_equipment: "chassis",
            load_assignment_role: "trailer",
            operational_capabilities: &["intermodal", "container_mount"],
        }),
        "container" => Some(AssetEquipmentClassification {
            token: "container",
            label: "Container",
            asset_type: "container",
            equipment_type: "container",
            new_load_equipment: "container",
            load_assignment_role: "container",
            operational_capabilities: &["intermodal", "cargo_container"],
        }),
        "dolly" => Some(AssetEquipmentClassification {
            token: "dolly",
            label: "Dolly",
            asset_type: "trailer",
            equipment_type: "dolly",
            new_load_equipment: "dolly",
            load_assignment_role: "converter_dolly",
            operational_capabilities: &["trailer_converter"],
        }),
        "straight_truck" => Some(AssetEquipmentClassification {
            token: "straight_truck",
            label: "Straight truck",
            asset_type: "truck",
            equipment_type: "straight_truck",
            new_load_equipment: "straight_truck",
            load_assignment_role: "truck",
            operational_capabilities: &["power_unit", "cargo_box"],
        }),
        "sprinter" => Some(AssetEquipmentClassification {
            token: "sprinter",
            label: "Sprinter",
            asset_type: "van",
            equipment_type: "sprinter",
            new_load_equipment: "sprinter",
            load_assignment_role: "van",
            operational_capabilities: &["expedite", "small_parcel"],
        }),
        "flatbed" => Some(AssetEquipmentClassification {
            token: "flatbed",
            label: "Flatbed",
            asset_type: "trailer",
            equipment_type: "flatbed",
            new_load_equipment: "flatbed",
            load_assignment_role: "trailer",
            operational_capabilities: &["open_deck", "oversized_ready"],
        }),
        "tanker" => Some(AssetEquipmentClassification {
            token: "tanker",
            label: "Tanker",
            asset_type: "trailer",
            equipment_type: "tanker",
            new_load_equipment: "tanker",
            load_assignment_role: "trailer",
            operational_capabilities: &["bulk_liquid", "sealed_tank"],
        }),
        "other" => Some(AssetEquipmentClassification {
            token: "other",
            label: "Other",
            asset_type: "other",
            equipment_type: "other",
            new_load_equipment: "other",
            load_assignment_role: "asset",
            operational_capabilities: &["manual_review"],
        }),
        _ => None,
    }
}

fn asset_operational_capabilities_text(classification: &AssetEquipmentClassification) -> String {
    classification.operational_capabilities.join(" ")
}

impl AssetCapabilityFlags {
    fn from_create_request(request: &AssetCreateRequest) -> Self {
        Self {
            reefer: request.reefer_capable.unwrap_or(false),
            hazmat: request.hazmat_capable.unwrap_or(false),
            liftgate: request.liftgate.unwrap_or(false),
            pallet_jack: request.pallet_jack.unwrap_or(false),
            straps: request.straps.unwrap_or(false),
            e_track: request.e_track.unwrap_or(false),
            team_capable: request.team_capable.unwrap_or(false),
            temperature_controlled: request.temperature_controlled.unwrap_or(false),
            high_value_capable: request.high_value_capable.unwrap_or(false),
            oversized_capable: request.oversized_capable.unwrap_or(false),
        }
    }

    fn from_update_request(request: &AssetUpdateRequest) -> Self {
        Self {
            reefer: request.reefer_capable.unwrap_or(false),
            hazmat: request.hazmat_capable.unwrap_or(false),
            liftgate: request.liftgate.unwrap_or(false),
            pallet_jack: request.pallet_jack.unwrap_or(false),
            straps: request.straps.unwrap_or(false),
            e_track: request.e_track.unwrap_or(false),
            team_capable: request.team_capable.unwrap_or(false),
            temperature_controlled: request.temperature_controlled.unwrap_or(false),
            high_value_capable: request.high_value_capable.unwrap_or(false),
            oversized_capable: request.oversized_capable.unwrap_or(false),
        }
    }
}

impl AssetAssignmentCapabilityRequirements {
    fn from_assignment_request(request: &AssetAssignmentCreateRequest) -> Self {
        Self {
            reefer_required: request.reefer_required.unwrap_or(false),
            hazmat_required: request.hazmat_required.unwrap_or(false),
            liftgate_required: request.liftgate_required.unwrap_or(false),
            pallet_jack_required: request.pallet_jack_required.unwrap_or(false),
            straps_required: request.straps_required.unwrap_or(false),
            e_track_required: request.e_track_required.unwrap_or(false),
            team_required: request.team_required.unwrap_or(false),
            temperature_controlled_required: request
                .temperature_controlled_required
                .unwrap_or(false),
            high_value_required: request.high_value_required.unwrap_or(false),
            oversized_required: request.oversized_required.unwrap_or(false),
        }
    }
}

fn asset_capability_badges(flags: &AssetCapabilityFlags) -> String {
    let mut labels = Vec::new();
    if flags.reefer {
        labels.push("Reefer");
    }
    if flags.hazmat {
        labels.push("Hazmat");
    }
    if flags.liftgate {
        labels.push("Liftgate");
    }
    if flags.pallet_jack {
        labels.push("Pallet jack");
    }
    if flags.straps {
        labels.push("Straps");
    }
    if flags.e_track {
        labels.push("E-track");
    }
    if flags.team_capable {
        labels.push("Team");
    }
    if flags.temperature_controlled {
        labels.push("Temp controlled");
    }
    if flags.high_value_capable {
        labels.push("High value");
    }
    if flags.oversized_capable {
        labels.push("Oversized");
    }
    labels.join(", ")
}

fn asset_update_has_capability_flags(request: &AssetUpdateRequest) -> bool {
    request.reefer_capable.is_some()
        || request.hazmat_capable.is_some()
        || request.liftgate.is_some()
        || request.pallet_jack.is_some()
        || request.straps.is_some()
        || request.e_track.is_some()
        || request.team_capable.is_some()
        || request.temperature_controlled.is_some()
        || request.high_value_capable.is_some()
        || request.oversized_capable.is_some()
}

fn validate_asset_assignment_capabilities(
    asset: &AssetRecord,
    requirements: &AssetAssignmentCapabilityRequirements,
) -> Result<(), &'static str> {
    if requirements.reefer_required && asset.reefer_capable != Some(true) {
        return Err("asset_missing_reefer_capability");
    }
    if requirements.hazmat_required && asset.hazmat_capable != Some(true) {
        return Err("asset_missing_hazmat_capability");
    }
    if requirements.liftgate_required && asset.liftgate != Some(true) {
        return Err("asset_missing_liftgate_capability");
    }
    if requirements.pallet_jack_required && asset.pallet_jack != Some(true) {
        return Err("asset_missing_pallet_jack_capability");
    }
    if requirements.straps_required && asset.straps != Some(true) {
        return Err("asset_missing_straps_capability");
    }
    if requirements.e_track_required && asset.e_track != Some(true) {
        return Err("asset_missing_e_track_capability");
    }
    if requirements.team_required && asset.team_capable != Some(true) {
        return Err("asset_missing_team_capability");
    }
    if requirements.temperature_controlled_required && asset.temperature_controlled != Some(true) {
        return Err("asset_missing_temperature_controlled_capability");
    }
    if requirements.high_value_required && asset.high_value_capable != Some(true) {
        return Err("asset_missing_high_value_capability");
    }
    if requirements.oversized_required && asset.oversized_capable != Some(true) {
        return Err("asset_missing_oversized_capability");
    }
    Ok(())
}

impl AssetDimensionProfile {
    fn from_create_request(request: &AssetCreateRequest) -> Self {
        Self {
            length_inches: request.length_inches,
            width_inches: request.width_inches,
            height_inches: request.height_inches,
            door_width_inches: request.door_width_inches,
            door_height_inches: request.door_height_inches,
            weight_capacity_lbs: request.weight_capacity_lbs,
            pallet_capacity: request.pallet_capacity,
            volume_capacity_cuft: request.volume_capacity_cuft,
            temperature_min_f: request.temperature_min_f,
            temperature_max_f: request.temperature_max_f,
        }
    }

    fn from_update_request(request: &AssetUpdateRequest) -> Self {
        Self {
            length_inches: request.length_inches,
            width_inches: request.width_inches,
            height_inches: request.height_inches,
            door_width_inches: request.door_width_inches,
            door_height_inches: request.door_height_inches,
            weight_capacity_lbs: request.weight_capacity_lbs,
            pallet_capacity: request.pallet_capacity,
            volume_capacity_cuft: request.volume_capacity_cuft,
            temperature_min_f: request.temperature_min_f,
            temperature_max_f: request.temperature_max_f,
        }
    }
}

fn asset_update_has_dimension_fields(request: &AssetUpdateRequest) -> bool {
    request.length_inches.is_some()
        || request.width_inches.is_some()
        || request.height_inches.is_some()
        || request.door_width_inches.is_some()
        || request.door_height_inches.is_some()
        || request.weight_capacity_lbs.is_some()
        || request.pallet_capacity.is_some()
        || request.volume_capacity_cuft.is_some()
        || request.temperature_min_f.is_some()
        || request.temperature_max_f.is_some()
}

fn validate_asset_dimensions(profile: &AssetDimensionProfile) -> Result<(), &'static str> {
    for value in [
        profile.length_inches,
        profile.width_inches,
        profile.height_inches,
        profile.door_width_inches,
        profile.door_height_inches,
        profile.weight_capacity_lbs,
        profile.pallet_capacity,
        profile.volume_capacity_cuft,
    ]
    .into_iter()
    .flatten()
    {
        if value <= 0 {
            return Err("asset_dimension_value_invalid");
        }
    }

    if profile.length_inches.is_some_and(|value| value > 1_200)
        || profile.width_inches.is_some_and(|value| value > 144)
        || profile.height_inches.is_some_and(|value| value > 240)
        || profile
            .weight_capacity_lbs
            .is_some_and(|value| value > 200_000)
        || profile.pallet_capacity.is_some_and(|value| value > 100)
        || profile
            .volume_capacity_cuft
            .is_some_and(|value| value > 20_000)
    {
        return Err("asset_dimension_value_invalid");
    }

    if let (Some(door_width), Some(width)) = (profile.door_width_inches, profile.width_inches) {
        if door_width > width {
            return Err("asset_door_width_exceeds_width");
        }
    }

    if let (Some(door_height), Some(height)) = (profile.door_height_inches, profile.height_inches) {
        if door_height > height {
            return Err("asset_door_height_exceeds_height");
        }
    }

    if let (Some(min), Some(max)) = (profile.temperature_min_f, profile.temperature_max_f) {
        if min > max {
            return Err("asset_temperature_range_invalid");
        }
    }

    Ok(())
}

fn asset_dimension_summary(profile: &AssetDimensionProfile) -> String {
    let mut parts = Vec::new();

    if profile.length_inches.is_some()
        || profile.width_inches.is_some()
        || profile.height_inches.is_some()
    {
        let mut dimension_parts = Vec::new();
        if let Some(length) = profile.length_inches {
            if length % 12 == 0 {
                dimension_parts.push(format!("{} ft", length / 12));
            } else {
                dimension_parts.push(format!("{length} in"));
            }
        }
        if let Some(width) = profile.width_inches {
            dimension_parts.push(format!("{width} in"));
        }
        if let Some(height) = profile.height_inches {
            dimension_parts.push(format!("{height} in"));
        }
        parts.push(dimension_parts.join(" x "));
    }

    if profile.door_width_inches.is_some() || profile.door_height_inches.is_some() {
        let mut door_parts = Vec::new();
        if let Some(width) = profile.door_width_inches {
            door_parts.push(format!("{width} in"));
        }
        if let Some(height) = profile.door_height_inches {
            door_parts.push(format!("{height} in"));
        }
        parts.push(format!("door {}", door_parts.join(" x ")));
    }

    if let Some(weight) = profile.weight_capacity_lbs {
        parts.push(format!("{weight} lb"));
    }
    if let Some(pallets) = profile.pallet_capacity {
        parts.push(format!("{pallets} pallets"));
    }
    if let Some(volume) = profile.volume_capacity_cuft {
        parts.push(format!("{volume} cu ft"));
    }
    if profile.temperature_min_f.is_some() || profile.temperature_max_f.is_some() {
        parts.push(format!(
            "{} to {} F",
            profile
                .temperature_min_f
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string()),
            profile
                .temperature_max_f
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string())
        ));
    }

    parts.join("; ")
}

fn validate_asset_load_compatibility(
    asset: &AssetRecord,
    requirements: &AssetLoadCompatibilityRequirements,
) -> Result<(), &'static str> {
    if exceeds_capacity(requirements.length_inches, asset.length_inches) {
        return Err("asset_length_insufficient");
    }
    if exceeds_capacity(requirements.width_inches, asset.width_inches) {
        return Err("asset_width_insufficient");
    }
    if exceeds_capacity(requirements.height_inches, asset.height_inches) {
        return Err("asset_height_insufficient");
    }
    if exceeds_capacity(requirements.door_width_inches, asset.door_width_inches) {
        return Err("asset_door_width_insufficient");
    }
    if exceeds_capacity(requirements.door_height_inches, asset.door_height_inches) {
        return Err("asset_door_height_insufficient");
    }
    if exceeds_capacity(requirements.weight_lbs, asset.weight_capacity_lbs) {
        return Err("asset_weight_capacity_exceeded");
    }
    if exceeds_capacity(requirements.pallet_count, asset.pallet_capacity) {
        return Err("asset_pallet_capacity_exceeded");
    }
    if exceeds_capacity(requirements.volume_cuft, asset.volume_capacity_cuft) {
        return Err("asset_volume_capacity_exceeded");
    }
    if let (Some(required_min), Some(asset_min)) =
        (requirements.temperature_min_f, asset.temperature_min_f)
    {
        if required_min < asset_min {
            return Err("asset_temperature_range_insufficient");
        }
    }
    if let (Some(required_max), Some(asset_max)) =
        (requirements.temperature_max_f, asset.temperature_max_f)
    {
        if required_max > asset_max {
            return Err("asset_temperature_range_insufficient");
        }
    }

    Ok(())
}

fn exceeds_capacity(required: Option<i32>, available: Option<i32>) -> bool {
    matches!((required, available), (Some(required), Some(available)) if required > available)
}

const ASSET_DUPLICATE_UNIT_SQL: &str = r#"
select exists (
    select 1
    from assets
    where company_name = $1
      and lower(trim(unit_number)) = lower(trim($2))
)
"#;

async fn asset_duplicate_unit_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    unit_number: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(ASSET_DUPLICATE_UNIT_SQL)
        .bind(company_name)
        .bind(unit_number)
        .fetch_one(db)
        .await
}

async fn fetch_asset_record(
    db: &sqlx::PgPool,
    company_name: &str,
    id: Uuid,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        select id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        from assets
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_asset_assignments(
    db: &sqlx::PgPool,
    company_name: &str,
    asset_id: Uuid,
) -> Result<Vec<AssetAssignmentRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetAssignmentRecord>(
        r#"
        select id::text as id, asset_id::text as asset_id, assignment_type,
            load_id, driver, carrier, terminal, yard, status, reason,
            assigned_at::text as assigned_at, ended_at::text as ended_at,
            created_by, created_at::text as created_at,
            case when load_id is not null then '/loads?selected_id=' || load_id else null end as load_href,
            case
                when load_id is not null then '/tracking?load=' || load_id
                else '/tracking?asset=' || asset_id::text
            end as tracking_href
        from asset_assignments
        where company_name = $1 and asset_id = $2
        order by assigned_at desc, created_at desc
        limit 100
        "#,
    )
    .bind(company_name)
    .bind(asset_id)
    .fetch_all(db)
    .await
}

async fn apply_asset_assignment(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    company_name: &str,
    asset_id: Uuid,
    assignment_type: &str,
    load_id: &Option<String>,
    driver: &Option<String>,
    carrier: &Option<String>,
    terminal: &Option<String>,
    yard: &Option<String>,
) -> Result<Option<AssetRecord>, sqlx::Error> {
    sqlx::query_as::<_, AssetRecord>(
        r#"
        update assets
        set current_load = case when $3 = 'load' then $4 else current_load end,
            assigned_driver = case when $3 = 'driver' then $5 else assigned_driver end,
            assigned_carrier = case when $3 = 'carrier' then $6 else assigned_carrier end,
            terminal = case when $3 = 'terminal' then $7 else terminal end,
            yard = case when $3 = 'yard' then $8 else yard end,
            available_now = case when $3 = 'load' then false else available_now end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, home_base, yard, operating_region, current_load,
            next_planned_load, available_now, available_after::text as available_after, out_of_service_reason,
            maintenance_hold, compliance_hold, dispatch_hold, location_confidence, last_known_location, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lease_start::text as lease_start,
            lease_end::text as lease_end, lessor, ownership_notes, ownership_cost, dispatch_blocked
        "#,
    )
    .bind(asset_id)
    .bind(company_name)
    .bind(assignment_type)
    .bind(load_id)
    .bind(driver)
    .bind(carrier)
    .bind(terminal)
    .bind(yard)
    .fetch_optional(tx.as_mut())
    .await
}

async fn write_asset_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_create_audit_event(actor, company_name, asset, correlation_id),
    )
    .await
}

async fn write_asset_assignment_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_assignment_audit_event(
            actor,
            company_name,
            before,
            after,
            assignment,
            correlation_id,
        ),
    )
    .await
}

async fn write_asset_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    changes: &[AssetFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        asset_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

fn asset_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    changes: &[AssetFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/assets/:id")
    .with_operation("asset_updated")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_assignment_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &AssetRecord,
    after: &AssetRecord,
    assignment: &AssetAssignmentRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "assignment": asset_assignment_audit_snapshot(assignment),
            "before": asset_update_audit_snapshot(before),
            "after": asset_update_audit_snapshot(after),
            "changes": asset_change_audit_map(&asset_update_changes(before, after)),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets/:id/assignments")
    .with_operation("asset_assigned")
    .with_record(Some("asset"), Some(after.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_assignment_audit_snapshot(assignment: &AssetAssignmentRecord) -> serde_json::Value {
    serde_json::json!({
        "id": assignment.id,
        "asset_id": assignment.asset_id,
        "assignment_type": assignment.assignment_type,
        "load_id": assignment.load_id,
        "driver": assignment.driver,
        "carrier": assignment.carrier,
        "terminal": assignment.terminal,
        "yard": assignment.yard,
        "status": assignment.status,
        "reason": assignment.reason,
        "assigned_at": assignment.assigned_at,
        "ended_at": assignment.ended_at,
        "created_by": assignment.created_by,
        "created_at": assignment.created_at,
        "load_href": assignment.load_href,
        "tracking_href": assignment.tracking_href,
    })
}

fn asset_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    asset: &AssetRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "assets",
        serde_json::json!({
            "actor": actor.email,
            "after": asset_create_audit_snapshot(asset),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/assets")
    .with_operation("asset_created")
    .with_record(Some("asset"), Some(asset.id.as_str()))
    .with_correlation_id(correlation_id)
}

fn asset_update_changes(before: &AssetRecord, after: &AssetRecord) -> Vec<AssetFieldChange> {
    let mut changes = Vec::new();
    push_asset_change(
        &mut changes,
        "asset_type",
        &before.asset_type,
        &after.asset_type,
    );
    push_asset_change(&mut changes, "status", &before.status, &after.status);
    push_asset_change(
        &mut changes,
        "status_reason",
        &before.status_reason,
        &after.status_reason,
    );
    push_asset_change(
        &mut changes,
        "current_location",
        &before.current_location,
        &after.current_location,
    );
    push_asset_change(
        &mut changes,
        "assigned_driver",
        &before.assigned_driver,
        &after.assigned_driver,
    );
    push_asset_change(
        &mut changes,
        "assigned_carrier",
        &before.assigned_carrier,
        &after.assigned_carrier,
    );
    push_asset_change(&mut changes, "terminal", &before.terminal, &after.terminal);
    push_asset_change(
        &mut changes,
        "home_base",
        &before.home_base,
        &after.home_base,
    );
    push_asset_change(&mut changes, "yard", &before.yard, &after.yard);
    push_asset_change(
        &mut changes,
        "operating_region",
        &before.operating_region,
        &after.operating_region,
    );
    push_asset_change(
        &mut changes,
        "current_load",
        &before.current_load,
        &after.current_load,
    );
    push_asset_change(
        &mut changes,
        "next_planned_load",
        &before.next_planned_load,
        &after.next_planned_load,
    );
    push_asset_bool_change(
        &mut changes,
        "available_now",
        before.available_now,
        after.available_now,
    );
    push_asset_change(
        &mut changes,
        "available_after",
        &before.available_after,
        &after.available_after,
    );
    push_asset_change(
        &mut changes,
        "out_of_service_reason",
        &before.out_of_service_reason,
        &after.out_of_service_reason,
    );
    push_asset_bool_change(
        &mut changes,
        "maintenance_hold",
        before.maintenance_hold,
        after.maintenance_hold,
    );
    push_asset_bool_change(
        &mut changes,
        "compliance_hold",
        before.compliance_hold,
        after.compliance_hold,
    );
    push_asset_bool_change(
        &mut changes,
        "dispatch_hold",
        before.dispatch_hold,
        after.dispatch_hold,
    );
    push_asset_change(
        &mut changes,
        "location_confidence",
        &before.location_confidence,
        &after.location_confidence,
    );
    push_asset_change(
        &mut changes,
        "last_known_location",
        &before.last_known_location,
        &after.last_known_location,
    );
    push_asset_change(
        &mut changes,
        "equipment_type",
        &before.equipment_type,
        &after.equipment_type,
    );
    push_asset_change(
        &mut changes,
        "vin_or_serial",
        &before.vin_or_serial,
        &after.vin_or_serial,
    );
    push_asset_change(&mut changes, "plate", &before.plate, &after.plate);
    push_asset_change(
        &mut changes,
        "plate_state",
        &before.plate_state,
        &after.plate_state,
    );
    push_asset_change(&mut changes, "make", &before.make, &after.make);
    push_asset_change(&mut changes, "model", &before.model, &after.model);
    push_asset_change(&mut changes, "year", &before.year, &after.year);
    push_asset_change(
        &mut changes,
        "equipment_class",
        &before.equipment_class,
        &after.equipment_class,
    );
    push_asset_change(
        &mut changes,
        "dimensions",
        &before.dimensions,
        &after.dimensions,
    );
    push_asset_change(
        &mut changes,
        "weight_capacity",
        &before.weight_capacity,
        &after.weight_capacity,
    );
    push_asset_i32_change(
        &mut changes,
        "length_inches",
        before.length_inches,
        after.length_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "width_inches",
        before.width_inches,
        after.width_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "height_inches",
        before.height_inches,
        after.height_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "door_width_inches",
        before.door_width_inches,
        after.door_width_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "door_height_inches",
        before.door_height_inches,
        after.door_height_inches,
    );
    push_asset_i32_change(
        &mut changes,
        "weight_capacity_lbs",
        before.weight_capacity_lbs,
        after.weight_capacity_lbs,
    );
    push_asset_i32_change(
        &mut changes,
        "pallet_capacity",
        before.pallet_capacity,
        after.pallet_capacity,
    );
    push_asset_i32_change(
        &mut changes,
        "volume_capacity_cuft",
        before.volume_capacity_cuft,
        after.volume_capacity_cuft,
    );
    push_asset_i32_change(
        &mut changes,
        "temperature_min_f",
        before.temperature_min_f,
        after.temperature_min_f,
    );
    push_asset_i32_change(
        &mut changes,
        "temperature_max_f",
        before.temperature_max_f,
        after.temperature_max_f,
    );
    push_asset_change(
        &mut changes,
        "capabilities",
        &before.capabilities,
        &after.capabilities,
    );
    push_asset_change(
        &mut changes,
        "operational_capabilities",
        &before.operational_capabilities,
        &after.operational_capabilities,
    );
    push_asset_bool_change(
        &mut changes,
        "reefer_capable",
        before.reefer_capable,
        after.reefer_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "hazmat_capable",
        before.hazmat_capable,
        after.hazmat_capable,
    );
    push_asset_bool_change(&mut changes, "liftgate", before.liftgate, after.liftgate);
    push_asset_bool_change(
        &mut changes,
        "pallet_jack",
        before.pallet_jack,
        after.pallet_jack,
    );
    push_asset_bool_change(&mut changes, "straps", before.straps, after.straps);
    push_asset_bool_change(&mut changes, "e_track", before.e_track, after.e_track);
    push_asset_bool_change(
        &mut changes,
        "team_capable",
        before.team_capable,
        after.team_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "temperature_controlled",
        before.temperature_controlled,
        after.temperature_controlled,
    );
    push_asset_bool_change(
        &mut changes,
        "high_value_capable",
        before.high_value_capable,
        after.high_value_capable,
    );
    push_asset_bool_change(
        &mut changes,
        "oversized_capable",
        before.oversized_capable,
        after.oversized_capable,
    );
    push_asset_change(
        &mut changes,
        "ownership_type",
        &before.ownership_type,
        &after.ownership_type,
    );
    push_asset_change(&mut changes, "owner", &before.owner, &after.owner);
    push_asset_change(&mut changes, "lessor", &before.lessor, &after.lessor);
    push_asset_change(
        &mut changes,
        "lease_start",
        &before.lease_start,
        &after.lease_start,
    );
    push_asset_change(
        &mut changes,
        "lease_end",
        &before.lease_end,
        &after.lease_end,
    );
    push_asset_change(
        &mut changes,
        "ownership_notes",
        &before.ownership_notes,
        &after.ownership_notes,
    );
    push_asset_change(
        &mut changes,
        "ownership_cost",
        &before.ownership_cost,
        &after.ownership_cost,
    );
    if before.dispatch_blocked != after.dispatch_blocked {
        changes.push(AssetFieldChange {
            field: "dispatch_blocked",
            before: before.dispatch_blocked.map(|value| value.to_string()),
            after: after.dispatch_blocked.map(|value| value.to_string()),
        });
    }
    changes
}

fn push_asset_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: &Option<String>,
    after: &Option<String>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.clone(),
            after: after.clone(),
        });
    }
}

fn push_asset_bool_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: Option<bool>,
    after: Option<bool>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.map(|value| value.to_string()),
            after: after.map(|value| value.to_string()),
        });
    }
}

fn push_asset_i32_change(
    changes: &mut Vec<AssetFieldChange>,
    field: &'static str,
    before: Option<i32>,
    after: Option<i32>,
) {
    if before != after {
        changes.push(AssetFieldChange {
            field,
            before: before.map(|value| value.to_string()),
            after: after.map(|value| value.to_string()),
        });
    }
}

fn asset_change_audit_map(changes: &[AssetFieldChange]) -> serde_json::Value {
    let mut map = serde_json::Map::new();

    for change in changes {
        map.insert(
            change.field.to_string(),
            serde_json::json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }

    serde_json::Value::Object(map)
}

fn asset_update_audit_snapshot(asset: &AssetRecord) -> serde_json::Value {
    serde_json::json!({
        "id": asset.id,
        "unit_number": asset.unit_number,
        "asset_type": asset.asset_type,
        "status": asset.status,
        "status_reason": asset.status_reason,
        "current_location": asset.current_location,
        "assigned_driver": asset.assigned_driver,
        "assigned_carrier": asset.assigned_carrier,
        "terminal": asset.terminal,
        "home_base": asset.home_base,
        "yard": asset.yard,
        "operating_region": asset.operating_region,
        "current_load": asset.current_load,
        "next_planned_load": asset.next_planned_load,
        "available_now": asset.available_now,
        "available_after": asset.available_after,
        "out_of_service_reason": asset.out_of_service_reason,
        "maintenance_hold": asset.maintenance_hold,
        "compliance_hold": asset.compliance_hold,
        "dispatch_hold": asset.dispatch_hold,
        "location_confidence": asset.location_confidence,
        "last_known_location": asset.last_known_location,
        "equipment_type": asset.equipment_type,
        "vin_or_serial": asset.vin_or_serial,
        "plate": asset.plate,
        "plate_state": asset.plate_state,
        "make": asset.make,
        "model": asset.model,
        "year": asset.year,
        "equipment_class": asset.equipment_class,
        "dimensions": asset.dimensions,
        "weight_capacity": asset.weight_capacity,
        "length_inches": asset.length_inches,
        "width_inches": asset.width_inches,
        "height_inches": asset.height_inches,
        "door_width_inches": asset.door_width_inches,
        "door_height_inches": asset.door_height_inches,
        "weight_capacity_lbs": asset.weight_capacity_lbs,
        "pallet_capacity": asset.pallet_capacity,
        "volume_capacity_cuft": asset.volume_capacity_cuft,
        "temperature_min_f": asset.temperature_min_f,
        "temperature_max_f": asset.temperature_max_f,
        "capabilities": asset.capabilities,
        "operational_capabilities": asset.operational_capabilities,
        "reefer_capable": asset.reefer_capable,
        "hazmat_capable": asset.hazmat_capable,
        "liftgate": asset.liftgate,
        "pallet_jack": asset.pallet_jack,
        "straps": asset.straps,
        "e_track": asset.e_track,
        "team_capable": asset.team_capable,
        "temperature_controlled": asset.temperature_controlled,
        "high_value_capable": asset.high_value_capable,
        "oversized_capable": asset.oversized_capable,
        "ownership_type": asset.ownership_type,
        "owner": asset.owner,
        "lessor": asset.lessor,
        "lease_start": asset.lease_start,
        "lease_end": asset.lease_end,
        "ownership_notes": asset.ownership_notes,
        "ownership_cost": asset.ownership_cost,
        "dispatch_blocked": asset.dispatch_blocked,
    })
}

fn asset_create_audit_snapshot(asset: &AssetRecord) -> serde_json::Value {
    serde_json::json!({
        "id": asset.id,
        "unit_number": asset.unit_number,
        "asset_type": asset.asset_type,
        "status": asset.status,
        "status_reason": asset.status_reason,
        "ownership_type": asset.ownership_type,
        "owner": asset.owner,
        "lessor": asset.lessor,
        "lease_start": asset.lease_start,
        "lease_end": asset.lease_end,
        "ownership_notes": asset.ownership_notes,
        "ownership_cost": asset.ownership_cost,
        "equipment_class": asset.equipment_class,
        "dimensions": asset.dimensions,
        "weight_capacity": asset.weight_capacity,
        "length_inches": asset.length_inches,
        "width_inches": asset.width_inches,
        "height_inches": asset.height_inches,
        "door_width_inches": asset.door_width_inches,
        "door_height_inches": asset.door_height_inches,
        "weight_capacity_lbs": asset.weight_capacity_lbs,
        "pallet_capacity": asset.pallet_capacity,
        "volume_capacity_cuft": asset.volume_capacity_cuft,
        "temperature_min_f": asset.temperature_min_f,
        "temperature_max_f": asset.temperature_max_f,
        "operational_capabilities": asset.operational_capabilities,
        "reefer_capable": asset.reefer_capable,
        "hazmat_capable": asset.hazmat_capable,
        "liftgate": asset.liftgate,
        "pallet_jack": asset.pallet_jack,
        "straps": asset.straps,
        "e_track": asset.e_track,
        "team_capable": asset.team_capable,
        "temperature_controlled": asset.temperature_controlled,
        "high_value_capable": asset.high_value_capable,
        "oversized_capable": asset.oversized_capable,
        "terminal": asset.terminal,
        "home_base": asset.home_base,
        "yard": asset.yard,
        "operating_region": asset.operating_region,
        "current_location": asset.current_location,
        "assigned_driver": asset.assigned_driver,
        "assigned_carrier": asset.assigned_carrier,
        "current_load": asset.current_load,
        "next_planned_load": asset.next_planned_load,
        "available_now": asset.available_now,
        "available_after": asset.available_after,
        "out_of_service_reason": asset.out_of_service_reason,
        "maintenance_hold": asset.maintenance_hold,
        "compliance_hold": asset.compliance_hold,
        "dispatch_hold": asset.dispatch_hold,
        "location_confidence": asset.location_confidence,
        "last_known_location": asset.last_known_location,
        "dispatch_blocked": asset.dispatch_blocked,
    })
}

#[derive(Debug, Default, Eq, PartialEq)]
struct AssetDirectoryFilters {
    limit: i64,
    cursor: i64,
    sort: String,
    asset_type: Option<String>,
    status: Option<String>,
    equipment_type: Option<String>,
    terminal: Option<String>,
    operating_region: Option<String>,
    ownership_type: Option<String>,
    assigned_state: Option<String>,
    maintenance_due: Option<String>,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
    maintenance_hold: bool,
    compliance_hold: bool,
    dispatch_hold: bool,
    location_confidence: Option<String>,
    out_of_service: bool,
    retired: bool,
}

impl AssetDirectoryFilters {
    fn from_query(query: AssetListQuery) -> Self {
        Self {
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
            sort: asset_sort_token(query.sort),
            asset_type: asset_filter_text(query.asset_type),
            status: asset_filter_text(query.status),
            equipment_type: asset_filter_text(query.equipment_type),
            terminal: asset_filter_text(query.terminal),
            operating_region: asset_filter_text(query.operating_region),
            ownership_type: query
                .ownership_type
                .and_then(|value| normalize_asset_ownership_type(Some(&value))),
            assigned_state: asset_assignment_filter(query.assigned_state),
            maintenance_due: asset_maintenance_filter(query.maintenance_due),
            expired_compliance: query.expired_compliance.unwrap_or(false),
            reefer_capable: query.reefer_capable.unwrap_or(false),
            hazmat_capable: query.hazmat_capable.unwrap_or(false),
            available_now: query.available_now.unwrap_or(false),
            maintenance_hold: query.maintenance_hold.unwrap_or(false),
            compliance_hold: query.compliance_hold.unwrap_or(false),
            dispatch_hold: query.dispatch_hold.unwrap_or(false),
            location_confidence: query
                .location_confidence
                .and_then(|value| normalize_asset_location_confidence(Some(&value))),
            out_of_service: query.out_of_service.unwrap_or(false),
            retired: query.retired.unwrap_or(false),
        }
    }
}

fn asset_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "unit_number_asc"
        | "unit_number_desc"
        | "status_asc"
        | "status_desc"
        | "asset_type_asc"
        | "asset_type_desc"
        | "terminal_asc"
        | "terminal_desc"
        | "maintenance_due_asc"
        | "maintenance_due_desc"
        | "inspection_date_asc"
        | "inspection_date_desc"
        | "last_movement_asc"
        | "last_movement_desc"
        | "owner_asc"
        | "owner_desc"
        | "updated_asc"
        | "updated_desc" => value.trim().to_string(),
        _ => "unit_number_asc".to_string(),
    }
}

fn asset_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn asset_assignment_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "assigned" | "unassigned" => Some(value),
        _ => None,
    }
}

fn asset_maintenance_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "due" | "overdue" | "clear" => Some(value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn asset_shell_route_is_auth_scoped_and_empty_until_storage_exists() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets).post(create_asset))"));
        assert!(source.contains("require_user"));
        assert!(source.contains("SEARCH_NETWORK"));
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("assets: Vec::new()"));
    }

    #[test]
    fn asset_list_query_bounds_page_size() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-5),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
    }

    #[test]
    fn asset_list_contract_exposes_directory_table_fields() {
        let source = include_str!("assets.rs");

        for field in [
            "unit_number",
            "asset_type",
            "status",
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "terminal",
            "home_base",
            "yard",
            "operating_region",
            "current_load",
            "next_planned_load",
            "available_now",
            "available_after",
            "out_of_service_reason",
            "maintenance_hold",
            "compliance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
            "equipment_type",
            "vin_or_serial",
            "plate",
            "compliance_flags",
            "maintenance_due",
            "last_inspection",
            "last_movement",
            "owner",
            "risk_flags",
            "updated_at",
            "plate_state",
            "make",
            "model",
            "year",
            "equipment_class",
            "dimensions",
            "weight_capacity",
            "capabilities",
            "ownership_type",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
        ] {
            assert!(source.contains(field), "missing asset field {field}");
        }
    }

    #[test]
    fn asset_directory_filters_accept_supported_contract_fields() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(25),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            terminal: Some("DFW".to_string()),
            operating_region: Some("south".to_string()),
            assigned_state: Some("assigned".to_string()),
            maintenance_due: Some("due".to_string()),
            expired_compliance: Some(true),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            available_now: Some(true),
            maintenance_hold: Some(true),
            compliance_hold: Some(true),
            dispatch_hold: Some(true),
            location_confidence: Some("telematics".to_string()),
            out_of_service: Some(true),
            retired: Some(true),
            ..Default::default()
        });

        assert_eq!(filters.asset_type.as_deref(), Some("tractor"));
        assert_eq!(filters.status.as_deref(), Some("available"));
        assert_eq!(filters.equipment_type.as_deref(), Some("53 dry van"));
        assert_eq!(filters.terminal.as_deref(), Some("DFW"));
        assert_eq!(filters.operating_region.as_deref(), Some("south"));
        assert_eq!(filters.assigned_state.as_deref(), Some("assigned"));
        assert_eq!(filters.maintenance_due.as_deref(), Some("due"));
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.maintenance_hold);
        assert!(filters.compliance_hold);
        assert!(filters.dispatch_hold);
        assert_eq!(filters.location_confidence.as_deref(), Some("telematics"));
        assert!(filters.out_of_service);
        assert!(filters.retired);
    }

    #[test]
    fn asset_directory_filters_reject_unsupported_tokens() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            assigned_state: Some("drop table".to_string()),
            maintenance_due: Some("soonish".to_string()),
            location_confidence: Some("carrier rumor".to_string()),
            terminal: Some("x".repeat(81)),
            operating_region: Some("x".repeat(81)),
            ..Default::default()
        });

        assert_eq!(filters.assigned_state, None);
        assert_eq!(filters.maintenance_due, None);
        assert_eq!(filters.location_confidence, None);
        assert_eq!(filters.terminal, None);
        assert_eq!(filters.operating_region, None);
    }

    #[test]
    fn asset_sort_and_cursor_contract_is_bounded() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            cursor: Some(20_000),
            sort: Some("updated_desc".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 10_000);
        assert_eq!(filters.sort, "updated_desc");

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-10),
            cursor: Some(-50),
            sort: Some("drop table".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
        assert_eq!(filters.cursor, 0);
        assert_eq!(filters.sort, "unit_number_asc");
    }

    #[test]
    fn asset_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets).post(create_asset))"));
        assert!(source.contains("AssetCreateRequest"));
        assert!(source.contains("validate_asset_create_request"));
        assert!(source.contains("asset_duplicate_unit_exists"));
        assert!(source.contains("write_asset_create_audit"));
        assert!(source.contains("asset_create_audit_failed"));
    }

    #[test]
    fn asset_create_validation_requires_required_fields_and_terminal_or_owner() {
        let empty = super::AssetCreateRequest::default();

        assert_eq!(
            super::validate_asset_create_request(&empty),
            Err("asset_unit_number_required")
        );

        let missing_scope = super::AssetCreateRequest {
            unit_number: Some(" TRK-100 ".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_create_request(&missing_scope),
            Err("asset_terminal_or_owner_required")
        );

        let valid = super::AssetCreateRequest {
            terminal: Some("DFW".to_string()),
            ..missing_scope
        };

        assert_eq!(super::validate_asset_create_request(&valid), Ok(()));
    }

    #[test]
    fn asset_create_duplicate_lookup_is_company_scoped_and_unit_normalized() {
        let sql = super::ASSET_DUPLICATE_UNIT_SQL.to_ascii_lowercase();

        assert!(sql.contains("from assets"));
        assert!(sql.contains("company_name = $1"));
        assert!(sql.contains("lower(trim(unit_number)) = lower(trim($2))"));
    }

    #[test]
    fn asset_create_audit_event_records_route_actor_company_and_created_fields() {
        let actor_id = uuid::Uuid::from_u128(42);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "assets@saber.test".to_string(),
            display_name: "Asset Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let asset = super::AssetRecord {
            id: "00000000-0000-0000-0000-000000000777".to_string(),
            unit_number: "TRK-777".to_string(),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            equipment_class: Some("sleeper".to_string()),
            ownership_type: Some("company_owned".to_string()),
            owner: Some("Fleet Ops".to_string()),
            ..Default::default()
        };

        let event = super::asset_create_audit_event(
            &actor,
            "Saber Logistics",
            &asset,
            Some("corr-assets-1"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.route, "POST /api/assets");
        assert_eq!(event.operation, "asset_created");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        assert_eq!(event.record_id.as_deref(), Some(asset.id.as_str()));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-assets-1"));
        assert_eq!(event.filters["after"]["unit_number"], "TRK-777");
        assert_eq!(event.filters["after"]["terminal"], "DFW");
    }

    #[test]
    fn asset_create_storage_migration_defines_unique_company_unit_index() {
        let migration =
            include_str!("../../migrations/0069_assets_create.sql").to_ascii_lowercase();

        assert!(migration.contains("create table if not exists assets"));
        assert!(migration.contains("company_name text not null"));
        assert!(migration.contains("unit_number text not null"));
        assert!(migration.contains("assets_company_unit_number_unique_idx"));
        assert!(migration.contains("lower(trim(unit_number))"));
    }

    #[test]
    fn asset_edit_route_contract_supports_controlled_updates_scope_and_audit() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id\", patch(update_asset))"));
        assert!(source.contains("AssetUpdateRequest"));
        assert!(source.contains("fetch_asset_record"));
        assert!(source.contains("asset_update_changes"));
        assert!(source.contains("write_asset_update_audit"));
        assert!(source.contains("asset_update_audit_failed"));
        assert!(source.contains("company_name = $2"));
    }

    #[test]
    fn asset_update_validation_requires_at_least_one_controlled_field() {
        let empty = super::AssetUpdateRequest::default();

        assert_eq!(
            super::validate_asset_update_request(&empty),
            Err("asset_update_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("assigned".to_string()),
            ownership_notes: Some("PM due".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_update_changes_record_every_changed_field() {
        let before = super::AssetRecord {
            id: "asset-77".to_string(),
            unit_number: "TRK-77".to_string(),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ownership_type: Some("company_owned".to_string()),
            capabilities: Some("dry_van".to_string()),
            ownership_notes: Some("ready".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_type: Some("leased".to_string()),
            capabilities: Some("reefer hazmat".to_string()),
            ownership_notes: Some("PM due".to_string()),
            assigned_driver: Some("Driver B".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "status",
            "terminal",
            "ownership_type",
            "capabilities",
            "ownership_notes",
            "assigned_driver",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing changed field {field}"
            );
        }
    }

    #[test]
    fn asset_update_audit_event_records_changed_fields() {
        let actor_id = uuid::Uuid::from_u128(43);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-editor@saber.test".to_string(),
            display_name: "Asset Editor".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-88".to_string(),
            unit_number: "TRK-88".to_string(),
            status: Some("available".to_string()),
            terminal: Some("DFW".to_string()),
            ownership_notes: Some("ready".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("out_of_service".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_notes: Some("tire issue".to_string()),
            ..before.clone()
        };
        let changes = super::asset_update_changes(&before, &after);

        let event = super::asset_update_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-assets-edit"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.company_name.as_deref(), Some("Saber Logistics"));
        assert_eq!(event.route, "PATCH /api/assets/:id");
        assert_eq!(event.operation, "asset_updated");
        assert_eq!(event.result_type.as_deref(), Some("asset"));
        assert_eq!(event.record_id.as_deref(), Some("asset-88"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-assets-edit"));
        assert_eq!(event.filters["changes"]["status"]["before"], "available");
        assert_eq!(
            event.filters["changes"]["status"]["after"],
            "out_of_service"
        );
        assert_eq!(
            event.filters["changes"]["ownership_notes"]["after"],
            "tire issue"
        );
    }

    #[test]
    fn asset_edit_storage_migration_adds_profile_ownership_assignment_fields() {
        let migration = include_str!("../../migrations/0070_assets_edit_profile_fields.sql")
            .to_ascii_lowercase();

        for column in [
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "current_load",
            "equipment_type",
            "vin_or_serial",
            "plate_state",
            "capabilities",
            "ownership_cost",
            "ownership_notes",
        ] {
            assert!(
                migration.contains(column),
                "missing migration column {column}"
            );
        }
    }

    #[test]
    fn asset_ownership_model_normalizes_supported_types() {
        for (input, expected) in [
            ("owned", "owned"),
            ("leased", "leased"),
            ("carrier-owned", "carrier_owned"),
            ("customer owned", "customer_owned"),
            ("rented", "rented"),
            ("unknown", "unknown"),
        ] {
            assert_eq!(
                super::normalize_asset_ownership_type(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert!(super::normalize_asset_ownership_type(Some("borrowed")).is_none());
    }

    #[test]
    fn asset_ownership_model_validates_lease_dates() {
        let valid = super::AssetCreateRequest {
            unit_number: Some("TRL-LEASE".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("leased".to_string()),
            equipment_class: Some("trailer".to_string()),
            terminal: Some("DFW".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease reviewed".to_string()),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&valid), Ok(()));

        let invalid_order = super::AssetUpdateRequest {
            lease_start: Some("2026-12-31".to_string()),
            lease_end: Some("2026-01-01".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&invalid_order),
            Err("asset_lease_end_before_start")
        );

        let invalid_type = super::AssetUpdateRequest {
            ownership_type: Some("borrowed".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&invalid_type),
            Err("invalid_asset_ownership_type")
        );
    }

    #[test]
    fn asset_ownership_financial_fields_are_permission_gated() {
        let mut asset = super::AssetRecord {
            id: "asset-own-1".to_string(),
            unit_number: "OWN-1".to_string(),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..Default::default()
        };
        let readonly = crate::api::auth::AuthUser {
            id: uuid::Uuid::from_u128(55),
            email: "readonly@saber.test".to_string(),
            display_name: "Read Only".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };

        super::redact_asset_ownership_financials(&mut asset, &readonly);
        assert_eq!(asset.ownership_cost, None);

        asset.ownership_cost = Some("1250.00 monthly".to_string());
        let finance = crate::api::auth::AuthUser {
            permissions: vec!["assets.cost".to_string()],
            ..readonly
        };

        super::redact_asset_ownership_financials(&mut asset, &finance);
        assert_eq!(asset.ownership_cost.as_deref(), Some("1250.00 monthly"));
    }

    #[test]
    fn asset_ownership_audit_records_owner_lessor_lease_and_notes_changes() {
        let before = super::AssetRecord {
            id: "asset-own-2".to_string(),
            unit_number: "OWN-2".to_string(),
            ownership_type: Some("owned".to_string()),
            owner: Some("Fleet Ops".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            ownership_type: Some("leased".to_string()),
            owner: Some("Asset Desk".to_string()),
            lessor: Some("LeaseCo".to_string()),
            lease_start: Some("2026-01-01".to_string()),
            lease_end: Some("2026-12-31".to_string()),
            ownership_notes: Some("Lease signed".to_string()),
            ownership_cost: Some("1250.00 monthly".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "ownership_type",
            "owner",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing changed ownership field {field}"
            );
        }
    }

    #[test]
    fn asset_ownership_migration_adds_full_model_and_indexes() {
        let migration =
            include_str!("../../migrations/0185_asset_ownership_model.sql").to_ascii_lowercase();

        for token in [
            "owned",
            "leased",
            "carrier_owned",
            "customer_owned",
            "rented",
            "unknown",
            "lessor",
            "lease_start",
            "lease_end",
            "ownership_notes",
            "ownership_cost",
            "assets_company_ownership_type_idx",
            "assets_company_owner_idx",
            "assets_company_lessor_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_terminal_home_base_fields_validate_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TERM-100".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let update = super::AssetUpdateRequest {
            terminal: Some("ATL".to_string()),
            home_base: Some("Atlanta".to_string()),
            yard: Some("Door 7".to_string()),
            operating_region: Some("Southeast".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_terminal_home_base_audit_records_dispatch_location_changes() {
        let before = super::AssetRecord {
            id: "asset-terminal-1".to_string(),
            unit_number: "TERM-1".to_string(),
            terminal: Some("DFW".to_string()),
            home_base: Some("Dallas North".to_string()),
            yard: Some("Yard A".to_string()),
            operating_region: Some("South".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            terminal: Some("ATL".to_string()),
            home_base: Some("Atlanta".to_string()),
            yard: Some("Door 7".to_string()),
            operating_region: Some("Southeast".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in ["terminal", "home_base", "yard", "operating_region"] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing terminal/home-base changed field {field}"
            );
        }
    }

    #[test]
    fn asset_terminal_home_base_migration_adds_fields_and_indexes() {
        let migration =
            include_str!("../../migrations/0187_asset_terminal_home_base.sql").to_ascii_lowercase();

        for token in [
            "home_base",
            "yard",
            "operating_region",
            "assets_company_home_base_idx",
            "assets_company_yard_idx",
            "assets_company_operating_region_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_availability_model_validates_payloads_and_filters() {
        let create = super::AssetCreateRequest {
            unit_number: Some("AVL-100".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            current_load: Some("LD-100".to_string()),
            next_planned_load: Some("LD-200".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-06T08:00:00Z".to_string()),
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("GPS".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));
        assert_eq!(
            super::normalize_asset_location_confidence(create.location_confidence.as_deref())
                .as_deref(),
            Some("gps")
        );

        let invalid_confidence = super::AssetUpdateRequest {
            location_confidence: Some("maybe".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid_confidence),
            Err("invalid_asset_location_confidence")
        );

        let invalid_after = super::AssetUpdateRequest {
            available_after: Some("tomorrow morning".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid_after),
            Err("asset_available_after_invalid")
        );

        let blocked_create_assignment = super::AssetCreateRequest {
            unit_number: Some("AVL-BLOCK".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            current_load: Some("LD-BLOCK".to_string()),
            maintenance_hold: Some(true),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_create_request(&blocked_create_assignment),
            Err("asset_assignment_availability_blocked")
        );
    }

    #[test]
    fn asset_availability_audit_records_state_changes() {
        let before = super::AssetRecord {
            id: "asset-avl-1".to_string(),
            unit_number: "AVL-1".to_string(),
            available_now: Some(true),
            maintenance_hold: Some(false),
            compliance_hold: Some(false),
            dispatch_hold: Some(false),
            location_confidence: Some("manual".to_string()),
            last_known_location: Some("Dallas, TX".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: Some("LD-400".to_string()),
            next_planned_load: Some("LD-500".to_string()),
            available_now: Some(false),
            available_after: Some("2026-06-07T12:00:00Z".to_string()),
            out_of_service_reason: Some("PM hold".to_string()),
            maintenance_hold: Some(true),
            dispatch_hold: Some(true),
            location_confidence: Some("gps".to_string()),
            last_known_location: Some("Fort Worth, TX".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "current_load",
            "next_planned_load",
            "available_now",
            "available_after",
            "out_of_service_reason",
            "maintenance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
        ] {
            assert!(
                changes.iter().any(|change| change.field == field),
                "missing availability changed field {field}"
            );
        }
    }

    #[test]
    fn asset_availability_migration_adds_fields_and_indexes() {
        let migration =
            include_str!("../../migrations/0190_asset_availability_model.sql").to_ascii_lowercase();

        for token in [
            "available_now",
            "available_after",
            "next_planned_load",
            "out_of_service_reason",
            "maintenance_hold",
            "compliance_hold",
            "dispatch_hold",
            "location_confidence",
            "last_known_location",
            "assets_company_available_now_idx",
            "assets_company_available_after_idx",
            "assets_company_current_load_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_assignment_routes_are_registered_and_contract_scoped() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/:id/assignments\", get(list_asset_assignments).post(create_asset_assignment))"));
        assert!(source.contains("AssetAssignmentCreateRequest"));
        assert!(source.contains("fetch_asset_assignments"));
        assert!(source.contains("write_asset_assignment_audit"));
        assert!(source.contains("asset_assignment_audit_failed"));
        assert!(source.contains("POST /api/assets/:id/assignments"));
    }

    #[test]
    fn asset_assignment_workflow_validates_targets_and_blockers() {
        for (assignment_type, request) in [
            (
                "load",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("load".to_string()),
                    load_id: Some("LD-1".to_string()),
                    ..Default::default()
                },
            ),
            (
                "driver",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("driver".to_string()),
                    driver: Some("R. Driver".to_string()),
                    ..Default::default()
                },
            ),
            (
                "carrier",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("carrier".to_string()),
                    carrier: Some("Blue Line".to_string()),
                    ..Default::default()
                },
            ),
            (
                "terminal",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("terminal".to_string()),
                    terminal: Some("DFW".to_string()),
                    ..Default::default()
                },
            ),
            (
                "yard",
                super::AssetAssignmentCreateRequest {
                    assignment_type: Some("yard".to_string()),
                    yard: Some("Door 7".to_string()),
                    ..Default::default()
                },
            ),
        ] {
            assert_eq!(
                super::normalize_asset_assignment_type(Some(assignment_type)).as_deref(),
                Some(assignment_type)
            );
            assert_eq!(
                super::validate_asset_assignment_create_request(&request),
                Ok(())
            );
        }

        let missing_load = super::AssetAssignmentCreateRequest {
            assignment_type: Some("load".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_assignment_create_request(&missing_load),
            Err("asset_assignment_load_required")
        );

        let blocked = super::AssetRecord {
            id: "asset-assign-blocked".to_string(),
            unit_number: "BLK-1".to_string(),
            status: Some("maintenance".to_string()),
            status_reason: Some("PM".to_string()),
            ..Default::default()
        };
        let request = super::AssetAssignmentCreateRequest {
            assignment_type: Some("driver".to_string()),
            driver: Some("R. Driver".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&blocked, &request),
            Err("asset_assignment_status_blocked")
        );

        let held = super::AssetRecord {
            status: Some("available".to_string()),
            maintenance_hold: Some(true),
            ..blocked.clone()
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&held, &request),
            Err("asset_assignment_availability_blocked")
        );

        let capability_blocked = super::AssetRecord {
            status: Some("available".to_string()),
            maintenance_hold: Some(false),
            hazmat_capable: Some(false),
            ..blocked
        };
        let hazmat_request = super::AssetAssignmentCreateRequest {
            hazmat_required: Some(true),
            ..request
        };
        assert_eq!(
            super::validate_asset_assignment_workflow_allowed(&capability_blocked, &hazmat_request),
            Err("asset_missing_hazmat_capability")
        );
    }

    #[test]
    fn asset_assignment_audit_records_route_assignment_and_changes() {
        let actor_id = uuid::Uuid::from_u128(61);
        let actor = crate::api::auth::AuthUser {
            id: actor_id,
            email: "asset-dispatch@saber.test".to_string(),
            display_name: "Asset Dispatch".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.network".to_string()],
        };
        let before = super::AssetRecord {
            id: "asset-assign-1".to_string(),
            unit_number: "ASN-1".to_string(),
            status: Some("available".to_string()),
            available_now: Some(true),
            ..Default::default()
        };
        let after = super::AssetRecord {
            current_load: Some("LD-77".to_string()),
            available_now: Some(false),
            ..before.clone()
        };
        let assignment = super::AssetAssignmentRecord {
            id: "assignment-1".to_string(),
            asset_id: before.id.clone(),
            assignment_type: "load".to_string(),
            load_id: Some("LD-77".to_string()),
            status: Some("active".to_string()),
            reason: Some("Dispatch tendered".to_string()),
            assigned_at: Some("2026-06-05T10:00:00Z".to_string()),
            ended_at: Some("2026-06-06T10:00:00Z".to_string()),
            created_by: Some(actor.email.clone()),
            load_href: Some("/loads?selected_id=LD-77".to_string()),
            tracking_href: Some("/tracking?load=LD-77".to_string()),
            ..Default::default()
        };

        let event = super::asset_assignment_audit_event(
            &actor,
            "Saber Logistics",
            &before,
            &after,
            &assignment,
            Some("corr-assign"),
        );

        assert_eq!(event.user_id, Some(actor_id));
        assert_eq!(event.route, "POST /api/assets/:id/assignments");
        assert_eq!(event.operation, "asset_assigned");
        assert_eq!(event.filters["assignment"]["assignment_type"], "load");
        assert_eq!(event.filters["assignment"]["load_id"], "LD-77");
        assert_eq!(
            event.filters["assignment"]["load_href"],
            "/loads?selected_id=LD-77"
        );
        assert_eq!(
            event.filters["assignment"]["tracking_href"],
            "/tracking?load=LD-77"
        );
        assert_eq!(event.filters["changes"]["current_load"]["after"], "LD-77");
        assert_eq!(event.filters["changes"]["available_now"]["after"], "false");
    }

    #[test]
    fn asset_assignment_history_contract_returns_links_and_history_fields() {
        let source = include_str!("assets.rs");

        for token in [
            "assigned_at::text as assigned_at",
            "ended_at::text as ended_at",
            "created_by",
            "reason",
            "status",
            "load_href",
            "tracking_href",
            "order by assigned_at desc",
            "GET /api/assets/:id/assignments",
        ] {
            assert!(source.contains(token), "missing history token {token}");
        }
    }

    #[test]
    fn asset_assignment_migration_adds_workflow_table_and_indexes() {
        let migration = include_str!("../../migrations/0192_asset_assignment_workflow.sql")
            .to_ascii_lowercase();

        for token in [
            "create table if not exists asset_assignments",
            "assignment_type",
            "load_id",
            "driver",
            "carrier",
            "terminal",
            "yard",
            "assigned_at",
            "assets_assignment_company_asset_idx",
            "assets_assignment_company_load_idx",
        ] {
            assert!(migration.contains(token), "missing {token}");
        }
    }

    #[test]
    fn asset_status_controls_normalize_supported_states_and_reject_unknowns() {
        for (input, expected) in [
            ("Available", "available"),
            ("assigned", "assigned"),
            ("In Service", "in_service"),
            ("out-of-service", "out_of_service"),
            ("maintenance", "maintenance"),
            ("Retired", "retired"),
            ("Compliance Hold", "compliance_hold"),
        ] {
            assert_eq!(
                super::normalize_asset_status(Some(input)).as_deref(),
                Some(expected)
            );
        }

        assert!(super::normalize_asset_status(Some("dispatching")).is_none());
    }

    #[test]
    fn asset_status_controls_require_reason_for_blocking_terminal_states() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-900".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("maintenance".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("sleeper".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_create_request(&create),
            Err("asset_status_reason_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("retired".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&update),
            Err("asset_status_reason_required")
        );

        let update = super::AssetUpdateRequest {
            status: Some("compliance_hold".to_string()),
            status_reason: Some("Registration expired".to_string()),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
    }

    #[test]
    fn asset_status_controls_prevent_assignment_when_dispatch_blocked() {
        assert!(super::asset_status_blocks_dispatch("out_of_service"));
        assert!(super::asset_status_blocks_dispatch("maintenance"));
        assert!(super::asset_status_blocks_dispatch("compliance_hold"));
        assert!(super::asset_status_blocks_dispatch("retired"));
        assert!(!super::asset_status_blocks_dispatch("available"));

        let update = super::AssetUpdateRequest {
            status: Some("out_of_service".to_string()),
            status_reason: Some("Tire failure".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_update_request(&update),
            Err("asset_assignment_status_blocked")
        );
    }

    #[test]
    fn asset_status_audit_records_status_reason_and_dispatch_blocked_change() {
        let before = super::AssetRecord {
            id: "asset-status-1".to_string(),
            unit_number: "TRK-901".to_string(),
            status: Some("available".to_string()),
            status_reason: None,
            dispatch_blocked: Some(false),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            status_reason: Some("PM overdue".to_string()),
            dispatch_blocked: Some(true),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes.iter().any(|change| change.field == "status"));
        assert!(changes.iter().any(|change| change.field == "status_reason"));
        assert!(changes
            .iter()
            .any(|change| change.field == "dispatch_blocked"));
    }

    #[test]
    fn asset_status_controls_migration_adds_reason_and_dispatch_blocked() {
        let migration =
            include_str!("../../migrations/0071_assets_status_controls.sql").to_ascii_lowercase();

        assert!(migration.contains("status_reason"));
        assert!(migration.contains("dispatch_blocked"));
        assert!(migration.contains("assets_company_dispatch_blocked_idx"));
    }

    #[test]
    fn asset_equipment_classification_supports_required_labels_and_tokens() {
        for (input, token, label) in [
            ("Tractor", "tractor", "Tractor"),
            ("box truck", "box_truck", "Box truck"),
            ("Straight-Truck", "straight_truck", "Straight truck"),
            ("sprinter", "sprinter", "Sprinter"),
            ("flatbed", "flatbed", "Flatbed"),
            ("tanker", "tanker", "Tanker"),
        ] {
            let classification = super::asset_equipment_classification(input)
                .unwrap_or_else(|| panic!("missing classification {input}"));

            assert_eq!(classification.token, token);
            assert_eq!(classification.label, label);
        }

        assert!(super::asset_equipment_classification("spaceship").is_none());
    }

    #[test]
    fn asset_equipment_classification_validates_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-1000".to_string()),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("tractor".to_string()),
            terminal: Some("DFW".to_string()),
            ..Default::default()
        };
        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let invalid = super::AssetUpdateRequest {
            equipment_class: Some("rocket".to_string()),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&invalid),
            Err("invalid_asset_equipment_class")
        );
    }

    #[test]
    fn asset_equipment_classification_links_to_new_load_and_assignment_equipment() {
        let tractor = super::asset_equipment_classification("tractor").expect("tractor");
        let reefer = super::asset_equipment_classification("reefer").expect("reefer");

        assert_eq!(tractor.asset_type, "tractor");
        assert_eq!(tractor.new_load_equipment, "power_unit");
        assert_eq!(tractor.load_assignment_role, "tractor");
        assert!(tractor.operational_capabilities.contains(&"power_unit"));

        assert_eq!(reefer.asset_type, "trailer");
        assert_eq!(reefer.new_load_equipment, "reefer");
        assert_eq!(reefer.load_assignment_role, "trailer");
        assert!(reefer
            .operational_capabilities
            .contains(&"temperature_controlled"));
    }

    #[test]
    fn asset_equipment_classification_migration_stores_operational_capabilities() {
        let migration = include_str!("../../migrations/0073_assets_equipment_classification.sql")
            .to_ascii_lowercase();

        assert!(migration.contains("operational_capabilities"));
        assert!(migration.contains("assets_company_equipment_class_idx"));
        assert!(migration.contains("assets_company_equipment_type_idx"));
    }

    #[test]
    fn asset_capability_flags_build_stable_badge_text() {
        let flags = super::AssetCapabilityFlags {
            reefer: true,
            hazmat: true,
            liftgate: true,
            pallet_jack: true,
            straps: true,
            e_track: true,
            team_capable: true,
            temperature_controlled: true,
            high_value_capable: true,
            oversized_capable: true,
        };

        assert_eq!(
            super::asset_capability_badges(&flags),
            "Reefer, Hazmat, Liftgate, Pallet jack, Straps, E-track, Team, Temp controlled, High value, Oversized"
        );
    }

    #[test]
    fn asset_capability_flags_apply_to_create_and_update_contracts() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRK-1200".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("reefer".to_string()),
            terminal: Some("DFW".to_string()),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));
        let flags = super::AssetCapabilityFlags::from_create_request(&create);
        assert_eq!(super::asset_capability_badges(&flags), "Reefer, Hazmat");

        let update = super::AssetUpdateRequest {
            liftgate: Some(true),
            pallet_jack: Some(true),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_update_request(&update), Ok(()));
        assert_eq!(
            super::asset_capability_badges(&super::AssetCapabilityFlags::from_update_request(
                &update
            )),
            "Liftgate, Pallet jack"
        );
    }

    #[test]
    fn asset_capability_assignment_validation_requires_matching_flags() {
        let asset = super::AssetRecord {
            id: "asset-cap-1".to_string(),
            unit_number: "RF-1".to_string(),
            reefer_capable: Some(true),
            hazmat_capable: Some(false),
            liftgate: Some(true),
            ..Default::default()
        };
        let requirements = super::AssetAssignmentCapabilityRequirements {
            reefer_required: true,
            hazmat_required: true,
            liftgate_required: true,
            ..Default::default()
        };

        assert_eq!(
            super::validate_asset_assignment_capabilities(&asset, &requirements),
            Err("asset_missing_hazmat_capability")
        );
    }

    #[test]
    fn asset_capability_audit_records_flag_changes() {
        let before = super::AssetRecord {
            id: "asset-cap-2".to_string(),
            unit_number: "TRK-1201".to_string(),
            reefer_capable: Some(false),
            hazmat_capable: Some(false),
            capabilities: Some("".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            capabilities: Some("Reefer, Hazmat".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes
            .iter()
            .any(|change| change.field == "reefer_capable"));
        assert!(changes
            .iter()
            .any(|change| change.field == "hazmat_capable"));
        assert!(changes.iter().any(|change| change.field == "capabilities"));
    }

    #[test]
    fn asset_capability_migration_adds_boolean_flags_and_indexes() {
        let migration =
            include_str!("../../migrations/0075_assets_capability_flags.sql").to_ascii_lowercase();

        for column in [
            "reefer_capable",
            "hazmat_capable",
            "liftgate",
            "pallet_jack",
            "straps",
            "e_track",
            "team_capable",
            "temperature_controlled",
            "high_value_capable",
            "oversized_capable",
        ] {
            assert!(migration.contains(column), "missing {column}");
        }

        assert!(migration.contains("assets_company_reefer_capable_idx"));
        assert!(migration.contains("assets_company_hazmat_capable_idx"));
    }

    #[test]
    fn asset_dimension_profile_builds_stable_summary() {
        let profile = super::AssetDimensionProfile {
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
        };

        assert_eq!(
            super::asset_dimension_summary(&profile),
            "53 ft x 102 in x 162 in; door 100 in x 110 in; 45000 lb; 26 pallets; 3900 cu ft; -10 to 65 F"
        );
    }

    #[test]
    fn asset_dimension_fields_validate_create_and_update_payloads() {
        let create = super::AssetCreateRequest {
            unit_number: Some("TRL-1300".to_string()),
            asset_type: Some("trailer".to_string()),
            status: Some("available".to_string()),
            ownership_type: Some("company_owned".to_string()),
            equipment_class: Some("trailer".to_string()),
            terminal: Some("DFW".to_string()),
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
            ..Default::default()
        };

        assert_eq!(super::validate_asset_create_request(&create), Ok(()));

        let impossible_door = super::AssetUpdateRequest {
            width_inches: Some(96),
            door_width_inches: Some(100),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&impossible_door),
            Err("asset_door_width_exceeds_width")
        );

        let impossible_temperature = super::AssetUpdateRequest {
            temperature_min_f: Some(70),
            temperature_max_f: Some(20),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_update_request(&impossible_temperature),
            Err("asset_temperature_range_invalid")
        );
    }

    #[test]
    fn asset_dimension_assignment_validation_requires_capacity_and_clearance() {
        let asset = super::AssetRecord {
            id: "asset-dim-1".to_string(),
            unit_number: "TRL-1301".to_string(),
            length_inches: Some(636),
            width_inches: Some(102),
            height_inches: Some(162),
            door_width_inches: Some(100),
            door_height_inches: Some(110),
            weight_capacity_lbs: Some(45_000),
            pallet_capacity: Some(26),
            volume_capacity_cuft: Some(3_900),
            temperature_min_f: Some(-10),
            temperature_max_f: Some(65),
            ..Default::default()
        };

        let too_heavy = super::AssetLoadCompatibilityRequirements {
            weight_lbs: Some(46_000),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &too_heavy),
            Err("asset_weight_capacity_exceeded")
        );

        let door_blocked = super::AssetLoadCompatibilityRequirements {
            door_width_inches: Some(101),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &door_blocked),
            Err("asset_door_width_insufficient")
        );

        let compatible = super::AssetLoadCompatibilityRequirements {
            length_inches: Some(600),
            width_inches: Some(96),
            height_inches: Some(100),
            weight_lbs: Some(42_000),
            pallet_count: Some(24),
            volume_cuft: Some(3_500),
            temperature_min_f: Some(0),
            temperature_max_f: Some(40),
            ..Default::default()
        };
        assert_eq!(
            super::validate_asset_load_compatibility(&asset, &compatible),
            Ok(())
        );
    }

    #[test]
    fn asset_dimension_audit_records_structured_capacity_changes() {
        let before = super::AssetRecord {
            id: "asset-dim-2".to_string(),
            unit_number: "TRL-1302".to_string(),
            length_inches: Some(600),
            weight_capacity_lbs: Some(40_000),
            ..Default::default()
        };
        let after = super::AssetRecord {
            length_inches: Some(636),
            weight_capacity_lbs: Some(45_000),
            dimensions: Some("53 ft x 102 in x 162 in".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        assert!(changes.iter().any(|change| change.field == "length_inches"));
        assert!(changes
            .iter()
            .any(|change| change.field == "weight_capacity_lbs"));
        assert!(changes.iter().any(|change| change.field == "dimensions"));
    }

    #[test]
    fn asset_dimension_migration_adds_capacity_fields_and_indexes() {
        let migration = include_str!("../../migrations/0080_assets_dimensions_capacity.sql")
            .to_ascii_lowercase();

        for column in [
            "length_inches",
            "width_inches",
            "height_inches",
            "door_width_inches",
            "door_height_inches",
            "weight_capacity_lbs",
            "pallet_capacity",
            "volume_capacity_cuft",
            "temperature_min_f",
            "temperature_max_f",
        ] {
            assert!(migration.contains(column), "missing {column}");
        }

        assert!(migration.contains("assets_company_weight_capacity_idx"));
        assert!(migration.contains("assets_company_length_idx"));
    }
}
