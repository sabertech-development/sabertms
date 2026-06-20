use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        permissions::{has_permission, SABERTECH_ADMIN_ACCESS},
    },
    state::AppState,
};

const STARTER_OBSERVABILITY_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_OBSERVABILITY_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_OBSERVABILITY_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_OBSERVABILITY_ROUTE: &str = "POST /api/starter-tms/observability/events";
const STARTER_DIAGNOSTICS_ROUTE: &str = "GET /api/starter-tms/observability/diagnostics";
const REDACTED: &str = "[redacted]";

pub fn starter_observability_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/observability/events",
            post(record_starter_observability_event),
        )
        .route(
            "/observability/diagnostics",
            get(get_starter_observability_diagnostics),
        )
}

#[derive(Debug, Deserialize)]
struct StarterObservabilityEventRequest {
    event_name: String,
    #[serde(default)]
    operation: Option<String>,
    #[serde(default)]
    severity: Option<String>,
    #[serde(default)]
    failure_category: Option<String>,
    #[serde(default)]
    correlation_id: Option<String>,
    #[serde(default)]
    metadata: Option<Value>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StarterObservabilityEventInput {
    pub event_name: String,
    pub operation: String,
    pub severity: String,
    pub failure_category: Option<String>,
    pub correlation_id: Option<String>,
    pub idempotency_key: String,
    pub metadata: Value,
}

#[derive(Debug, Serialize)]
struct StarterObservabilityEventResponse {
    event: &'static str,
    state: &'static str,
    id: Uuid,
    event_name: String,
    correlation_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StarterDiagnosticsQuery {
    company_name: Option<String>,
    limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
struct StarterDiagnosticCountRow {
    event_name: String,
    failure_category: Option<String>,
    severity: String,
    count: i64,
}

#[derive(Debug, Serialize, FromRow)]
struct StarterDiagnosticRecentEventRow {
    event_name: String,
    operation: String,
    severity: String,
    failure_category: Option<String>,
    correlation_id: Option<String>,
    idempotency_key: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
struct StarterDiagnosticsResponse {
    company_name: String,
    support_safe: bool,
    raw_payloads_included: bool,
    counts: Vec<StarterDiagnosticCountRow>,
    recent_events: Vec<StarterDiagnosticRecentEventRow>,
}

async fn record_starter_observability_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<StarterObservabilityEventRequest>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = starter_observability_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_observability_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let event = match validate_starter_observability_event_request(request, idempotency_key) {
        Ok(event) => event,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };
    let id = Uuid::new_v4();

    if insert_starter_observability_event(db, id, Some(user.id), Some(&company_name), &event)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_observability_event_failed",
        );
    }

    Json(StarterObservabilityEventResponse {
        event: "starter_tms_observability",
        state: "recorded",
        id,
        event_name: event.event_name,
        correlation_id: event.correlation_id,
    })
    .into_response()
}

async fn get_starter_observability_diagnostics(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<StarterDiagnosticsQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if !starter_observability_diagnostics_allowed(&user) {
        return api_error(StatusCode::FORBIDDEN, "forbidden");
    }
    let Some(company_name) = query
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
    else {
        return api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_diagnostics_company_required",
        );
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let limit = query.limit.unwrap_or(20).clamp(1, 50);

    let counts = match sqlx::query_as::<_, StarterDiagnosticCountRow>(
        r#"
        select event_name,
               failure_category,
               severity,
               count(*)::bigint as count
        from starter_tms_observability_events
        where lower(company_name) = lower($1)
        group by event_name, failure_category, severity
        order by count(*) desc, event_name asc
        limit 50
        "#,
    )
    .bind(&company_name)
    .fetch_all(db)
    .await
    {
        Ok(counts) => counts,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_diagnostics_query_failed",
            )
        }
    };

    let recent_events = match sqlx::query_as::<_, StarterDiagnosticRecentEventRow>(
        r#"
        select event_name, operation, severity, failure_category, correlation_id,
               idempotency_key, created_at
        from starter_tms_observability_events
        where lower(company_name) = lower($1)
        order by created_at desc
        limit $2
        "#,
    )
    .bind(&company_name)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(events) => events,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_diagnostics_query_failed",
            )
        }
    };

    Json(StarterDiagnosticsResponse {
        company_name,
        support_safe: true,
        raw_payloads_included: false,
        counts,
        recent_events,
    })
    .into_response()
}

pub async fn write_starter_observability_event_internal(
    db: &PgPool,
    user_id: Option<Uuid>,
    company_name: Option<&str>,
    event_name: &str,
    operation: &str,
    failure_category: Option<&str>,
    correlation_id: Option<&str>,
    idempotency_key: Option<&str>,
    metadata: Value,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    let event = StarterObservabilityEventInput {
        event_name: normalize_starter_observability_event_name(event_name)
            .unwrap_or("starter_tms_unknown_event")
            .to_string(),
        operation: normalize_code(operation, "starter_tms_observability")
            .unwrap_or_else(|| "starter_tms_observability".to_string()),
        severity: if failure_category.is_some() {
            "warning".to_string()
        } else {
            "info".to_string()
        },
        failure_category: failure_category
            .and_then(|value| normalize_code(value, "failure"))
            .map(|value| value.to_string()),
        correlation_id: correlation_id.and_then(normalize_correlation_id),
        idempotency_key: idempotency_key
            .and_then(normalize_idempotency_key)
            .unwrap_or_else(|| format!("starter-observability:{id}")),
        metadata: sanitize_observability_metadata(metadata),
    };

    insert_starter_observability_event(db, id, user_id, company_name, &event).await?;
    Ok(id)
}

async fn insert_starter_observability_event(
    db: &PgPool,
    id: Uuid,
    user_id: Option<Uuid>,
    company_name: Option<&str>,
    event: &StarterObservabilityEventInput,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into starter_tms_observability_events (
            id, user_id, company_name, event_name, operation, severity,
            failure_category, correlation_id, idempotency_key, metadata, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::jsonb, now())
        "#,
    )
    .bind(id)
    .bind(user_id)
    .bind(
        company_name
            .map(str::trim)
            .filter(|value| !value.is_empty()),
    )
    .bind(&event.event_name)
    .bind(&event.operation)
    .bind(&event.severity)
    .bind(&event.failure_category)
    .bind(&event.correlation_id)
    .bind(&event.idempotency_key)
    .bind(event.metadata.to_string())
    .execute(db)
    .await
    .map(|_| ())
}

fn validate_starter_observability_event_request(
    request: StarterObservabilityEventRequest,
    idempotency_key: String,
) -> Result<StarterObservabilityEventInput, &'static str> {
    let event_name = normalize_starter_observability_event_name(&request.event_name)
        .ok_or("invalid_starter_tms_observability_event")?;
    let operation = request
        .operation
        .as_deref()
        .and_then(|value| normalize_code(value, event_name))
        .unwrap_or_else(|| event_name.to_string());
    let severity = normalize_starter_observability_severity(request.severity.as_deref())?;
    let failure_category = request
        .failure_category
        .as_deref()
        .and_then(|value| normalize_code(value, "failure"));

    Ok(StarterObservabilityEventInput {
        event_name: event_name.to_string(),
        operation,
        severity,
        failure_category,
        correlation_id: request
            .correlation_id
            .as_deref()
            .and_then(normalize_correlation_id),
        idempotency_key,
        metadata: sanitize_observability_metadata(request.metadata.unwrap_or(Value::Null)),
    })
}

fn normalize_starter_observability_event_name(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "draft_save" => Some("draft_save"),
        "draft_save_failure" => Some("draft_save_failure"),
        "draft_clear" => Some("draft_clear"),
        "draft_discard_cancelled" => Some("draft_discard_cancelled"),
        "validation_summary" => Some("validation_summary"),
        "validation_blocked" => Some("validation_blocked"),
        "mileage_estimate_attempt" => Some("mileage_estimate_attempt"),
        "mileage_estimate_success" => Some("mileage_estimate_success"),
        "mileage_estimate_failure" => Some("mileage_estimate_failure"),
        "create_load_attempt" => Some("create_load_attempt"),
        "create_load_success" => Some("create_load_success"),
        "create_load_failure" => Some("create_load_failure"),
        "subscription_denial" => Some("subscription_denial"),
        "place_autocomplete_failure" => Some("place_autocomplete_failure"),
        "mileage_provider_failure" => Some("mileage_provider_failure"),
        "readiness_completed" => Some("readiness_completed"),
        "rate_saved" => Some("rate_saved"),
        "mileage_estimated" => Some("mileage_estimated"),
        "load_created" => Some("load_created"),
        "push_queued" => Some("push_queued"),
        "push_posted" => Some("push_posted"),
        "push_failed" => Some("push_failed"),
        "tracking_viewed" => Some("tracking_viewed"),
        "document_uploaded" => Some("document_uploaded"),
        "packet_exported" => Some("packet_exported"),
        "follow_up_completed" => Some("follow_up_completed"),
        "support_opened" => Some("support_opened"),
        "checkout_started" => Some("checkout_started"),
        _ => None,
    }
}

fn normalize_starter_observability_severity(value: Option<&str>) -> Result<String, &'static str> {
    let normalized = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("info")
        .to_ascii_lowercase();
    match normalized.as_str() {
        "info" | "warning" | "error" => Ok(normalized),
        _ => Err("invalid_starter_tms_observability_severity"),
    }
}

fn normalize_code(value: &str, fallback: &str) -> Option<String> {
    let normalized = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    if normalized.is_empty() {
        Some(fallback.to_string())
    } else if normalized.len() <= 80 {
        Some(normalized)
    } else {
        None
    }
}

fn normalize_correlation_id(value: &str) -> Option<String> {
    let value = value.trim();
    ((8..=120).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.')))
    .then(|| value.to_string())
}

fn normalize_idempotency_key(value: &str) -> Option<String> {
    let value = value.trim();
    ((12..=160).contains(&value.len())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.')))
    .then(|| value.to_string())
}

fn starter_observability_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    let valid = headers
        .get(STARTER_OBSERVABILITY_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == STARTER_OBSERVABILITY_CSRF_TOKEN);
    valid
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "csrf_required"))
}

fn starter_observability_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    headers
        .get(STARTER_OBSERVABILITY_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(normalize_idempotency_key)
        .ok_or_else(|| {
            api_error(
                StatusCode::BAD_REQUEST,
                "starter_tms_observability_idempotency_required",
            )
        })
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn starter_observability_diagnostics_allowed(user: &AuthUser) -> bool {
    has_permission(user, SABERTECH_ADMIN_ACCESS)
}

fn sanitize_observability_metadata(value: Value) -> Value {
    match value {
        Value::String(value) => Value::String(sanitize_observability_text("", &value)),
        Value::Array(values) => Value::Array(
            values
                .into_iter()
                .take(20)
                .map(sanitize_observability_metadata)
                .collect(),
        ),
        Value::Object(values) => {
            let mut sanitized = serde_json::Map::new();
            for (key, value) in values.into_iter().take(40) {
                let key = sanitize_metadata_key(&key);
                let value = if metadata_key_is_sensitive(&key) {
                    Value::String(REDACTED.to_string())
                } else {
                    sanitize_observability_metadata_with_key(&key, value)
                };
                sanitized.insert(key, value);
            }
            Value::Object(sanitized)
        }
        value => value,
    }
}

fn sanitize_observability_metadata_with_key(key: &str, value: Value) -> Value {
    match value {
        Value::String(value) => Value::String(sanitize_observability_text(key, &value)),
        Value::Array(values) => Value::Array(
            values
                .into_iter()
                .take(20)
                .map(|value| sanitize_observability_metadata_with_key(key, value))
                .collect(),
        ),
        Value::Object(values) => {
            let mut sanitized = serde_json::Map::new();
            for (child_key, child_value) in values.into_iter().take(40) {
                let child_key = sanitize_metadata_key(&child_key);
                let child_value = if metadata_key_is_sensitive(&child_key) {
                    Value::String(REDACTED.to_string())
                } else {
                    sanitize_observability_metadata_with_key(&child_key, child_value)
                };
                sanitized.insert(child_key, child_value);
            }
            Value::Object(sanitized)
        }
        value => value,
    }
}

fn sanitize_metadata_key(key: &str) -> String {
    let key = key
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    if key.is_empty() {
        "field".to_string()
    } else {
        key.chars().take(64).collect()
    }
}

fn sanitize_observability_text(key: &str, value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        return String::new();
    }
    if metadata_key_is_sensitive(key) || metadata_text_is_sensitive(value) {
        return REDACTED.to_string();
    }
    value.chars().take(160).collect()
}

fn metadata_key_is_sensitive(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    [
        "password",
        "secret",
        "token",
        "cookie",
        "authorization",
        "credential",
        "database",
        "db_url",
        "sql",
        "stack",
        "payload",
        "provider",
        "private",
        "note",
        "margin",
        "cost",
        "rate",
        "price",
        "customer",
        "contact",
        "email",
        "phone",
        "address",
        "location",
        "origin",
        "destination",
        "pickup",
        "dropoff",
        "lat",
        "lng",
        "lon",
        "coordinate",
    ]
    .iter()
    .any(|needle| key.contains(needle))
}

fn metadata_text_is_sensitive(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "bearer ",
        "password",
        "secret",
        "token=",
        "cookie",
        "postgres://",
        "database_url",
        "select * from",
        "insert into",
        "stack trace",
        "panic at",
        "provider payload",
    ]
    .iter()
    .any(|needle| value.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_observability_accepts_required_event_names_and_metadata() {
        for event_name in [
            "draft_save",
            "draft_save_failure",
            "draft_clear",
            "draft_discard_cancelled",
            "validation_summary",
            "validation_blocked",
            "mileage_estimate_attempt",
            "mileage_estimate_success",
            "mileage_estimate_failure",
            "create_load_attempt",
            "create_load_success",
            "create_load_failure",
            "subscription_denial",
            "place_autocomplete_failure",
            "mileage_provider_failure",
            "readiness_completed",
            "rate_saved",
            "mileage_estimated",
            "load_created",
            "push_queued",
            "push_posted",
            "push_failed",
            "tracking_viewed",
            "document_uploaded",
            "packet_exported",
            "follow_up_completed",
            "support_opened",
            "checkout_started",
        ] {
            let event = validate_starter_observability_event_request(
                StarterObservabilityEventRequest {
                    event_name: event_name.to_string(),
                    operation: Some(event_name.to_string()),
                    severity: Some("info".to_string()),
                    failure_category: None,
                    correlation_id: Some("starter-corr-123".to_string()),
                    metadata: Some(serde_json::json!({
                        "blocker_count": 1,
                        "field_id": "pickup_location"
                    })),
                },
                "starter-observability:test-key".to_string(),
            )
            .expect("valid event");

            assert_eq!(event.event_name, event_name);
            assert_eq!(event.correlation_id.as_deref(), Some("starter-corr-123"));
            assert_eq!(event.idempotency_key, "starter-observability:test-key");
        }
    }

    #[test]
    fn starter_observability_redacts_customer_provider_secret_sql_and_coordinate_data() {
        let event = validate_starter_observability_event_request(
            StarterObservabilityEventRequest {
                event_name: "mileage_provider_failure".to_string(),
                operation: Some("mileage provider".to_string()),
                severity: Some("warning".to_string()),
                failure_category: Some("provider payload".to_string()),
                correlation_id: Some("starter-corr-redaction".to_string()),
                metadata: Some(serde_json::json!({
                    "customer_name": "Acme Foods",
                    "provider_payload": {"distance": "100 mi"},
                    "token": "secret-token",
                    "sql": "select * from loads",
                    "lat": "32.7767",
                    "safe_count": 2,
                    "failure_category": "provider_unavailable"
                })),
            },
            "starter-observability:redaction".to_string(),
        )
        .expect("valid event");
        let body = event.metadata.to_string();

        assert!(body.contains(REDACTED));
        assert!(body.contains("\"safe_count\":2"));
        assert!(body.contains("provider_unavailable"));
        assert!(!body.contains("Acme Foods"));
        assert!(!body.contains("secret-token"));
        assert!(!body.contains("select * from"));
        assert!(!body.contains("32.7767"));
    }

    #[test]
    fn starter_observability_requires_csrf_idempotency_and_admin_diagnostics() {
        let mut headers = HeaderMap::new();
        assert!(starter_observability_require_csrf(&headers).is_err());
        assert!(starter_observability_idempotency_key(&headers).is_err());

        headers.insert(
            STARTER_OBSERVABILITY_CSRF_HEADER,
            STARTER_OBSERVABILITY_CSRF_TOKEN.parse().unwrap(),
        );
        headers.insert(
            STARTER_OBSERVABILITY_IDEMPOTENCY_HEADER,
            "starter-observability:abc123".parse().unwrap(),
        );
        assert!(starter_observability_require_csrf(&headers).is_ok());
        assert_eq!(
            starter_observability_idempotency_key(&headers).unwrap(),
            "starter-observability:abc123"
        );

        let normal = test_user(Vec::new());
        let admin = test_user(vec![SABERTECH_ADMIN_ACCESS.to_string()]);
        assert!(!starter_observability_diagnostics_allowed(&normal));
        assert!(starter_observability_diagnostics_allowed(&admin));
    }

    #[test]
    fn starter_observability_routes_are_documented_and_support_safe() {
        let routes = include_str!("../../../apiroutes.md");
        let source = include_str!("starter_observability.rs");

        for required in [
            "POST /api/starter-tms/observability/events",
            "GET /api/starter-tms/observability/diagnostics",
            "Starter TMS Batch 07 route contract",
            "draft_save",
            "subscription_denial",
            "support-safe",
        ] {
            assert!(
                routes.contains(required),
                "missing Starter observability route doc {required}"
            );
        }
        assert!(source.contains("SABERTECH_ADMIN_ACCESS"));
        assert!(source.contains("raw_payloads_included: false"));
        assert!(source.contains("metadata_key_is_sensitive"));
    }

    fn test_user(permissions: Vec<String>) -> AuthUser {
        AuthUser {
            id: Uuid::new_v4(),
            email: "operator@saber.test".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("Acme Logistics".to_string()),
            permissions,
        }
    }
}
