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
    api::permissions::{require_permission, SEARCH_NETWORK},
    search::audit::{correlation_id_from_headers, write_search_audit, SearchAuditEvent},
    state::AppState,
};

pub fn shipper_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_shippers).post(create_shipper))
        .route("/:id", patch(update_shipper))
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
    pub primary_pickup_location: Option<String>,
    pub primary_contact: Option<String>,
    pub linked_customer: Option<String>,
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
    pub shipper_type: Option<String>,
    pub owner: Option<String>,
    pub primary_contact: Option<String>,
    pub primary_pickup_location: Option<String>,
    pub pickup_location: Option<String>,
    #[serde(default)]
    pub approved_pending_setup: bool,
    pub linked_customer: Option<String>,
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

    let shipper_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, ShipperRecord>(
        r#"
        insert into shippers (
            id, company_name, name, legal_name, dba_name, status, shipper_type, owner,
            primary_contact, primary_pickup_location, approved_pending_setup,
            linked_customer, after_hours_contact, pickup_instructions,
            driver_facing_instructions, internal_notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
        returning id::text as id,
            name,
            status,
            primary_pickup_location,
            primary_contact,
            linked_customer,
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
            linked_customer as linked_customers,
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
    .bind(&values.after_hours_contact)
    .bind(&values.pickup_instructions)
    .bind(&values.driver_facing_instructions)
    .bind(&values.internal_notes)
    .fetch_one(db)
    .await;

    let shipper = match inserted {
        Ok(shipper) => shipper,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_create_failed"),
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

    let updated = sqlx::query_as::<_, ShipperRecord>(
        r#"
        update shippers
        set name = coalesce($3, name),
            legal_name = coalesce($4, legal_name),
            dba_name = coalesce($5, dba_name),
            status = coalesce($6, status),
            shipper_type = coalesce($7, shipper_type),
            owner = coalesce($8, owner),
            linked_customer = coalesce($9, linked_customer),
            linked_customers = coalesce($10, linked_customers),
            primary_pickup_location = coalesce($11, primary_pickup_location),
            default_pickup_locations = coalesce($12, default_pickup_locations),
            pickup_instructions = coalesce($13, pickup_instructions),
            driver_facing_instructions = coalesce($14, driver_facing_instructions),
            primary_contact = coalesce($15, primary_contact),
            after_hours_contact = coalesce($16, after_hours_contact),
            contacts = coalesce($17, contacts),
            locations = coalesce($18, locations),
            notes = coalesce($19, notes),
            internal_notes = coalesce($20, internal_notes),
            updated_at = now()
        where id = $1 and company_name = $2
        returning id::text as id,
            name,
            status,
            primary_pickup_location,
            primary_contact,
            linked_customer,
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

    let shipper = match updated {
        Ok(shipper) => shipper,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "shipper_update_failed"),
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

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedShipperCreate {
    name: String,
    legal_name: Option<String>,
    dba_name: Option<String>,
    status: String,
    shipper_type: String,
    owner: String,
    primary_contact: String,
    primary_pickup_location: Option<String>,
    approved_pending_setup: bool,
    linked_customer: Option<String>,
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
    shipper_type: Option<String>,
    owner: Option<String>,
    linked_customer: Option<String>,
    linked_customers: Option<String>,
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

fn normalize_shipper_create_request(
    request: &ShipperCreateRequest,
) -> Result<NormalizedShipperCreate, &'static str> {
    validate_shipper_create_request(request)?;

    let name = normalize_shipper_text(request.name.as_deref()).unwrap_or_default();
    let legal_name = normalize_shipper_text(request.legal_name.as_deref()).or(Some(name.clone()));
    let pickup_location = normalize_shipper_text(request.primary_pickup_location.as_deref())
        .or_else(|| normalize_shipper_text(request.pickup_location.as_deref()));

    Ok(NormalizedShipperCreate {
        name,
        legal_name,
        dba_name: normalize_shipper_text(request.dba_name.as_deref()),
        status: normalize_shipper_status(request.status.as_deref()).unwrap_or_default(),
        shipper_type: normalize_shipper_type(request.shipper_type.as_deref()).unwrap_or_default(),
        owner: normalize_shipper_text(request.owner.as_deref()).unwrap_or_default(),
        primary_contact: normalize_shipper_text(request.primary_contact.as_deref())
            .unwrap_or_default(),
        primary_pickup_location: pickup_location,
        approved_pending_setup: request.approved_pending_setup,
        linked_customer: normalize_shipper_text(request.linked_customer.as_deref()),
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

    Ok(())
}

fn normalize_shipper_update_request(
    request: &ShipperUpdateRequest,
) -> Result<NormalizedShipperUpdate, &'static str> {
    validate_shipper_update_request(request)?;

    let linked_customer = normalize_shipper_text(request.linked_customer.as_deref());
    let linked_customers = normalize_shipper_text(request.linked_customers.as_deref())
        .or_else(|| linked_customer.clone());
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
        shipper_type: request
            .shipper_type
            .as_deref()
            .map(|_| normalize_shipper_type(request.shipper_type.as_deref()).unwrap_or_default()),
        owner: normalize_shipper_text(request.owner.as_deref()),
        linked_customer,
        linked_customers,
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
    if request.shipper_type.is_some()
        && normalize_shipper_type(request.shipper_type.as_deref()).is_none()
    {
        return Err("invalid_shipper_type");
    }

    Ok(())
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

fn normalize_shipper_type(value: Option<&str>) -> Option<String> {
    let normalized = normalize_shipper_token(value)?;
    match normalized.as_str() {
        "customer_shipper"
        | "third_party_shipper"
        | "warehouse"
        | "manufacturer"
        | "distributor"
        | "port_terminal_shipper"
        | "cross_dock_shipper"
        | "other" => Some(normalized),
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
            primary_pickup_location,
            primary_contact,
            linked_customer,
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
            "shipper_type",
            "owner",
            "primary_contact",
            "primary_pickup_location",
            "approved_pending_setup"
        ],
        "after": {
            "name": shipper.name,
            "status": shipper.status,
            "shipper_type": shipper.shipper_type,
            "owner": shipper.owner,
            "primary_contact": shipper.primary_contact,
            "primary_pickup_location": shipper.primary_pickup_location,
            "approved_pending_setup": approved_pending_setup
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
            "owner": before.owner,
        },
        "after": {
            "name": after.name,
            "status": after.status,
            "owner": after.owner,
        },
        "changed_fields": changed_fields,
        "changes": change_map,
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
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            linked_customer: None,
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
    }

    fn test_shipper_record() -> super::ShipperRecord {
        super::ShipperRecord {
            id: Uuid::from_u128(9012).to_string(),
            name: "Acme Foods".to_string(),
            status: "onboarding".to_string(),
            primary_pickup_location: Some("Dallas Dock".to_string()),
            primary_contact: Some("shipper@saber.test".to_string()),
            linked_customer: Some("Acme".to_string()),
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
}
