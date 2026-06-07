use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    api::auth::{api_error, require_user},
    state::AppState,
};

const GOOGLE_PLACES_AUTOCOMPLETE_URL: &str =
    "https://maps.googleapis.com/maps/api/place/autocomplete/json";

pub fn place_routes() -> Router<AppState> {
    Router::new().route("/autocomplete", get(autocomplete_places))
}

#[derive(Debug, Deserialize)]
pub struct PlaceAutocompleteQuery {
    pub input: Option<String>,
    pub limit: Option<usize>,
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

fn normalize_place_input(input: Option<&str>) -> Option<String> {
    let input = input?.trim();
    if input.chars().count() < 2 || input.chars().count() > 120 {
        return None;
    }
    Some(input.to_string())
}

fn google_places_autocomplete_url(input: &str, api_key: &str) -> String {
    format!(
        "{GOOGLE_PLACES_AUTOCOMPLETE_URL}?input={}&components=country:us&key={}",
        urlencoding::encode(input),
        urlencoding::encode(api_key)
    )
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
