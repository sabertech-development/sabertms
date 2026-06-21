use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    middleware::rate_limit::RateLimitTier,
    state::AppState,
};

const GOOGLE_PLACES_AUTOCOMPLETE_URL: &str =
    "https://maps.googleapis.com/maps/api/place/autocomplete/json";
const GOOGLE_ROUTES_COMPUTE_URL: &str = "https://routes.googleapis.com/directions/v2:computeRoutes";
const GOOGLE_ROUTES_FIELD_MASK: &str =
    "routes.distanceMeters,routes.duration,routes.localizedValues.distance,routes.localizedValues.duration";
const PLACES_PROVIDER_TIMEOUT: Duration = Duration::from_secs(5);

pub fn place_routes() -> Router<AppState> {
    Router::new()
        .route("/autocomplete", get(autocomplete_places))
        .route("/distance", get(distance_places))
}

#[derive(Debug, Deserialize)]
pub struct PlaceAutocompleteQuery {
    pub input: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct PlaceDistanceQuery {
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub origin_place_id: Option<String>,
    pub destination_place_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PlaceSuggestion {
    pub place_id: String,
    pub description: String,
    pub main_text: String,
    pub secondary_text: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PlaceAutocompleteResponse {
    pub suggestions: Vec<PlaceSuggestion>,
    pub provider: &'static str,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct PlaceDistanceResponse {
    pub miles: f64,
    pub meters: u64,
    pub distance_text: String,
    pub duration_text: Option<String>,
    pub provider: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PlaceDistanceEndpoint {
    description: String,
    place_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GooglePlacesAutocompleteResponse {
    #[serde(default)]
    predictions: Vec<GooglePlacesPrediction>,
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GooglePlacesPrediction {
    place_id: Option<String>,
    description: Option<String>,
    structured_formatting: Option<GooglePlacesStructuredFormatting>,
}

#[derive(Debug, Deserialize)]
struct GooglePlacesStructuredFormatting {
    main_text: Option<String>,
    secondary_text: Option<String>,
}

#[derive(Debug, Serialize)]
struct GoogleRoutesRequest {
    origin: GoogleRoutesWaypoint,
    destination: GoogleRoutesWaypoint,
    #[serde(rename = "travelMode")]
    travel_mode: &'static str,
    units: &'static str,
}

#[derive(Debug, Serialize)]
struct GoogleRoutesWaypoint {
    #[serde(rename = "placeId", skip_serializing_if = "Option::is_none")]
    place_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleRoutesResponse {
    #[serde(default)]
    routes: Vec<GoogleRoute>,
}

#[derive(Debug, Deserialize)]
struct GoogleRoute {
    #[serde(rename = "distanceMeters")]
    distance_meters: Option<u64>,
    duration: Option<String>,
    #[serde(rename = "localizedValues")]
    localized_values: Option<GoogleRouteLocalizedValues>,
}

#[derive(Debug, Deserialize)]
struct GoogleRouteLocalizedValues {
    distance: Option<GoogleRouteLocalizedText>,
    duration: Option<GoogleRouteLocalizedText>,
}

#[derive(Debug, Deserialize)]
struct GoogleRouteLocalizedText {
    text: Option<String>,
}

async fn autocomplete_places(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PlaceAutocompleteQuery>,
) -> Response {
    if let Err(response) = require_user(&state, &headers).await {
        return response;
    }

    let Some(input) = normalize_place_input(query.input.as_deref()) else {
        return Json(PlaceAutocompleteResponse {
            suggestions: Vec::new(),
            provider: "google_places",
        })
        .into_response();
    };
    let Some(api_key) = state.config.google_maps_api_key.as_deref() else {
        return api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "places_api_key_unconfigured",
        );
    };

    let limit = query.limit.unwrap_or(6).clamp(1, 8);
    let url = google_places_autocomplete_url(&input, api_key);
    let response = match reqwest::get(url).await {
        Ok(response) => response,
        Err(_) => return api_error(StatusCode::BAD_GATEWAY, "places_provider_unavailable"),
    };

    if !response.status().is_success() {
        return api_error(StatusCode::BAD_GATEWAY, "places_provider_unavailable");
    }

    let Ok(body) = response.json::<GooglePlacesAutocompleteResponse>().await else {
        return api_error(StatusCode::BAD_GATEWAY, "places_provider_unavailable");
    };
    if !matches!(
        body.status.as_deref(),
        None | Some("OK") | Some("ZERO_RESULTS")
    ) {
        return api_error(StatusCode::BAD_GATEWAY, "places_provider_unavailable");
    }

    Json(PlaceAutocompleteResponse {
        suggestions: google_place_suggestions(body)
            .into_iter()
            .take(limit)
            .collect(),
        provider: "google_places",
    })
    .into_response()
}

async fn distance_places(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PlaceDistanceQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    distance_places_for_user(&state, query, &user).await
}

async fn distance_places_for_user(
    state: &AppState,
    query: PlaceDistanceQuery,
    user: &AuthUser,
) -> Response {
    let Some(company_name) = place_company_scope(user) else {
        return api_error(StatusCode::FORBIDDEN, "company_scope_required");
    };
    if !state
        .search_rate_limiter
        .check_company_tier(RateLimitTier::LoadsRead, Some(&company_name))
    {
        return api_error(
            StatusCode::TOO_MANY_REQUESTS,
            "places_distance_rate_limited",
        );
    }

    let Some(origin) =
        normalize_distance_endpoint(query.origin.as_deref(), query.origin_place_id.as_deref())
    else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_places_distance_request");
    };
    let Some(destination) = normalize_distance_endpoint(
        query.destination.as_deref(),
        query.destination_place_id.as_deref(),
    ) else {
        return api_error(StatusCode::BAD_REQUEST, "invalid_places_distance_request");
    };
    let Some(api_key) = state.config.google_maps_api_key.as_deref() else {
        return api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "places_api_key_unconfigured",
        );
    };
    let request_body = google_routes_request(&origin, &destination);
    let client = match reqwest::Client::builder()
        .timeout(PLACES_PROVIDER_TIMEOUT)
        .build()
    {
        Ok(client) => client,
        Err(_) => return api_error(StatusCode::BAD_GATEWAY, "places_distance_unavailable"),
    };
    let response = match client
        .post(GOOGLE_ROUTES_COMPUTE_URL)
        .header("X-Goog-Api-Key", api_key)
        .header("X-Goog-FieldMask", GOOGLE_ROUTES_FIELD_MASK)
        .json(&request_body)
        .send()
        .await
    {
        Ok(response) => response,
        Err(_) => return api_error(StatusCode::BAD_GATEWAY, "places_distance_unavailable"),
    };

    if !response.status().is_success() {
        return api_error(StatusCode::BAD_GATEWAY, "places_distance_unavailable");
    }

    let Ok(body) = response.json::<GoogleRoutesResponse>().await else {
        return api_error(StatusCode::BAD_GATEWAY, "places_distance_unavailable");
    };
    let Some(distance) = google_routes_response_to_place_distance(body) else {
        return api_error(StatusCode::BAD_GATEWAY, "places_distance_unavailable");
    };

    Json(distance).into_response()
}

fn normalize_place_input(input: Option<&str>) -> Option<String> {
    let input = input?.trim();
    if input.chars().count() < 2 || input.chars().count() > 120 {
        return None;
    }
    Some(input.to_string())
}

fn normalize_distance_endpoint(
    description: Option<&str>,
    place_id: Option<&str>,
) -> Option<PlaceDistanceEndpoint> {
    let description = description?.trim();
    if description.chars().count() < 2 || description.chars().count() > 160 {
        return None;
    }
    if !description.chars().all(|character| !character.is_control()) {
        return None;
    }
    let place_id = match place_id.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) if normalize_google_place_id(value).is_none() => return None,
        Some(value) => Some(value.to_string()),
        None => None,
    };

    Some(PlaceDistanceEndpoint {
        description: description.to_string(),
        place_id,
    })
}

fn normalize_google_place_id(place_id: &str) -> Option<String> {
    let place_id = place_id.trim();
    if place_id.chars().count() < 4 || place_id.chars().count() > 180 {
        return None;
    }
    if !place_id
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return None;
    }
    Some(place_id.to_string())
}

fn google_places_autocomplete_url(input: &str, api_key: &str) -> String {
    format!(
        "{GOOGLE_PLACES_AUTOCOMPLETE_URL}?input={}&components=country:us&key={}",
        urlencoding::encode(input),
        urlencoding::encode(api_key)
    )
}

fn google_routes_request(
    origin: &PlaceDistanceEndpoint,
    destination: &PlaceDistanceEndpoint,
) -> GoogleRoutesRequest {
    GoogleRoutesRequest {
        origin: google_routes_waypoint(origin),
        destination: google_routes_waypoint(destination),
        travel_mode: "DRIVE",
        units: "IMPERIAL",
    }
}

fn google_routes_waypoint(endpoint: &PlaceDistanceEndpoint) -> GoogleRoutesWaypoint {
    match endpoint.place_id.as_deref() {
        Some(place_id) => GoogleRoutesWaypoint {
            place_id: Some(place_id.to_string()),
            address: None,
        },
        None => GoogleRoutesWaypoint {
            place_id: None,
            address: Some(endpoint.description.clone()),
        },
    }
}

fn google_place_suggestions(body: GooglePlacesAutocompleteResponse) -> Vec<PlaceSuggestion> {
    body.predictions
        .into_iter()
        .filter_map(|prediction| {
            let place_id = prediction.place_id?.trim().to_string();
            let description = prediction.description?.trim().to_string();
            if place_id.is_empty() || description.is_empty() {
                return None;
            }
            let formatting = prediction.structured_formatting;
            Some(PlaceSuggestion {
                place_id,
                main_text: formatting
                    .as_ref()
                    .and_then(|value| value.main_text.as_deref())
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or(&description)
                    .to_string(),
                secondary_text: formatting
                    .and_then(|value| value.secondary_text)
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .unwrap_or_default(),
                description,
            })
        })
        .collect()
}

fn google_routes_response_to_place_distance(
    body: GoogleRoutesResponse,
) -> Option<PlaceDistanceResponse> {
    let route = body.routes.into_iter().next()?;
    let meters = route.distance_meters?;
    if meters == 0 {
        return None;
    }
    let miles = ((meters as f64 / 1609.344) * 10.0).round() / 10.0;
    let localized = route.localized_values;
    let distance_text = localized
        .as_ref()
        .and_then(|values| values.distance.as_ref())
        .and_then(|distance| distance.text.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{miles:.1} mi"));
    let duration_text = localized
        .and_then(|values| values.duration)
        .and_then(|duration| duration.text)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            route
                .duration
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        });
    Some(PlaceDistanceResponse {
        miles,
        meters,
        distance_text,
        duration_text,
        provider: "google_routes",
    })
}

fn place_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::Request,
    };
    use std::net::SocketAddr;
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{
        config::{AppConfig, DEFAULT_LOADBOARD_BASE_URL},
        loadboard::client::LoadboardClient,
        middleware::rate_limit::RateLimiter,
    };

    fn test_state(google_maps_api_key: Option<String>) -> AppState {
        AppState {
            config: AppConfig {
                bind_addr: SocketAddr::from(([127, 0, 0, 1], 3000)),
                database_url: None,
                database_schema: None,
                run_migrations: false,
                cookie_secure: false,
                loadboard_base_url: DEFAULT_LOADBOARD_BASE_URL.to_string(),
                public_base_url: None,
                database_secret_ref: None,
                session_secret_ref: None,
                stloads_secret_ref: None,
                stloads_provider_enabled: true,
                operations_freeze_mode: false,
                google_maps_api_key,
                safer_web_api_key: None,
                code_engine_app_name: None,
                code_engine_project: None,
                code_engine_region: None,
                sabertech_admin_password: None,
                dev_admin_password: None,
            },
            db: None,
            search_rate_limiter: RateLimiter::default(),
            loadboard_client: LoadboardClient::new(DEFAULT_LOADBOARD_BASE_URL, None),
        }
    }

    #[test]
    fn place_autocomplete_url_encodes_query_and_key_without_logging_secret() {
        let url = google_places_autocomplete_url("Dallas yard", "key with spaces");
        assert!(url.contains("input=Dallas%20yard"));
        assert!(url.contains("components=country:us"));
        assert!(url.contains("key=key%20with%20spaces"));
        assert!(!url.contains("types=establishment%7Cgeocode"));
    }

    #[test]
    fn place_suggestions_drop_incomplete_predictions_and_preserve_safe_labels() {
        let body = GooglePlacesAutocompleteResponse {
            predictions: vec![
                GooglePlacesPrediction {
                    place_id: Some("place-1".to_string()),
                    description: Some("Dallas Warehouse, Dallas, TX, USA".to_string()),
                    structured_formatting: Some(GooglePlacesStructuredFormatting {
                        main_text: Some("Dallas Warehouse".to_string()),
                        secondary_text: Some("Dallas, TX, USA".to_string()),
                    }),
                },
                GooglePlacesPrediction {
                    place_id: None,
                    description: Some("Missing".to_string()),
                    structured_formatting: None,
                },
            ],
            status: Some("OK".to_string()),
        };

        let suggestions = google_place_suggestions(body);

        assert_eq!(suggestions.len(), 1);
        assert_eq!(suggestions[0].place_id, "place-1");
        assert_eq!(suggestions[0].main_text, "Dallas Warehouse");
        assert_eq!(suggestions[0].secondary_text, "Dallas, TX, USA");
    }

    #[test]
    fn place_input_requires_short_operator_queries() {
        assert_eq!(normalize_place_input(Some("D")), None);
        assert_eq!(
            normalize_place_input(Some(" Dallas ")),
            Some("Dallas".to_string())
        );
        assert_eq!(normalize_place_input(Some(&"x".repeat(121))), None);
    }

    #[test]
    fn place_distance_routes_request_uses_place_ids_and_imperial_units_without_key_in_body() {
        let origin = normalize_distance_endpoint(Some("Dallas, TX, USA"), Some("ChIJdallas_123"))
            .expect("valid origin");
        let destination =
            normalize_distance_endpoint(Some("Austin, TX, USA"), Some("ChIJaustin-456"))
                .expect("valid destination");

        let request = google_routes_request(&origin, &destination);
        let request = serde_json::to_value(request).expect("routes request json");

        assert_eq!(request["origin"]["placeId"], "ChIJdallas_123");
        assert_eq!(request["destination"]["placeId"], "ChIJaustin-456");
        assert_eq!(request["travelMode"], "DRIVE");
        assert_eq!(request["units"], "IMPERIAL");
        assert!(!request.to_string().contains("key with spaces"));
    }

    #[test]
    fn place_distance_routes_request_falls_back_to_safe_addresses() {
        let origin =
            normalize_distance_endpoint(Some("Dallas, TX, USA"), None).expect("valid origin");
        let destination =
            normalize_distance_endpoint(Some("Austin, TX, USA"), None).expect("valid destination");

        let request = google_routes_request(&origin, &destination);
        let request = serde_json::to_value(request).expect("routes request json");

        assert_eq!(request["origin"]["address"], "Dallas, TX, USA");
        assert_eq!(request["destination"]["address"], "Austin, TX, USA");
    }

    #[test]
    fn place_distance_endpoint_requires_safe_description_and_place_id_shape() {
        assert!(normalize_distance_endpoint(Some("D"), None).is_none());
        assert!(normalize_distance_endpoint(Some(&"x".repeat(161)), None).is_none());
        assert!(normalize_distance_endpoint(Some("Dallas\nTX"), None).is_none());
        assert!(normalize_distance_endpoint(Some("Dallas, TX"), Some("bad/id")).is_none());

        let endpoint = normalize_distance_endpoint(Some(" Dallas, TX "), Some("ChIJ123_ok"))
            .expect("valid endpoint");

        assert_eq!(endpoint.description, "Dallas, TX");
        assert_eq!(endpoint.place_id.as_deref(), Some("ChIJ123_ok"));
    }

    #[test]
    fn place_distance_provider_mapping_rejects_invalid_and_zero_distance() {
        let zero = GoogleRoutesResponse {
            routes: vec![GoogleRoute {
                distance_meters: Some(0),
                duration: Some("0s".to_string()),
                localized_values: Some(GoogleRouteLocalizedValues {
                    distance: Some(GoogleRouteLocalizedText {
                        text: Some("0 mi".to_string()),
                    }),
                    duration: None,
                }),
            }],
        };
        let denied = GoogleRoutesResponse { routes: Vec::new() };
        let missing_distance = GoogleRoutesResponse {
            routes: vec![GoogleRoute {
                distance_meters: None,
                duration: Some("11100s".to_string()),
                localized_values: None,
            }],
        };

        assert!(google_routes_response_to_place_distance(zero).is_none());
        assert!(google_routes_response_to_place_distance(denied).is_none());
        assert!(google_routes_response_to_place_distance(missing_distance).is_none());
    }

    #[test]
    fn place_distance_provider_mapping_returns_safe_miles_without_secret() {
        let body = GoogleRoutesResponse {
            routes: vec![GoogleRoute {
                distance_meters: Some(321_869),
                duration: Some("11100s".to_string()),
                localized_values: Some(GoogleRouteLocalizedValues {
                    distance: Some(GoogleRouteLocalizedText {
                        text: Some("200 mi".to_string()),
                    }),
                    duration: Some(GoogleRouteLocalizedText {
                        text: Some("3 hours 5 mins".to_string()),
                    }),
                }),
            }],
        };

        let response = google_routes_response_to_place_distance(body).expect("distance response");

        assert_eq!(response.miles, 200.0);
        assert_eq!(response.meters, 321_869);
        assert_eq!(response.distance_text, "200 mi");
        assert_eq!(response.duration_text.as_deref(), Some("3 hours 5 mins"));
        assert_eq!(response.provider, "google_routes");
    }

    #[test]
    fn place_distance_company_scope_requires_non_empty_company() {
        let user = AuthUser {
            id: Uuid::new_v4(),
            email: "operator@saber.example".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some(" Saber Logistics ".to_string()),
            permissions: Vec::new(),
        };
        let missing = AuthUser {
            company_name: Some(" ".to_string()),
            ..user.clone()
        };

        assert_eq!(
            place_company_scope(&user).as_deref(),
            Some("Saber Logistics")
        );
        assert!(place_company_scope(&missing).is_none());
    }

    #[test]
    fn place_distance_open_review_uses_auth_company_scope_and_rate_limit_without_plan_lock() {
        let source = include_str!("places.rs");
        let section = source
            .split("async fn distance_places_for_user")
            .nth(1)
            .expect("distance helper")
            .split("fn normalize_place_input")
            .next()
            .expect("distance helper section");

        for required in [
            "place_company_scope(user)",
            "check_company_tier(RateLimitTier::LoadsRead",
            "normalize_distance_endpoint",
            "places_api_key_unconfigured",
            "places_distance_unavailable",
        ] {
            assert!(section.contains(required), "missing {required}");
        }
        for forbidden in [
            "require_starter_tms_entitlement",
            "StarterTmsPremiumAction::Mileage",
            "checkout",
            "stripe",
        ] {
            assert!(!section.contains(forbidden), "found plan lock {forbidden}");
        }
    }

    #[tokio::test]
    async fn place_distance_reports_missing_key_without_provider_or_secret_leakage() {
        let state = test_state(None);
        let user = AuthUser {
            id: Uuid::new_v4(),
            email: "operator@saber.example".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: Vec::new(),
        };

        let response = distance_places_for_user(
            &state,
            PlaceDistanceQuery {
                origin: Some("Dallas, TX".to_string()),
                destination: Some("Austin, TX".to_string()),
                origin_place_id: Some("ChIJdallas_123".to_string()),
                destination_place_id: Some("ChIJaustin_456".to_string()),
            },
            &user,
        )
        .await;

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = std::str::from_utf8(&body).unwrap();
        assert!(body.contains("places_api_key_unconfigured"));
        assert!(!body.contains("Dallas"));
        assert!(!body.contains("Austin"));
        assert!(!body.contains("ChIJ"));
    }

    #[tokio::test]
    async fn place_distance_route_denies_unauthenticated_requests() {
        let app = place_routes().with_state(test_state(Some("test-key".to_string())));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/distance?origin=Dallas%2C%20TX&destination=Austin%2C%20TX")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = std::str::from_utf8(&body).unwrap();
        assert!(body.contains("authentication_required"));
        assert!(!body.contains("test-key"));
    }
}
