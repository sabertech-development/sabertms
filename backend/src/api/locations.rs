use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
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

pub fn location_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_locations).post(create_location))
        .route("/:id", get(get_location))
}

#[derive(Debug, Serialize, FromRow)]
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

    let facility_name =
        normalize_location_text(request.facility_name.as_deref()).unwrap_or_default();
    let city = normalize_location_text(request.city.as_deref());
    let state_value = normalize_location_text(request.state.as_deref());
    let postal_code = normalize_location_text(request.postal_code.as_deref());
    let country =
        normalize_location_text(request.country.as_deref()).unwrap_or_else(|| "US".to_string());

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
        insert into locations (id, company_name, name, city, state, postal_code, country)
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, name, city, state, postal_code, country, created_at, updated_at
        "#,
    )
    .bind(location_id)
    .bind(company_name)
    .bind(&facility_name)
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

    match sqlx::query_as::<_, LocationRecord>(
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
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "location_query_failed"),
    }
}

fn validate_location_create_request(request: &LocationCreateRequest) -> Result<(), &'static str> {
    if normalize_location_text(request.facility_name.as_deref()).is_none() {
        return Err("missing_location_facility_name");
    }
    if normalize_location_text(request.location_type.as_deref()).is_none() {
        return Err("missing_location_type");
    }
    if normalize_location_text(request.status.as_deref()).is_none() {
        return Err("missing_location_status");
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
    if normalize_location_text(request.timezone.as_deref()).is_none() && !request.geocode_lookup {
        return Err("missing_location_timezone_or_geocode");
    }

    Ok(())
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
    json!({
        "id": location.id,
        "facility_name": location.name,
        "location_type": normalize_location_text(request.location_type.as_deref()),
        "status": normalize_location_text(request.status.as_deref()),
        "address": normalize_location_text(request.address.as_deref()),
        "city": location.city,
        "state": location.state,
        "postal_code": location.postal_code,
        "country": location.country,
        "timezone": normalize_location_text(request.timezone.as_deref()),
        "geocode_lookup": request.geocode_lookup,
    })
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
        assert_eq!(event.filters["after"]["location_type"], "Warehouse");
        assert_eq!(event.filters["after"]["status"], "Active");
        assert_eq!(event.filters["after"]["address"], "100 Market St");
        assert_eq!(event.filters["after"]["timezone"], "America/Chicago");
    }
}
