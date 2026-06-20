use std::{env, time::Instant};

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, TimeZone, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    api::{
        auth::{api_error, require_user, AuthUser},
        permissions::{has_permission, SABERTECH_ADMIN_ACCESS},
        starter_observability::write_starter_observability_event_internal,
    },
    state::AppState,
};

type HmacSha256 = Hmac<Sha256>;

const STARTER_TMS_PLAN_CODE: &str = "starter";
const STARTER_TMS_PLAN_LABEL: &str = "Saber Launch";
const STARTER_TMS_ACTIVE_TIER_CODE: &str = "saber_launch";
const STARTER_TMS_ADMIN_BUILD_STATE: &str = "admin_build_access";
const STARTER_TMS_SOURCE: &str = "starter_tms";
const STARTER_TMS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_TMS_USAGE_ROUTE: &str = "GET /api/starter-tms/usage";
const STARTER_TMS_UPGRADE_ROUTE: &str = "POST /api/starter-tms/billing/checkout";
const STARTER_TMS_LOAD_SOURCE_LABEL: &str = "Starter TMS /tms";
const STARTER_TMS_TRIAL_DAYS: i64 = 7;
const STARTER_TMS_MONTHLY_LOAD_LIMIT: i64 = 25;
const STARTER_TMS_MONTHLY_MILEAGE_LIMIT: i64 = 100;
const STARTER_TMS_DOCUMENT_UPLOAD_LIMIT: i64 = 100;
const STARTER_TMS_USER_SEAT_LIMIT: i64 = 1;
const STARTER_TMS_RETENTION_DAYS: i64 = 90;
const STARTER_TMS_USAGE_AUDIT_EVIDENCE: &str = "company_scoped_starter_usage_snapshot";
const STRIPE_SECRET_KEY_ENV: &str = "STRIPE_SECRET_KEY";
const STRIPE_WEBHOOK_SECRET_ENV: &str = "STRIPE_WEBHOOK_SECRET";
const STRIPE_STARTER_PRICE_ID_ENV: &str = "STRIPE_STARTER_PRICE_ID";
const PUBLIC_BASE_URL_ENV: &str = "PUBLIC_BASE_URL";
const STRIPE_CHECKOUT_SESSIONS_URL: &str = "https://api.stripe.com/v1/checkout/sessions";
const STRIPE_BILLING_PORTAL_SESSIONS_URL: &str =
    "https://api.stripe.com/v1/billing_portal/sessions";
const STRIPE_IDEMPOTENCY_HEADER: &str = "Idempotency-Key";
const STARTER_BILLING_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_BILLING_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_BILLING_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STRIPE_SIGNATURE_HEADER: &str = "stripe-signature";
const STRIPE_SIGNATURE_TOLERANCE_SECONDS: i64 = 300;

pub fn starter_billing_routes() -> Router<AppState> {
    Router::new()
        .route("/entitlement", get(starter_tms_entitlement))
        .route("/usage", get(starter_tms_usage))
        .route("/billing/checkout", post(create_starter_checkout))
        .route("/billing/portal", post(create_starter_billing_portal))
        .route("/billing/webhook", post(stripe_starter_webhook))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StarterTmsPremiumAction {
    CreateLoad,
    Mileage,
    DraftPersistence,
    DocumentUpload,
    FollowUpsLite,
    StloadsPush,
    TrackingLite,
}

impl StarterTmsPremiumAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::CreateLoad => "create_load",
            Self::Mileage => "mileage",
            Self::DraftPersistence => "draft_persistence",
            Self::DocumentUpload => "document_upload",
            Self::FollowUpsLite => "follow_ups_lite",
            Self::StloadsPush => "stloads_push",
            Self::TrackingLite => "tracking_lite",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StarterTmsEntitlementDecision {
    pub allowed: bool,
    pub state: &'static str,
    pub plan_code: Option<&'static str>,
    pub reason: Option<&'static str>,
    pub admin_build_access: bool,
    pub trial_started_at: Option<DateTime<Utc>>,
    pub trial_ends_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StarterTmsSubscriptionSnapshot {
    pub plan_code: String,
    pub status: String,
    pub entitlement_state: String,
    pub current_period_end: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StarterTmsTrialWindow {
    pub started_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct StarterTmsSubscriptionRow {
    company_name: String,
    stripe_customer_id: Option<String>,
    stripe_subscription_id: Option<String>,
    plan_code: String,
    status: String,
    entitlement_state: String,
    current_period_end: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Default)]
struct StarterBillingRequest {
    #[serde(default)]
    return_path: Option<String>,
}

#[derive(Debug, Serialize)]
struct StarterTmsEntitlementResponse {
    entitled: bool,
    plan: Option<&'static str>,
    state: &'static str,
    active_tier: &'static str,
    plan_label: &'static str,
    actions: Vec<&'static str>,
    billing_available: bool,
    admin_build_access: bool,
    upgrade_required: bool,
    upgrade_route: &'static str,
    trial: StarterTmsTrialResponse,
    tiers: Vec<StarterTmsPlanTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct StarterTmsUsageCounts {
    monthly_loads_created: i64,
    monthly_mileage_estimates: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTmsUsageResponse {
    source: &'static str,
    customer_route: &'static str,
    plan: Option<&'static str>,
    entitlement_state: &'static str,
    active_tier: &'static str,
    plan_label: &'static str,
    admin_build_access: bool,
    billing_available: bool,
    upgrade_required: bool,
    upgrade_route: &'static str,
    trial: StarterTmsTrialResponse,
    tiers: Vec<StarterTmsPlanTier>,
    limits: Vec<StarterTmsPlanLimit>,
    policies: Vec<StarterTmsPlanPolicy>,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTmsTrialResponse {
    status: &'static str,
    days: i64,
    days_remaining: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    started_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ends_at: Option<DateTime<Utc>>,
    upgrade_required: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTmsPlanTier {
    code: &'static str,
    label: &'static str,
    state: &'static str,
    summary: &'static str,
    active: bool,
    enabled: bool,
    checkout_enabled: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTmsPlanLimit {
    key: &'static str,
    label: &'static str,
    limit: i64,
    used: i64,
    remaining: i64,
    state: &'static str,
    enabled: bool,
    server_enforced: bool,
    reset: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTmsPlanPolicy {
    key: &'static str,
    label: &'static str,
    value: &'static str,
    state: &'static str,
    server_enforced: bool,
}

#[derive(Debug, Serialize)]
struct StarterBillingSessionResponse {
    url: String,
    state: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StripeBillingSettings {
    secret_key: String,
    starter_price_id: String,
    public_base_url: String,
}

#[derive(Debug, Deserialize)]
struct StripeSessionResponse {
    id: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StripeWebhookEvent {
    id: String,
    #[serde(rename = "type")]
    event_type: String,
    data: StripeWebhookData,
}

#[derive(Debug, Deserialize)]
struct StripeWebhookData {
    object: Value,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StarterTmsSubscriptionUpdate {
    company_name: String,
    stripe_customer_id: Option<String>,
    stripe_subscription_id: Option<String>,
    plan_code: String,
    status: String,
    entitlement_state: String,
    current_period_end: Option<DateTime<Utc>>,
}

impl StarterTmsEntitlementDecision {
    fn allowed_active() -> Self {
        Self {
            allowed: true,
            state: "active",
            plan_code: Some(STARTER_TMS_PLAN_CODE),
            reason: None,
            admin_build_access: false,
            trial_started_at: None,
            trial_ends_at: None,
        }
    }

    fn allowed_subscription_trial() -> Self {
        Self {
            allowed: true,
            state: "trialing",
            plan_code: Some(STARTER_TMS_PLAN_CODE),
            reason: None,
            admin_build_access: false,
            trial_started_at: None,
            trial_ends_at: None,
        }
    }

    fn allowed_trial(trial: &StarterTmsTrialWindow) -> Self {
        Self {
            allowed: true,
            state: "trialing",
            plan_code: Some(STARTER_TMS_PLAN_CODE),
            reason: None,
            admin_build_access: false,
            trial_started_at: Some(trial.started_at),
            trial_ends_at: Some(trial.ends_at),
        }
    }

    fn allowed_admin_build() -> Self {
        Self {
            allowed: true,
            state: STARTER_TMS_ADMIN_BUILD_STATE,
            plan_code: None,
            reason: None,
            admin_build_access: true,
            trial_started_at: None,
            trial_ends_at: None,
        }
    }

    fn denied(state: &'static str, reason: &'static str) -> Self {
        Self {
            allowed: false,
            state,
            plan_code: None,
            reason: Some(reason),
            admin_build_access: false,
            trial_started_at: None,
            trial_ends_at: None,
        }
    }

    fn denied_with_trial(
        state: &'static str,
        reason: &'static str,
        trial: &StarterTmsTrialWindow,
    ) -> Self {
        Self {
            allowed: false,
            state,
            plan_code: Some(STARTER_TMS_PLAN_CODE),
            reason: Some(reason),
            admin_build_access: false,
            trial_started_at: Some(trial.started_at),
            trial_ends_at: Some(trial.ends_at),
        }
    }

    fn to_response(&self, billing_available: bool) -> StarterTmsEntitlementResponse {
        StarterTmsEntitlementResponse {
            entitled: self.allowed,
            plan: self.plan_code,
            state: self.state,
            active_tier: STARTER_TMS_ACTIVE_TIER_CODE,
            plan_label: STARTER_TMS_PLAN_LABEL,
            actions: if self.allowed {
                vec![
                    StarterTmsPremiumAction::CreateLoad.as_str(),
                    StarterTmsPremiumAction::Mileage.as_str(),
                ]
            } else {
                Vec::new()
            },
            billing_available,
            admin_build_access: self.admin_build_access,
            upgrade_required: starter_tms_upgrade_required(self),
            upgrade_route: STARTER_TMS_UPGRADE_ROUTE,
            trial: starter_tms_trial_response(self, Utc::now()),
            tiers: starter_tms_plan_tiers(billing_available),
            reason: self.reason,
        }
    }
}

impl StarterTmsSubscriptionRow {
    fn snapshot(&self) -> StarterTmsSubscriptionSnapshot {
        StarterTmsSubscriptionSnapshot {
            plan_code: self.plan_code.clone(),
            status: self.status.clone(),
            entitlement_state: self.entitlement_state.clone(),
            current_period_end: self.current_period_end,
        }
    }
}

pub async fn require_starter_tms_entitlement(
    state: &AppState,
    user: &AuthUser,
    action: StarterTmsPremiumAction,
) -> Result<StarterTmsEntitlementDecision, Response> {
    let decision = match starter_tms_entitlement_decision_for_user(state, user).await {
        Ok(decision) => decision,
        Err(response) => return Err(response),
    };

    if !decision.allowed {
        return Err(starter_tms_denial_response(state, user, action, &decision).await);
    }

    let counts = if decision.admin_build_access {
        StarterTmsUsageCounts::default()
    } else {
        let Some(company_name) = starter_company_scope(user) else {
            return Err(api_error(
                StatusCode::FORBIDDEN,
                "starter_tms_company_scope_required",
            ));
        };
        let Some(db) = &state.db else {
            return Err(api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "database_unconfigured",
            ));
        };
        match starter_tms_usage_counts_for_company(db, &company_name).await {
            Ok(counts) => counts,
            Err(_) => {
                return Err(api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "starter_tms_usage_query_failed",
                ))
            }
        }
    };

    if let Err(limit_decision) = starter_tms_plan_limit_decision(&decision, action, &counts) {
        return Err(starter_tms_denial_response(state, user, action, &limit_decision).await);
    }

    Ok(decision)
}

async fn starter_tms_entitlement(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let decision = match starter_tms_entitlement_decision_for_user(&state, &user).await {
        Ok(decision) => decision,
        Err(response) => return response,
    };

    Json(decision.to_response(stripe_billing_available(&state))).into_response()
}

async fn starter_tms_usage(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let decision = match starter_tms_entitlement_decision_for_user(&state, &user).await {
        Ok(decision) => decision,
        Err(response) => return response,
    };
    let counts = match starter_tms_usage_counts_for_company(db, &company_name).await {
        Ok(counts) => counts,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_usage_query_failed",
            )
        }
    };

    Json(starter_tms_usage_response_from_counts(
        &decision,
        counts,
        stripe_billing_available(&state),
    ))
    .into_response()
}

async fn create_starter_checkout(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: Option<Json<StarterBillingRequest>>,
) -> Response {
    let started = Instant::now();
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = starter_billing_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_billing_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let settings = match stripe_billing_settings(&state) {
        Ok(settings) => settings,
        Err(response) => return response,
    };

    let existing = match starter_tms_subscription_for_company(db, &company_name).await {
        Ok(existing) => existing,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_subscription_query_failed",
            )
        }
    };
    let request = request.map(|Json(request)| request).unwrap_or_default();
    let return_path = safe_billing_return_path(request.return_path.as_deref());
    let form = stripe_checkout_session_form(
        &settings,
        &company_name,
        &user,
        existing.as_ref(),
        return_path,
    );

    let _ = write_starter_billing_event(
        db,
        Some(user.id),
        Some(&company_name),
        "POST /api/starter-tms/billing/checkout",
        "stripe_checkout_create_attempt",
        "attempted",
        Some(&idempotency_key),
        None,
        None,
    )
    .await;

    let response = match reqwest::Client::new()
        .post(STRIPE_CHECKOUT_SESSIONS_URL)
        .bearer_auth(&settings.secret_key)
        .header(STRIPE_IDEMPOTENCY_HEADER, &idempotency_key)
        .form(&form)
        .send()
        .await
    {
        Ok(response) => response,
        Err(_) => {
            let _ = write_starter_billing_event(
                db,
                Some(user.id),
                Some(&company_name),
                "POST /api/starter-tms/billing/checkout",
                "stripe_checkout_create_failed",
                "provider_unavailable",
                Some(&idempotency_key),
                None,
                None,
            )
            .await;
            return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
        }
    };

    if !response.status().is_success() {
        let _ = write_starter_billing_event(
            db,
            Some(user.id),
            Some(&company_name),
            "POST /api/starter-tms/billing/checkout",
            "stripe_checkout_create_failed",
            "provider_rejected",
            Some(&idempotency_key),
            None,
            None,
        )
        .await;
        return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
    }

    let Ok(session) = response.json::<StripeSessionResponse>().await else {
        return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
    };
    let Some(url) = session.url.filter(|url| url.starts_with("https://")) else {
        return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
    };

    let _ = write_starter_billing_event(
        db,
        Some(user.id),
        Some(&company_name),
        "POST /api/starter-tms/billing/checkout",
        "stripe_checkout_created",
        "success",
        Some(&idempotency_key),
        session.id.as_deref(),
        Some("checkout.session"),
    )
    .await;

    let _elapsed = started.elapsed();
    Json(StarterBillingSessionResponse {
        url,
        state: "checkout_created",
    })
    .into_response()
}

async fn create_starter_billing_portal(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: Option<Json<StarterBillingRequest>>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    if let Err(response) = starter_billing_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_billing_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let Some(company_name) = starter_company_scope(&user) else {
        return api_error(StatusCode::FORBIDDEN, "starter_tms_company_scope_required");
    };
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let settings = match stripe_billing_settings(&state) {
        Ok(settings) => settings,
        Err(response) => return response,
    };
    let existing = match starter_tms_subscription_for_company(db, &company_name).await {
        Ok(Some(existing)) => existing,
        Ok(None) => {
            return api_error(
                StatusCode::PAYMENT_REQUIRED,
                "starter_tms_billing_customer_required",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_subscription_query_failed",
            )
        }
    };
    let Some(customer_id) = existing
        .stripe_customer_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(
            StatusCode::PAYMENT_REQUIRED,
            "starter_tms_billing_customer_required",
        );
    };

    let request = request.map(|Json(request)| request).unwrap_or_default();
    let return_url = billing_url(
        &settings.public_base_url,
        safe_billing_return_path(request.return_path.as_deref()),
    );
    let form = vec![
        ("customer".to_string(), customer_id.to_string()),
        ("return_url".to_string(), return_url),
    ];

    let _ = write_starter_billing_event(
        db,
        Some(user.id),
        Some(&company_name),
        "POST /api/starter-tms/billing/portal",
        "stripe_portal_create_attempt",
        "attempted",
        Some(&idempotency_key),
        None,
        None,
    )
    .await;

    let response = match reqwest::Client::new()
        .post(STRIPE_BILLING_PORTAL_SESSIONS_URL)
        .bearer_auth(&settings.secret_key)
        .header(STRIPE_IDEMPOTENCY_HEADER, &idempotency_key)
        .form(&form)
        .send()
        .await
    {
        Ok(response) => response,
        Err(_) => return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable"),
    };

    if !response.status().is_success() {
        return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
    }

    let Ok(session) = response.json::<StripeSessionResponse>().await else {
        return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
    };
    let Some(url) = session.url.filter(|url| url.starts_with("https://")) else {
        return api_error(StatusCode::BAD_GATEWAY, "starter_tms_billing_unavailable");
    };

    let _ = write_starter_billing_event(
        db,
        Some(user.id),
        Some(&company_name),
        "POST /api/starter-tms/billing/portal",
        "stripe_portal_created",
        "success",
        Some(&idempotency_key),
        session.id.as_deref(),
        Some("billing_portal.session"),
    )
    .await;

    Json(StarterBillingSessionResponse {
        url,
        state: "portal_created",
    })
    .into_response()
}

async fn stripe_starter_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let signature = match headers
        .get(STRIPE_SIGNATURE_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(signature) => signature,
        None => {
            return api_error(
                StatusCode::BAD_REQUEST,
                "starter_tms_webhook_signature_required",
            )
        }
    };
    let webhook_secret = match env::var(STRIPE_WEBHOOK_SECRET_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        Some(secret) => secret,
        None => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "starter_tms_webhook_secret_unconfigured",
            )
        }
    };
    if verify_stripe_webhook_signature(&body, signature, &webhook_secret, Utc::now().timestamp())
        .is_err()
    {
        return api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_webhook_signature_invalid",
        );
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };
    let event = match serde_json::from_slice::<StripeWebhookEvent>(&body) {
        Ok(event) => event,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "starter_tms_webhook_invalid_json"),
    };

    let update = starter_subscription_update_from_webhook(&event);
    if let Some(update) = update {
        if upsert_starter_tms_subscription(db, &update).await.is_err() {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_subscription_update_failed",
            );
        }
        if write_starter_billing_event(
            db,
            None,
            Some(&update.company_name),
            "POST /api/starter-tms/billing/webhook",
            "stripe_webhook_subscription_updated",
            "accepted",
            None,
            Some(&event.id),
            Some(&event.event_type),
        )
        .await
        .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_webhook_audit_failed",
            );
        }
    } else if write_starter_billing_event(
        db,
        None,
        None,
        "POST /api/starter-tms/billing/webhook",
        "stripe_webhook_ignored",
        "ignored",
        None,
        Some(&event.id),
        Some(&event.event_type),
    )
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_webhook_audit_failed",
        );
    }

    Json(serde_json::json!({
        "state": "accepted"
    }))
    .into_response()
}

async fn starter_tms_entitlement_decision_for_user(
    state: &AppState,
    user: &AuthUser,
) -> Result<StarterTmsEntitlementDecision, Response> {
    if has_permission(user, SABERTECH_ADMIN_ACCESS) {
        return Ok(StarterTmsEntitlementDecision::allowed_admin_build());
    }

    let Some(company_name) = starter_company_scope(user) else {
        return Err(api_error(
            StatusCode::FORBIDDEN,
            "starter_tms_company_scope_required",
        ));
    };
    let Some(db) = &state.db else {
        return Err(api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unconfigured",
        ));
    };
    let subscription = match starter_tms_subscription_for_company(db, &company_name).await {
        Ok(subscription) => subscription.map(|row| row.snapshot()),
        Err(_) => {
            return Err(api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_subscription_query_failed",
            ))
        }
    };
    let trial_window = match starter_tms_trial_window_for_company(db, &company_name).await {
        Ok(trial_window) => trial_window,
        Err(_) => {
            return Err(api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_trial_query_failed",
            ))
        }
    };

    Ok(starter_tms_entitlement_decision_from_subscription_at(
        user,
        subscription.as_ref(),
        trial_window.as_ref(),
        Utc::now(),
    ))
}

pub fn starter_tms_entitlement_decision_from_subscription(
    user: &AuthUser,
    subscription: Option<&StarterTmsSubscriptionSnapshot>,
) -> StarterTmsEntitlementDecision {
    starter_tms_entitlement_decision_from_subscription_at(user, subscription, None, Utc::now())
}

pub fn starter_tms_entitlement_decision_from_subscription_at(
    user: &AuthUser,
    subscription: Option<&StarterTmsSubscriptionSnapshot>,
    trial_window: Option<&StarterTmsTrialWindow>,
    now: DateTime<Utc>,
) -> StarterTmsEntitlementDecision {
    if has_permission(user, SABERTECH_ADMIN_ACCESS) {
        return StarterTmsEntitlementDecision::allowed_admin_build();
    }

    let Some(subscription) = subscription else {
        if let Some(trial_window) = trial_window {
            if trial_window.ends_at > now {
                return StarterTmsEntitlementDecision::allowed_trial(trial_window);
            }
            return StarterTmsEntitlementDecision::denied_with_trial(
                "expired",
                "starter_tms_trial_expired",
                trial_window,
            );
        }
        return StarterTmsEntitlementDecision::denied("none", "starter_tms_subscription_required");
    };
    if !subscription
        .plan_code
        .trim()
        .eq_ignore_ascii_case(STARTER_TMS_PLAN_CODE)
    {
        return StarterTmsEntitlementDecision::denied(
            "inactive",
            "starter_tms_subscription_required",
        );
    }
    if !matches!(
        subscription.status.trim().to_ascii_lowercase().as_str(),
        "active" | "trialing"
    ) {
        return StarterTmsEntitlementDecision::denied(
            "inactive",
            "starter_tms_subscription_inactive",
        );
    }
    if !matches!(
        subscription
            .entitlement_state
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "active" | "trialing"
    ) {
        return StarterTmsEntitlementDecision::denied(
            "inactive",
            "starter_tms_subscription_inactive",
        );
    }
    if subscription
        .current_period_end
        .is_some_and(|period_end| period_end < now)
    {
        return StarterTmsEntitlementDecision::denied(
            "expired",
            "starter_tms_subscription_inactive",
        );
    }

    if subscription.status.trim().eq_ignore_ascii_case("trialing")
        || subscription
            .entitlement_state
            .trim()
            .eq_ignore_ascii_case("trialing")
    {
        StarterTmsEntitlementDecision::allowed_subscription_trial()
    } else {
        StarterTmsEntitlementDecision::allowed_active()
    }
}

fn starter_tms_plan_limit_decision(
    decision: &StarterTmsEntitlementDecision,
    action: StarterTmsPremiumAction,
    counts: &StarterTmsUsageCounts,
) -> Result<(), StarterTmsEntitlementDecision> {
    if !decision.allowed {
        return Err(decision.clone());
    }
    if decision.admin_build_access {
        return Ok(());
    }

    match action {
        StarterTmsPremiumAction::CreateLoad
            if counts.monthly_loads_created >= STARTER_TMS_MONTHLY_LOAD_LIMIT =>
        {
            Err(StarterTmsEntitlementDecision::denied(
                "limit_reached",
                "starter_tms_monthly_load_limit_reached",
            ))
        }
        StarterTmsPremiumAction::Mileage
            if counts.monthly_mileage_estimates >= STARTER_TMS_MONTHLY_MILEAGE_LIMIT =>
        {
            Err(StarterTmsEntitlementDecision::denied(
                "limit_reached",
                "starter_tms_monthly_mileage_limit_reached",
            ))
        }
        StarterTmsPremiumAction::DraftPersistence => Err(StarterTmsEntitlementDecision::denied(
            "not_enabled",
            "starter_tms_server_drafts_not_enabled",
        )),
        StarterTmsPremiumAction::DocumentUpload => Ok(()),
        StarterTmsPremiumAction::FollowUpsLite => Ok(()),
        StarterTmsPremiumAction::StloadsPush => Ok(()),
        StarterTmsPremiumAction::TrackingLite => Ok(()),
        _ => Ok(()),
    }
}

fn starter_tms_usage_response_from_counts(
    decision: &StarterTmsEntitlementDecision,
    counts: StarterTmsUsageCounts,
    billing_available: bool,
) -> StarterTmsUsageResponse {
    let monthly_loads = starter_tms_plan_limit(
        "monthly_load_creation",
        "Monthly loads",
        STARTER_TMS_MONTHLY_LOAD_LIMIT,
        counts.monthly_loads_created,
        true,
        "monthly",
    );
    let mileage = starter_tms_plan_limit(
        "monthly_mileage_estimates",
        "Mileage estimates",
        STARTER_TMS_MONTHLY_MILEAGE_LIMIT,
        counts.monthly_mileage_estimates,
        true,
        "monthly",
    );
    let seats = starter_tms_plan_limit(
        "user_seats",
        "Users",
        STARTER_TMS_USER_SEAT_LIMIT,
        1,
        true,
        "subscription_period",
    );
    let server_drafts = starter_tms_plan_limit(
        "server_drafts",
        "Server drafts",
        0,
        0,
        false,
        "not_applicable",
    );
    let document_uploads = starter_tms_plan_limit(
        "document_uploads",
        "Document uploads",
        STARTER_TMS_DOCUMENT_UPLOAD_LIMIT,
        0,
        true,
        "monthly",
    );

    StarterTmsUsageResponse {
        source: STARTER_TMS_SOURCE,
        customer_route: STARTER_TMS_CUSTOMER_ROUTE,
        plan: decision.plan_code,
        entitlement_state: decision.state,
        active_tier: STARTER_TMS_ACTIVE_TIER_CODE,
        plan_label: STARTER_TMS_PLAN_LABEL,
        admin_build_access: decision.admin_build_access,
        billing_available,
        upgrade_required: starter_tms_upgrade_required(decision),
        upgrade_route: STARTER_TMS_UPGRADE_ROUTE,
        trial: starter_tms_trial_response(decision, Utc::now()),
        tiers: starter_tms_plan_tiers(billing_available),
        limits: vec![
            monthly_loads,
            mileage,
            seats,
            server_drafts,
            document_uploads,
        ],
        policies: starter_tms_plan_policies(),
        audit_evidence: STARTER_TMS_USAGE_AUDIT_EVIDENCE,
    }
}

fn starter_tms_upgrade_required(decision: &StarterTmsEntitlementDecision) -> bool {
    !decision.allowed && !decision.admin_build_access
}

fn starter_tms_trial_response(
    decision: &StarterTmsEntitlementDecision,
    now: DateTime<Utc>,
) -> StarterTmsTrialResponse {
    let status = if decision.admin_build_access {
        "internal_preview"
    } else if decision.trial_ends_at.is_some() && decision.state == "trialing" && decision.allowed {
        "active"
    } else if decision.trial_ends_at.is_some() && decision.state == "expired" {
        "expired"
    } else if decision.allowed {
        "subscribed"
    } else {
        "upgrade_required"
    };
    let days_remaining = decision
        .trial_ends_at
        .map(|ends_at| starter_tms_trial_days_remaining(ends_at, now))
        .unwrap_or(0);

    StarterTmsTrialResponse {
        status,
        days: STARTER_TMS_TRIAL_DAYS,
        days_remaining,
        started_at: decision.trial_started_at,
        ends_at: decision.trial_ends_at,
        upgrade_required: starter_tms_upgrade_required(decision),
    }
}

fn starter_tms_trial_days_remaining(ends_at: DateTime<Utc>, now: DateTime<Utc>) -> i64 {
    let remaining_seconds = (ends_at - now).num_seconds();
    if remaining_seconds <= 0 {
        0
    } else {
        (remaining_seconds + 86_399) / 86_400
    }
}

fn starter_tms_plan_tiers(billing_available: bool) -> Vec<StarterTmsPlanTier> {
    vec![
        StarterTmsPlanTier {
            code: STARTER_TMS_ACTIVE_TIER_CODE,
            label: STARTER_TMS_PLAN_LABEL,
            state: "active",
            summary: "Introductory TMS with build load, mileage, status, settings, and support.",
            active: true,
            enabled: true,
            checkout_enabled: billing_available,
        },
        StarterTmsPlanTier {
            code: "saber_growth",
            label: "Saber Growth",
            state: "locked",
            summary: "Expanded workflows are gated until this tier is released.",
            active: false,
            enabled: false,
            checkout_enabled: false,
        },
        StarterTmsPlanTier {
            code: "saber_pro",
            label: "Saber Pro",
            state: "locked",
            summary: "Advanced broker automation remains unavailable in the launch shell.",
            active: false,
            enabled: false,
            checkout_enabled: false,
        },
        StarterTmsPlanTier {
            code: "saber_command",
            label: "Saber Command",
            state: "locked",
            summary: "Command center features stay outside Saber Launch entitlement.",
            active: false,
            enabled: false,
            checkout_enabled: false,
        },
        StarterTmsPlanTier {
            code: "saber_enterprise",
            label: "Saber Enterprise",
            state: "locked",
            summary: "Enterprise operations remain scoped out for this subscription gate.",
            active: false,
            enabled: false,
            checkout_enabled: false,
        },
    ]
}

fn starter_tms_plan_limit(
    key: &'static str,
    label: &'static str,
    limit: i64,
    used: i64,
    enabled: bool,
    reset: &'static str,
) -> StarterTmsPlanLimit {
    let safe_used = used.max(0);
    let remaining = if enabled {
        limit.saturating_sub(safe_used).max(0)
    } else {
        0
    };
    StarterTmsPlanLimit {
        key,
        label,
        limit,
        used: safe_used,
        remaining,
        state: starter_tms_plan_limit_state(enabled, safe_used, limit),
        enabled,
        server_enforced: true,
        reset,
    }
}

fn starter_tms_plan_limit_state(enabled: bool, used: i64, limit: i64) -> &'static str {
    if !enabled {
        return "not_enabled";
    }
    if limit <= 0 || used >= limit {
        return "at_limit";
    }
    let remaining = limit - used;
    if remaining <= 1 || used.saturating_mul(100) >= limit.saturating_mul(80) {
        "near_limit"
    } else {
        "available"
    }
}

fn starter_tms_plan_policies() -> Vec<StarterTmsPlanPolicy> {
    vec![
        StarterTmsPlanPolicy {
            key: "support_level",
            label: "Support",
            value: "Starter support",
            state: "included",
            server_enforced: true,
        },
        StarterTmsPlanPolicy {
            key: "retention_period",
            label: "Retention",
            value: "90 days",
            state: "included",
            server_enforced: true,
        },
        StarterTmsPlanPolicy {
            key: "document_storage",
            label: "Documents",
            value: "Documents Lite",
            state: "included",
            server_enforced: true,
        },
        StarterTmsPlanPolicy {
            key: "premium_boundaries",
            label: "Included",
            value: "Build load, mileage, summaries, status, settings",
            state: "starter_scope",
            server_enforced: true,
        },
    ]
}

async fn starter_tms_usage_counts_for_company(
    db: &PgPool,
    company_name: &str,
) -> Result<StarterTmsUsageCounts, sqlx::Error> {
    let monthly_loads_created = sqlx::query_scalar::<_, i64>(
        r#"
        select count(distinct loads.id)::bigint
        from loads
        join load_events on load_events.load_id = loads.id
        where lower(loads.company_name) = lower($1)
          and load_events.event_type = 'load_created'
          and lower(coalesce(
              load_events.event_data->'after'->>'source_label',
              load_events.event_data->>'source_label',
              ''
          )) = lower($2)
          and load_events.created_at >= date_trunc('month', now())
        "#,
    )
    .bind(company_name)
    .bind(STARTER_TMS_LOAD_SOURCE_LABEL)
    .fetch_one(db)
    .await?;

    let monthly_mileage_estimates = sqlx::query_scalar::<_, i64>(
        r#"
        select count(*)::bigint
        from starter_tms_observability_events
        where lower(company_name) = lower($1)
          and event_name = 'mileage_estimate_success'
          and created_at >= date_trunc('month', now())
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await?;

    Ok(StarterTmsUsageCounts {
        monthly_loads_created,
        monthly_mileage_estimates,
    })
}

async fn starter_tms_denial_response(
    state: &AppState,
    user: &AuthUser,
    action: StarterTmsPremiumAction,
    decision: &StarterTmsEntitlementDecision,
) -> Response {
    if let (Some(db), Some(company_name)) = (&state.db, starter_company_scope(user)) {
        let failure = decision
            .reason
            .unwrap_or("starter_tms_subscription_required");
        let _ = write_starter_billing_event(
            db,
            Some(user.id),
            Some(&company_name),
            "starter_tms_subscription_denial",
            action.as_str(),
            failure,
            None,
            None,
            None,
        )
        .await;
        let _ = write_starter_observability_event_internal(
            db,
            Some(user.id),
            Some(&company_name),
            "subscription_denial",
            action.as_str(),
            Some(failure),
            None,
            Some(&format!("starter-observability-denial:{}", action.as_str())),
            serde_json::json!({
                "action": action.as_str(),
                "state": decision.state,
                "failure_category": failure
            }),
        )
        .await;
    }

    api_error(
        StatusCode::PAYMENT_REQUIRED,
        decision
            .reason
            .unwrap_or("starter_tms_subscription_required"),
    )
}

async fn starter_tms_subscription_for_company(
    db: &PgPool,
    company_name: &str,
) -> Result<Option<StarterTmsSubscriptionRow>, sqlx::Error> {
    sqlx::query_as::<_, StarterTmsSubscriptionRow>(
        r#"
        select company_name, stripe_customer_id, stripe_subscription_id, plan_code, status,
               entitlement_state, current_period_end
        from starter_tms_subscriptions
        where lower(company_name) = lower($1)
        limit 1
        "#,
    )
    .bind(company_name)
    .fetch_optional(db)
    .await
}

async fn starter_tms_trial_window_for_company(
    db: &PgPool,
    company_name: &str,
) -> Result<Option<StarterTmsTrialWindow>, sqlx::Error> {
    let window = sqlx::query_as::<_, (Option<DateTime<Utc>>, Option<DateTime<Utc>>)>(
        r#"
        select
            min(created_at) as started_at,
            min(coalesce(trial_expires_at, created_at + interval '7 days')) as ends_at
        from users
        where lower(company_name) = lower($1)
          and disabled = false
        "#,
    )
    .bind(company_name)
    .fetch_one(db)
    .await?;

    Ok(match window {
        (Some(started_at), Some(ends_at)) => Some(StarterTmsTrialWindow {
            started_at,
            ends_at,
        }),
        _ => None,
    })
}

async fn upsert_starter_tms_subscription(
    db: &PgPool,
    update: &StarterTmsSubscriptionUpdate,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into starter_tms_subscriptions (
            company_name, stripe_customer_id, stripe_subscription_id, plan_code,
            status, entitlement_state, current_period_end, updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, now())
        on conflict (company_name) do update
        set stripe_customer_id = coalesce(excluded.stripe_customer_id, starter_tms_subscriptions.stripe_customer_id),
            stripe_subscription_id = coalesce(excluded.stripe_subscription_id, starter_tms_subscriptions.stripe_subscription_id),
            plan_code = excluded.plan_code,
            status = excluded.status,
            entitlement_state = excluded.entitlement_state,
            current_period_end = excluded.current_period_end,
            updated_at = now()
        "#,
    )
    .bind(&update.company_name)
    .bind(&update.stripe_customer_id)
    .bind(&update.stripe_subscription_id)
    .bind(&update.plan_code)
    .bind(&update.status)
    .bind(&update.entitlement_state)
    .bind(update.current_period_end)
    .execute(db)
    .await
    .map(|_| ())
}

async fn write_starter_billing_event(
    db: &PgPool,
    user_id: Option<Uuid>,
    company_name: Option<&str>,
    route: &str,
    operation: &str,
    status: &str,
    idempotency_key: Option<&str>,
    stripe_event_id: Option<&str>,
    stripe_event_type: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into starter_tms_billing_events (
            id, user_id, company_name, route, operation, status, idempotency_key,
            stripe_event_id, stripe_event_type, created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())
        on conflict (stripe_event_id) where stripe_event_id is not null do update
        set status = excluded.status,
            operation = excluded.operation,
            company_name = coalesce(excluded.company_name, starter_tms_billing_events.company_name),
            stripe_event_type = coalesce(excluded.stripe_event_type, starter_tms_billing_events.stripe_event_type)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(company_name.map(str::trim).filter(|value| !value.is_empty()))
    .bind(route)
    .bind(operation)
    .bind(status)
    .bind(idempotency_key)
    .bind(stripe_event_id)
    .bind(stripe_event_type)
    .execute(db)
    .await
    .map(|_| ())
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn stripe_billing_settings(state: &AppState) -> Result<StripeBillingSettings, Response> {
    let secret_key = env::var(STRIPE_SECRET_KEY_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| value.starts_with("sk_"))
        .ok_or_else(|| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "starter_tms_billing_unconfigured",
            )
        })?;
    let starter_price_id = env::var(STRIPE_STARTER_PRICE_ID_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| value.starts_with("price_"))
        .ok_or_else(|| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "starter_tms_billing_unconfigured",
            )
        })?;
    let public_base_url = state
        .config
        .public_base_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| {
            env::var(PUBLIC_BASE_URL_ENV)
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| value.starts_with("https://"))
        })
        .ok_or_else(|| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "starter_tms_billing_unconfigured",
            )
        })?;

    Ok(StripeBillingSettings {
        secret_key,
        starter_price_id,
        public_base_url: public_base_url.trim_end_matches('/').to_string(),
    })
}

fn stripe_billing_available(state: &AppState) -> bool {
    stripe_billing_settings(state).is_ok()
}

fn starter_billing_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let Some(key) = headers
        .get(STARTER_BILLING_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_idempotency_required",
        ));
    };
    let valid_shape = (12..=160).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'));
    if !valid_shape {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_idempotency_invalid",
        ));
    }
    Ok(key.to_string())
}

fn starter_billing_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    let valid = headers
        .get(STARTER_BILLING_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == STARTER_BILLING_CSRF_TOKEN);
    valid
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "starter_tms_billing_csrf_required"))
}

fn stripe_checkout_session_form(
    settings: &StripeBillingSettings,
    company_name: &str,
    user: &AuthUser,
    existing: Option<&StarterTmsSubscriptionRow>,
    return_path: &str,
) -> Vec<(String, String)> {
    let success_url = billing_url(
        &settings.public_base_url,
        &format!("{return_path}?billing=success"),
    );
    let cancel_url = billing_url(
        &settings.public_base_url,
        &format!("{return_path}?billing=cancel"),
    );
    let mut form = vec![
        ("mode".to_string(), "subscription".to_string()),
        (
            "line_items[0][price]".to_string(),
            settings.starter_price_id.clone(),
        ),
        ("line_items[0][quantity]".to_string(), "1".to_string()),
        ("success_url".to_string(), success_url),
        ("cancel_url".to_string(), cancel_url),
        ("client_reference_id".to_string(), company_name.to_string()),
        (
            "metadata[company_name]".to_string(),
            company_name.to_string(),
        ),
        (
            "metadata[plan_code]".to_string(),
            STARTER_TMS_PLAN_CODE.to_string(),
        ),
        (
            "metadata[tier_code]".to_string(),
            STARTER_TMS_ACTIVE_TIER_CODE.to_string(),
        ),
        (
            "subscription_data[metadata][company_name]".to_string(),
            company_name.to_string(),
        ),
        (
            "subscription_data[metadata][plan_code]".to_string(),
            STARTER_TMS_PLAN_CODE.to_string(),
        ),
        (
            "subscription_data[metadata][tier_code]".to_string(),
            STARTER_TMS_ACTIVE_TIER_CODE.to_string(),
        ),
    ];

    if let Some(customer_id) = existing
        .and_then(|existing| existing.stripe_customer_id.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        form.push(("customer".to_string(), customer_id.to_string()));
    } else if !user.email.trim().is_empty() {
        form.push(("customer_email".to_string(), user.email.trim().to_string()));
    }

    form
}

fn billing_url(base_url: &str, path: &str) -> String {
    let base = base_url.trim_end_matches('/');
    let path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    format!("{base}{path}")
}

fn safe_billing_return_path(path: Option<&str>) -> &str {
    let Some(path) = path.map(str::trim).filter(|value| !value.is_empty()) else {
        return "/tms";
    };
    if path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains("://")
        && path.chars().count() <= 80
    {
        path
    } else {
        "/tms"
    }
}

fn verify_stripe_webhook_signature(
    payload: &[u8],
    signature_header: &str,
    secret: &str,
    now_timestamp: i64,
) -> Result<(), &'static str> {
    let (timestamp, signatures) =
        parse_stripe_signature_header(signature_header).ok_or("invalid_signature_header")?;
    if (now_timestamp - timestamp).abs() > STRIPE_SIGNATURE_TOLERANCE_SECONDS {
        return Err("signature_timestamp_out_of_tolerance");
    }

    let mut signed_payload = timestamp.to_string().into_bytes();
    signed_payload.push(b'.');
    signed_payload.extend_from_slice(payload);

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| "invalid_secret")?;
    mac.update(&signed_payload);
    let expected = mac.finalize().into_bytes();

    signatures
        .iter()
        .any(|signature| {
            hex::decode(signature)
                .map(|provided| constant_time_eq(&expected, &provided))
                .unwrap_or(false)
        })
        .then_some(())
        .ok_or("signature_mismatch")
}

fn parse_stripe_signature_header(header: &str) -> Option<(i64, Vec<String>)> {
    let mut timestamp = None;
    let mut signatures = Vec::new();

    for part in header.split(',') {
        let (key, value) = part.split_once('=')?;
        match key.trim() {
            "t" => timestamp = value.trim().parse::<i64>().ok(),
            "v1" => signatures.push(value.trim().to_string()),
            _ => {}
        }
    }

    Some((timestamp?, signatures))
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    let diff = left
        .iter()
        .zip(right.iter())
        .fold(0_u8, |diff, (left, right)| diff | (left ^ right));
    diff == 0
}

fn starter_subscription_update_from_webhook(
    event: &StripeWebhookEvent,
) -> Option<StarterTmsSubscriptionUpdate> {
    match event.event_type.as_str() {
        "customer.subscription.created"
        | "customer.subscription.updated"
        | "customer.subscription.deleted" => subscription_update_from_subscription_object(event),
        "checkout.session.completed" => subscription_update_from_checkout_session(event),
        _ => None,
    }
}

fn subscription_update_from_subscription_object(
    event: &StripeWebhookEvent,
) -> Option<StarterTmsSubscriptionUpdate> {
    let object = &event.data.object;
    let company_name = stripe_company_name(object)?;
    let status = if event.event_type == "customer.subscription.deleted" {
        "canceled".to_string()
    } else {
        value_string(object, "status").unwrap_or_else(|| "unknown".to_string())
    };
    let entitlement_state = starter_entitlement_state_for_stripe_status(&status).to_string();
    let plan_code = stripe_plan_code(object);

    Some(StarterTmsSubscriptionUpdate {
        company_name,
        stripe_customer_id: value_string(object, "customer"),
        stripe_subscription_id: value_string(object, "id"),
        plan_code,
        status,
        entitlement_state,
        current_period_end: value_timestamp(object, "current_period_end"),
    })
}

fn subscription_update_from_checkout_session(
    event: &StripeWebhookEvent,
) -> Option<StarterTmsSubscriptionUpdate> {
    let object = &event.data.object;
    let company_name = stripe_company_name(object)?;
    let plan_code = stripe_plan_code(object);

    Some(StarterTmsSubscriptionUpdate {
        company_name,
        stripe_customer_id: value_string(object, "customer"),
        stripe_subscription_id: value_string(object, "subscription"),
        plan_code,
        status: "checkout_completed".to_string(),
        entitlement_state: "inactive".to_string(),
        current_period_end: None,
    })
}

fn stripe_company_name(object: &Value) -> Option<String> {
    value_string(object, "client_reference_id")
        .or_else(|| metadata_string(object, "company_name"))
        .or_else(|| metadata_string(object, "company"))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn stripe_plan_code(object: &Value) -> String {
    metadata_string(object, "plan_code")
        .unwrap_or_else(|| STARTER_TMS_PLAN_CODE.to_string())
        .trim()
        .to_ascii_lowercase()
}

fn starter_entitlement_state_for_stripe_status(status: &str) -> &'static str {
    match status.trim().to_ascii_lowercase().as_str() {
        "active" | "trialing" => "active",
        _ => "inactive",
    }
}

fn value_string(object: &Value, key: &str) -> Option<String> {
    match object.get(key)? {
        Value::String(value) => Some(value.clone()),
        Value::Object(map) => map.get("id").and_then(Value::as_str).map(str::to_string),
        _ => None,
    }
}

fn metadata_string(object: &Value, key: &str) -> Option<String> {
    object
        .get("metadata")
        .and_then(Value::as_object)
        .and_then(|metadata| metadata.get(key))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn value_timestamp(object: &Value, key: &str) -> Option<DateTime<Utc>> {
    let timestamp = object.get(key)?.as_i64()?;
    Utc.timestamp_opt(timestamp, 0).single()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{header, Method, Request},
    };
    use std::{net::SocketAddr, time::Duration};
    use tower::ServiceExt;

    use crate::{
        config::{AppConfig, DEFAULT_LOADBOARD_BASE_URL},
        loadboard::client::LoadboardClient,
        middleware::rate_limit::RateLimiter,
    };

    #[test]
    fn entitlement_decision_covers_no_plan_active_inactive_and_admin_build_access() {
        let user = test_user(Vec::new());
        let admin = test_user(vec![SABERTECH_ADMIN_ACCESS.to_string()]);
        let now = Utc.with_ymd_and_hms(2026, 6, 19, 12, 0, 0).unwrap();
        let active_trial = StarterTmsTrialWindow {
            started_at: now - chrono::Duration::days(1),
            ends_at: now + chrono::Duration::days(6),
        };
        let expired_trial = StarterTmsTrialWindow {
            started_at: now - chrono::Duration::days(8),
            ends_at: now - chrono::Duration::days(1),
        };
        let active = subscription("starter", "active", "active");
        let trialing = subscription("starter", "trialing", "trialing");
        let canceled = subscription("starter", "canceled", "inactive");
        let past_due = subscription("starter", "past_due", "inactive");
        let wrong_plan = subscription("enterprise", "active", "active");

        assert_eq!(
            starter_tms_entitlement_decision_from_subscription(&user, None).reason,
            Some("starter_tms_subscription_required")
        );
        let active_trial_decision = starter_tms_entitlement_decision_from_subscription_at(
            &user,
            None,
            Some(&active_trial),
            now,
        );
        assert!(active_trial_decision.allowed);
        assert_eq!(active_trial_decision.state, "trialing");
        assert_eq!(active_trial_decision.plan_code, Some(STARTER_TMS_PLAN_CODE));
        assert_eq!(
            active_trial_decision.trial_ends_at,
            Some(active_trial.ends_at)
        );
        let expired_trial_decision = starter_tms_entitlement_decision_from_subscription_at(
            &user,
            None,
            Some(&expired_trial),
            now,
        );
        assert!(!expired_trial_decision.allowed);
        assert_eq!(expired_trial_decision.state, "expired");
        assert_eq!(
            expired_trial_decision.reason,
            Some("starter_tms_trial_expired")
        );
        assert!(starter_tms_entitlement_decision_from_subscription(&user, Some(&active)).allowed);
        let stripe_trial =
            starter_tms_entitlement_decision_from_subscription(&user, Some(&trialing));
        assert!(stripe_trial.allowed);
        assert_eq!(stripe_trial.state, "trialing");
        assert_eq!(
            starter_tms_entitlement_decision_from_subscription(&user, Some(&canceled)).reason,
            Some("starter_tms_subscription_inactive")
        );
        assert_eq!(
            starter_tms_entitlement_decision_from_subscription(&user, Some(&past_due)).reason,
            Some("starter_tms_subscription_inactive")
        );
        assert_eq!(
            starter_tms_entitlement_decision_from_subscription(&user, Some(&wrong_plan)).reason,
            Some("starter_tms_subscription_required")
        );

        let admin_decision = starter_tms_entitlement_decision_from_subscription(&admin, None);
        assert!(admin_decision.allowed);
        assert!(admin_decision.admin_build_access);
        assert_eq!(admin_decision.state, STARTER_TMS_ADMIN_BUILD_STATE);
    }

    #[test]
    fn entitlement_response_does_not_leak_stripe_price_customer_or_secret_values() {
        let trial = StarterTmsTrialWindow {
            started_at: Utc::now() - chrono::Duration::days(1),
            ends_at: Utc::now() + chrono::Duration::days(6),
        };
        let response = StarterTmsEntitlementDecision::allowed_trial(&trial).to_response(true);
        let body = serde_json::to_string(&response).expect("entitlement json");

        assert!(body.contains("create_load"));
        assert!(body.contains("mileage"));
        assert!(body.contains("saber_launch"));
        assert!(body.contains("Saber Launch"));
        assert!(body.contains("\"trialing\""));
        assert!(body.contains("\"days\":7"));
        assert_eq!(response.tiers.len(), 5);
        assert_eq!(response.tiers.iter().filter(|tier| tier.enabled).count(), 1);
        assert!(response
            .tiers
            .iter()
            .any(|tier| tier.code == STARTER_TMS_ACTIVE_TIER_CODE && tier.checkout_enabled));
        assert!(!body.to_ascii_lowercase().contains("stripe"));
        assert!(!body.to_ascii_lowercase().contains("price_"));
        assert!(!body.to_ascii_lowercase().contains("secret"));
        assert!(!body.to_ascii_lowercase().contains("cus_"));
        assert!(!body.contains(STRIPE_SECRET_KEY_ENV));
        assert!(!body.contains(STRIPE_STARTER_PRICE_ID_ENV));
    }

    #[test]
    fn starter_plan_usage_response_covers_limits_and_redacts_billing_internals() {
        let routes = include_str!("../../../apiroutes.md");
        let counts = StarterTmsUsageCounts {
            monthly_loads_created: 24,
            monthly_mileage_estimates: 100,
        };
        let response = starter_tms_usage_response_from_counts(
            &StarterTmsEntitlementDecision::allowed_active(),
            counts,
            true,
        );
        let body = serde_json::to_string(&response).expect("usage json");

        assert_eq!(STARTER_TMS_USAGE_ROUTE, "GET /api/starter-tms/usage");
        assert_eq!(response.source, "starter_tms");
        assert_eq!(response.customer_route, "/tms");
        assert_eq!(response.plan, Some("starter"));
        assert_eq!(response.active_tier, STARTER_TMS_ACTIVE_TIER_CODE);
        assert_eq!(response.plan_label, STARTER_TMS_PLAN_LABEL);
        assert_eq!(response.trial.status, "subscribed");
        assert_eq!(response.trial.days, STARTER_TMS_TRIAL_DAYS);
        assert!(!response.upgrade_required);
        assert_eq!(response.upgrade_route, STARTER_TMS_UPGRADE_ROUTE);
        assert_eq!(response.tiers.len(), 5);
        assert_eq!(response.tiers.iter().filter(|tier| tier.active).count(), 1);
        assert!(response.tiers.iter().any(|tier| {
            tier.code == STARTER_TMS_ACTIVE_TIER_CODE
                && tier.label == STARTER_TMS_PLAN_LABEL
                && tier.enabled
                && tier.checkout_enabled
        }));
        assert!(response
            .tiers
            .iter()
            .filter(|tier| tier.code != STARTER_TMS_ACTIVE_TIER_CODE)
            .all(|tier| !tier.enabled && !tier.checkout_enabled));
        assert_eq!(
            response.audit_evidence,
            "company_scoped_starter_usage_snapshot"
        );
        assert!(response.billing_available);
        assert!(response.limits.iter().any(|limit| {
            limit.key == "monthly_load_creation"
                && limit.limit == STARTER_TMS_MONTHLY_LOAD_LIMIT
                && limit.used == 24
                && limit.remaining == 1
                && limit.state == "near_limit"
        }));
        assert!(response.limits.iter().any(|limit| {
            limit.key == "monthly_mileage_estimates"
                && limit.limit == STARTER_TMS_MONTHLY_MILEAGE_LIMIT
                && limit.used == 100
                && limit.remaining == 0
                && limit.state == "at_limit"
        }));
        assert!(response.limits.iter().any(|limit| {
            limit.key == "user_seats"
                && limit.limit == STARTER_TMS_USER_SEAT_LIMIT
                && limit.used == 1
                && limit.server_enforced
        }));
        assert!(response.limits.iter().any(|limit| {
            limit.key == "document_uploads"
                && limit.enabled
                && limit.state == "available"
                && limit.server_enforced
        }));
        assert!(response
            .policies
            .iter()
            .any(|policy| { policy.key == "support_level" && policy.value == "Starter support" }));
        assert!(response
            .policies
            .iter()
            .any(|policy| { policy.key == "retention_period" && policy.value == "90 days" }));
        assert!(routes.contains("Starter TMS Batch 14 route contract"));
        assert!(routes.contains("GET /api/starter-tms/usage"));
        assert!(routes.contains("starter_tms_trial_expired"));

        for forbidden in [
            "stripe_customer_id",
            "stripe_subscription_id",
            "price_",
            "sk_",
            "STRIPE",
            "provider_payload",
            "database",
            "permission",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !body.contains(forbidden),
                "Starter usage response leaked {forbidden}: {body}"
            );
        }
    }

    #[test]
    fn starter_plan_limit_decision_blocks_usage_limits_and_disabled_premium_boundaries() {
        let active = StarterTmsEntitlementDecision::allowed_active();
        let admin = StarterTmsEntitlementDecision::allowed_admin_build();
        let under_limit = StarterTmsUsageCounts {
            monthly_loads_created: STARTER_TMS_MONTHLY_LOAD_LIMIT - 1,
            monthly_mileage_estimates: STARTER_TMS_MONTHLY_MILEAGE_LIMIT - 1,
        };
        let at_limit = StarterTmsUsageCounts {
            monthly_loads_created: STARTER_TMS_MONTHLY_LOAD_LIMIT,
            monthly_mileage_estimates: STARTER_TMS_MONTHLY_MILEAGE_LIMIT,
        };

        assert!(starter_tms_plan_limit_decision(
            &active,
            StarterTmsPremiumAction::CreateLoad,
            &under_limit,
        )
        .is_ok());
        assert_eq!(
            starter_tms_plan_limit_decision(
                &active,
                StarterTmsPremiumAction::CreateLoad,
                &at_limit,
            )
            .unwrap_err()
            .reason,
            Some("starter_tms_monthly_load_limit_reached")
        );
        assert_eq!(
            starter_tms_plan_limit_decision(&active, StarterTmsPremiumAction::Mileage, &at_limit,)
                .unwrap_err()
                .reason,
            Some("starter_tms_monthly_mileage_limit_reached")
        );
        assert!(starter_tms_plan_limit_decision(
            &active,
            StarterTmsPremiumAction::DocumentUpload,
            &under_limit,
        )
        .is_ok());
        assert_eq!(
            starter_tms_plan_limit_decision(
                &active,
                StarterTmsPremiumAction::DraftPersistence,
                &under_limit,
            )
            .unwrap_err()
            .reason,
            Some("starter_tms_server_drafts_not_enabled")
        );
        assert!(starter_tms_plan_limit_decision(
            &admin,
            StarterTmsPremiumAction::CreateLoad,
            &at_limit,
        )
        .is_ok());
    }

    #[test]
    fn stripe_webhook_signature_validation_accepts_only_current_matching_signatures() {
        let payload = br#"{"id":"evt_1","type":"checkout.session.completed","data":{"object":{}}}"#;
        let secret = "whsec_test_secret";
        let timestamp = Utc::now().timestamp();
        let signature = sign_payload(payload, secret, timestamp);
        let header = format!("t={timestamp},v1={signature}");

        assert!(verify_stripe_webhook_signature(payload, &header, secret, timestamp).is_ok());
        assert!(verify_stripe_webhook_signature(payload, &header, "wrong", timestamp).is_err());
        assert!(verify_stripe_webhook_signature(
            payload,
            &header,
            secret,
            timestamp + STRIPE_SIGNATURE_TOLERANCE_SECONDS + 1
        )
        .is_err());
        assert!(
            verify_stripe_webhook_signature(payload, "t=bad,v1=abc", secret, timestamp).is_err()
        );
    }

    #[test]
    fn checkout_and_portal_helpers_require_idempotency_and_safe_return_paths() {
        let mut headers = HeaderMap::new();
        assert!(starter_billing_require_csrf(&headers).is_err());
        assert!(starter_billing_idempotency_key(&headers).is_err());

        headers.insert(STARTER_BILLING_CSRF_HEADER, "wrong-token".parse().unwrap());
        assert!(starter_billing_require_csrf(&headers).is_err());
        headers.insert(
            STARTER_BILLING_CSRF_HEADER,
            STARTER_BILLING_CSRF_TOKEN.parse().unwrap(),
        );
        assert!(starter_billing_require_csrf(&headers).is_ok());

        headers.insert(
            STARTER_BILLING_IDEMPOTENCY_HEADER,
            "starter-billing:abc12345".parse().unwrap(),
        );
        assert_eq!(
            starter_billing_idempotency_key(&headers).unwrap(),
            "starter-billing:abc12345"
        );

        headers.insert(STARTER_BILLING_IDEMPOTENCY_HEADER, "short".parse().unwrap());
        assert!(starter_billing_idempotency_key(&headers).is_err());

        assert_eq!(safe_billing_return_path(Some("/tms")), "/tms");
        assert_eq!(safe_billing_return_path(Some("https://evil.test")), "/tms");
        assert_eq!(safe_billing_return_path(Some("//evil.test")), "/tms");
    }

    #[test]
    fn checkout_form_keeps_stripe_secret_server_side_and_tags_company_subscription() {
        let settings = StripeBillingSettings {
            secret_key: "sk_test_secret".to_string(),
            starter_price_id: "price_starter_123".to_string(),
            public_base_url: "https://sabertms.test".to_string(),
        };
        let user = test_user(Vec::new());
        let form = stripe_checkout_session_form(&settings, "Acme Logistics", &user, None, "/tms");
        let body = serde_json::to_string(&form).expect("form json");

        assert!(body.contains("price_starter_123"));
        assert!(body.contains("Acme Logistics"));
        assert!(body.contains("subscription_data[metadata][company_name]"));
        assert!(body.contains("metadata[tier_code]"));
        assert!(body.contains("saber_launch"));
        assert!(body.contains("https://sabertms.test/tms?billing=success"));
        assert!(!body.contains("sk_test_secret"));
        assert!(!body.contains(STRIPE_SECRET_KEY_ENV));
    }

    #[test]
    fn webhook_mapping_marks_subscription_statuses_without_activating_checkout_alone() {
        let subscription_event = StripeWebhookEvent {
            id: "evt_sub".to_string(),
            event_type: "customer.subscription.updated".to_string(),
            data: StripeWebhookData {
                object: serde_json::json!({
                    "id": "sub_123",
                    "customer": "cus_123",
                    "status": "active",
                    "current_period_end": Utc::now().timestamp() + 3600,
                    "metadata": {
                        "company_name": "Acme Logistics",
                        "plan_code": "starter"
                    }
                }),
            },
        };
        let checkout_event = StripeWebhookEvent {
            id: "evt_checkout".to_string(),
            event_type: "checkout.session.completed".to_string(),
            data: StripeWebhookData {
                object: serde_json::json!({
                    "customer": "cus_123",
                    "subscription": "sub_123",
                    "client_reference_id": "Acme Logistics",
                    "metadata": {
                        "plan_code": "starter"
                    }
                }),
            },
        };

        let subscription_update =
            starter_subscription_update_from_webhook(&subscription_event).expect("subscription");
        assert_eq!(subscription_update.company_name, "Acme Logistics");
        assert_eq!(subscription_update.status, "active");
        assert_eq!(subscription_update.entitlement_state, "active");

        let checkout_update =
            starter_subscription_update_from_webhook(&checkout_event).expect("checkout");
        assert_eq!(checkout_update.status, "checkout_completed");
        assert_eq!(checkout_update.entitlement_state, "inactive");
    }

    #[tokio::test]
    async fn starter_billing_routes_require_authentication_before_customer_billing_work() {
        let app = starter_billing_routes().with_state(test_state());
        let cases = [
            (Method::GET, "/entitlement"),
            (Method::GET, "/usage"),
            (Method::POST, "/billing/checkout"),
            (Method::POST, "/billing/portal"),
        ];

        for (method, uri) in cases {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(uri)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from("{}"))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let body = std::str::from_utf8(&body).unwrap();
            assert!(body.contains("authentication_required"));
            assert!(!body.contains("price_"));
            assert!(!body.contains("STRIPE"));
        }
    }

    #[test]
    fn starter_billing_routes_are_documented_with_no_secret_exposure_contract() {
        let routes = include_str!("../../../apiroutes.md");
        let source = include_str!("starter_billing.rs");

        for route in [
            "GET /api/starter-tms/entitlement",
            "GET /api/starter-tms/usage",
            "POST /api/starter-tms/billing/checkout",
            "POST /api/starter-tms/billing/portal",
            "POST /api/starter-tms/billing/webhook",
        ] {
            assert!(routes.contains(route), "missing route doc {route}");
        }
        assert!(source.contains("STRIPE_WEBHOOK_SECRET"));
        assert!(source.contains("verify_stripe_webhook_signature"));
        assert!(source.contains("starter_tms_billing_events"));
        assert!(source.contains("starter_tms_subscriptions"));
        assert!(source.contains("starter_tms_trial_window_for_company"));
        assert!(source.contains("trial_expires_at"));
    }

    fn subscription(
        plan_code: &str,
        status: &str,
        entitlement_state: &str,
    ) -> StarterTmsSubscriptionSnapshot {
        StarterTmsSubscriptionSnapshot {
            plan_code: plan_code.to_string(),
            status: status.to_string(),
            entitlement_state: entitlement_state.to_string(),
            current_period_end: Some(Utc::now() + chrono::Duration::days(1)),
        }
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

    fn sign_payload(payload: &[u8], secret: &str, timestamp: i64) -> String {
        let mut signed_payload = timestamp.to_string().into_bytes();
        signed_payload.push(b'.');
        signed_payload.extend_from_slice(payload);

        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(&signed_payload);
        hex::encode(mac.finalize().into_bytes())
    }

    fn test_state() -> AppState {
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
                google_maps_api_key: None,
                safer_web_api_key: None,
                code_engine_app_name: None,
                code_engine_project: None,
                code_engine_region: None,
                sabertech_admin_password: None,
                dev_admin_password: None,
            },
            db: None,
            search_rate_limiter: RateLimiter::new(120, Duration::from_secs(60)),
            loadboard_client: LoadboardClient::new(DEFAULT_LOADBOARD_BASE_URL, None),
        }
    }
}
