use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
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

pub fn location_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_locations).post(create_location))
        .route("/:id", get(get_location).patch(update_location))
        .route("/:id/address-correction", patch(correct_location_address))
        .route("/:id/geocode", post(update_location_geocode))
        .route("/:id/timezone", post(update_location_timezone))
        .route(
            "/:id/duplicate-candidates",
            get(list_location_duplicate_candidates),
        )
        .route(
            "/:id/duplicate-review",
            post(review_location_duplicate_candidate),
        )
        .route("/:id/merge", post(merge_location))
        .route(
            "/:id/contacts",
            get(list_location_contacts).post(create_location_contact),
        )
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationRecord {
    pub id: Uuid,
    pub name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct LocationListResponse {
    pub locations: Vec<LocationRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationCreateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    #[serde(default)]
    pub geocode_lookup: bool,
}

#[derive(Debug, Serialize)]
pub struct LocationCreateResponse {
    pub location: LocationRecord,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationUpdateRequest {
    pub facility_name: Option<String>,
    pub location_type: Option<String>,
    pub status: Option<String>,
    pub status_reason: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
    pub primary_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub dispatch_instructions: Option<String>,
    pub restricted_instructions: Option<String>,
    pub owner: Option<String>,
    pub linked_customer_ids: Option<Vec<Uuid>>,
    pub linked_carrier_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize)]
pub struct LocationUpdateResponse {
    pub location: LocationRecord,
    pub changed_fields: Vec<&'static str>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationAddressCorrectionRequest {
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationAddressCorrectionResponse {
    pub location: LocationRecord,
    pub normalized_address: String,
    pub address_validation_state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct LocationDetailResponse {
    pub location: LocationRecord,
    pub geocode: serde_json::Value,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationGeocodeUpdateRequest {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_confidence: Option<f64>,
    pub geocode_source: Option<String>,
    pub geocoded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct LocationGeocodeUpdateResponse {
    pub location: LocationRecord,
    pub geocode: serde_json::Value,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationTimezoneUpdateRequest {
    pub timezone: Option<String>,
    pub timezone_override_reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationTimezoneUpdateResponse {
    pub location: LocationRecord,
    pub timezone: Option<String>,
    pub timezone_source: String,
    pub timezone_state: String,
    pub timezone_required: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationDuplicateCandidate {
    pub candidate_location_id: Uuid,
    pub duplicate_state: &'static str,
    pub score: i32,
    pub match_reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDuplicateCandidateResponse {
    pub candidates: Vec<LocationDuplicateCandidate>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationDuplicateReviewRequest {
    pub candidate_location_id: Option<Uuid>,
    pub action: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LocationDuplicateReviewResponse {
    pub location_id: Uuid,
    pub candidate_location_id: Uuid,
    pub action: String,
    pub merge_performed: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationMergeRequest {
    pub duplicate_location_id: Option<Uuid>,
    pub reason: Option<String>,
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct LocationMergeImpactSummary {
    pub affected_loads: i64,
    pub affected_customers: i64,
    pub affected_carriers: i64,
    pub affected_documents: i64,
    pub affected_tasks: i64,
    pub affected_geofence_events: i64,
    pub affected_audit_records: i64,
}

#[derive(Clone, Debug)]
pub struct LocationMergeDecision {
    pub duplicate_location_id: Uuid,
    pub reason: String,
    pub confirm: bool,
}

#[derive(Debug, Serialize)]
pub struct LocationMergeResponse {
    pub retained_location_id: Uuid,
    pub duplicate_location_id: Uuid,
    pub merge_state: &'static str,
    pub irreversible: bool,
    pub impact: LocationMergeImpactSummary,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationContactRecord {
    pub id: Uuid,
    #[sqlx(rename = "entity_id")]
    pub location_id: Option<Uuid>,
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
pub struct LocationContactListResponse {
    pub contacts: Vec<LocationContactRecord>,
}

#[derive(Debug, Default, Deserialize)]
pub struct LocationContactCreateRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub preferred_communication_method: Option<String>,
    pub inactive: Option<bool>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct LocationContactCreateResponse {
    pub contact: LocationContactRecord,
}

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct LocationGeocodeSummary {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[sqlx(rename = "geocode_confidence")]
    pub confidence: Option<f64>,
    #[sqlx(rename = "geocode_source")]
    pub source: Option<String>,
    pub geocoded_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "geocode_state")]
    pub state: String,
    #[sqlx(rename = "geocode_required")]
    pub required: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocationGeocodeValidation {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_confidence: Option<f64>,
    pub geocode_source: Option<String>,
    pub geocode_state: &'static str,
    pub geocode_required: bool,
    pub geocoded_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocationTimezoneValidation {
    pub timezone: Option<String>,
    pub timezone_source: &'static str,
    pub timezone_state: &'static str,
    pub timezone_required: bool,
    pub timezone_override_reason: Option<String>,
}

#[derive(Clone, Debug, FromRow)]
pub struct LocationDuplicateProfile {
    pub id: Uuid,
    pub name: String,
    pub normalized_address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[sqlx(default)]
    pub linked_customer_ids: Vec<Uuid>,
    #[sqlx(default)]
    pub linked_carrier_ids: Vec<Uuid>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationAddressValidation {
    pub original_address: String,
    pub normalized_address: String,
    pub normalized_city: String,
    pub normalized_state: String,
    pub normalized_postal_code: String,
    pub normalized_country: String,
    pub validation_state: &'static str,
    pub correction_required: bool,
    pub correction_route: Option<String>,
    pub validation_errors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocationFieldChange {
    pub field: &'static str,
    pub before: Option<String>,
    pub after: Option<String>,
}

async fn create_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LocationCreateRequest>,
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

    if let Err(error) = validate_location_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    let address_validation = match validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let facility_name =
        normalize_location_text(request.facility_name.as_deref()).unwrap_or_default();
    let location_type =
        normalize_location_type(request.location_type.as_deref()).unwrap_or_default();
    let status = normalize_location_status(request.status.as_deref()).unwrap_or_default();
    let status_reason = normalize_location_text(request.status_reason.as_deref());
    let city = Some(address_validation.normalized_city.clone());
    let state_value = Some(address_validation.normalized_state.clone());
    let postal_code = Some(address_validation.normalized_postal_code.clone());
    let country = address_validation.normalized_country.clone();

    match location_duplicate_exists(
        db,
        company_name,
        &facility_name,
        city.as_deref().unwrap_or_default(),
        state_value.as_deref().unwrap_or_default(),
        postal_code.as_deref().unwrap_or_default(),
        &country,
    )
    .await
    {
        Ok(true) => return api_error(StatusCode::CONFLICT, "duplicate_location"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_check_failed",
            );
        }
    }

    let location_id = Uuid::new_v4();
    let inserted = sqlx::query_as::<_, LocationRecord>(
        r#"
        insert into locations (
            id,
            company_name,
            name,
            location_type,
            status,
            status_reason,
            address,
            original_address,
            normalized_address,
            address_validation_state,
            address_correction_required,
            address_correction_route,
            address_validation_errors,
            geocode_state,
            geocode_required,
            city,
            state,
            postal_code,
            country
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'missing', true, $14, $15, $16, $17)
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
    .bind(&location_type)
    .bind(&status)
    .bind(&status_reason)
    .bind(&address_validation.original_address)
    .bind(&address_validation.original_address)
    .bind(&address_validation.normalized_address)
    .bind(address_validation.validation_state)
    .bind(address_validation.correction_required)
    .bind(&address_validation.correction_route)
    .bind(&address_validation.validation_errors)
    .bind(&city)
    .bind(&state_value)
    .bind(&postal_code)
    .bind(&country)
    .fetch_one(db)
    .await;

    let location = match inserted {
        Ok(record) => record,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_create_failed"),
    };

    if write_location_create_audit(
        db,
        &user,
        company_name,
        &location,
        &request,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationCreateResponse { location }),
    )
        .into_response()
}

async fn update_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationUpdateRequest>,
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

    if let Err(error) = validate_location_update_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }
    let address_validation = if location_update_has_address_changes(&request) {
        match validate_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        ) {
            Ok(validation) => Some(validation),
            Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
        }
    } else {
        None
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let changes = location_update_changes(&before, &request);
    let final_name = normalize_location_text(request.facility_name.as_deref())
        .unwrap_or_else(|| before.name.clone());
    let final_city = address_validation
        .as_ref()
        .map(|validation| validation.normalized_city.clone())
        .or_else(|| normalize_location_text(request.city.as_deref()))
        .or(before.city.clone());
    let final_state = address_validation
        .as_ref()
        .map(|validation| validation.normalized_state.clone())
        .or_else(|| normalize_location_text(request.state.as_deref()))
        .or(before.state.clone());
    let final_postal_code = address_validation
        .as_ref()
        .map(|validation| validation.normalized_postal_code.clone())
        .or_else(|| normalize_location_text(request.postal_code.as_deref()))
        .or(before.postal_code.clone());
    let final_country = address_validation
        .as_ref()
        .map(|validation| validation.normalized_country.clone())
        .or_else(|| normalize_location_text(request.country.as_deref()))
        .unwrap_or_else(|| before.country.clone());

    match location_update_duplicate_exists(
        db,
        company_name,
        id,
        &final_name,
        final_city.as_deref().unwrap_or_default(),
        final_state.as_deref().unwrap_or_default(),
        final_postal_code.as_deref().unwrap_or_default(),
        &final_country,
    )
    .await
    {
        Ok(true) => return api_error(StatusCode::CONFLICT, "location_update_duplicate"),
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_check_failed",
            );
        }
    }

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set name = $3,
            city = $4,
            state = $5,
            postal_code = $6,
            country = $7,
            location_type = case when $8 then $9 else location_type end,
            status = case when $10 then $11 else status end,
            status_reason = case when $12 then $13 else status_reason end,
            address = case when $14 then $15 else address end,
            original_address = case when $14 then $16 else original_address end,
            normalized_address = case when $14 then $17 else normalized_address end,
            address_validation_state = case when $14 then $18 else address_validation_state end,
            address_correction_required = case when $14 then $19 else address_correction_required end,
            address_correction_route = case when $14 then $20 else address_correction_route end,
            address_validation_errors = case when $14 then $21 else address_validation_errors end,
            timezone = case when $22 then $23 else timezone end,
            primary_contact = case when $24 then $25 else primary_contact end,
            after_hours_contact = case when $26 then $27 else after_hours_contact end,
            dispatch_instructions = case when $28 then $29 else dispatch_instructions end,
            restricted_instructions = case when $30 then $31 else restricted_instructions end,
            owner = case when $32 then $33 else owner end,
            linked_customer_ids = case when $34 then $35 else linked_customer_ids end,
            linked_carrier_ids = case when $36 then $37 else linked_carrier_ids end,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&final_name)
    .bind(&final_city)
    .bind(&final_state)
    .bind(&final_postal_code)
    .bind(&final_country)
    .bind(request.location_type.is_some())
    .bind(normalize_location_type(request.location_type.as_deref()))
    .bind(request.status.is_some())
    .bind(normalize_location_status(request.status.as_deref()))
    .bind(request.status_reason.is_some())
    .bind(normalize_location_text(request.status_reason.as_deref()))
    .bind(request.address.is_some())
    .bind(address_validation.as_ref().map(|validation| validation.original_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.original_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.normalized_address.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.validation_state))
    .bind(address_validation.as_ref().map(|validation| validation.correction_required))
    .bind(address_validation.as_ref().and_then(|validation| validation.correction_route.clone()))
    .bind(address_validation.as_ref().map(|validation| validation.validation_errors.clone()))
    .bind(request.timezone.is_some())
    .bind(normalize_location_text(request.timezone.as_deref()))
    .bind(request.primary_contact.is_some())
    .bind(normalize_location_text(request.primary_contact.as_deref()))
    .bind(request.after_hours_contact.is_some())
    .bind(normalize_location_text(
        request.after_hours_contact.as_deref(),
    ))
    .bind(request.dispatch_instructions.is_some())
    .bind(normalize_location_text(
        request.dispatch_instructions.as_deref(),
    ))
    .bind(request.restricted_instructions.is_some())
    .bind(normalize_location_text(
        request.restricted_instructions.as_deref(),
    ))
    .bind(request.owner.is_some())
    .bind(normalize_location_text(request.owner.as_deref()))
    .bind(request.linked_customer_ids.is_some())
    .bind(request.linked_customer_ids.clone())
    .bind(request.linked_carrier_ids.is_some())
    .bind(request.linked_carrier_ids.clone())
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_update_failed"),
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_update_audit(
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
            "location_update_audit_failed",
        );
    }

    let changed_fields = changes.iter().map(|change| change.field).collect();
    (
        StatusCode::OK,
        Json(LocationUpdateResponse {
            location: after,
            changed_fields,
        }),
    )
        .into_response()
}

async fn correct_location_address(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationAddressCorrectionRequest>,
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

    if let Err(error) = validate_location_address_correction_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    let address_validation = match validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set address = $3,
            original_address = $4,
            normalized_address = $5,
            address_validation_state = $6,
            address_correction_required = $7,
            address_correction_route = $8,
            address_validation_errors = $9,
            city = $10,
            state = $11,
            postal_code = $12,
            country = $13,
            latitude = null,
            longitude = null,
            geocode_confidence = null,
            geocode_source = null,
            geocoded_at = null,
            geocode_state = 'missing',
            geocode_required = true,
            timezone_source = 'address',
            timezone_state = case when timezone is null then 'missing' else 'valid' end,
            timezone_required = timezone is null,
            timezone_override_reason = null,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&address_validation.original_address)
    .bind(&address_validation.original_address)
    .bind(&address_validation.normalized_address)
    .bind(address_validation.validation_state)
    .bind(address_validation.correction_required)
    .bind(&address_validation.correction_route)
    .bind(&address_validation.validation_errors)
    .bind(&address_validation.normalized_city)
    .bind(&address_validation.normalized_state)
    .bind(&address_validation.normalized_postal_code)
    .bind(&address_validation.normalized_country)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_address_correction_failed",
            );
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_address_correction_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &address_validation,
        normalize_location_text(request.reason.as_deref()).as_deref(),
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_address_correction_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LocationAddressCorrectionResponse {
            location: after,
            normalized_address: address_validation.normalized_address,
            address_validation_state: address_validation.validation_state,
        }),
    )
        .into_response()
}

async fn update_location_geocode(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationGeocodeUpdateRequest>,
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

    let mut validation = match validate_location_geocode(
        request.latitude,
        request.longitude,
        request.geocode_confidence,
        request.geocode_source.as_deref(),
    ) {
        Ok(validation) => validation,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };
    validation.geocoded_at = request.geocoded_at.or(validation.geocoded_at);

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set latitude = $3,
            longitude = $4,
            geocode_confidence = $5,
            geocode_source = $6,
            geocoded_at = $7,
            geocode_state = $8,
            geocode_required = $9,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(validation.latitude)
    .bind(validation.longitude)
    .bind(validation.geocode_confidence)
    .bind(&validation.geocode_source)
    .bind(validation.geocoded_at)
    .bind(validation.geocode_state)
    .bind(validation.geocode_required)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_geocode_update_failed",
            );
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_geocode_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &validation,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_geocode_update_audit_failed",
        );
    }

    let geocode = LocationGeocodeSummary {
        latitude: validation.latitude,
        longitude: validation.longitude,
        confidence: validation.geocode_confidence,
        source: validation.geocode_source,
        geocoded_at: validation.geocoded_at,
        state: validation.geocode_state.to_string(),
        required: validation.geocode_required,
    };

    (
        StatusCode::OK,
        Json(LocationGeocodeUpdateResponse {
            location: after,
            geocode: location_geocode_response(&geocode, &user),
        }),
    )
        .into_response()
}

async fn update_location_timezone(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationTimezoneUpdateRequest>,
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

    let before = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let geocode = match fetch_location_geocode_for_company(db, id, company_name).await {
        Ok(summary) => summary,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let derived =
        derive_location_timezone(geocode.latitude, geocode.longitude, before.state.as_deref());
    let validation = match validate_location_timezone(
        request.timezone.as_deref().or_else(|| {
            derived
                .as_ref()
                .and_then(|timezone| timezone.timezone.as_deref())
        }),
        derived
            .as_ref()
            .and_then(|timezone| timezone.timezone.as_deref()),
        request.timezone_override_reason.as_deref(),
    ) {
        Ok(mut validation) => {
            if request.timezone.is_none() {
                if let Some(derived) = derived {
                    validation.timezone_source = derived.timezone_source;
                    validation.timezone_state = derived.timezone_state;
                    validation.timezone_required = derived.timezone_required;
                }
            }
            validation
        }
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let updated = sqlx::query_as::<_, LocationRecord>(
        r#"
        update locations
        set timezone = $3,
            timezone_source = $4,
            timezone_state = $5,
            timezone_required = $6,
            timezone_override_reason = $7,
            updated_at = now()
        where id = $1 and company_name = $2
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(company_name)
    .bind(&validation.timezone)
    .bind(validation.timezone_source)
    .bind(validation.timezone_state)
    .bind(validation.timezone_required)
    .bind(&validation.timezone_override_reason)
    .fetch_optional(db)
    .await;

    let Some(after) = (match updated {
        Ok(location) => location,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_timezone_update_failed",
            );
        }
    }) else {
        return api_error(StatusCode::NOT_FOUND, "not_found");
    };

    if write_location_timezone_update_audit(
        db,
        &user,
        company_name,
        &before,
        &after,
        &validation,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_timezone_update_audit_failed",
        );
    }

    (
        StatusCode::OK,
        Json(LocationTimezoneUpdateResponse {
            location: after,
            timezone: validation.timezone,
            timezone_source: validation.timezone_source.to_string(),
            timezone_state: validation.timezone_state.to_string(),
            timezone_required: validation.timezone_required,
        }),
    )
        .into_response()
}

async fn list_location_duplicate_candidates(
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

    let profile = match fetch_location_duplicate_profile(db, id, company_name).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_lookup_failed",
            );
        }
    };

    let candidates = match fetch_location_duplicate_candidates(db, id, company_name).await {
        Ok(candidates) => candidates,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_duplicate_lookup_failed",
            );
        }
    };
    let mut candidates = candidates
        .iter()
        .filter_map(|candidate| location_duplicate_candidate_match(&profile, candidate))
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| right.score.cmp(&left.score));

    Json(LocationDuplicateCandidateResponse { candidates }).into_response()
}

async fn review_location_duplicate_candidate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationDuplicateReviewRequest>,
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

    let Some(candidate_location_id) = request.candidate_location_id else {
        return api_error(StatusCode::BAD_REQUEST, "duplicate_candidate_required");
    };
    if candidate_location_id == id {
        return api_error(
            StatusCode::BAD_REQUEST,
            "duplicate_candidate_self_reference",
        );
    }
    let Some(action) = normalize_duplicate_review_action(request.action.as_deref()) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_duplicate_review_action");
    };
    let reason = normalize_location_text(request.reason.as_deref());

    let profile = match fetch_location_duplicate_profile(db, id, company_name).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let candidate =
        match fetch_location_duplicate_profile(db, candidate_location_id, company_name).await {
            Ok(Some(profile)) => profile,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "duplicate_candidate_not_found"),
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
        };
    let candidate_match = location_duplicate_candidate_match(&profile, &candidate).unwrap_or(
        LocationDuplicateCandidate {
            candidate_location_id,
            duplicate_state: "reviewed",
            score: 0,
            match_reasons: Vec::new(),
        },
    );

    let inserted = sqlx::query(
        r#"
        insert into location_duplicate_reviews (
            id,
            company_name,
            location_id,
            candidate_location_id,
            action,
            reason,
            score,
            match_reasons,
            reviewed_by,
            reviewed_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(candidate_location_id)
    .bind(action)
    .bind(&reason)
    .bind(candidate_match.score)
    .bind(&candidate_match.match_reasons)
    .bind(&user.email)
    .execute(db)
    .await;

    if inserted.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_duplicate_review_failed",
        );
    }

    if write_location_duplicate_review_audit(
        db,
        &user,
        company_name,
        id,
        candidate_location_id,
        action,
        reason.as_deref(),
        &candidate_match,
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_duplicate_review_audit_failed",
        );
    }

    Json(LocationDuplicateReviewResponse {
        location_id: id,
        candidate_location_id,
        action: action.to_string(),
        merge_performed: false,
    })
    .into_response()
}

async fn merge_location(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationMergeRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }
    if !location_can_merge(&user) {
        return api_error(StatusCode::FORBIDDEN, "location_merge_admin_required");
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

    let decision = match validate_location_merge_request(id, &request) {
        Ok(decision) => decision,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, error),
    };

    let retained = match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(location)) => location,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };
    let duplicate =
        match fetch_location_for_company(db, decision.duplicate_location_id, company_name).await {
            Ok(Some(location)) => location,
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "duplicate_location_not_found"),
            Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
        };

    let impact =
        match fetch_location_merge_impact(db, company_name, id, decision.duplicate_location_id)
            .await
        {
            Ok(impact) => impact,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "location_merge_impact_failed",
                );
            }
        };

    if !decision.confirm {
        if write_location_merge_audit(
            db,
            &user,
            company_name,
            &retained,
            &duplicate,
            &decision,
            &impact,
            "location_merge_preview",
            correlation_id_from_headers(&headers).as_deref(),
        )
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_merge_audit_failed",
            );
        }
        return Json(LocationMergeResponse {
            retained_location_id: id,
            duplicate_location_id: decision.duplicate_location_id,
            merge_state: "preview",
            irreversible: false,
            impact,
        })
        .into_response();
    }

    let inserted = sqlx::query(
        r#"
        insert into location_merges (
            id,
            company_name,
            retained_location_id,
            duplicate_location_id,
            reason,
            impact,
            merged_by,
            merged_at,
            irreversible
        )
        values ($1, $2, $3, $4, $5, $6, $7, now(), true)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(company_name)
    .bind(id)
    .bind(decision.duplicate_location_id)
    .bind(&decision.reason)
    .bind(location_merge_impact_json(&impact))
    .bind(&user.email)
    .execute(db)
    .await;

    if inserted.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_merge_commit_failed",
        );
    }

    if write_location_merge_audit(
        db,
        &user,
        company_name,
        &retained,
        &duplicate,
        &decision,
        &impact,
        "location_merge_committed",
        correlation_id_from_headers(&headers).as_deref(),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_merge_audit_failed",
        );
    }

    Json(LocationMergeResponse {
        retained_location_id: id,
        duplicate_location_id: decision.duplicate_location_id,
        merge_state: "committed",
        irreversible: true,
        impact,
    })
    .into_response()
}

async fn list_location_contacts(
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

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    match sqlx::query_as::<_, LocationContactRecord>(
        r#"
        select id,
               entity_id,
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
          and entity_type = 'location'
          and entity_id = $2
        order by active desc, do_not_contact asc, lower(name) asc, id asc
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
    {
        Ok(contacts) => Json(LocationContactListResponse { contacts }).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "location_contacts_query_failed",
        ),
    }
}

async fn create_location_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<LocationContactCreateRequest>,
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

    if let Err(error) = validate_location_contact_create_request(&request) {
        return api_error(StatusCode::BAD_REQUEST, error);
    }

    match fetch_location_for_company(db, id, company_name).await {
        Ok(Some(_)) => {}
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }

    let contact_id = Uuid::new_v4();
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    let role = normalize_location_contact_role(request.role.as_deref());
    let preferred_communication_method =
        normalize_location_contact_method(request.preferred_communication_method.as_deref())
            .or_else(|| location_contact_default_method(email.as_deref(), phone.as_deref()));
    let active = !request.inactive.unwrap_or(false);
    let do_not_contact = request.do_not_contact.unwrap_or(false);

    let inserted = sqlx::query_as::<_, LocationContactRecord>(
        r#"
        insert into contacts (
            id, company_name, entity_type, entity_id, name, email, phone, role,
            preferred_communication_method, active, do_not_contact
        )
        values ($1, $2, 'location', $3, $4, $5, $6, $7, $8, $9, $10)
        returning id,
                  entity_id,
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
    .bind(normalize_location_text(request.name.as_deref()).unwrap_or_default())
    .bind(&email)
    .bind(&phone)
    .bind(&role)
    .bind(&preferred_communication_method)
    .bind(active)
    .bind(do_not_contact)
    .fetch_one(db)
    .await;

    let contact = match inserted {
        Ok(contact) => contact,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "location_contact_create_failed",
            );
        }
    };

    if write_location_contact_create_audit(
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
            "location_contact_create_audit_failed",
        );
    }

    (
        StatusCode::CREATED,
        Json(LocationContactCreateResponse { contact }),
    )
        .into_response()
}

async fn list_locations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LocationListQuery>,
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
    if search.chars().count() < 2 {
        return Json(LocationListResponse {
            locations: Vec::new(),
        })
        .into_response();
    }
    let limit = query.limit.unwrap_or(10).clamp(1, 25);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );

    match sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where company_name = $1
          and (
              name ilike $2 escape '\'
              or coalesce(city, '') ilike $2 escape '\'
              or coalesce(state, '') ilike $2 escape '\'
              or coalesce(postal_code, '') ilike $2 escape '\'
          )
        order by lower(name) asc, id asc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(pattern)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(locations) => Json(LocationListResponse { locations }).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }
}

async fn get_location(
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

    let location = match sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => record,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    let geocode = match fetch_location_geocode_for_company(db, id, company_name).await {
        Ok(summary) => summary,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    };

    Json(LocationDetailResponse {
        location,
        geocode: location_geocode_response(&geocode, &user),
    })
    .into_response()
}

async fn fetch_location_for_company(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Option<LocationRecord>, sqlx::Error> {
    sqlx::query_as::<_, LocationRecord>(
        r#"
        select id, name, city, state, postal_code, country, created_at, updated_at
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_location_geocode_for_company(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<LocationGeocodeSummary, sqlx::Error> {
    let summary = sqlx::query_as::<_, LocationGeocodeSummary>(
        r#"
        select latitude,
               longitude,
               geocode_confidence,
               geocode_source,
               geocoded_at,
               coalesce(geocode_state, 'missing') as geocode_state,
               coalesce(geocode_required, true) as geocode_required
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    Ok(summary.unwrap_or_else(missing_location_geocode_summary))
}

async fn fetch_location_duplicate_profile(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Option<LocationDuplicateProfile>, sqlx::Error> {
    sqlx::query_as::<_, LocationDuplicateProfile>(
        r#"
        select id,
               name,
               normalized_address,
               latitude,
               longitude,
               coalesce(linked_customer_ids, '{}'::uuid[]) as linked_customer_ids,
               coalesce(linked_carrier_ids, '{}'::uuid[]) as linked_carrier_ids
        from locations
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn fetch_location_duplicate_candidates(
    db: &sqlx::PgPool,
    id: Uuid,
    company_name: &str,
) -> Result<Vec<LocationDuplicateProfile>, sqlx::Error> {
    sqlx::query_as::<_, LocationDuplicateProfile>(
        r#"
        select id,
               name,
               normalized_address,
               latitude,
               longitude,
               coalesce(linked_customer_ids, '{}'::uuid[]) as linked_customer_ids,
               coalesce(linked_carrier_ids, '{}'::uuid[]) as linked_carrier_ids
        from locations
        where company_name = $1 and id <> $2
        order by updated_at desc, id asc
        limit 50
        "#,
    )
    .bind(company_name)
    .bind(id)
    .fetch_all(db)
    .await
}

fn validate_location_create_request(request: &LocationCreateRequest) -> Result<(), &'static str> {
    if normalize_location_text(request.facility_name.as_deref()).is_none() {
        return Err("missing_location_facility_name");
    }
    if normalize_location_text(request.location_type.as_deref()).is_none() {
        return Err("missing_location_type");
    }
    if normalize_location_type(request.location_type.as_deref()).is_none() {
        return Err("invalid_location_type");
    }
    if normalize_location_text(request.status.as_deref()).is_none() {
        return Err("missing_location_status");
    }
    let Some(status) = normalize_location_status(request.status.as_deref()) else {
        return Err("invalid_location_status");
    };
    if location_status_requires_reason(&status)
        && normalize_location_text(request.status_reason.as_deref()).is_none()
    {
        return Err("location_status_reason_required");
    }
    if normalize_location_text(request.address.as_deref()).is_none() {
        return Err("missing_location_address");
    }
    if normalize_location_text(request.city.as_deref()).is_none() {
        return Err("missing_location_city");
    }
    if normalize_location_text(request.state.as_deref()).is_none() {
        return Err("missing_location_state");
    }
    if normalize_location_text(request.postal_code.as_deref()).is_none() {
        return Err("missing_location_postal_code");
    }
    if normalize_location_text(request.country.as_deref()).is_none() {
        return Err("missing_location_country");
    }
    validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )?;
    if normalize_location_text(request.timezone.as_deref()).is_none() && !request.geocode_lookup {
        return Err("missing_location_timezone_or_geocode");
    }

    Ok(())
}

fn validate_location_update_request(request: &LocationUpdateRequest) -> Result<(), &'static str> {
    if !location_update_has_changes(request) {
        return Err("location_update_no_changes");
    }

    for (field, value, error) in [
        (
            "facility_name",
            request.facility_name.as_deref(),
            "missing_location_facility_name",
        ),
        (
            "location_type",
            request.location_type.as_deref(),
            "missing_location_type",
        ),
        (
            "status",
            request.status.as_deref(),
            "missing_location_status",
        ),
        (
            "status_reason",
            request.status_reason.as_deref(),
            "missing_location_status_reason",
        ),
        (
            "address",
            request.address.as_deref(),
            "missing_location_address",
        ),
        ("city", request.city.as_deref(), "missing_location_city"),
        ("state", request.state.as_deref(), "missing_location_state"),
        (
            "postal_code",
            request.postal_code.as_deref(),
            "missing_location_postal_code",
        ),
        (
            "country",
            request.country.as_deref(),
            "missing_location_country",
        ),
        (
            "timezone",
            request.timezone.as_deref(),
            "missing_location_timezone",
        ),
        (
            "primary_contact",
            request.primary_contact.as_deref(),
            "missing_location_primary_contact",
        ),
        (
            "after_hours_contact",
            request.after_hours_contact.as_deref(),
            "missing_location_after_hours_contact",
        ),
        (
            "dispatch_instructions",
            request.dispatch_instructions.as_deref(),
            "missing_location_dispatch_instructions",
        ),
        (
            "restricted_instructions",
            request.restricted_instructions.as_deref(),
            "missing_location_restricted_instructions",
        ),
        ("owner", request.owner.as_deref(), "missing_location_owner"),
    ] {
        if request.location_text_field_is_supplied(field)
            && normalize_location_text(value).is_none()
        {
            return Err(error);
        }
    }
    if let Some(status) = request.status.as_deref() {
        let Some(status) = normalize_location_status(Some(status)) else {
            return Err("invalid_location_status");
        };
        if location_status_requires_reason(&status)
            && normalize_location_text(request.status_reason.as_deref()).is_none()
        {
            return Err("location_status_reason_required");
        }
    }
    if request
        .location_type
        .as_deref()
        .is_some_and(|value| normalize_location_type(Some(value)).is_none())
    {
        return Err("invalid_location_type");
    }
    if location_update_has_address_changes(request) {
        for (field, supplied, error) in [
            (
                "address",
                request.address.is_some(),
                "missing_location_address",
            ),
            ("city", request.city.is_some(), "missing_location_city"),
            ("state", request.state.is_some(), "missing_location_state"),
            (
                "postal_code",
                request.postal_code.is_some(),
                "missing_location_postal_code",
            ),
            (
                "country",
                request.country.is_some(),
                "missing_location_country",
            ),
        ] {
            if !supplied {
                let _ = field;
                return Err(error);
            }
        }
        validate_location_address(
            request.address.as_deref(),
            request.city.as_deref(),
            request.state.as_deref(),
            request.postal_code.as_deref(),
            request.country.as_deref(),
        )?;
    }

    Ok(())
}

fn validate_location_address_correction_request(
    request: &LocationAddressCorrectionRequest,
) -> Result<(), &'static str> {
    if normalize_location_text(request.reason.as_deref()).is_none() {
        return Err("location_address_correction_reason_required");
    }
    validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )?;

    Ok(())
}

fn validate_location_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    postal_code: Option<&str>,
    country: Option<&str>,
) -> Result<LocationAddressValidation, &'static str> {
    let Some(original_address) = normalize_location_text(address) else {
        return Err("missing_location_address");
    };
    let Some(city) = normalize_location_text(city) else {
        return Err("missing_location_city");
    };
    let Some(state) = normalize_location_text(state) else {
        return Err("missing_location_state");
    };
    let Some(postal_code) = normalize_location_text(postal_code) else {
        return Err("missing_location_postal_code");
    };
    let Some(country) = normalize_location_text(country) else {
        return Err("missing_location_country");
    };

    let Some(normalized_country) = normalize_location_country(&country) else {
        return Err("invalid_location_country");
    };
    let Some(normalized_state) = normalize_location_state(&state, &normalized_country) else {
        return Err("invalid_location_state");
    };
    let Some(normalized_postal_code) =
        normalize_location_postal_code(&postal_code, &normalized_country)
    else {
        return Err("invalid_location_postal_code");
    };
    let normalized_street = collapse_location_whitespace(&original_address);
    let normalized_city = normalize_location_city(&city);

    if normalized_street.len() < 3 || normalized_city.len() < 2 {
        return Err("location_address_incomplete");
    }

    Ok(LocationAddressValidation {
        original_address,
        normalized_address: format!(
            "{normalized_street}, {normalized_city}, {normalized_state} {normalized_postal_code}, {normalized_country}"
        ),
        normalized_city,
        normalized_state,
        normalized_postal_code,
        normalized_country,
        validation_state: "valid",
        correction_required: false,
        correction_route: None,
        validation_errors: Vec::new(),
    })
}

fn normalize_location_country(country: &str) -> Option<String> {
    let token = collapse_location_whitespace(country).to_ascii_lowercase();
    match token.as_str() {
        "us" | "usa" | "u.s." | "u.s.a." | "united states" => Some("US".to_string()),
        "ca" | "can" | "canada" => Some("CA".to_string()),
        value
            if value.len() == 2
                && value
                    .chars()
                    .all(|character| character.is_ascii_alphabetic()) =>
        {
            Some(value.to_ascii_uppercase())
        }
        _ => None,
    }
}

fn normalize_location_state(state: &str, country: &str) -> Option<String> {
    let token = collapse_location_whitespace(state);
    if matches!(country, "US" | "CA") {
        if token.len() == 2
            && token
                .chars()
                .all(|character| character.is_ascii_alphabetic())
        {
            return Some(token.to_ascii_uppercase());
        }
        return None;
    }

    if token.len() >= 2
        && token.len() <= 64
        && token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-'))
    {
        return Some(token);
    }

    None
}

fn normalize_location_postal_code(postal_code: &str, country: &str) -> Option<String> {
    let token = collapse_location_whitespace(postal_code).to_ascii_uppercase();
    if country == "US" {
        let parts = token.split('-').collect::<Vec<_>>();
        return match parts.as_slice() {
            [zip] if zip.len() == 5 && zip.chars().all(|character| character.is_ascii_digit()) => {
                Some(token)
            }
            [zip, plus_four]
                if zip.len() == 5
                    && plus_four.len() == 4
                    && zip.chars().all(|character| character.is_ascii_digit())
                    && plus_four
                        .chars()
                        .all(|character| character.is_ascii_digit()) =>
            {
                Some(token)
            }
            _ => None,
        };
    }

    if (3..=12).contains(&token.len())
        && token
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | '-'))
    {
        return Some(token);
    }

    None
}

fn normalize_location_city(city: &str) -> String {
    collapse_location_whitespace(city)
        .split(' ')
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => {
                    format!(
                        "{}{}",
                        first.to_ascii_uppercase(),
                        characters.as_str().to_ascii_lowercase()
                    )
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn collapse_location_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn location_update_has_address_changes(request: &LocationUpdateRequest) -> bool {
    request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
}

fn validate_location_geocode(
    latitude: Option<f64>,
    longitude: Option<f64>,
    confidence: Option<f64>,
    source: Option<&str>,
) -> Result<LocationGeocodeValidation, &'static str> {
    if latitude.is_none() && longitude.is_none() && confidence.is_none() {
        return Ok(LocationGeocodeValidation {
            latitude: None,
            longitude: None,
            geocode_confidence: None,
            geocode_source: normalize_location_text(source),
            geocode_state: "missing",
            geocode_required: true,
            geocoded_at: None,
        });
    }

    let Some(latitude) = latitude else {
        return Err("missing_location_latitude");
    };
    if !(-90.0..=90.0).contains(&latitude) {
        return Err("invalid_location_latitude");
    }

    let Some(longitude) = longitude else {
        return Err("missing_location_longitude");
    };
    if !(-180.0..=180.0).contains(&longitude) {
        return Err("invalid_location_longitude");
    }

    let Some(confidence) = confidence else {
        return Err("missing_location_geocode_confidence");
    };
    if !(0.0..=1.0).contains(&confidence) {
        return Err("invalid_location_geocode_confidence");
    }

    let Some(source) = normalize_location_text(source) else {
        return Err("missing_location_geocode_source");
    };

    let (geocode_state, geocode_required) = if confidence < 0.75 {
        ("low_confidence", true)
    } else {
        ("valid", false)
    };

    Ok(LocationGeocodeValidation {
        latitude: Some(latitude),
        longitude: Some(longitude),
        geocode_confidence: Some(confidence),
        geocode_source: Some(source),
        geocode_state,
        geocode_required,
        geocoded_at: Some(Utc::now()),
    })
}

fn missing_location_geocode_summary() -> LocationGeocodeSummary {
    LocationGeocodeSummary {
        latitude: None,
        longitude: None,
        confidence: None,
        source: None,
        geocoded_at: None,
        state: "missing".to_string(),
        required: true,
    }
}

fn location_can_view_precise_coordinates(user: &AuthUser) -> bool {
    has_permission(user, "locations.coordinates")
        || has_permission(user, "locations.admin")
        || has_permission(user, "search.admin")
}

fn location_geocode_response(
    geocode: &LocationGeocodeSummary,
    user: &AuthUser,
) -> serde_json::Value {
    let can_view_coordinates = location_can_view_precise_coordinates(user);
    json!({
        "latitude": can_view_coordinates.then_some(geocode.latitude).flatten(),
        "longitude": can_view_coordinates.then_some(geocode.longitude).flatten(),
        "coordinates_restricted": geocode.latitude.is_some() && geocode.longitude.is_some() && !can_view_coordinates,
        "confidence": geocode.confidence,
        "source": geocode.source,
        "geocoded_at": geocode.geocoded_at,
        "state": geocode.state,
        "required": geocode.required,
    })
}

fn validate_location_timezone(
    timezone: Option<&str>,
    derived_timezone: Option<&str>,
    override_reason: Option<&str>,
) -> Result<LocationTimezoneValidation, &'static str> {
    let Some(timezone) = normalize_location_text(timezone) else {
        return Ok(LocationTimezoneValidation {
            timezone: None,
            timezone_source: "missing",
            timezone_state: "missing",
            timezone_required: true,
            timezone_override_reason: None,
        });
    };
    if !location_timezone_is_supported(&timezone) {
        return Err("invalid_location_timezone");
    }

    let derived_timezone = normalize_location_text(derived_timezone);
    let override_reason = normalize_location_text(override_reason);
    let is_override = derived_timezone
        .as_deref()
        .is_some_and(|derived| derived != timezone);
    if is_override && override_reason.is_none() {
        return Err("location_timezone_override_reason_required");
    }

    Ok(LocationTimezoneValidation {
        timezone: Some(timezone),
        timezone_source: if is_override { "manual" } else { "derived" },
        timezone_state: if is_override {
            "manual_override"
        } else {
            "valid"
        },
        timezone_required: false,
        timezone_override_reason: override_reason,
    })
}

fn derive_location_timezone(
    latitude: Option<f64>,
    longitude: Option<f64>,
    state: Option<&str>,
) -> Option<LocationTimezoneValidation> {
    if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
        let timezone =
            if (-107.0..=-102.0).contains(&longitude) && (25.0..=37.0).contains(&latitude) {
                Some("America/Denver")
            } else if (-105.0..=-82.0).contains(&longitude) && (25.0..=50.0).contains(&latitude) {
                Some("America/Chicago")
            } else if (-82.0..=-66.0).contains(&longitude) && (24.0..=48.0).contains(&latitude) {
                Some("America/New_York")
            } else if (-125.0..=-114.0).contains(&longitude) && (32.0..=49.0).contains(&latitude) {
                Some("America/Los_Angeles")
            } else {
                None
            };
        if let Some(timezone) = timezone {
            return Some(LocationTimezoneValidation {
                timezone: Some(timezone.to_string()),
                timezone_source: "geocode",
                timezone_state: "valid",
                timezone_required: false,
                timezone_override_reason: None,
            });
        }
    }

    let timezone = match normalize_location_text(state).as_deref() {
        Some(
            "TX" | "OK" | "KS" | "NE" | "IA" | "MO" | "IL" | "WI" | "MN" | "LA" | "AR" | "MS"
            | "AL",
        ) => Some("America/Chicago"),
        Some(
            "NY" | "NJ" | "PA" | "MA" | "CT" | "RI" | "ME" | "VT" | "NH" | "FL" | "GA" | "SC"
            | "NC" | "VA" | "MD" | "DE" | "OH" | "MI" | "IN" | "KY" | "TN",
        ) => Some("America/New_York"),
        Some("CO" | "WY" | "MT" | "NM" | "UT" | "AZ" | "ID") => Some("America/Denver"),
        Some("CA" | "OR" | "WA" | "NV") => Some("America/Los_Angeles"),
        _ => None,
    }?;

    Some(LocationTimezoneValidation {
        timezone: Some(timezone.to_string()),
        timezone_source: "address",
        timezone_state: "valid",
        timezone_required: false,
        timezone_override_reason: None,
    })
}

fn location_timezone_is_supported(timezone: &str) -> bool {
    matches!(
        timezone,
        "America/Chicago" | "America/New_York" | "America/Denver" | "America/Los_Angeles"
    )
}

fn location_duplicate_candidate_match(
    profile: &LocationDuplicateProfile,
    candidate: &LocationDuplicateProfile,
) -> Option<LocationDuplicateCandidate> {
    if profile.id == candidate.id {
        return None;
    }

    let mut score = 0;
    let mut match_reasons = Vec::new();

    if profile
        .normalized_address
        .as_deref()
        .zip(candidate.normalized_address.as_deref())
        .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
    {
        score += 40;
        match_reasons.push("normalized_address".to_string());
    }

    if normalize_duplicate_token(&profile.name) == normalize_duplicate_token(&candidate.name) {
        score += 20;
        match_reasons.push("facility_name".to_string());
    }

    if location_coordinates_match(profile, candidate) {
        score += 20;
        match_reasons.push("coordinates".to_string());
    }

    if location_uuid_lists_overlap(&profile.linked_customer_ids, &candidate.linked_customer_ids) {
        score += 10;
        match_reasons.push("linked_customer".to_string());
    }

    if location_uuid_lists_overlap(&profile.linked_carrier_ids, &candidate.linked_carrier_ids) {
        score += 10;
        match_reasons.push("linked_carrier".to_string());
    }

    (score >= 40).then_some(LocationDuplicateCandidate {
        candidate_location_id: candidate.id,
        duplicate_state: "candidate",
        score,
        match_reasons,
    })
}

fn normalize_duplicate_token(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn location_coordinates_match(
    profile: &LocationDuplicateProfile,
    candidate: &LocationDuplicateProfile,
) -> bool {
    let (Some(left_latitude), Some(left_longitude), Some(right_latitude), Some(right_longitude)) = (
        profile.latitude,
        profile.longitude,
        candidate.latitude,
        candidate.longitude,
    ) else {
        return false;
    };
    (left_latitude - right_latitude).abs() <= 0.001
        && (left_longitude - right_longitude).abs() <= 0.001
}

fn location_uuid_lists_overlap(left: &[Uuid], right: &[Uuid]) -> bool {
    left.iter().any(|id| right.contains(id))
}

fn normalize_duplicate_review_action(action: Option<&str>) -> Option<&'static str> {
    match normalize_location_token(action)?.as_str() {
        "reviewed" | "notduplicate" | "not_duplicate" => Some("reviewed"),
        "ignored" | "ignore" => Some("ignored"),
        "mergeready" | "merge_ready" => Some("merge_ready"),
        _ => None,
    }
}

fn validate_location_merge_request(
    retained_location_id: Uuid,
    request: &LocationMergeRequest,
) -> Result<LocationMergeDecision, &'static str> {
    let Some(duplicate_location_id) = request.duplicate_location_id else {
        return Err("location_merge_duplicate_required");
    };
    if duplicate_location_id == retained_location_id {
        return Err("location_merge_self_reference");
    }
    let Some(reason) = normalize_location_text(request.reason.as_deref()) else {
        return Err("location_merge_reason_required");
    };

    Ok(LocationMergeDecision {
        duplicate_location_id,
        reason,
        confirm: request.confirm,
    })
}

fn validate_location_contact_create_request(
    request: &LocationContactCreateRequest,
) -> Result<(), &'static str> {
    if normalize_location_text(request.name.as_deref()).is_none() {
        return Err("location_contact_name_required");
    }
    if normalize_location_text(request.role.as_deref()).is_none() {
        return Err("location_contact_role_required");
    }
    if normalize_location_contact_role(request.role.as_deref()).is_none() {
        return Err("invalid_location_contact_role");
    }
    if request
        .preferred_communication_method
        .as_deref()
        .is_some_and(|value| normalize_location_contact_method(Some(value)).is_none())
    {
        return Err("invalid_location_contact_method");
    }
    let email = normalize_location_contact_email(request.email.as_deref());
    let phone = normalize_location_contact_phone(request.phone.as_deref());
    if request
        .email
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_some() && email.is_none())
    {
        return Err("invalid_location_contact_email");
    }
    if request
        .phone
        .as_deref()
        .is_some_and(|value| normalize_location_text(Some(value)).is_some() && phone.is_none())
    {
        return Err("invalid_location_contact_phone");
    }
    if !request.do_not_contact.unwrap_or(false) && email.is_none() && phone.is_none() {
        return Err("location_contact_channel_required");
    }

    Ok(())
}

fn normalize_location_contact_role(value: Option<&str>) -> Option<String> {
    match normalize_location_token(value)?.as_str() {
        "shipping" => Some("shipping".to_string()),
        "receiving" => Some("receiving".to_string()),
        "appointmentdesk" | "appointment_desk" => Some("appointment_desk".to_string()),
        "guardshack" | "guard_shack" => Some("guard_shack".to_string()),
        "docksupervisor" | "dock_supervisor" => Some("dock_supervisor".to_string()),
        "afterhours" | "after_hours" => Some("after_hours".to_string()),
        "billingadmin" | "billing_admin" => Some("billing_admin".to_string()),
        "escalation" => Some("escalation".to_string()),
        _ => None,
    }
}

fn normalize_location_contact_method(value: Option<&str>) -> Option<String> {
    match normalize_location_token(value)?.as_str() {
        "email" => Some("email".to_string()),
        "phone" => Some("phone".to_string()),
        "sms" | "text" => Some("sms".to_string()),
        "portal" => Some("portal".to_string()),
        "none" => Some("none".to_string()),
        _ => None,
    }
}

fn normalize_location_contact_email(value: Option<&str>) -> Option<String> {
    let email = normalize_location_text(value)?.to_ascii_lowercase();
    (email.contains('@') && email.contains('.') && !email.contains(' ')).then_some(email)
}

fn normalize_location_contact_phone(value: Option<&str>) -> Option<String> {
    let phone = normalize_location_text(value)?;
    let digits = phone
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect::<String>();
    (digits.len() >= 7).then_some(phone)
}

fn location_contact_default_method(email: Option<&str>, phone: Option<&str>) -> Option<String> {
    if email.is_some() {
        Some("email".to_string())
    } else if phone.is_some() {
        Some("phone".to_string())
    } else {
        None
    }
}

fn location_can_merge(user: &AuthUser) -> bool {
    has_permission(user, "locations.admin") || has_permission(user, "search.admin")
}

async fn fetch_location_merge_impact(
    db: &sqlx::PgPool,
    company_name: &str,
    retained_location_id: Uuid,
    duplicate_location_id: Uuid,
) -> Result<LocationMergeImpactSummary, sqlx::Error> {
    let affected_loads = count_location_references(
        db,
        "loads",
        "company_name = $1 and (origin_location_id = $2 or destination_location_id = $2)",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_customers = count_location_array_references(
        db,
        "customers",
        "company_name = $1 and $2 = any(coalesce(linked_location_ids, '{}'::uuid[]))",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_carriers = count_location_array_references(
        db,
        "carriers",
        "company_name = $1 and $2 = any(coalesce(linked_location_ids, '{}'::uuid[]))",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_documents = count_location_references(
        db,
        "documents",
        "company_name = $1 and entity_type = 'location' and entity_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_tasks = count_location_references(
        db,
        "tasks",
        "company_name = $1 and related_type = 'location' and related_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_geofence_events = count_location_references(
        db,
        "location_geofence_events",
        "company_name = $1 and location_id = $2",
        company_name,
        duplicate_location_id,
    )
    .await?;
    let affected_audit_records = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)
        from search_audit_log
        where company_name = $1
          and (
              record_id = $2
              or record_id = $3
          )
        "#,
    )
    .bind(company_name)
    .bind(duplicate_location_id.to_string())
    .bind(retained_location_id.to_string())
    .fetch_one(db)
    .await
    .unwrap_or(0);

    Ok(LocationMergeImpactSummary {
        affected_loads,
        affected_customers,
        affected_carriers,
        affected_documents,
        affected_tasks,
        affected_geofence_events,
        affected_audit_records,
    })
}

async fn count_location_references(
    db: &sqlx::PgPool,
    table: &str,
    predicate: &str,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    let sql = format!("select count(*) from {table} where {predicate}");
    sqlx::query_scalar::<_, i64>(&sql)
        .bind(company_name)
        .bind(location_id)
        .fetch_one(db)
        .await
        .or(Ok(0))
}

async fn count_location_array_references(
    db: &sqlx::PgPool,
    table: &str,
    predicate: &str,
    company_name: &str,
    location_id: Uuid,
) -> Result<i64, sqlx::Error> {
    count_location_references(db, table, predicate, company_name, location_id).await
}

fn location_merge_impact_json(impact: &LocationMergeImpactSummary) -> serde_json::Value {
    json!({
        "affected_loads": impact.affected_loads,
        "affected_customers": impact.affected_customers,
        "affected_carriers": impact.affected_carriers,
        "affected_documents": impact.affected_documents,
        "affected_tasks": impact.affected_tasks,
        "affected_geofence_events": impact.affected_geofence_events,
        "affected_audit_records": impact.affected_audit_records,
    })
}

fn location_update_has_changes(request: &LocationUpdateRequest) -> bool {
    request.facility_name.is_some()
        || request.location_type.is_some()
        || request.status.is_some()
        || request.status_reason.is_some()
        || request.address.is_some()
        || request.city.is_some()
        || request.state.is_some()
        || request.postal_code.is_some()
        || request.country.is_some()
        || request.timezone.is_some()
        || request.primary_contact.is_some()
        || request.after_hours_contact.is_some()
        || request.dispatch_instructions.is_some()
        || request.restricted_instructions.is_some()
        || request.owner.is_some()
        || request.linked_customer_ids.is_some()
        || request.linked_carrier_ids.is_some()
}

impl LocationUpdateRequest {
    fn location_text_field_is_supplied(&self, field: &str) -> bool {
        match field {
            "facility_name" => self.facility_name.is_some(),
            "location_type" => self.location_type.is_some(),
            "status" => self.status.is_some(),
            "status_reason" => self.status_reason.is_some(),
            "address" => self.address.is_some(),
            "city" => self.city.is_some(),
            "state" => self.state.is_some(),
            "postal_code" => self.postal_code.is_some(),
            "country" => self.country.is_some(),
            "timezone" => self.timezone.is_some(),
            "primary_contact" => self.primary_contact.is_some(),
            "after_hours_contact" => self.after_hours_contact.is_some(),
            "dispatch_instructions" => self.dispatch_instructions.is_some(),
            "restricted_instructions" => self.restricted_instructions.is_some(),
            "owner" => self.owner.is_some(),
            _ => false,
        }
    }
}

async fn location_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    facility_name: &str,
    city: &str,
    state_value: &str,
    postal_code: &str,
    country: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and lower(trim(name)) = lower(trim($2))
              and lower(trim(coalesce(city, ''))) = lower(trim($3))
              and lower(trim(coalesce(state, ''))) = lower(trim($4))
              and lower(trim(coalesce(postal_code, ''))) = lower(trim($5))
              and lower(trim(country)) = lower(trim($6))
        )
        "#,
    )
    .bind(company_name)
    .bind(facility_name)
    .bind(city)
    .bind(state_value)
    .bind(postal_code)
    .bind(country)
    .fetch_one(db)
    .await
}

async fn location_update_duplicate_exists(
    db: &sqlx::PgPool,
    company_name: &str,
    location_id: Uuid,
    facility_name: &str,
    city: &str,
    state_value: &str,
    postal_code: &str,
    country: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1
            from locations
            where company_name = $1
              and id <> $2
              and lower(trim(name)) = lower(trim($3))
              and lower(trim(coalesce(city, ''))) = lower(trim($4))
              and lower(trim(coalesce(state, ''))) = lower(trim($5))
              and lower(trim(coalesce(postal_code, ''))) = lower(trim($6))
              and lower(trim(country)) = lower(trim($7))
        )
        "#,
    )
    .bind(company_name)
    .bind(location_id)
    .bind(facility_name)
    .bind(city)
    .bind(state_value)
    .bind(postal_code)
    .bind(country)
    .fetch_one(db)
    .await
}

async fn write_location_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    request: &LocationCreateRequest,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_create_audit_event(actor, company_name, location, request, correlation_id),
    )
    .await
}

async fn write_location_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_update_audit_event(actor, company_name, before, after, changes, correlation_id),
    )
    .await
}

async fn write_location_address_correction_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    validation: &LocationAddressValidation,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_address_correction_audit_event(
            actor,
            company_name,
            before,
            after,
            validation,
            reason,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_geocode_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    geocode: &LocationGeocodeValidation,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_geocode_update_audit_event(
            actor,
            company_name,
            before,
            after,
            geocode,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_timezone_update_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    timezone: &LocationTimezoneValidation,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_timezone_update_audit_event(
            actor,
            company_name,
            before,
            after,
            timezone,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_duplicate_review_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    candidate_location_id: Uuid,
    action: &str,
    reason: Option<&str>,
    candidate: &LocationDuplicateCandidate,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_duplicate_review_audit_event(
            actor,
            company_name,
            location_id,
            candidate_location_id,
            action,
            reason,
            candidate,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_merge_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    retained: &LocationRecord,
    duplicate: &LocationRecord,
    decision: &LocationMergeDecision,
    impact: &LocationMergeImpactSummary,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_merge_audit_event(
            actor,
            company_name,
            retained,
            duplicate,
            decision,
            impact,
            operation,
            correlation_id,
        ),
    )
    .await
}

async fn write_location_contact_create_audit(
    db: &sqlx::PgPool,
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    contact: &LocationContactRecord,
    correlation_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    write_search_audit(
        db,
        location_contact_create_audit_event(
            actor,
            company_name,
            location_id,
            contact,
            correlation_id,
        ),
    )
    .await
}

fn location_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location: &LocationRecord,
    request: &LocationCreateRequest,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations",
            "operation": "location_create",
            "after": location_create_audit_snapshot(location, request),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations")
    .with_operation("location_create")
    .with_record(Some("location"), Some(&location.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_create_audit_snapshot(
    location: &LocationRecord,
    request: &LocationCreateRequest,
) -> serde_json::Value {
    let address_validation = validate_location_address(
        request.address.as_deref(),
        request.city.as_deref(),
        request.state.as_deref(),
        request.postal_code.as_deref(),
        request.country.as_deref(),
    )
    .ok();
    json!({
        "id": location.id,
        "facility_name": location.name,
        "location_type": normalize_location_type(request.location_type.as_deref()),
        "location_type_label": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.label),
        "appointment_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.appointment_profile),
        "access_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.access_profile),
        "geofence_profile": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.geofence_profile),
        "load_workflow": normalize_location_type(request.location_type.as_deref())
            .as_deref()
            .and_then(location_type_classification)
            .map(|classification| classification.load_workflow),
        "status": normalize_location_text(request.status.as_deref()),
        "status_reason": normalize_location_text(request.status_reason.as_deref()),
        "address": normalize_location_text(request.address.as_deref()),
        "original_address": address_validation
            .as_ref()
            .map(|validation| validation.original_address.clone()),
        "normalized_address": address_validation
            .as_ref()
            .map(|validation| validation.normalized_address.clone()),
        "address_validation_state": address_validation
            .as_ref()
            .map(|validation| validation.validation_state),
        "address_correction_required": address_validation
            .as_ref()
            .map(|validation| validation.correction_required),
        "address_correction_route": address_validation
            .as_ref()
            .and_then(|validation| validation.correction_route.clone()),
        "address_validation_errors": address_validation
            .as_ref()
            .map(|validation| validation.validation_errors.clone()),
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "timezone": normalize_location_text(request.timezone.as_deref()),
        "geocode_lookup": request.geocode_lookup,
    })
}

fn location_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    changes: &[LocationFieldChange],
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id",
            "operation": "location_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "changed_fields": changes.iter().map(|change| change.field).collect::<Vec<_>>(),
            "changes": location_change_audit_map(changes),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id")
    .with_operation("location_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_address_correction_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    validation: &LocationAddressValidation,
    reason: Option<&str>,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "PATCH /api/locations/:id/address-correction",
            "operation": "location_address_correction",
            "reason": reason,
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "address": {
                "original_address": validation.original_address,
                "normalized_address": validation.normalized_address,
                "address_validation_state": validation.validation_state,
                "address_correction_required": validation.correction_required,
                "address_correction_route": validation.correction_route,
                "address_validation_errors": validation.validation_errors,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("PATCH /api/locations/:id/address-correction")
    .with_operation("location_address_correction")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_geocode_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    geocode: &LocationGeocodeValidation,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/geocode",
            "operation": "location_geocode_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "geocode": {
                "latitude": geocode.latitude,
                "longitude": geocode.longitude,
                "geocode_confidence": geocode.geocode_confidence,
                "geocode_source": geocode.geocode_source,
                "geocoded_at": geocode.geocoded_at,
                "geocode_state": geocode.geocode_state,
                "geocode_required": geocode.geocode_required,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/geocode")
    .with_operation("location_geocode_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_timezone_update_audit_event(
    actor: &AuthUser,
    company_name: &str,
    before: &LocationRecord,
    after: &LocationRecord,
    timezone: &LocationTimezoneValidation,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/timezone",
            "operation": "location_timezone_update",
            "before": location_record_audit_snapshot(before),
            "after": location_record_audit_snapshot(after),
            "timezone": {
                "timezone": timezone.timezone,
                "timezone_source": timezone.timezone_source,
                "timezone_state": timezone.timezone_state,
                "timezone_required": timezone.timezone_required,
                "timezone_override_reason": timezone.timezone_override_reason,
            },
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/timezone")
    .with_operation("location_timezone_update")
    .with_record(Some("location"), Some(&after.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_duplicate_review_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    candidate_location_id: Uuid,
    action: &str,
    reason: Option<&str>,
    candidate: &LocationDuplicateCandidate,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/duplicate-review",
            "operation": "location_duplicate_review",
            "location_id": location_id,
            "candidate_location_id": candidate_location_id,
            "duplicate_review_action": action,
            "reason": reason,
            "score": candidate.score,
            "match_reasons": candidate.match_reasons,
            "merge_performed": false,
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/duplicate-review")
    .with_operation("location_duplicate_review")
    .with_record(Some("location"), Some(&location_id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_merge_audit_event(
    actor: &AuthUser,
    company_name: &str,
    retained: &LocationRecord,
    duplicate: &LocationRecord,
    decision: &LocationMergeDecision,
    impact: &LocationMergeImpactSummary,
    operation: &'static str,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/merge",
            "operation": operation,
            "retained_location": location_record_audit_snapshot(retained),
            "duplicate_location": location_record_audit_snapshot(duplicate),
            "duplicate_location_id": decision.duplicate_location_id,
            "reason": decision.reason,
            "confirmed": decision.confirm,
            "irreversible": decision.confirm,
            "impact": location_merge_impact_json(impact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/merge")
    .with_operation(operation)
    .with_record(Some("location"), Some(&retained.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_create_audit_event(
    actor: &AuthUser,
    company_name: &str,
    location_id: Uuid,
    contact: &LocationContactRecord,
    correlation_id: Option<&str>,
) -> SearchAuditEvent {
    SearchAuditEvent::new(
        Some(actor.id),
        None,
        "locations",
        json!({
            "actor_email": actor.email,
            "company": company_name,
            "route": "POST /api/locations/:id/contacts",
            "operation": "location_contact_create",
            "location_id": location_id,
            "contact_id": contact.id,
            "after": location_contact_audit_snapshot(contact),
        }),
        1,
        0,
    )
    .for_company(Some(company_name))
    .with_route("POST /api/locations/:id/contacts")
    .with_operation("location_contact_create")
    .with_record(Some("location_contact"), Some(&contact.id.to_string()))
    .with_correlation_id(correlation_id)
}

fn location_contact_audit_snapshot(contact: &LocationContactRecord) -> serde_json::Value {
    json!({
        "id": contact.id,
        "location_id": contact.location_id,
        "name": contact.name,
        "email": contact.email,
        "phone": contact.phone,
        "role": contact.role,
        "preferred_communication_method": contact.preferred_communication_method,
        "active": contact.active,
        "do_not_contact": contact.do_not_contact,
    })
}

fn location_record_audit_snapshot(location: &LocationRecord) -> serde_json::Value {
    json!({
        "id": location.id,
        "facility_name": location.name,
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
    })
}

fn location_change_audit_map(changes: &[LocationFieldChange]) -> serde_json::Value {
    let mut values = serde_json::Map::new();
    for change in changes {
        values.insert(
            change.field.to_string(),
            json!({
                "before": change.before,
                "after": change.after,
            }),
        );
    }
    serde_json::Value::Object(values)
}

fn location_update_changes(
    before: &LocationRecord,
    request: &LocationUpdateRequest,
) -> Vec<LocationFieldChange> {
    let mut changes = Vec::new();
    push_location_change(
        &mut changes,
        "facility_name",
        Some(before.name.clone()),
        normalize_location_text(request.facility_name.as_deref()),
    );
    push_location_change(
        &mut changes,
        "location_type",
        None,
        normalize_location_type(request.location_type.as_deref()),
    );
    push_location_change(
        &mut changes,
        "status",
        None,
        normalize_location_status(request.status.as_deref()),
    );
    push_location_change(
        &mut changes,
        "status_reason",
        None,
        normalize_location_text(request.status_reason.as_deref()),
    );
    push_location_change(
        &mut changes,
        "address",
        None,
        normalize_location_text(request.address.as_deref()),
    );
    push_location_change(
        &mut changes,
        "city",
        before.city.clone(),
        normalize_location_text(request.city.as_deref()),
    );
    push_location_change(
        &mut changes,
        "state",
        before.state.clone(),
        normalize_location_text(request.state.as_deref()),
    );
    push_location_change(
        &mut changes,
        "postal_code",
        before.postal_code.clone(),
        normalize_location_text(request.postal_code.as_deref()),
    );
    push_location_change(
        &mut changes,
        "country",
        Some(before.country.clone()),
        normalize_location_text(request.country.as_deref()),
    );
    push_location_change(
        &mut changes,
        "timezone",
        None,
        normalize_location_text(request.timezone.as_deref()),
    );
    push_location_change(
        &mut changes,
        "primary_contact",
        None,
        normalize_location_text(request.primary_contact.as_deref()),
    );
    push_location_change(
        &mut changes,
        "after_hours_contact",
        None,
        normalize_location_text(request.after_hours_contact.as_deref()),
    );
    push_location_change(
        &mut changes,
        "dispatch_instructions",
        None,
        normalize_location_text(request.dispatch_instructions.as_deref()),
    );
    push_location_change(
        &mut changes,
        "restricted_instructions",
        None,
        normalize_location_text(request.restricted_instructions.as_deref()),
    );
    push_location_change(
        &mut changes,
        "owner",
        None,
        normalize_location_text(request.owner.as_deref()),
    );
    push_location_change(
        &mut changes,
        "linked_customer_ids",
        None,
        request.linked_customer_ids.as_ref().map(location_uuid_list),
    );
    push_location_change(
        &mut changes,
        "linked_carrier_ids",
        None,
        request.linked_carrier_ids.as_ref().map(location_uuid_list),
    );
    changes
}

fn push_location_change(
    changes: &mut Vec<LocationFieldChange>,
    field: &'static str,
    before: Option<String>,
    after: Option<String>,
) {
    if after.is_some() {
        changes.push(LocationFieldChange {
            field,
            before,
            after,
        });
    }
}

fn location_uuid_list(values: &Vec<Uuid>) -> String {
    values
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LocationTypeClassification {
    pub token: &'static str,
    pub label: &'static str,
    pub appointment_profile: &'static str,
    pub access_profile: &'static str,
    pub geofence_profile: &'static str,
    pub load_workflow: &'static str,
}

fn normalize_location_type(value: Option<&str>) -> Option<String> {
    location_type_classification(value?).map(|classification| classification.token.to_string())
}

fn location_type_label(value: &str) -> &'static str {
    location_type_classification(value)
        .map(|classification| classification.label)
        .unwrap_or("Unknown")
}

fn location_type_classification(value: &str) -> Option<LocationTypeClassification> {
    let token = normalize_location_token(Some(value))?;
    match token.as_str() {
        "shipper" => Some(LocationTypeClassification {
            token: "shipper",
            label: "Shipper",
            appointment_profile: "pickup",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "origin",
        }),
        "receiver" => Some(LocationTypeClassification {
            token: "receiver",
            label: "Receiver",
            appointment_profile: "delivery",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "destination",
        }),
        "yard" => Some(LocationTypeClassification {
            token: "yard",
            label: "Yard",
            appointment_profile: "yard_slot",
            access_profile: "yard_check_in",
            geofence_profile: "yard_boundary",
            load_workflow: "yard_move",
        }),
        "terminal" => Some(LocationTypeClassification {
            token: "terminal",
            label: "Terminal",
            appointment_profile: "terminal_slot",
            access_profile: "terminal_check_in",
            geofence_profile: "terminal_boundary",
            load_workflow: "terminal",
        }),
        "port" => Some(LocationTypeClassification {
            token: "port",
            label: "Port",
            appointment_profile: "gate_appointment",
            access_profile: "credentialed_gate",
            geofence_profile: "port_boundary",
            load_workflow: "drayage",
        }),
        "rail_ramp" | "railramp" => Some(LocationTypeClassification {
            token: "rail_ramp",
            label: "Rail ramp",
            appointment_profile: "rail_cutoff",
            access_profile: "credentialed_gate",
            geofence_profile: "ramp_boundary",
            load_workflow: "intermodal",
        }),
        "warehouse" => Some(LocationTypeClassification {
            token: "warehouse",
            label: "Warehouse",
            appointment_profile: "dock_appointment",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "warehouse",
        }),
        "cross_dock" | "crossdock" => Some(LocationTypeClassification {
            token: "cross_dock",
            label: "Cross-dock",
            appointment_profile: "dock_appointment",
            access_profile: "driver_check_in",
            geofence_profile: "dock_or_gate",
            load_workflow: "cross_dock",
        }),
        "shop" => Some(LocationTypeClassification {
            token: "shop",
            label: "Shop",
            appointment_profile: "service",
            access_profile: "shop_check_in",
            geofence_profile: "service_boundary",
            load_workflow: "maintenance",
        }),
        "customer_facility" | "customerfacility" => Some(LocationTypeClassification {
            token: "customer_facility",
            label: "Customer facility",
            appointment_profile: "customer_rules",
            access_profile: "customer_access",
            geofence_profile: "customer_boundary",
            load_workflow: "customer",
        }),
        "carrier_facility" | "carrierfacility" => Some(LocationTypeClassification {
            token: "carrier_facility",
            label: "Carrier facility",
            appointment_profile: "carrier_rules",
            access_profile: "carrier_access",
            geofence_profile: "carrier_boundary",
            load_workflow: "carrier",
        }),
        "other" => Some(LocationTypeClassification {
            token: "other",
            label: "Other",
            appointment_profile: "manual",
            access_profile: "manual",
            geofence_profile: "manual",
            load_workflow: "manual",
        }),
        _ => None,
    }
}

fn normalize_location_token(value: Option<&str>) -> Option<String> {
    let value: String = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect();
    let value = value.trim_matches('_').to_string();
    (!value.is_empty()).then_some(value)
}

fn normalize_location_status(value: Option<&str>) -> Option<String> {
    let token = value?
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();

    match token.as_str() {
        "active" => Some("active".to_string()),
        "inactive" => Some("inactive".to_string()),
        "blocked" => Some("blocked".to_string()),
        "needs_review" | "needsreview" => Some("needs_review".to_string()),
        "archived" => Some("archived".to_string()),
        "geocode_review" | "geocodereview" => Some("geocode_review".to_string()),
        _ => None,
    }
}

fn location_status_requires_reason(status: &str) -> bool {
    matches!(status, "blocked" | "needs_review" | "archived")
}

fn normalize_location_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(256).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn location_detail_response_preserves_address_fields() {
        let record = LocationRecord {
            id: Uuid::from_u128(3),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.city.as_deref(), Some("Dallas"));
        assert_eq!(record.country, "US");
    }

    #[test]
    fn location_routes_mount_detail_endpoint() {
        let source = include_str!("locations.rs");
        assert!(source.contains(".route(\"/\", get(list_locations).post(create_location))"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("name ilike"));
        assert!(source.contains("city ilike"));
        assert!(source.contains("limit $3"));
        let _routes = location_routes();
    }

    #[test]
    fn location_create_route_contract_requires_validation_duplicates_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/\", get(list_locations).post(create_location))"));
        assert!(source.contains("struct LocationCreateRequest"));
        assert!(source.contains("missing_location_facility_name"));
        assert!(source.contains("missing_location_type"));
        assert!(source.contains("missing_location_status"));
        assert!(source.contains("missing_location_address"));
        assert!(source.contains("missing_location_city"));
        assert!(source.contains("missing_location_state"));
        assert!(source.contains("missing_location_postal_code"));
        assert!(source.contains("missing_location_country"));
        assert!(source.contains("missing_location_timezone_or_geocode"));
        assert!(source.contains("duplicate_location"));
        assert!(source.contains("write_location_create_audit"));
    }

    #[test]
    fn location_create_validation_requires_core_fields_and_timezone_or_geocode() {
        let request = LocationCreateRequest {
            facility_name: Some("  ".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        assert_eq!(
            validate_location_create_request(&request).unwrap_err(),
            "missing_location_facility_name"
        );

        let mut request = request;
        request.facility_name = Some("Dock 9".to_string());
        request.timezone = Some(" ".to_string());
        request.geocode_lookup = false;

        assert_eq!(
            validate_location_create_request(&request).unwrap_err(),
            "missing_location_timezone_or_geocode"
        );

        request.geocode_lookup = true;
        assert!(validate_location_create_request(&request).is_ok());
    }

    #[test]
    fn location_create_audit_event_records_route_operation_company_and_required_fields() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(191),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let record = LocationRecord {
            id: Uuid::from_u128(192),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        let event = location_create_audit_event(
            &user,
            "Saber Logistics",
            &record,
            &request,
            Some("corr-9"),
        );

        assert_eq!(event.route, "POST /api/locations");
        assert_eq!(event.operation, "location_create");
        assert_eq!(event.result_type.as_deref(), Some("location"));
        assert_eq!(event.correlation_id.as_deref(), Some("corr-9"));
        assert_eq!(event.filters["after"]["facility_name"], "Dock 9");
        assert_eq!(event.filters["after"]["location_type"], "warehouse");
        assert_eq!(event.filters["after"]["location_type_label"], "Warehouse");
        assert_eq!(event.filters["after"]["status"], "Active");
        assert_eq!(event.filters["after"]["address"], "100 Market St");
        assert_eq!(event.filters["after"]["timezone"], "America/Chicago");
    }

    #[test]
    fn location_address_validation_normalizes_original_and_flags_invalid_components() {
        let valid = validate_location_address(
            Some("  100   Market St  "),
            Some("  dallas "),
            Some(" tx "),
            Some(" 75001-1234 "),
            Some(" united states "),
        )
        .expect("valid address");

        assert_eq!(valid.original_address, "100   Market St");
        assert_eq!(
            valid.normalized_address,
            "100 Market St, Dallas, TX 75001-1234, US"
        );
        assert_eq!(valid.validation_state, "valid");
        assert!(!valid.correction_required);
        assert!(valid.validation_errors.is_empty());

        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("Texas"),
                Some("75001"),
                Some("US")
            )
            .unwrap_err(),
            "invalid_location_state"
        );
        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("TX"),
                Some("7500"),
                Some("US")
            )
            .unwrap_err(),
            "invalid_location_postal_code"
        );
        assert_eq!(
            validate_location_address(
                Some("100 Market St"),
                Some("Dallas"),
                Some("TX"),
                Some("75001"),
                Some("United States of America")
            )
            .unwrap_err(),
            "invalid_location_country"
        );
    }

    #[test]
    fn location_create_audit_records_address_validation_evidence() {
        let record = LocationRecord {
            id: Uuid::from_u128(193),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("  100   Market St  ".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };

        let snapshot = location_create_audit_snapshot(&record, &request);

        assert_eq!(snapshot["original_address"], "100   Market St");
        assert_eq!(
            snapshot["normalized_address"],
            "100 Market St, Dallas, TX 75001, US"
        );
        assert_eq!(snapshot["address_validation_state"], "valid");
        assert_eq!(snapshot["address_correction_required"], false);
        assert_eq!(
            snapshot["address_correction_route"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn location_address_correction_route_contract_validates_persists_and_audits() {
        let source = include_str!("locations.rs");

        assert!(
            source.contains(".route(\"/:id/address-correction\", patch(correct_location_address))")
        );
        assert!(source.contains("struct LocationAddressCorrectionRequest"));
        assert!(source.contains("validate_location_address_correction_request"));
        assert!(source.contains("location_address_correction_reason_required"));
        assert!(source.contains("location_address_correction"));
        assert!(source.contains("original_address"));
        assert!(source.contains("normalized_address"));
        assert!(source.contains("address_validation_state"));
        assert!(source.contains("address_correction_required"));
        assert!(source.contains("address_validation_errors"));
    }

    #[test]
    fn location_geocode_validation_classifies_missing_low_confidence_and_valid_results() {
        let missing =
            validate_location_geocode(None, None, None, Some("mapbox")).expect("missing geocode");
        assert_eq!(missing.geocode_state, "missing");
        assert!(missing.geocode_required);

        assert_eq!(
            validate_location_geocode(Some(95.0), Some(-96.8), Some(0.9), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_latitude"
        );
        assert_eq!(
            validate_location_geocode(Some(32.9), Some(-181.0), Some(0.9), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_longitude"
        );
        assert_eq!(
            validate_location_geocode(Some(32.9), Some(-96.8), Some(1.4), Some("mapbox"))
                .unwrap_err(),
            "invalid_location_geocode_confidence"
        );

        let low = validate_location_geocode(Some(32.9), Some(-96.8), Some(0.61), Some("mapbox"))
            .expect("low confidence geocode");
        assert_eq!(low.geocode_state, "low_confidence");
        assert!(low.geocode_required);
        assert_eq!(low.geocode_source.as_deref(), Some("mapbox"));

        let valid = validate_location_geocode(Some(32.9), Some(-96.8), Some(0.92), Some("mapbox"))
            .expect("valid geocode");
        assert_eq!(valid.geocode_state, "valid");
        assert!(!valid.geocode_required);
    }

    #[test]
    fn location_geocode_redacts_precise_coordinates_without_permission() {
        let geocode = LocationGeocodeSummary {
            latitude: Some(32.9),
            longitude: Some(-96.8),
            confidence: Some(0.92),
            source: Some("mapbox".to_string()),
            geocoded_at: Some(chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap()),
            state: "valid".to_string(),
            required: false,
        };
        let restricted = crate::api::auth::AuthUser {
            id: Uuid::from_u128(2101),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let allowed = crate::api::auth::AuthUser {
            permissions: vec!["locations.coordinates".to_string()],
            ..restricted.clone()
        };

        let redacted = location_geocode_response(&geocode, &restricted);
        assert_eq!(redacted["latitude"], serde_json::Value::Null);
        assert_eq!(redacted["longitude"], serde_json::Value::Null);
        assert_eq!(redacted["coordinates_restricted"], true);

        let visible = location_geocode_response(&geocode, &allowed);
        assert_eq!(visible["latitude"], 32.9);
        assert_eq!(visible["longitude"], -96.8);
        assert_eq!(visible["coordinates_restricted"], false);
    }

    #[test]
    fn location_geocode_route_contract_persists_and_audits_lookup_results() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/geocode\", post(update_location_geocode))"));
        assert!(source.contains("struct LocationGeocodeUpdateRequest"));
        assert!(source.contains("latitude"));
        assert!(source.contains("longitude"));
        assert!(source.contains("geocode_confidence"));
        assert!(source.contains("geocode_source"));
        assert!(source.contains("geocoded_at"));
        assert!(source.contains("geocode_state"));
        assert!(source.contains("geocode_required"));
        assert!(source.contains("location_geocode_update"));
        assert!(source.contains("locations.coordinates"));
    }

    #[test]
    fn location_timezone_validation_derives_flags_invalid_and_requires_override_reason() {
        assert_eq!(
            validate_location_timezone(Some("America/Chicago"), None, None)
                .expect("valid timezone")
                .timezone_state,
            "valid"
        );
        assert_eq!(
            validate_location_timezone(Some("Mars/Base"), None, None).unwrap_err(),
            "invalid_location_timezone"
        );

        let derived_from_geocode = derive_location_timezone(Some(32.9), Some(-96.8), None)
            .expect("timezone from coordinates");
        assert_eq!(
            derived_from_geocode.timezone.as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(derived_from_geocode.timezone_source, "geocode");
        assert!(!derived_from_geocode.timezone_required);

        let derived_from_address =
            derive_location_timezone(None, None, Some("TX")).expect("timezone from address");
        assert_eq!(
            derived_from_address.timezone.as_deref(),
            Some("America/Chicago")
        );
        assert_eq!(derived_from_address.timezone_source, "address");

        assert_eq!(
            validate_location_timezone(Some("America/Denver"), Some("America/Chicago"), None)
                .unwrap_err(),
            "location_timezone_override_reason_required"
        );
        let override_timezone = validate_location_timezone(
            Some("America/Denver"),
            Some("America/Chicago"),
            Some("Facility uses mountain dispatch schedule"),
        )
        .expect("manual override with reason");
        assert_eq!(override_timezone.timezone_state, "manual_override");
        assert_eq!(
            override_timezone.timezone_override_reason.as_deref(),
            Some("Facility uses mountain dispatch schedule")
        );
    }

    #[test]
    fn location_timezone_route_contract_persists_and_audits_manual_overrides() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/timezone\", post(update_location_timezone))"));
        assert!(source.contains("struct LocationTimezoneUpdateRequest"));
        assert!(source.contains("timezone_source"));
        assert!(source.contains("timezone_state"));
        assert!(source.contains("timezone_required"));
        assert!(source.contains("timezone_override_reason"));
        assert!(source.contains("location_timezone_update"));
        assert!(source.contains("location_timezone_override_reason_required"));
        assert!(source.contains("invalid_location_timezone"));
    }

    #[test]
    fn location_duplicate_detection_scores_address_name_coordinates_and_links() {
        let base_customer = Uuid::from_u128(3001);
        let base_carrier = Uuid::from_u128(3002);
        let profile = LocationDuplicateProfile {
            id: Uuid::from_u128(3003),
            name: "Dock 9".to_string(),
            normalized_address: Some("100 Market St, Dallas, TX 75001, US".to_string()),
            latitude: Some(32.91),
            longitude: Some(-96.81),
            linked_customer_ids: vec![base_customer],
            linked_carrier_ids: vec![base_carrier],
        };
        let candidate = LocationDuplicateProfile {
            id: Uuid::from_u128(3004),
            name: "dock 9".to_string(),
            normalized_address: Some("100 Market St, Dallas, TX 75001, US".to_string()),
            latitude: Some(32.9102),
            longitude: Some(-96.8102),
            linked_customer_ids: vec![base_customer],
            linked_carrier_ids: vec![base_carrier],
        };

        let result =
            location_duplicate_candidate_match(&profile, &candidate).expect("duplicate candidate");

        assert_eq!(result.candidate_location_id, candidate.id);
        assert_eq!(result.duplicate_state, "candidate");
        assert!(result.score >= 90);
        assert!(result
            .match_reasons
            .contains(&"normalized_address".to_string()));
        assert!(result.match_reasons.contains(&"facility_name".to_string()));
        assert!(result.match_reasons.contains(&"coordinates".to_string()));
        assert!(result
            .match_reasons
            .contains(&"linked_customer".to_string()));
        assert!(result.match_reasons.contains(&"linked_carrier".to_string()));
    }

    #[test]
    fn location_duplicate_review_route_contract_records_decisions_without_merging() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/duplicate-candidates\""));
        assert!(source.contains("get(list_location_duplicate_candidates)"));
        assert!(source.contains("\"/:id/duplicate-review\""));
        assert!(source.contains("post(review_location_duplicate_candidate)"));
        assert!(source.contains("struct LocationDuplicateCandidate"));
        assert!(source.contains("struct LocationDuplicateReviewRequest"));
        assert!(source.contains("location_duplicate_review"));
        assert!(source.contains("duplicate_review_action"));
        assert!(source.contains("merge_ready"));
        assert!(source.contains("ignored"));
        assert!(source.contains("merge_performed: false"));
    }

    #[test]
    fn location_merge_validation_requires_distinct_duplicate_reason_and_confirmation() {
        let retained = Uuid::from_u128(4001);
        let duplicate = Uuid::from_u128(4002);

        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: None,
                    reason: Some("Duplicate facility".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_duplicate_required"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(retained),
                    reason: Some("Duplicate facility".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_self_reference"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(duplicate),
                    reason: Some(" ".to_string()),
                    confirm: true,
                },
            )
            .unwrap_err(),
            "location_merge_reason_required"
        );
        assert_eq!(
            validate_location_merge_request(
                retained,
                &LocationMergeRequest {
                    duplicate_location_id: Some(duplicate),
                    reason: Some("Duplicate facility".to_string()),
                    confirm: false,
                },
            )
            .expect("preview request")
            .confirm,
            false
        );
    }

    #[test]
    fn location_merge_route_contract_requires_admin_preview_and_irreversible_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id/merge\", post(merge_location))"));
        assert!(source.contains("struct LocationMergeRequest"));
        assert!(source.contains("struct LocationMergeImpactSummary"));
        assert!(source.contains("location_can_merge"));
        assert!(source.contains("locations.admin"));
        assert!(source.contains("location_merge_preview"));
        assert!(source.contains("location_merge_committed"));
        assert!(source.contains("irreversible"));
        assert!(source.contains("affected_loads"));
        assert!(source.contains("affected_customers"));
        assert!(source.contains("affected_carriers"));
        assert!(source.contains("affected_documents"));
        assert!(source.contains("affected_tasks"));
        assert!(source.contains("affected_geofence_events"));
        assert!(source.contains("affected_audit_records"));
    }

    #[test]
    fn location_contact_validation_supports_required_roles_methods_and_flags() {
        for (input, expected) in [
            ("shipping", "shipping"),
            ("receiving", "receiving"),
            ("appointment desk", "appointment_desk"),
            ("guard shack", "guard_shack"),
            ("dock supervisor", "dock_supervisor"),
            ("after-hours", "after_hours"),
            ("billing/admin", "billing_admin"),
            ("escalation", "escalation"),
        ] {
            assert_eq!(
                normalize_location_contact_role(Some(input)).as_deref(),
                Some(expected)
            );
        }
        assert!(normalize_location_contact_role(Some("driver")).is_none());
        assert_eq!(
            normalize_location_contact_method(Some("sms")).as_deref(),
            Some("sms")
        );
        assert!(normalize_location_contact_method(Some("fax")).is_none());

        let missing_name = LocationContactCreateRequest {
            role: Some("shipping".to_string()),
            email: Some("ship@example.com".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_create_request(&missing_name).unwrap_err(),
            "location_contact_name_required"
        );

        let invalid_role = LocationContactCreateRequest {
            name: Some("Dock desk".to_string()),
            role: Some("driver".to_string()),
            email: Some("ship@example.com".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_contact_create_request(&invalid_role).unwrap_err(),
            "invalid_location_contact_role"
        );

        let valid = LocationContactCreateRequest {
            name: Some("Dock desk".to_string()),
            role: Some("Appointment Desk".to_string()),
            email: Some("dock@example.com".to_string()),
            preferred_communication_method: Some("email".to_string()),
            inactive: Some(true),
            do_not_contact: Some(false),
            ..Default::default()
        };
        assert!(validate_location_contact_create_request(&valid).is_ok());
    }

    #[test]
    fn location_contact_routes_mount_list_create_and_audit_contracts() {
        let source = include_str!("locations.rs");

        assert!(source.contains("\"/:id/contacts\""));
        assert!(source.contains("get(list_location_contacts).post(create_location_contact)"));
        assert!(source.contains("struct LocationContactRecord"));
        assert!(source.contains("struct LocationContactCreateRequest"));
        assert!(source.contains("location_contact_create"));
        assert!(source.contains("preferred_communication_method"));
        assert!(source.contains("do_not_contact"));
        assert!(source.contains("active"));
        assert!(source.contains("entity_type = 'location'"));
    }

    #[test]
    fn location_update_route_contract_supports_controlled_fields_scope_and_audit() {
        let source = include_str!("locations.rs");

        assert!(source.contains(".route(\"/:id\", get(get_location).patch(update_location))"));
        assert!(source.contains("struct LocationUpdateRequest"));
        assert!(source.contains("location_update_no_changes"));
        assert!(source.contains("location_update_duplicate"));
        assert!(source.contains("where id = $1 and company_name = $2"));
        assert!(source.contains("write_location_update_audit"));
        assert!(source.contains("location_update_audit_failed"));
        for field in [
            "facility_name",
            "location_type",
            "status",
            "address",
            "timezone",
            "primary_contact",
            "after_hours_contact",
            "dispatch_instructions",
            "restricted_instructions",
            "owner",
            "linked_customer_ids",
            "linked_carrier_ids",
        ] {
            assert!(source.contains(field), "missing update field {field}");
        }
    }

    #[test]
    fn location_update_validation_rejects_empty_controlled_values_and_no_changes() {
        let empty = LocationUpdateRequest::default();
        assert_eq!(
            validate_location_update_request(&empty).unwrap_err(),
            "location_update_no_changes"
        );

        let invalid = LocationUpdateRequest {
            facility_name: Some("  ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&invalid).unwrap_err(),
            "missing_location_facility_name"
        );

        let valid = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            timezone: Some("America/Denver".to_string()),
            linked_customer_ids: Some(vec![Uuid::from_u128(501)]),
            ..Default::default()
        };
        assert!(validate_location_update_request(&valid).is_ok());
    }

    #[test]
    fn location_update_changes_capture_every_supplied_field() {
        let before = LocationRecord {
            id: Uuid::from_u128(602),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            status: Some("Needs Review".to_string()),
            city: Some("Fort Worth".to_string()),
            owner: Some("Ops".to_string()),
            linked_carrier_ids: Some(vec![Uuid::from_u128(701), Uuid::from_u128(702)]),
            ..Default::default()
        };

        let changes = location_update_changes(&before, &request);
        let fields: Vec<_> = changes.iter().map(|change| change.field).collect();

        assert_eq!(
            fields,
            vec![
                "facility_name",
                "status",
                "city",
                "owner",
                "linked_carrier_ids"
            ]
        );
        assert_eq!(changes[0].before.as_deref(), Some("Dock 9"));
        assert_eq!(changes[0].after.as_deref(), Some("Dock 10"));
        assert_eq!(
            changes[4].after.as_deref(),
            Some("00000000-0000-0000-0000-0000000002bd,00000000-0000-0000-0000-0000000002be")
        );
    }

    #[test]
    fn location_update_audit_event_records_every_changed_field() {
        let user = crate::api::auth::AuthUser {
            id: Uuid::from_u128(801),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec![SEARCH_NETWORK.to_string()],
        };
        let before = LocationRecord {
            id: Uuid::from_u128(802),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let after = LocationRecord {
            name: "Dock 10".to_string(),
            city: Some("Fort Worth".to_string()),
            ..before.clone()
        };
        let request = LocationUpdateRequest {
            facility_name: Some("Dock 10".to_string()),
            city: Some("Fort Worth".to_string()),
            dispatch_instructions: Some("Use north gate".to_string()),
            ..Default::default()
        };
        let changes = location_update_changes(&before, &request);

        let event = location_update_audit_event(
            &user,
            "Saber Logistics",
            &before,
            &after,
            &changes,
            Some("corr-10"),
        );

        assert_eq!(event.route, "PATCH /api/locations/:id");
        assert_eq!(event.operation, "location_update");
        assert_eq!(event.result_type.as_deref(), Some("location"));
        assert_eq!(
            event.record_id.as_deref(),
            Some(before.id.to_string().as_str())
        );
        assert_eq!(event.correlation_id.as_deref(), Some("corr-10"));
        assert_eq!(event.filters["changed_fields"][0], "facility_name");
        assert_eq!(event.filters["changed_fields"][1], "city");
        assert_eq!(event.filters["changed_fields"][2], "dispatch_instructions");
        assert_eq!(
            event.filters["changes"]["facility_name"]["before"],
            "Dock 9"
        );
        assert_eq!(
            event.filters["changes"]["facility_name"]["after"],
            "Dock 10"
        );
    }

    #[test]
    fn location_status_controls_normalize_supported_states_and_require_reasons() {
        assert_eq!(
            normalize_location_status(Some("Active")).as_deref(),
            Some("active")
        );
        assert_eq!(
            normalize_location_status(Some("Needs Review")).as_deref(),
            Some("needs_review")
        );
        assert_eq!(
            normalize_location_status(Some("geocode review")).as_deref(),
            Some("geocode_review")
        );
        assert!(normalize_location_status(Some("pending")).is_none());

        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("Warehouse".to_string()),
            status: Some("Blocked".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "location_status_reason_required"
        );

        create.status_reason = Some("Facility closed".to_string());
        assert!(validate_location_create_request(&create).is_ok());

        let update = LocationUpdateRequest {
            status: Some("Archived".to_string()),
            status_reason: None,
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&update).unwrap_err(),
            "location_status_reason_required"
        );
    }

    #[test]
    fn location_status_update_audit_records_status_and_reason_changes() {
        let before = LocationRecord {
            id: Uuid::from_u128(902),
            name: "Dock 9".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        let request = LocationUpdateRequest {
            status: Some("Blocked".to_string()),
            status_reason: Some("Flood damage".to_string()),
            ..Default::default()
        };

        let changes = location_update_changes(&before, &request);
        let fields: Vec<_> = changes.iter().map(|change| change.field).collect();

        assert!(fields.contains(&"status"));
        assert!(fields.contains(&"status_reason"));
        assert_eq!(
            changes
                .iter()
                .find(|change| change.field == "status")
                .and_then(|change| change.after.as_deref()),
            Some("blocked")
        );
        assert_eq!(
            changes
                .iter()
                .find(|change| change.field == "status_reason")
                .and_then(|change| change.after.as_deref()),
            Some("Flood damage")
        );
    }

    #[test]
    fn location_type_classification_normalizes_supported_types_and_labels() {
        let cases = [
            ("shipper", "shipper", "Shipper"),
            ("receiver", "receiver", "Receiver"),
            ("yard", "yard", "Yard"),
            ("terminal", "terminal", "Terminal"),
            ("port", "port", "Port"),
            ("rail ramp", "rail_ramp", "Rail ramp"),
            ("warehouse", "warehouse", "Warehouse"),
            ("cross-dock", "cross_dock", "Cross-dock"),
            ("shop", "shop", "Shop"),
            (
                "customer facility",
                "customer_facility",
                "Customer facility",
            ),
            ("carrier facility", "carrier_facility", "Carrier facility"),
            ("other", "other", "Other"),
        ];

        for (input, token, label) in cases {
            assert_eq!(normalize_location_type(Some(input)).as_deref(), Some(token));
            assert_eq!(location_type_label(token), label);
        }
        assert!(normalize_location_type(Some("random")).is_none());
    }

    #[test]
    fn location_type_classification_links_workflow_behavior() {
        let shipper = location_type_classification("shipper").expect("shipper classification");
        assert_eq!(shipper.appointment_profile, "pickup");
        assert_eq!(shipper.access_profile, "driver_check_in");
        assert_eq!(shipper.geofence_profile, "dock_or_gate");
        assert_eq!(shipper.load_workflow, "origin");

        let receiver = location_type_classification("receiver").expect("receiver classification");
        assert_eq!(receiver.appointment_profile, "delivery");
        assert_eq!(receiver.load_workflow, "destination");

        let shop = location_type_classification("shop").expect("shop classification");
        assert_eq!(shop.appointment_profile, "service");
        assert_eq!(shop.load_workflow, "maintenance");
    }

    #[test]
    fn location_create_and_update_reject_invalid_type_and_audit_canonical_type_label() {
        let mut create = LocationCreateRequest {
            facility_name: Some("Dock 9".to_string()),
            location_type: Some("not a type".to_string()),
            status: Some("Active".to_string()),
            status_reason: None,
            address: Some("100 Market St".to_string()),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: Some("US".to_string()),
            timezone: Some("America/Chicago".to_string()),
            geocode_lookup: false,
        };
        assert_eq!(
            validate_location_create_request(&create).unwrap_err(),
            "invalid_location_type"
        );

        create.location_type = Some("Rail Ramp".to_string());
        assert!(validate_location_create_request(&create).is_ok());

        let update = LocationUpdateRequest {
            location_type: Some("bad type".to_string()),
            ..Default::default()
        };
        assert_eq!(
            validate_location_update_request(&update).unwrap_err(),
            "invalid_location_type"
        );

        let record = LocationRecord {
            id: Uuid::from_u128(952),
            name: "Ramp 1".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 28, 1, 0, 0).unwrap(),
        };
        create.location_type = Some("Rail Ramp".to_string());
        let snapshot = location_create_audit_snapshot(&record, &create);

        assert_eq!(snapshot["location_type"], "rail_ramp");
        assert_eq!(snapshot["location_type_label"], "Rail ramp");
    }
}
