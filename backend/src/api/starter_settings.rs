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

const STARTER_SETTINGS_CSRF_HEADER: &str = "x-sabertms-csrf";
const STARTER_SETTINGS_CSRF_TOKEN: &str = "starter-tms.v1";
const STARTER_SETTINGS_IDEMPOTENCY_HEADER: &str = "idempotency-key";
const STARTER_SETTINGS_SOURCE: &str = "starter_tms";
const STARTER_SETTINGS_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_SETTINGS_ROUTE: &str = "PATCH /api/starter-tms/settings";
const STARTER_SETTINGS_OPERATION: &str = "starter_tms_settings_updated";

pub fn starter_settings_routes() -> Router<AppState> {
    Router::new().route(
        "/settings",
        get(get_starter_settings).patch(update_starter_settings),
    )
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSettingsResponse {
    source: &'static str,
    customer_route: &'static str,
    account: StarterAccountSettings,
    company: StarterCompanySettings,
    broker_compliance: StarterBrokerComplianceSettings,
    readiness: StarterBrokerReadiness,
    notifications: StarterNotificationPreferences,
    session_controls: StarterSessionControls,
    billing: StarterBillingSettings,
    write_enabled: bool,
    replayed: bool,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterAccountSettings {
    display_name: String,
    email: String,
    phone: Option<String>,
    password_management_state: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterCompanySettings {
    company_display_name: String,
    primary_contact_name: Option<String>,
    primary_contact_email: Option<String>,
    primary_contact_phone: Option<String>,
    billing_contact_name: Option<String>,
    billing_contact_email: Option<String>,
    billing_contact_phone: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct StarterBrokerComplianceSettings {
    legal_business_name: Option<String>,
    mc_number: Option<String>,
    dot_number: Option<String>,
    broker_authority_status: String,
    boc3_filing_confirmed: bool,
    fmcsa_profile_confirmed: bool,
    kyc_certification_confirmed: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterBrokerReadiness {
    can_create_load: bool,
    state: &'static str,
    blockers: Vec<&'static str>,
    required_fields: Vec<&'static str>,
    safer_web_configured: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct StarterNotificationPreferences {
    load_created_email: bool,
    status_update_email: bool,
    support_updates_email: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSessionControls {
    sign_out_available: bool,
    password_change_available: bool,
    password_change_state: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterBillingSettings {
    billing_contact_placeholder: bool,
    stripe_customer_visible: bool,
    plan_identifier_visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StarterSettingsRecord {
    company_name: String,
    company_display_name: String,
    primary_contact_name: Option<String>,
    primary_contact_email: Option<String>,
    primary_contact_phone: Option<String>,
    billing_contact_name: Option<String>,
    billing_contact_email: Option<String>,
    billing_contact_phone: Option<String>,
    broker_compliance: StarterBrokerComplianceSettings,
    notifications: StarterNotificationPreferences,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, FromRow)]
struct StarterSettingsRow {
    company_name: String,
    company_display_name: String,
    primary_contact_name: Option<String>,
    primary_contact_email: Option<String>,
    primary_contact_phone: Option<String>,
    billing_contact_name: Option<String>,
    billing_contact_email: Option<String>,
    billing_contact_phone: Option<String>,
    legal_business_name: Option<String>,
    mc_number: Option<String>,
    dot_number: Option<String>,
    broker_authority_status: String,
    boc3_filing_confirmed: bool,
    fmcsa_profile_confirmed: bool,
    kyc_certification_confirmed: bool,
    notifications: Value,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
struct StarterAccountRow {
    email: String,
    display_name: Option<String>,
    phone: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct StarterSettingsPatch {
    account_display_name: Option<String>,
    account_phone: Option<Option<String>>,
    company_display_name: Option<String>,
    primary_contact_name: Option<Option<String>>,
    primary_contact_email: Option<Option<String>>,
    primary_contact_phone: Option<Option<String>>,
    billing_contact_name: Option<Option<String>>,
    billing_contact_email: Option<Option<String>>,
    billing_contact_phone: Option<Option<String>>,
    legal_business_name: Option<Option<String>>,
    mc_number: Option<Option<String>>,
    dot_number: Option<Option<String>>,
    broker_authority_status: Option<String>,
    boc3_filing_confirmed: Option<bool>,
    fmcsa_profile_confirmed: Option<bool>,
    kyc_certification_confirmed: Option<bool>,
    notifications: Option<StarterNotificationPreferences>,
}

impl Default for StarterBrokerComplianceSettings {
    fn default() -> Self {
        Self {
            legal_business_name: None,
            mc_number: None,
            dot_number: None,
            broker_authority_status: "not_confirmed".to_string(),
            boc3_filing_confirmed: false,
            fmcsa_profile_confirmed: false,
            kyc_certification_confirmed: false,
        }
    }
}

impl Default for StarterNotificationPreferences {
    fn default() -> Self {
        Self {
            load_created_email: true,
            status_update_email: true,
            support_updates_email: true,
        }
    }
}

async fn get_starter_settings(State(state): State<AppState>, headers: HeaderMap) -> Response {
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

    let response = match starter_settings_response(
        db,
        &user,
        &company_name,
        false,
        state.config.safer_web_api_key.is_some(),
    )
    .await
    {
        Ok(response) => response,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_settings_query_failed",
            )
        }
    };

    Json(response).into_response()
}

async fn update_starter_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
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
    if let Err(response) = starter_settings_require_csrf(&headers) {
        return response;
    }
    let idempotency_key = match starter_settings_idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let patch = match normalize_starter_settings_patch(&payload) {
        Ok(patch) => patch,
        Err(code) => return api_error(StatusCode::BAD_REQUEST, code),
    };

    match starter_settings_idempotency_seen(db, &company_name, &idempotency_key).await {
        Ok(true) => match starter_settings_response(
            db,
            &user,
            &company_name,
            true,
            state.config.safer_web_api_key.is_some(),
        )
        .await
        {
            Ok(response) => return Json(response).into_response(),
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "starter_tms_settings_query_failed",
                )
            }
        },
        Ok(false) => {}
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_settings_idempotency_failed",
            )
        }
    }

    let account_before = match starter_account_for_user(db, &user, &company_name).await {
        Ok(account) => account,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_settings_query_failed",
            )
        }
    };
    let settings_before =
        match starter_settings_for_company(db, &company_name, &account_before).await {
            Ok(settings) => settings,
            Err(_) => {
                return api_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "starter_tms_settings_query_failed",
                )
            }
        };
    let audit_account_before = account_before.clone();
    let audit_settings_before = settings_before.clone();
    let (account_after, settings_after, changed_fields) =
        apply_starter_settings_patch(account_before, settings_before, patch);

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_settings_update_failed",
            )
        }
    };

    if sqlx::query(
        r#"
        update users
        set display_name = $2,
            phone = $3,
            updated_at = now()
        where id = $1 and lower(company_name) = lower($4)
        "#,
    )
    .bind(user.id)
    .bind(&account_after.display_name)
    .bind(account_after.phone.as_deref())
    .bind(&company_name)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_settings_update_failed",
        );
    }

    if sqlx::query(
        r#"
        insert into starter_tms_company_settings (
            company_name, company_display_name, primary_contact_name, primary_contact_email,
            primary_contact_phone, billing_contact_name, billing_contact_email,
            billing_contact_phone, legal_business_name, mc_number, dot_number,
            broker_authority_status, boc3_filing_confirmed, fmcsa_profile_confirmed,
            kyc_certification_confirmed, kyc_certified_at, kyc_certified_by_user_id,
            notifications, updated_by_user_id
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                $11, $12, $13, $14, $15,
                case when $15 then now() else null end,
                case when $15 then $16 else null end,
                $17, $16)
        on conflict (company_name) do update
        set company_display_name = excluded.company_display_name,
            primary_contact_name = excluded.primary_contact_name,
            primary_contact_email = excluded.primary_contact_email,
            primary_contact_phone = excluded.primary_contact_phone,
            billing_contact_name = excluded.billing_contact_name,
            billing_contact_email = excluded.billing_contact_email,
            billing_contact_phone = excluded.billing_contact_phone,
            legal_business_name = excluded.legal_business_name,
            mc_number = excluded.mc_number,
            dot_number = excluded.dot_number,
            broker_authority_status = excluded.broker_authority_status,
            boc3_filing_confirmed = excluded.boc3_filing_confirmed,
            fmcsa_profile_confirmed = excluded.fmcsa_profile_confirmed,
            kyc_certification_confirmed = excluded.kyc_certification_confirmed,
            kyc_certified_at = case
                when excluded.kyc_certification_confirmed then coalesce(starter_tms_company_settings.kyc_certified_at, now())
                else null
            end,
            kyc_certified_by_user_id = case
                when excluded.kyc_certification_confirmed then coalesce(starter_tms_company_settings.kyc_certified_by_user_id, excluded.kyc_certified_by_user_id)
                else null
            end,
            notifications = excluded.notifications,
            updated_by_user_id = excluded.updated_by_user_id,
            updated_at = now()
        "#,
    )
    .bind(&settings_after.company_name)
    .bind(&settings_after.company_display_name)
    .bind(settings_after.primary_contact_name.as_deref())
    .bind(settings_after.primary_contact_email.as_deref())
    .bind(settings_after.primary_contact_phone.as_deref())
    .bind(settings_after.billing_contact_name.as_deref())
    .bind(settings_after.billing_contact_email.as_deref())
    .bind(settings_after.billing_contact_phone.as_deref())
    .bind(settings_after.broker_compliance.legal_business_name.as_deref())
    .bind(settings_after.broker_compliance.mc_number.as_deref())
    .bind(settings_after.broker_compliance.dot_number.as_deref())
    .bind(&settings_after.broker_compliance.broker_authority_status)
    .bind(settings_after.broker_compliance.boc3_filing_confirmed)
    .bind(settings_after.broker_compliance.fmcsa_profile_confirmed)
    .bind(settings_after.broker_compliance.kyc_certification_confirmed)
    .bind(user.id)
    .bind(settings_notifications_value(&settings_after.notifications))
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_settings_update_failed",
        );
    }

    let before_values = starter_settings_audit_values(
        &audit_account_before.email,
        &audit_settings_before,
        Some((
            &audit_account_before.display_name,
            audit_account_before.phone.as_deref(),
        )),
    );
    let after_values = starter_settings_audit_values(
        &account_after.email,
        &settings_after,
        Some((&account_after.display_name, account_after.phone.as_deref())),
    );

    if sqlx::query(
        r#"
        insert into starter_tms_settings_audit (
            id, company_name, user_id, operation, route, idempotency_key,
            changed_fields, before_values, after_values
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&company_name)
    .bind(user.id)
    .bind(STARTER_SETTINGS_OPERATION)
    .bind(STARTER_SETTINGS_ROUTE)
    .bind(&idempotency_key)
    .bind(&changed_fields)
    .bind(before_values)
    .bind(after_values)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_settings_audit_failed",
        );
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_settings_update_failed",
        );
    }

    match starter_settings_response(
        db,
        &user,
        &company_name,
        false,
        state.config.safer_web_api_key.is_some(),
    )
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(_) => api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "starter_tms_settings_query_failed",
        ),
    }
}

async fn starter_settings_response(
    db: &PgPool,
    user: &AuthUser,
    company_name: &str,
    replayed: bool,
    safer_web_configured: bool,
) -> Result<StarterSettingsResponse, sqlx::Error> {
    let account = starter_account_for_user(db, user, company_name).await?;
    let settings = starter_settings_for_company(db, company_name, &account).await?;
    Ok(starter_settings_response_from_record(
        account,
        settings,
        replayed,
        safer_web_configured,
    ))
}

fn starter_settings_response_from_record(
    account: StarterAccountSettings,
    settings: StarterSettingsRecord,
    replayed: bool,
    safer_web_configured: bool,
) -> StarterSettingsResponse {
    StarterSettingsResponse {
        source: STARTER_SETTINGS_SOURCE,
        customer_route: STARTER_SETTINGS_CUSTOMER_ROUTE,
        account,
        company: StarterCompanySettings {
            company_display_name: settings.company_display_name,
            primary_contact_name: settings.primary_contact_name,
            primary_contact_email: settings.primary_contact_email,
            primary_contact_phone: settings.primary_contact_phone,
            billing_contact_name: settings.billing_contact_name,
            billing_contact_email: settings.billing_contact_email,
            billing_contact_phone: settings.billing_contact_phone,
        },
        broker_compliance: settings.broker_compliance.clone(),
        readiness: starter_broker_readiness(&settings.broker_compliance, safer_web_configured),
        notifications: settings.notifications,
        session_controls: StarterSessionControls {
            sign_out_available: true,
            password_change_available: false,
            password_change_state: "not_enabled",
        },
        billing: StarterBillingSettings {
            billing_contact_placeholder: true,
            stripe_customer_visible: false,
            plan_identifier_visible: false,
        },
        write_enabled: true,
        replayed,
        updated_at: settings.updated_at,
    }
}

async fn starter_account_for_user(
    db: &PgPool,
    user: &AuthUser,
    company_name: &str,
) -> Result<StarterAccountSettings, sqlx::Error> {
    let row = sqlx::query_as::<_, StarterAccountRow>(
        r#"
        select email, display_name, phone
        from users
        where id = $1 and lower(company_name) = lower($2)
        "#,
    )
    .bind(user.id)
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    let email = row
        .as_ref()
        .map(|row| row.email.clone())
        .unwrap_or_else(|| user.email.clone());
    let display_name = row
        .as_ref()
        .and_then(|row| clean_optional_text(row.display_name.as_deref()))
        .or_else(|| clean_optional_text(Some(&user.display_name)))
        .unwrap_or_else(|| email.clone());

    Ok(StarterAccountSettings {
        display_name,
        email,
        phone: row.and_then(|row| clean_optional_text(row.phone.as_deref())),
        password_management_state: "not_enabled",
    })
}

async fn starter_settings_for_company(
    db: &PgPool,
    company_name: &str,
    account: &StarterAccountSettings,
) -> Result<StarterSettingsRecord, sqlx::Error> {
    let row = sqlx::query_as::<_, StarterSettingsRow>(
        r#"
        select company_name, company_display_name, primary_contact_name, primary_contact_email,
               primary_contact_phone, billing_contact_name, billing_contact_email,
               billing_contact_phone, legal_business_name, mc_number, dot_number,
               broker_authority_status, boc3_filing_confirmed, fmcsa_profile_confirmed,
               kyc_certification_confirmed, notifications, updated_at
        from starter_tms_company_settings
        where lower(company_name) = lower($1)
        "#,
    )
    .bind(company_name)
    .fetch_optional(db)
    .await?;

    Ok(match row {
        Some(row) => starter_settings_record_from_row(row),
        None => default_starter_settings_record(company_name, account),
    })
}

fn starter_settings_record_from_row(row: StarterSettingsRow) -> StarterSettingsRecord {
    StarterSettingsRecord {
        company_name: row.company_name,
        company_display_name: row.company_display_name,
        primary_contact_name: clean_optional_text(row.primary_contact_name.as_deref()),
        primary_contact_email: clean_optional_text(row.primary_contact_email.as_deref()),
        primary_contact_phone: clean_optional_text(row.primary_contact_phone.as_deref()),
        billing_contact_name: clean_optional_text(row.billing_contact_name.as_deref()),
        billing_contact_email: clean_optional_text(row.billing_contact_email.as_deref()),
        billing_contact_phone: clean_optional_text(row.billing_contact_phone.as_deref()),
        broker_compliance: StarterBrokerComplianceSettings {
            legal_business_name: clean_optional_text(row.legal_business_name.as_deref()),
            mc_number: clean_optional_text(row.mc_number.as_deref()),
            dot_number: clean_optional_text(row.dot_number.as_deref()),
            broker_authority_status: starter_authority_status_or_default(
                &row.broker_authority_status,
            ),
            boc3_filing_confirmed: row.boc3_filing_confirmed,
            fmcsa_profile_confirmed: row.fmcsa_profile_confirmed,
            kyc_certification_confirmed: row.kyc_certification_confirmed,
        },
        notifications: serde_json::from_value(row.notifications).unwrap_or_default(),
        updated_at: Some(row.updated_at),
    }
}

fn default_starter_settings_record(
    company_name: &str,
    account: &StarterAccountSettings,
) -> StarterSettingsRecord {
    StarterSettingsRecord {
        company_name: company_name.to_string(),
        company_display_name: company_name.to_string(),
        primary_contact_name: Some(account.display_name.clone()),
        primary_contact_email: Some(account.email.clone()),
        primary_contact_phone: account.phone.clone(),
        billing_contact_name: None,
        billing_contact_email: None,
        billing_contact_phone: None,
        broker_compliance: StarterBrokerComplianceSettings {
            legal_business_name: Some(company_name.to_string()),
            ..StarterBrokerComplianceSettings::default()
        },
        notifications: StarterNotificationPreferences::default(),
        updated_at: None,
    }
}

pub async fn require_starter_tms_broker_readiness(
    state: &AppState,
    user: &AuthUser,
) -> Result<(), Response> {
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
    let account = starter_account_for_user(db, user, &company_name)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_settings_query_failed",
            )
        })?;
    let settings = starter_settings_for_company(db, &company_name, &account)
        .await
        .map_err(|_| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "starter_tms_settings_query_failed",
            )
        })?;
    if starter_broker_readiness(
        &settings.broker_compliance,
        state.config.safer_web_api_key.is_some(),
    )
    .can_create_load
    {
        Ok(())
    } else {
        Err(api_error(
            StatusCode::FORBIDDEN,
            "starter_tms_broker_readiness_required",
        ))
    }
}

fn starter_broker_readiness(
    compliance: &StarterBrokerComplianceSettings,
    safer_web_configured: bool,
) -> StarterBrokerReadiness {
    let mut blockers = Vec::new();
    if compliance
        .legal_business_name
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        blockers.push("legal_business_name_required");
    }
    if compliance
        .mc_number
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        blockers.push("mc_number_required");
    }
    if compliance.broker_authority_status != "active" {
        blockers.push("active_broker_authority_required");
    }
    if !compliance.boc3_filing_confirmed {
        blockers.push("boc3_filing_required");
    }
    if !compliance.fmcsa_profile_confirmed {
        blockers.push("fmcsa_profile_required");
    }
    if !compliance.kyc_certification_confirmed {
        blockers.push("kyc_certification_required");
    }

    StarterBrokerReadiness {
        can_create_load: blockers.is_empty(),
        state: if blockers.is_empty() {
            "ready"
        } else {
            "action_required"
        },
        blockers,
        required_fields: vec![
            "legal_business_name",
            "mc_number",
            "broker_authority_status",
            "boc3_filing_confirmed",
            "fmcsa_profile_confirmed",
            "kyc_certification_confirmed",
        ],
        safer_web_configured,
    }
}

fn normalize_starter_settings_patch(value: &Value) -> Result<StarterSettingsPatch, &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_settings_payload_invalid");
    };
    let mut patch = StarterSettingsPatch::default();

    for (key, nested) in object {
        match key.as_str() {
            "account" => parse_account_settings_patch(nested, &mut patch)?,
            "company" => parse_company_settings_patch(nested, &mut patch)?,
            "broker_compliance" => parse_broker_compliance_patch(nested, &mut patch)?,
            "notifications" => parse_notification_settings_patch(nested, &mut patch)?,
            _ => return Err("starter_tms_settings_forbidden_field"),
        }
    }

    if patch.is_empty() {
        return Err("starter_tms_settings_empty");
    }

    Ok(patch)
}

fn parse_account_settings_patch(
    value: &Value,
    patch: &mut StarterSettingsPatch,
) -> Result<(), &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_settings_payload_invalid");
    };

    for (key, value) in object {
        match key.as_str() {
            "display_name" => {
                patch.account_display_name = Some(required_settings_text(
                    value,
                    120,
                    "starter_tms_settings_display_name_invalid",
                )?)
            }
            "phone" => {
                patch.account_phone =
                    Some(optional_phone(value, "starter_tms_settings_phone_invalid")?)
            }
            _ => return Err("starter_tms_settings_forbidden_field"),
        }
    }
    Ok(())
}

fn parse_company_settings_patch(
    value: &Value,
    patch: &mut StarterSettingsPatch,
) -> Result<(), &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_settings_payload_invalid");
    };

    for (key, value) in object {
        match key.as_str() {
            "company_display_name" => {
                patch.company_display_name = Some(required_settings_text(
                    value,
                    160,
                    "starter_tms_settings_company_display_invalid",
                )?)
            }
            "primary_contact_name" => {
                patch.primary_contact_name = Some(optional_settings_text(
                    value,
                    120,
                    "starter_tms_settings_contact_invalid",
                )?)
            }
            "primary_contact_email" => patch.primary_contact_email = Some(optional_email(value)?),
            "primary_contact_phone" => {
                patch.primary_contact_phone =
                    Some(optional_phone(value, "starter_tms_settings_phone_invalid")?)
            }
            "billing_contact_name" => {
                patch.billing_contact_name = Some(optional_settings_text(
                    value,
                    120,
                    "starter_tms_settings_contact_invalid",
                )?)
            }
            "billing_contact_email" => patch.billing_contact_email = Some(optional_email(value)?),
            "billing_contact_phone" => {
                patch.billing_contact_phone =
                    Some(optional_phone(value, "starter_tms_settings_phone_invalid")?)
            }
            _ => return Err("starter_tms_settings_forbidden_field"),
        }
    }
    Ok(())
}

fn parse_notification_settings_patch(
    value: &Value,
    patch: &mut StarterSettingsPatch,
) -> Result<(), &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_settings_payload_invalid");
    };
    let mut notifications = StarterNotificationPreferences::default();

    for (key, value) in object {
        let Some(enabled) = value.as_bool() else {
            return Err("starter_tms_settings_notifications_invalid");
        };
        match key.as_str() {
            "load_created_email" => notifications.load_created_email = enabled,
            "status_update_email" => notifications.status_update_email = enabled,
            "support_updates_email" => notifications.support_updates_email = enabled,
            _ => return Err("starter_tms_settings_forbidden_field"),
        }
    }

    patch.notifications = Some(notifications);
    Ok(())
}

fn parse_broker_compliance_patch(
    value: &Value,
    patch: &mut StarterSettingsPatch,
) -> Result<(), &'static str> {
    let Some(object) = value.as_object() else {
        return Err("starter_tms_settings_payload_invalid");
    };

    for (key, value) in object {
        match key.as_str() {
            "legal_business_name" => {
                patch.legal_business_name = Some(optional_settings_text(
                    value,
                    160,
                    "starter_tms_broker_legal_name_invalid",
                )?)
            }
            "mc_number" => patch.mc_number = Some(optional_mc_number(value)?),
            "dot_number" => patch.dot_number = Some(optional_dot_number(value)?),
            "broker_authority_status" => {
                patch.broker_authority_status = Some(parse_broker_authority_status(value)?);
            }
            "boc3_filing_confirmed" => {
                patch.boc3_filing_confirmed = Some(
                    value
                        .as_bool()
                        .ok_or("starter_tms_broker_confirmation_invalid")?,
                )
            }
            "fmcsa_profile_confirmed" => {
                patch.fmcsa_profile_confirmed = Some(
                    value
                        .as_bool()
                        .ok_or("starter_tms_broker_confirmation_invalid")?,
                )
            }
            "kyc_certification_confirmed" => {
                patch.kyc_certification_confirmed = Some(
                    value
                        .as_bool()
                        .ok_or("starter_tms_broker_confirmation_invalid")?,
                )
            }
            _ => return Err("starter_tms_settings_forbidden_field"),
        }
    }

    Ok(())
}

fn required_settings_text(
    value: &Value,
    max_len: usize,
    error: &'static str,
) -> Result<String, &'static str> {
    let Some(value) = value.as_str() else {
        return Err(error);
    };
    let value = value.trim();
    if value.is_empty() || value.len() > max_len {
        return Err(error);
    }
    Ok(value.to_string())
}

fn optional_settings_text(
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
    if value.len() > max_len {
        return Err(error);
    }
    Ok(Some(value.to_string()))
}

fn optional_email(value: &Value) -> Result<Option<String>, &'static str> {
    let email = optional_settings_text(value, 254, "starter_tms_settings_email_invalid")?;
    if let Some(email) = &email {
        let valid = email.contains('@')
            && !email.contains(char::is_whitespace)
            && !email.starts_with('@')
            && !email.ends_with('@');
        if !valid {
            return Err("starter_tms_settings_email_invalid");
        }
    }
    Ok(email)
}

fn optional_phone(value: &Value, error: &'static str) -> Result<Option<String>, &'static str> {
    let phone = optional_settings_text(value, 32, error)?;
    if let Some(phone) = &phone {
        let valid = phone
            .chars()
            .all(|ch| ch.is_ascii_digit() || matches!(ch, '+' | '-' | '(' | ')' | ' ' | '.'));
        if !valid {
            return Err(error);
        }
    }
    Ok(phone)
}

fn optional_mc_number(value: &Value) -> Result<Option<String>, &'static str> {
    let number = optional_settings_text(value, 20, "starter_tms_broker_mc_number_invalid")?;
    let Some(number) = number else {
        return Ok(None);
    };
    let normalized = number.to_ascii_uppercase().replace(' ', "");
    let valid = (2..=20).contains(&normalized.len())
        && normalized.chars().any(|ch| ch.is_ascii_digit())
        && normalized
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-');
    if !valid {
        return Err("starter_tms_broker_mc_number_invalid");
    }
    Ok(Some(normalized))
}

fn optional_dot_number(value: &Value) -> Result<Option<String>, &'static str> {
    let number = optional_settings_text(value, 12, "starter_tms_broker_dot_number_invalid")?;
    let Some(number) = number else {
        return Ok(None);
    };
    let normalized = number.replace([' ', '-'], "");
    let valid =
        (2..=12).contains(&normalized.len()) && normalized.chars().all(|ch| ch.is_ascii_digit());
    if !valid {
        return Err("starter_tms_broker_dot_number_invalid");
    }
    Ok(Some(normalized))
}

fn starter_authority_status_or_default(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "pending" => "pending".to_string(),
        "active" => "active".to_string(),
        "inactive" => "inactive".to_string(),
        "not_confirmed" | "not confirmed" | "" => "not_confirmed".to_string(),
        _ => "not_confirmed".to_string(),
    }
}

fn parse_broker_authority_status(value: &Value) -> Result<String, &'static str> {
    let Some(value) = value.as_str() else {
        return Err("starter_tms_broker_authority_status_invalid");
    };
    match value.trim().to_ascii_lowercase().as_str() {
        "pending" => Ok("pending".to_string()),
        "active" => Ok("active".to_string()),
        "inactive" => Ok("inactive".to_string()),
        "not_confirmed" | "not confirmed" | "" => Ok("not_confirmed".to_string()),
        _ => Err("starter_tms_broker_authority_status_invalid"),
    }
}

fn apply_starter_settings_patch(
    mut account: StarterAccountSettings,
    mut settings: StarterSettingsRecord,
    patch: StarterSettingsPatch,
) -> (StarterAccountSettings, StarterSettingsRecord, Vec<String>) {
    let account_before = account.clone();
    let settings_before = settings.clone();

    if let Some(display_name) = patch.account_display_name {
        account.display_name = display_name;
    }
    if let Some(phone) = patch.account_phone {
        account.phone = phone;
    }
    if let Some(value) = patch.company_display_name {
        settings.company_display_name = value;
    }
    if let Some(value) = patch.primary_contact_name {
        settings.primary_contact_name = value;
    }
    if let Some(value) = patch.primary_contact_email {
        settings.primary_contact_email = value;
    }
    if let Some(value) = patch.primary_contact_phone {
        settings.primary_contact_phone = value;
    }
    if let Some(value) = patch.billing_contact_name {
        settings.billing_contact_name = value;
    }
    if let Some(value) = patch.billing_contact_email {
        settings.billing_contact_email = value;
    }
    if let Some(value) = patch.billing_contact_phone {
        settings.billing_contact_phone = value;
    }
    if let Some(value) = patch.legal_business_name {
        settings.broker_compliance.legal_business_name = value;
    }
    if let Some(value) = patch.mc_number {
        settings.broker_compliance.mc_number = value;
    }
    if let Some(value) = patch.dot_number {
        settings.broker_compliance.dot_number = value;
    }
    if let Some(value) = patch.broker_authority_status {
        settings.broker_compliance.broker_authority_status = value;
    }
    if let Some(value) = patch.boc3_filing_confirmed {
        settings.broker_compliance.boc3_filing_confirmed = value;
    }
    if let Some(value) = patch.fmcsa_profile_confirmed {
        settings.broker_compliance.fmcsa_profile_confirmed = value;
    }
    if let Some(value) = patch.kyc_certification_confirmed {
        settings.broker_compliance.kyc_certification_confirmed = value;
    }
    if let Some(value) = patch.notifications {
        settings.notifications = value;
    }

    let changed_fields =
        starter_settings_changed_fields(&account_before, &account, &settings_before, &settings);
    (account, settings, changed_fields)
}

fn starter_settings_changed_fields(
    account_before: &StarterAccountSettings,
    account_after: &StarterAccountSettings,
    settings_before: &StarterSettingsRecord,
    settings_after: &StarterSettingsRecord,
) -> Vec<String> {
    let mut fields = Vec::new();
    if account_before.display_name != account_after.display_name {
        fields.push("account.display_name".to_string());
    }
    if account_before.phone != account_after.phone {
        fields.push("account.phone".to_string());
    }
    for (field, changed) in [
        (
            "company.company_display_name",
            settings_before.company_display_name != settings_after.company_display_name,
        ),
        (
            "company.primary_contact_name",
            settings_before.primary_contact_name != settings_after.primary_contact_name,
        ),
        (
            "company.primary_contact_email",
            settings_before.primary_contact_email != settings_after.primary_contact_email,
        ),
        (
            "company.primary_contact_phone",
            settings_before.primary_contact_phone != settings_after.primary_contact_phone,
        ),
        (
            "company.billing_contact_name",
            settings_before.billing_contact_name != settings_after.billing_contact_name,
        ),
        (
            "company.billing_contact_email",
            settings_before.billing_contact_email != settings_after.billing_contact_email,
        ),
        (
            "company.billing_contact_phone",
            settings_before.billing_contact_phone != settings_after.billing_contact_phone,
        ),
        (
            "broker_compliance.legal_business_name",
            settings_before.broker_compliance.legal_business_name
                != settings_after.broker_compliance.legal_business_name,
        ),
        (
            "broker_compliance.mc_number",
            settings_before.broker_compliance.mc_number
                != settings_after.broker_compliance.mc_number,
        ),
        (
            "broker_compliance.dot_number",
            settings_before.broker_compliance.dot_number
                != settings_after.broker_compliance.dot_number,
        ),
        (
            "broker_compliance.broker_authority_status",
            settings_before.broker_compliance.broker_authority_status
                != settings_after.broker_compliance.broker_authority_status,
        ),
        (
            "broker_compliance.boc3_filing_confirmed",
            settings_before.broker_compliance.boc3_filing_confirmed
                != settings_after.broker_compliance.boc3_filing_confirmed,
        ),
        (
            "broker_compliance.fmcsa_profile_confirmed",
            settings_before.broker_compliance.fmcsa_profile_confirmed
                != settings_after.broker_compliance.fmcsa_profile_confirmed,
        ),
        (
            "broker_compliance.kyc_certification_confirmed",
            settings_before
                .broker_compliance
                .kyc_certification_confirmed
                != settings_after.broker_compliance.kyc_certification_confirmed,
        ),
        (
            "notifications",
            settings_before.notifications != settings_after.notifications,
        ),
    ] {
        if changed {
            fields.push(field.to_string());
        }
    }
    fields
}

async fn starter_settings_idempotency_seen(
    db: &PgPool,
    company_name: &str,
    idempotency_key: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"
        select exists(
            select 1 from starter_tms_settings_audit
            where lower(company_name) = lower($1) and idempotency_key = $2
        )
        "#,
    )
    .bind(company_name)
    .bind(idempotency_key)
    .fetch_one(db)
    .await
}

fn starter_settings_audit_values(
    email: &str,
    settings: &StarterSettingsRecord,
    account_override: Option<(&str, Option<&str>)>,
) -> Value {
    let (display_name, phone) = account_override.unwrap_or(("", None));
    json!({
        "account": {
            "display_name_present": !display_name.trim().is_empty(),
            "email_domain": email.split('@').nth(1).unwrap_or("local"),
            "phone_present": phone.is_some()
        },
        "company": {
            "company_display_name": settings.company_display_name,
            "primary_contact_name_present": settings.primary_contact_name.is_some(),
            "primary_contact_email_present": settings.primary_contact_email.is_some(),
            "primary_contact_phone_present": settings.primary_contact_phone.is_some(),
            "billing_contact_name_present": settings.billing_contact_name.is_some(),
            "billing_contact_email_present": settings.billing_contact_email.is_some(),
            "billing_contact_phone_present": settings.billing_contact_phone.is_some()
        },
        "broker_compliance": {
            "legal_business_name_present": settings.broker_compliance.legal_business_name.is_some(),
            "mc_number_present": settings.broker_compliance.mc_number.is_some(),
            "dot_number_present": settings.broker_compliance.dot_number.is_some(),
            "broker_authority_status": settings.broker_compliance.broker_authority_status,
            "boc3_filing_confirmed": settings.broker_compliance.boc3_filing_confirmed,
            "fmcsa_profile_confirmed": settings.broker_compliance.fmcsa_profile_confirmed,
            "kyc_certification_confirmed": settings.broker_compliance.kyc_certification_confirmed,
            "readiness_state": starter_broker_readiness(&settings.broker_compliance, false).state
        },
        "notifications": settings.notifications
    })
}

fn settings_notifications_value(notifications: &StarterNotificationPreferences) -> Value {
    serde_json::to_value(notifications).unwrap_or_else(|_| json!({}))
}

fn starter_settings_require_csrf(headers: &HeaderMap) -> Result<(), Response> {
    headers
        .get(STARTER_SETTINGS_CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| *value == STARTER_SETTINGS_CSRF_TOKEN)
        .map(|_| ())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "csrf_required"))
}

fn starter_settings_idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let key = headers
        .get(STARTER_SETTINGS_IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            api_error(
                StatusCode::BAD_REQUEST,
                "starter_tms_settings_idempotency_required",
            )
        })?;

    let valid = (8..=128).contains(&key.len())
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'));
    if !valid {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "starter_tms_settings_idempotency_invalid",
        ));
    }

    Ok(key.to_string())
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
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

impl StarterSettingsPatch {
    fn is_empty(&self) -> bool {
        self.account_display_name.is_none()
            && self.account_phone.is_none()
            && self.company_display_name.is_none()
            && self.primary_contact_name.is_none()
            && self.primary_contact_email.is_none()
            && self.primary_contact_phone.is_none()
            && self.billing_contact_name.is_none()
            && self.billing_contact_email.is_none()
            && self.billing_contact_phone.is_none()
            && self.legal_business_name.is_none()
            && self.mc_number.is_none()
            && self.dot_number.is_none()
            && self.broker_authority_status.is_none()
            && self.boc3_filing_confirmed.is_none()
            && self.fmcsa_profile_confirmed.is_none()
            && self.kyc_certification_confirmed.is_none()
            && self.notifications.is_none()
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

    fn sample_account() -> StarterAccountSettings {
        StarterAccountSettings {
            display_name: "Operator One".to_string(),
            email: "operator@saber.example".to_string(),
            phone: Some("+1 555 0100".to_string()),
            password_management_state: "not_enabled",
        }
    }

    fn sample_settings() -> StarterSettingsRecord {
        default_starter_settings_record("Saber Logistics", &sample_account())
    }

    #[test]
    fn starter_settings_response_is_customer_safe() {
        let response =
            starter_settings_response_from_record(sample_account(), sample_settings(), false, true);
        let payload = serde_json::to_string(&response).expect("settings json");

        assert_eq!(response.source, "starter_tms");
        assert_eq!(response.customer_route, "/tms");
        assert!(response.write_enabled);
        assert!(response.session_controls.sign_out_available);
        assert!(!response.session_controls.password_change_available);
        assert!(response.billing.billing_contact_placeholder);
        assert!(!response.billing.stripe_customer_visible);
        assert!(!response.billing.plan_identifier_visible);
        assert!(!response.readiness.can_create_load);
        assert!(response.readiness.blockers.contains(&"mc_number_required"));
        assert!(response.readiness.safer_web_configured);

        for forbidden in [
            "database",
            "provider",
            "credential",
            "permission",
            "Feature Library",
            "margin",
            "cost",
            "stripe_customer_id",
            "price_",
            "admin_tenant",
            "SABERTECH_ADMIN_ACCESS",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter settings leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_settings_patch_accepts_customer_fields_and_rejects_forbidden_fields() {
        let patch = normalize_starter_settings_patch(&json!({
            "account": {
                "display_name": "Ops Lead",
                "phone": "+1 555 0199"
            },
            "company": {
                "company_display_name": "Saber Logistics",
                "primary_contact_name": "Ops Lead",
                "primary_contact_email": "ops@saber.example",
                "primary_contact_phone": "+1 555 0199",
                "billing_contact_name": "Billing",
                "billing_contact_email": "billing@saber.example",
                "billing_contact_phone": "+1 555 0110"
            },
            "broker_compliance": {
                "legal_business_name": "Saber Logistics LLC",
                "mc_number": "MC-123456",
                "dot_number": "1234567",
                "broker_authority_status": "active",
                "boc3_filing_confirmed": true,
                "fmcsa_profile_confirmed": true,
                "kyc_certification_confirmed": true
            },
            "notifications": {
                "load_created_email": true,
                "status_update_email": true,
                "support_updates_email": false
            }
        }))
        .expect("valid patch");

        assert_eq!(patch.account_display_name.as_deref(), Some("Ops Lead"));
        assert_eq!(
            patch
                .primary_contact_email
                .as_ref()
                .and_then(|value| value.as_deref()),
            Some("ops@saber.example")
        );
        assert_eq!(
            patch
                .notifications
                .as_ref()
                .map(|notifications| notifications.support_updates_email),
            Some(false)
        );
        assert_eq!(
            patch.mc_number.as_ref().and_then(|value| value.as_deref()),
            Some("MC-123456")
        );
        assert_eq!(
            patch.dot_number.as_ref().and_then(|value| value.as_deref()),
            Some("1234567")
        );
        assert_eq!(patch.broker_authority_status.as_deref(), Some("active"));
        assert_eq!(patch.boc3_filing_confirmed, Some(true));

        for payload in [
            json!({"admin": {"tenant": true}}),
            json!({"company": {"provider_credentials": "secret"}}),
            json!({"company": {"margin_settings": "hidden"}}),
            json!({"notifications": {"raw_provider_payload": true}}),
            json!({"broker_compliance": {"provider_payload": true}}),
        ] {
            assert_eq!(
                normalize_starter_settings_patch(&payload).unwrap_err(),
                "starter_tms_settings_forbidden_field"
            );
        }
    }

    #[test]
    fn starter_settings_validation_returns_stable_errors() {
        assert_eq!(
            normalize_starter_settings_patch(&json!({})).unwrap_err(),
            "starter_tms_settings_empty"
        );
        assert_eq!(
            normalize_starter_settings_patch(&json!({"account": {"display_name": ""}}))
                .unwrap_err(),
            "starter_tms_settings_display_name_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(&json!({"company": {"primary_contact_email": "bad"}}))
                .unwrap_err(),
            "starter_tms_settings_email_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(
                &json!({"company": {"primary_contact_phone": "call me"}})
            )
            .unwrap_err(),
            "starter_tms_settings_phone_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(
                &json!({"notifications": {"load_created_email": "yes"}})
            )
            .unwrap_err(),
            "starter_tms_settings_notifications_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(&json!({"broker_compliance": {"mc_number": "M"}}))
                .unwrap_err(),
            "starter_tms_broker_mc_number_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(
                &json!({"broker_compliance": {"dot_number": "DOT-ABC"}})
            )
            .unwrap_err(),
            "starter_tms_broker_dot_number_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(
                &json!({"broker_compliance": {"broker_authority_status": "revoked"}})
            )
            .unwrap_err(),
            "starter_tms_broker_authority_status_invalid"
        );
        assert_eq!(
            normalize_starter_settings_patch(
                &json!({"broker_compliance": {"boc3_filing_confirmed": "yes"}})
            )
            .unwrap_err(),
            "starter_tms_broker_confirmation_invalid"
        );
    }

    #[test]
    fn starter_settings_patch_applies_changes_and_records_audit_fields() {
        let account = sample_account();
        let settings = sample_settings();
        let patch = normalize_starter_settings_patch(&json!({
            "account": {"display_name": "Ops Lead", "phone": null},
            "company": {
                "company_display_name": "Saber Freight",
                "billing_contact_email": "billing@saber.example"
            },
            "broker_compliance": {
                "legal_business_name": "Saber Freight LLC",
                "mc_number": "MC 987654",
                "dot_number": "9876543",
                "broker_authority_status": "active",
                "boc3_filing_confirmed": true,
                "fmcsa_profile_confirmed": true,
                "kyc_certification_confirmed": true
            },
            "notifications": {"load_created_email": true, "status_update_email": false}
        }))
        .expect("valid patch");
        let (account, settings, changed_fields) =
            apply_starter_settings_patch(account, settings, patch);
        let audit = starter_settings_audit_values(
            &account.email,
            &settings,
            Some((&account.display_name, account.phone.as_deref())),
        );

        assert_eq!(account.display_name, "Ops Lead");
        assert_eq!(account.phone, None);
        assert_eq!(settings.company_display_name, "Saber Freight");
        assert_eq!(
            settings.billing_contact_email.as_deref(),
            Some("billing@saber.example")
        );
        assert_eq!(
            settings.broker_compliance.legal_business_name.as_deref(),
            Some("Saber Freight LLC")
        );
        assert_eq!(
            settings.broker_compliance.mc_number.as_deref(),
            Some("MC987654")
        );
        assert_eq!(
            settings.broker_compliance.dot_number.as_deref(),
            Some("9876543")
        );
        assert_eq!(settings.broker_compliance.broker_authority_status, "active");
        assert!(starter_broker_readiness(&settings.broker_compliance, false).can_create_load);
        assert!(changed_fields.contains(&"account.display_name".to_string()));
        assert!(changed_fields.contains(&"account.phone".to_string()));
        assert!(changed_fields.contains(&"broker_compliance.mc_number".to_string()));
        assert!(
            changed_fields.contains(&"broker_compliance.kyc_certification_confirmed".to_string())
        );
        assert!(changed_fields.contains(&"notifications".to_string()));
        assert_eq!(audit["account"]["email_domain"], "saber.example");
        assert_eq!(audit["account"]["phone_present"], false);
        assert_eq!(audit["broker_compliance"]["mc_number_present"], true);
        assert_eq!(audit["broker_compliance"]["readiness_state"], "ready");
        assert!(audit.to_string().contains("billing_contact_email_present"));
        assert!(!audit.to_string().contains("billing@saber.example"));
        assert!(!audit.to_string().contains("MC987654"));
        assert!(!audit.to_string().contains("9876543"));
    }

    #[test]
    fn starter_settings_sql_and_migration_cover_company_scope_idempotency_and_audit() {
        let source = include_str!("starter_settings.rs");
        let migration = include_str!("../../migrations/0407_starter_tms_settings.sql");
        let broker_migration =
            include_str!("../../migrations/0409_starter_tms_broker_compliance.sql");

        for required in [
            "where id = $1 and lower(company_name) = lower($2)",
            "where lower(company_name) = lower($1)",
            "starter_tms_settings_audit",
            "idempotency_key",
            "STARTER_SETTINGS_CSRF_TOKEN",
            "starter_tms_settings_forbidden_field",
            "starter_tms_broker_readiness_required",
            "broker_compliance.kyc_certification_confirmed",
            "mc_number",
            "boc3_filing_confirmed",
        ] {
            assert!(
                source.contains(required)
                    || migration.contains(required)
                    || broker_migration.contains(required),
                "missing Starter settings evidence {required}"
            );
        }
    }

    #[tokio::test]
    async fn starter_settings_requires_authenticated_session() {
        let app = starter_settings_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/settings")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn starter_settings_update_requires_authenticated_session() {
        let app = starter_settings_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri("/settings")
                    .header(STARTER_SETTINGS_CSRF_HEADER, STARTER_SETTINGS_CSRF_TOKEN)
                    .header(STARTER_SETTINGS_IDEMPOTENCY_HEADER, "settings-test-key")
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}
