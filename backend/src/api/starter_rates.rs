use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    state::AppState,
};

const STARTER_RATES_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_RATES_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_RATES_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_RATES_SOURCE: &str = "starter_tms";
const STARTER_RATES_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_RATES_ROUTE: &str = "PATCH /api/starter-tms/rates";
const STARTER_RATES_OPERATION: &str = "starter_tms_broker_rates_updated";
const STARTER_RATES_AUDIT_EVIDENCE: &str = "company_scoped_broker_rate_config";

pub fn starter_rates_routes() -> Router<AppState> {
    Router::new().route("/rates", get(get_starter_rates).patch(update_starter_rates))
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterRatesResponse {
    source: &'static str,
    customer_route: &'static str,
    configuration: StarterBrokerRateConfig,
    write_enabled: bool,
    replayed: bool,
    updated_at: Option<DateTime<Utc>>,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct StarterBrokerRateConfig {
    pricing_mode: String,
    currency: String,
    linehaul_rate_cents_per_mile: i64,
    minimum_charge_cents: i64,
    fuel_surcharge_basis_points: i32,
    accessorial_policy: String,
    quote_expiration_days: i16,
    rate_confirmation_required: bool,
    customer_quote_terms: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StarterBrokerRateRecord {
    company_name: String,
    configuration: StarterBrokerRateConfig,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, FromRow)]
struct StarterBrokerRateRow {
    company_name: String,
    pricing_mode: String,
    currency: String,
    linehaul_rate_cents_per_mile: i64,
    minimum_charge_cents: i64,
    fuel_surcharge_basis_points: i32,
    accessorial_policy: String,
    quote_expiration_days: i16,
    rate_confirmation_required: bool,
    customer_quote_terms: Option<String>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct StarterBrokerRatePatch {
    pricing_mode: Option<String>,
    currency: Option<String>,
    linehaul_rate_cents_per_mile: Option<i64>,
    minimum_charge_cents: Option<i64>,
    fuel_surcharge_basis_points: Option<i32>,
    accessorial_policy: Option<String>,
    quote_expiration_days: Option<i16>,
    rate_confirmation_required: Option<bool>,
    customer_quote_terms: Option<Option<String>>,
}

async fn get_starter_rates(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_rates_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match starter_rates_response(db, &company_name, false).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_rates_query_failed",
        ),
    }
}

async fn update_starter_rates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_rates_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    if let Err(response) = starter_rates_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_rates_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let patch = match normalize_starter_rates_patch(&payload) {
        Ok(patch) => patch,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match starter_rates_idempotency_seen(db, &company_name, &idempotency_key).await {
        Ok(true) => match starter_rates_response(db, &company_name, true).await {
            Ok(response) => return Json(response).into_response(),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "starter_tms_rates_query_failed",
                )
            }
        },
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_rates_idempotency_failed",
            )
        }
    }

    let before = match starter_rates_for_company(db, &company_name).await {
        Ok(record) => record,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_rates_query_failed",
            )
        }
    };
    let (after, changed_fields) = apply_starter_rates_patch(before.clone(), patch);

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_rates_update_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        insert into starter_tms_broker_rate_configs (
            company_name, pricing_mode, currency, linehaul_rate_cents_per_mile,
            minimum_charge_cents, fuel_surcharge_basis_points, accessorial_policy,
            quote_expiration_days, rate_confirmation_required, customer_quote_terms,
            updated_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        on conflict (company_name) do update
        set pricing_mode = excluded.pricing_mode,
            currency = excluded.currency,
            linehaul_rate_cents_per_mile = excluded.linehaul_rate_cents_per_mile,
            minimum_charge_cents = excluded.minimum_charge_cents,
            fuel_surcharge_basis_points = excluded.fuel_surcharge_basis_points,
            accessorial_policy = excluded.accessorial_policy,
            quote_expiration_days = excluded.quote_expiration_days,
            rate_confirmation_required = excluded.rate_confirmation_required,
            customer_quote_terms = excluded.customer_quote_terms,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_at = now()
        "#,
    )
    .bind(&after.company_name)
    .bind(&after.configuration.pricing_mode)
    .bind(&after.configuration.currency)
    .bind(after.configuration.linehaul_rate_cents_per_mile)
    .bind(after.configuration.minimum_charge_cents)
    .bind(after.configuration.fuel_surcharge_basis_points)
    .bind(&after.configuration.accessorial_policy)
    .bind(after.configuration.quote_expiration_days)
    .bind(after.configuration.rate_confirmation_required)
    .bind(after.configuration.customer_quote_terms.as_deref())
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_rates_update_failed",
        );
    }

    if sqlx::query(
        r#"
        insert into starter_tms_broker_rate_config_audit (
            id, company_name, user_id, operation, route, idempotency_key,
            changed_fields, before_values, after_values
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&company_name)
    .bind(user.id)
    .bind(STARTER_RATES_OPERATION)
    .bind(STARTER_RATES_ROUTE)
    .bind(&idempotency_key)
    .bind(&changed_fields)
    .bind(starter_rates_audit_values(&before.configuration))
    .bind(starter_rates_audit_values(&after.configuration))
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_rates_audit_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_rates_update_failed",
        );
    }

    match starter_rates_response(db, &company_name, false).await {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_rates_query_failed",
        ),
    }
}

async fn starter_rates_response(
    db: &PgPool,
    company_name: &str,
    replayed: bool,
) -> Result<StarterRatesResponse, sqlx::Error> {
    let record = starter_rates_for_company(db, company_name).await?;
    Ok(starter_rates_response_from_record(record, replayed))
}

fn starter_rates_response_from_record(
    record: StarterBrokerRateRecord,
    replayed: bool,
) -> StarterRatesResponse {
    StarterRatesResponse {
        source: STARTER_RATES_SOURCE,
        customer_route: STARTER_RATES_CUSTOMER_ROUTE,
        configuration: record.configuration,
        write_enabled: true,
        replayed,
        updated_at: record.updated_at,
        audit_evidence: STARTER_RATES_AUDIT_EVIDENCE,
    }
}

async fn starter_rates_for_company(
    db: &PgPool,
    company_name: &str,
) -> Result<StarterBrokerRateRecord, sqlx::Error> {
    let row = sqlx::query_as::<_, StarterBrokerRateRow>(
        r#"
        select company_name, pricing_mode, currency, linehaul_rate_cents_per_mile,
               minimum_charge_cents, fuel_surcharge_basis_points, accessorial_policy,
               quote_expiration_days, rate_confirmation_required, customer_quote_terms,
               updated_at
        from starter_tms_broker_rate_configs
        where lower(company_name) = lower($1)
        "#,
    )
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    Ok(match row {
        Some(row) => StarterBrokerRateRecord {
            company_name: row.company_name,
            configuration: StarterBrokerRateConfig {
                pricing_mode: row.pricing_mode,
                currency: row.currency,
                linehaul_rate_cents_per_mile: row.linehaul_rate_cents_per_mile,
                minimum_charge_cents: row.minimum_charge_cents,
                fuel_surcharge_basis_points: row.fuel_surcharge_basis_points,
                accessorial_policy: row.accessorial_policy,
                quote_expiration_days: row.quote_expiration_days,
                rate_confirmation_required: row.rate_confirmation_required,
                customer_quote_terms: clean_optional_text(row.customer_quote_terms.as_deref()),
            },
            updated_at: Some(row.updated_at),
        },
        None => default_starter_rates_record(company_name),
    })
}

fn default_starter_rates_record(company_name: &str) -> StarterBrokerRateRecord {
    StarterBrokerRateRecord {
        company_name: company_name.to_string(),
        configuration: StarterBrokerRateConfig {
            pricing_mode: "per_mile".to_string(),
            currency: "USD".to_string(),
            linehaul_rate_cents_per_mile: 250,
            minimum_charge_cents: 75000,
            fuel_surcharge_basis_points: 1500,
            accessorial_policy: "approval_required".to_string(),
            quote_expiration_days: 7,
            rate_confirmation_required: true,
            customer_quote_terms: Some(
                "Rates are estimates until the broker confirms the load.".to_string(),
            ),
        },
        updated_at: None,
    }
}

fn normalize_starter_rates_patch(value: &Value) -> Result<StarterBrokerRatePatch, &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_rates_payload_invalid");
    };
    let mut patch = StarterBrokerRatePatch::default();

    for (key, nested) in object {
        match key.as_str() {
            "configuration" => parse_starter_rates_configuration_patch(nested, &mut patch)?,
            _ => return Err("starter_tms_rates_forbidden_field"),
        }
    }

    if patch.is_empty() {
        return Err("starter_tms_rates_empty");
    }

    Ok(patch)
}

fn parse_starter_rates_configuration_patch(
    value: &Value,
    patch: &mut StarterBrokerRatePatch,
) -> Result<(), &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_rates_payload_invalid");
    };

    for (key, value) in object {
        match key.as_str() {
            "pricing_mode" => {
                patch.pricing_mode = Some(required_choice(
                    value,
                    &["manual_quote", "per_mile", "minimum_plus_mileage"],
                    "starter_tms_rates_pricing_mode_invalid",
                )?)
            }
            "currency" => {
                patch.currency = Some(required_choice(
                    value,
                    &["USD", "CAD"],
                    "starter_tms_rates_currency_invalid",
                )?)
            }
            "linehaul_rate_cents_per_mile" => {
                patch.linehaul_rate_cents_per_mile = Some(required_i64_range(
                    value,
                    0,
                    100_000,
                    "starter_tms_rates_linehaul_invalid",
                )?)
            }
            "minimum_charge_cents" => {
                patch.minimum_charge_cents = Some(required_i64_range(
                    value,
                    0,
                    100_000_000,
                    "starter_tms_rates_minimum_invalid",
                )?)
            }
            "fuel_surcharge_basis_points" => {
                patch.fuel_surcharge_basis_points =
                    Some(
                        required_i64_range(value, 0, 10_000, "starter_tms_rates_fuel_invalid")?
                            as i32,
                    )
            }
            "accessorial_policy" => {
                patch.accessorial_policy = Some(required_choice(
                    value,
                    &["approval_required", "pass_through", "included"],
                    "starter_tms_rates_accessorial_policy_invalid",
                )?)
            }
            "quote_expiration_days" => {
                patch.quote_expiration_days = Some(required_i64_range(
                    value,
                    1,
                    90,
                    "starter_tms_rates_quote_expiration_invalid",
                )? as i16)
            }
            "rate_confirmation_required" => {
                patch.rate_confirmation_required = Some(
                    value
                        .as_bool()
                        .ok_or("starter_tms_rates_confirmation_invalid")?,
                )
            }
            "customer_quote_terms" => {
                patch.customer_quote_terms = Some(optional_text(
                    value,
                    500,
                    "starter_tms_rates_terms_invalid",
                )?)
            }
            _ => return Err("starter_tms_rates_forbidden_field"),
        }
    }

    Ok(())
}

fn required_choice(
    value: &Value,
    choices: &[&str],
    error: &'static str,
) -> Result<String, &'static str> {
    let Some(value) = value.as_str() else {
        return Err(error);
    };
    let normalized = value.trim();
    choices
        .iter()
        .find(|choice| choice.eq_ignore_ascii_case(normalized))
        .map(|choice| (*choice).to_string())
        .ok_or(error)
}

fn required_i64_range(
    value: &Value,
    min: i64,
    max: i64,
    error: &'static str,
) -> Result<i64, &'static str> {
    let Some(value) = value.as_i64() else {
        return Err(error);
    };
    if value < min || value > max {
        return Err(error);
    }
    Ok(value)
}

fn optional_text(
    value: &Value,
    max_len: usize,
    error: &'static str,
) -> Result<Option<String>, &'static str> {
    if value.is_null() {
        return Ok(None);
    }
    let Some(value) = value.as_str() else {
        return Err(error);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.len() > max_len || value.contains('<') || value.contains('>') {
        return Err(error);
    }
    Ok(Some(value.to_string()))
}

fn apply_starter_rates_patch(
    mut record: StarterBrokerRateRecord,
    patch: StarterBrokerRatePatch,
) -> (StarterBrokerRateRecord, Vec<String>) {
    let before = record.configuration.clone();

    if let Some(value) = patch.pricing_mode {
        record.configuration.pricing_mode = value;
    }
    if let Some(value) = patch.currency {
        record.configuration.currency = value;
    }
    if let Some(value) = patch.linehaul_rate_cents_per_mile {
        record.configuration.linehaul_rate_cents_per_mile = value;
    }
    if let Some(value) = patch.minimum_charge_cents {
        record.configuration.minimum_charge_cents = value;
    }
    if let Some(value) = patch.fuel_surcharge_basis_points {
        record.configuration.fuel_surcharge_basis_points = value;
    }
    if let Some(value) = patch.accessorial_policy {
        record.configuration.accessorial_policy = value;
    }
    if let Some(value) = patch.quote_expiration_days {
        record.configuration.quote_expiration_days = value;
    }
    if let Some(value) = patch.rate_confirmation_required {
        record.configuration.rate_confirmation_required = value;
    }
    if let Some(value) = patch.customer_quote_terms {
        record.configuration.customer_quote_terms = value;
    }

    let changed_fields = starter_rates_changed_fields(&before, &record.configuration);
    (record, changed_fields)
}

fn starter_rates_changed_fields(
    before: &StarterBrokerRateConfig,
    after: &StarterBrokerRateConfig,
) -> Vec<String> {
    let mut fields = Vec::new();
    for (field, changed) in [
        (
            "configuration.pricing_mode",
            before.pricing_mode != after.pricing_mode,
        ),
        ("configuration.currency", before.currency != after.currency),
        (
            "configuration.linehaul_rate_cents_per_mile",
            before.linehaul_rate_cents_per_mile != after.linehaul_rate_cents_per_mile,
        ),
        (
            "configuration.minimum_charge_cents",
            before.minimum_charge_cents != after.minimum_charge_cents,
        ),
        (
            "configuration.fuel_surcharge_basis_points",
            before.fuel_surcharge_basis_points != after.fuel_surcharge_basis_points,
        ),
        (
            "configuration.accessorial_policy",
            before.accessorial_policy != after.accessorial_policy,
        ),
        (
            "configuration.quote_expiration_days",
            before.quote_expiration_days != after.quote_expiration_days,
        ),
        (
            "configuration.rate_confirmation_required",
            before.rate_confirmation_required != after.rate_confirmation_required,
        ),
        (
            "configuration.customer_quote_terms",
            before.customer_quote_terms != after.customer_quote_terms,
        ),
    ] {
        if changed {
            fields.push(field.to_string());
        }
    }
    fields
}

async fn starter_rates_idempotency_seen(
    db: &PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1 from starter_tms_broker_rate_config_audit
            where lower(company_name) = lower($1) and idempotency_key = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_one(db)
    .await
}

fn starter_rates_audit_values(config: &StarterBrokerRateConfig) -> Value {
    json!({
        "configuration": {
            "pricing_mode": config.pricing_mode.as_str(),
            "currency": config.currency.as_str(),
            "linehaul_rate_configured": config.linehaul_rate_cents_per_mile > 0,
            "minimum_charge_configured": config.minimum_charge_cents > 0,
            "fuel_surcharge_configured": config.fuel_surcharge_basis_points > 0,
            "accessorial_policy": config.accessorial_policy.as_str(),
            "quote_expiration_days": config.quote_expiration_days,
            "rate_confirmation_required": config.rate_confirmation_required,
            "customer_quote_terms_present": config.customer_quote_terms.is_some()
        }
    })
}

fn starter_rates_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(STARTER_RATES_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == STARTER_RATES_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "csrf_required"))
}

fn starter_rates_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(STARTER_RATES_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            api_error(
                StatusCode::BAD_REQUEST,
                "starter_tms_rates_idempotency_required",
            )
        })?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_rates_idempotency_invalid",
        ));
    }

    Ok(key.to_string())
}

fn starter_rates_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
        .map(str::to_string)
}

fn clean_optional_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

impl StarterBrokerRatePatch {
    fn is_empty(&self) -> bool {
        self.pricing_mode.is_none()
            && self.currency.is_none()
            && self.linehaul_rate_cents_per_mile.is_none()
            && self.minimum_charge_cents.is_none()
            && self.fuel_surcharge_basis_points.is_none()
            && self.accessorial_policy.is_none()
            && self.quote_expiration_days.is_none()
            && self.rate_confirmation_required.is_none()
            && self.customer_quote_terms.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    use crate::{
        config::AppConfig, loadboard::client::LoadboardClient, middleware::rate_limit::RateLimiter,
    };

    fn test_state() -> AppState {
        let mut config = AppConfig::from_env();
        config.database_url = None;

        AppState {
            config,
            db: None,
            search_rate_limiter: RateLimiter::default(),
            loadboard_client: LoadboardClient::new("https://stloads.example", None),
        }
    }

    #[test]
    fn starter_rates_response_is_customer_safe_and_writable() {
        let response = starter_rates_response_from_record(
            default_starter_rates_record("Saber Logistics"),
            false,
        );
        let payload = serde_json::to_string(&response).expect("rates response json");

        assert_eq!(response.source, "starter_tms");
        assert_eq!(response.customer_route, "/tms");
        assert!(response.write_enabled);
        assert_eq!(response.configuration.currency, "USD");
        assert_eq!(response.configuration.pricing_mode, "per_mile");
        assert_eq!(response.configuration.linehaul_rate_cents_per_mile, 250);
        assert_eq!(response.configuration.minimum_charge_cents, 75000);
        assert_eq!(response.audit_evidence, STARTER_RATES_AUDIT_EVIDENCE);

        for forbidden in [
            "/api/finance/rates",
            "finance.rates",
            "provider_payload",
            "database",
            "permission",
            "Feature Library",
            "margin",
            "cost",
            "stripe_customer_id",
            "price_",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter rates leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_rates_patch_accepts_basic_broker_configuration() {
        let patch = normalize_starter_rates_patch(&json!({
            "configuration": {
                "pricing_mode": "minimum_plus_mileage",
                "currency": "CAD",
                "linehaul_rate_cents_per_mile": 325,
                "minimum_charge_cents": 92500,
                "fuel_surcharge_basis_points": 1825,
                "accessorial_policy": "pass_through",
                "quote_expiration_days": 14,
                "rate_confirmation_required": true,
                "customer_quote_terms": "Quote expires after acceptance window."
            }
        }))
        .expect("valid rates patch");
        let before = default_starter_rates_record("Saber Logistics");
        let (after, changed_fields) = apply_starter_rates_patch(before, patch);

        assert_eq!(after.configuration.pricing_mode, "minimum_plus_mileage");
        assert_eq!(after.configuration.currency, "CAD");
        assert_eq!(after.configuration.linehaul_rate_cents_per_mile, 325);
        assert_eq!(after.configuration.minimum_charge_cents, 92500);
        assert_eq!(after.configuration.fuel_surcharge_basis_points, 1825);
        assert_eq!(after.configuration.accessorial_policy, "pass_through");
        assert_eq!(after.configuration.quote_expiration_days, 14);
        assert!(changed_fields.contains(&"configuration.pricing_mode".to_string()));
        assert!(changed_fields.contains(&"configuration.currency".to_string()));
        assert!(changed_fields.contains(&"configuration.customer_quote_terms".to_string()));
    }

    #[test]
    fn starter_rates_patch_rejects_forbidden_or_unsafe_fields() {
        for payload in [
            json!({"admin": {"tenant": true}}),
            json!({"configuration": {"provider_payload": "secret"}}),
            json!({"configuration": {"margin": 10}}),
            json!({"configuration": {"cost_amount": 1200}}),
            json!({"configuration": {"customer_quote_terms": "<script>alert(1)</script>"}}),
        ] {
            let error = normalize_starter_rates_patch(&payload).unwrap_err();
            assert!(
                matches!(
                    error,
                    "starter_tms_rates_forbidden_field" | "starter_tms_rates_terms_invalid"
                ),
                "unexpected error {error}"
            );
        }
    }

    #[test]
    fn starter_rates_validation_returns_stable_errors() {
        for (payload, expected) in [
            (json!({}), "starter_tms_rates_empty"),
            (
                json!({"configuration": {"pricing_mode": "spot_market"}}),
                "starter_tms_rates_pricing_mode_invalid",
            ),
            (
                json!({"configuration": {"currency": "EUR"}}),
                "starter_tms_rates_currency_invalid",
            ),
            (
                json!({"configuration": {"linehaul_rate_cents_per_mile": -1}}),
                "starter_tms_rates_linehaul_invalid",
            ),
            (
                json!({"configuration": {"minimum_charge_cents": -1}}),
                "starter_tms_rates_minimum_invalid",
            ),
            (
                json!({"configuration": {"fuel_surcharge_basis_points": 10001}}),
                "starter_tms_rates_fuel_invalid",
            ),
            (
                json!({"configuration": {"accessorial_policy": "hidden"}}),
                "starter_tms_rates_accessorial_policy_invalid",
            ),
            (
                json!({"configuration": {"quote_expiration_days": 0}}),
                "starter_tms_rates_quote_expiration_invalid",
            ),
        ] {
            assert_eq!(
                normalize_starter_rates_patch(&payload).unwrap_err(),
                expected
            );
        }
    }

    #[test]
    fn starter_rates_audit_values_do_not_store_raw_terms_or_amounts() {
        let config = StarterBrokerRateConfig {
            customer_quote_terms: Some("Customer-specific sensitive terms".to_string()),
            ..default_starter_rates_record("Saber Logistics").configuration
        };
        let audit = starter_rates_audit_values(&config);
        let audit_json = audit.to_string();

        assert_eq!(audit["configuration"]["linehaul_rate_configured"], true);
        assert_eq!(audit["configuration"]["customer_quote_terms_present"], true);
        assert!(!audit_json.contains("Customer-specific"));
        assert!(!audit_json.contains("75000"));
        assert!(!audit_json.contains("250"));
    }

    #[test]
    fn starter_rates_sql_and_migration_cover_scope_idempotency_and_audit() {
        let source = include_str!("starter_rates.rs");
        let migration = include_str!("../../migrations/0408_starter_tms_broker_rates.sql");

        for required in [
            "where lower(company_name) = lower($1)",
            "starter_tms_broker_rate_config_audit",
            "idempotency_key",
            "STARTER_RATES_CSRF_TOKEN",
            "starter_tms_rates_forbidden_field",
            "starter_tms_broker_rate_configs",
        ] {
            assert!(
                source.contains(required) || migration.contains(required),
                "missing Starter rates evidence {required}"
            );
        }
    }

    #[tokio::test]
    async fn starter_rates_requires_authenticated_session() {
        let app = starter_rates_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/rates")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn starter_rates_update_requires_authenticated_session() {
        let app = starter_rates_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri("/rates")
                    .header(STARTER_RATES_CSRF_HEADER, STARTER_RATES_CSRF_TOKEN)
                    .header(STARTER_RATES_IDEMPOTENCY_HEADER, "rates-test-key")
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
