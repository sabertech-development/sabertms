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
    Router::new()
        .route("/", get(list_assets).post(create_asset))
        .route("/:id", patch(update_asset))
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
    pub assigned_state: Option<String>,
    pub maintenance_due: Option<String>,
    pub expired_compliance: Option<bool>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub available_now: Option<bool>,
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
    pub current_load: Option<String>,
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
    pub lessor: Option<String>,
    pub notes: Option<String>,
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
    pub equipment_class: Option<String>,
    pub terminal: Option<String>,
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
    pub current_load: Option<String>,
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
    pub notes: Option<String>,
    pub ownership_cost: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetUpdateResponse {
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
    let ownership_type = normalize_asset_text(request.ownership_type.as_deref());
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
            ownership_type, equipment_class, equipment_type, capabilities, operational_capabilities,
            terminal, owner, dispatch_blocked, dimensions, weight_capacity, length_inches,
            width_inches, height_inches, door_width_inches, door_height_inches, weight_capacity_lbs,
            pallet_capacity, volume_capacity_cuft, temperature_min_f, temperature_max_f,
            reefer_capable, hazmat_capable, liftgate,
            pallet_jack, straps, e_track, team_capable, temperature_controlled,
            high_value_capable, oversized_capable
        )
        values (
            $1, $2, $3, $4, $5, $10, $6, $7, $12, $14, $13, $8, $9, $11,
            $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26,
            $27, $28, $29, $30, $31, $32, $33, $34, $35, $36
        )
        returning id::text as id, unit_number, asset_type, status, status_reason,
            null::text as current_location,
            null::text as assigned_driver,
            null::text as assigned_carrier,
            terminal,
            null::text as current_load,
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
            null::text as lessor,
            null::text as notes,
            null::text as ownership_cost,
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
    .fetch_one(db)
    .await;

    let asset = match inserted {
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
            current_load = coalesce($10, current_load),
            equipment_type = coalesce($11, equipment_type),
            vin_or_serial = coalesce($12, vin_or_serial),
            plate = coalesce($13, plate),
            plate_state = coalesce($14, plate_state),
            make = coalesce($15, make),
            model = coalesce($16, model),
            year = coalesce($17, year),
            equipment_class = coalesce($18, equipment_class),
            dimensions = coalesce($19, dimensions),
            weight_capacity = coalesce($20, weight_capacity),
            length_inches = coalesce($21, length_inches),
            width_inches = coalesce($22, width_inches),
            height_inches = coalesce($23, height_inches),
            door_width_inches = coalesce($24, door_width_inches),
            door_height_inches = coalesce($25, door_height_inches),
            weight_capacity_lbs = coalesce($26, weight_capacity_lbs),
            pallet_capacity = coalesce($27, pallet_capacity),
            volume_capacity_cuft = coalesce($28, volume_capacity_cuft),
            temperature_min_f = coalesce($29, temperature_min_f),
            temperature_max_f = coalesce($30, temperature_max_f),
            capabilities = coalesce($31, capabilities),
            operational_capabilities = coalesce($32, operational_capabilities),
            reefer_capable = coalesce($33, reefer_capable),
            hazmat_capable = coalesce($34, hazmat_capable),
            liftgate = coalesce($35, liftgate),
            pallet_jack = coalesce($36, pallet_jack),
            straps = coalesce($37, straps),
            e_track = coalesce($38, e_track),
            team_capable = coalesce($39, team_capable),
            temperature_controlled = coalesce($40, temperature_controlled),
            high_value_capable = coalesce($41, high_value_capable),
            oversized_capable = coalesce($42, oversized_capable),
            ownership_type = coalesce($43, ownership_type),
            owner = coalesce($44, owner),
            lessor = coalesce($45, lessor),
            notes = coalesce($46, notes),
            ownership_cost = coalesce($47, ownership_cost),
            dispatch_blocked = coalesce($48, dispatch_blocked),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id, unit_number, asset_type, status, status_reason, current_location,
            assigned_driver, assigned_carrier, terminal, current_load, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lessor, notes, ownership_cost, dispatch_blocked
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
    .bind(normalize_asset_text(request.ownership_type.as_deref()))
    .bind(normalize_asset_text(request.owner.as_deref()))
    .bind(normalize_asset_text(request.lessor.as_deref()))
    .bind(normalize_asset_text(request.notes.as_deref()))
    .bind(normalize_asset_text(request.ownership_cost.as_deref()))
    .bind(next_dispatch_blocked)
    .fetch_optional(db)
    .await;

    let Some(asset) = (match updated {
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

    Json(AssetUpdateResponse { asset }).into_response()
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

    if normalize_asset_text(request.ownership_type.as_deref()).is_none() {
        return Err("asset_ownership_type_required");
    }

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
        request.current_load.as_deref(),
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
        request.notes.as_deref(),
        request.ownership_cost.as_deref(),
    ]
    .into_iter()
    .all(|value| normalize_asset_text(value).is_none())
    {
        return Err("asset_update_required");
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

    validate_asset_dimensions(&AssetDimensionProfile::from_update_request(request))?;

    Ok(())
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

    Ok(())
}

fn asset_update_assigns_dispatch(request: &AssetUpdateRequest) -> bool {
    normalize_asset_text(request.assigned_driver.as_deref()).is_some()
        || normalize_asset_text(request.assigned_carrier.as_deref()).is_some()
        || normalize_asset_text(request.current_load.as_deref()).is_some()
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
            assigned_driver, assigned_carrier, terminal, current_load, equipment_type,
            vin_or_serial, plate, compliance_flags, maintenance_due, last_inspection,
            last_movement, owner, risk_flags, updated_at::text as updated_at, plate_state,
            make, model, year, equipment_class, dimensions, weight_capacity,
            length_inches, width_inches, height_inches, door_width_inches, door_height_inches,
            weight_capacity_lbs, pallet_capacity, volume_capacity_cuft, temperature_min_f,
            temperature_max_f, capabilities,
            operational_capabilities, reefer_capable, hazmat_capable, liftgate, pallet_jack,
            straps, e_track, team_capable, temperature_controlled, high_value_capable,
            oversized_capable, ownership_type, lessor, notes, ownership_cost, dispatch_blocked
        from assets
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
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
        "current_load",
        &before.current_load,
        &after.current_load,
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
    push_asset_change(&mut changes, "notes", &before.notes, &after.notes);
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
        "current_load": asset.current_load,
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
        "notes": asset.notes,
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
        "owner": asset.owner,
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
    assigned_state: Option<String>,
    maintenance_due: Option<String>,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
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
            assigned_state: asset_assignment_filter(query.assigned_state),
            maintenance_due: asset_maintenance_filter(query.maintenance_due),
            expired_compliance: query.expired_compliance.unwrap_or(false),
            reefer_capable: query.reefer_capable.unwrap_or(false),
            hazmat_capable: query.hazmat_capable.unwrap_or(false),
            available_now: query.available_now.unwrap_or(false),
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
            "current_load",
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
            "notes",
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
            assigned_state: Some("assigned".to_string()),
            maintenance_due: Some("due".to_string()),
            expired_compliance: Some(true),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            available_now: Some(true),
            out_of_service: Some(true),
            retired: Some(true),
            ..Default::default()
        });

        assert_eq!(filters.asset_type.as_deref(), Some("tractor"));
        assert_eq!(filters.status.as_deref(), Some("available"));
        assert_eq!(filters.equipment_type.as_deref(), Some("53 dry van"));
        assert_eq!(filters.terminal.as_deref(), Some("DFW"));
        assert_eq!(filters.assigned_state.as_deref(), Some("assigned"));
        assert_eq!(filters.maintenance_due.as_deref(), Some("due"));
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.out_of_service);
        assert!(filters.retired);
    }

    #[test]
    fn asset_directory_filters_reject_unsupported_tokens() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            assigned_state: Some("drop table".to_string()),
            maintenance_due: Some("soonish".to_string()),
            terminal: Some("x".repeat(81)),
            ..Default::default()
        });

        assert_eq!(filters.assigned_state, None);
        assert_eq!(filters.maintenance_due, None);
        assert_eq!(filters.terminal, None);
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
            notes: Some("PM due".to_string()),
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
            notes: Some("ready".to_string()),
            assigned_driver: Some("Driver A".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("maintenance".to_string()),
            terminal: Some("LAX".to_string()),
            ownership_type: Some("leased".to_string()),
            capabilities: Some("reefer hazmat".to_string()),
            notes: Some("PM due".to_string()),
            assigned_driver: Some("Driver B".to_string()),
            ..before.clone()
        };

        let changes = super::asset_update_changes(&before, &after);

        for field in [
            "status",
            "terminal",
            "ownership_type",
            "capabilities",
            "notes",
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
            notes: Some("ready".to_string()),
            ..Default::default()
        };
        let after = super::AssetRecord {
            status: Some("out_of_service".to_string()),
            terminal: Some("LAX".to_string()),
            notes: Some("tire issue".to_string()),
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
        assert_eq!(event.filters["changes"]["notes"]["after"], "tire issue");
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
            "notes",
        ] {
            assert!(
                migration.contains(column),
                "missing migration column {column}"
            );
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
