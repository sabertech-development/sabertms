use std::time::Duration;

use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2, PasswordHash, PasswordVerifier,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::state::AppState;

const SESSION_COOKIE: &str = "sabertms_session";
const SESSION_TTL: Duration = Duration::from_secs(60 * 60 * 12);

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/session", get(session))
        .route("/login", post(login))
        .route("/register", post(register))
        .route("/logout", post(logout))
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub display_name: String,
    pub company_name: String,
    pub phone: String,
    #[serde(default)]
    pub role_title: Option<String>,
    #[serde(default)]
    pub source_route: Option<String>,
    #[serde(default)]
    pub marketing_contact_consent: bool,
    #[serde(default)]
    pub phone_contact_consent: bool,
    #[serde(default)]
    pub privacy_policy_version: Option<String>,
    pub password: String,
}

#[derive(Debug, PartialEq, Eq)]
enum RegistrationValidationError {
    MissingEmail,
    InvalidEmail,
    MissingDisplayName,
    MissingCompanyName,
    PasswordTooShort,
}

#[derive(Debug)]
struct NormalizedRegistration {
    email: String,
    display_name: String,
    company_name: String,
    phone: Option<String>,
    role_title: Option<String>,
    source_route: String,
    marketing_contact_consent: bool,
    phone_contact_consent: bool,
    privacy_policy_version: Option<String>,
    password: String,
    trial_role: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
struct RegistrationLeadInput {
    submitted_email: String,
    normalized_email: String,
    submitted_phone: Option<String>,
    normalized_phone: Option<String>,
    display_name: String,
    company_name: String,
    normalized_company_name: String,
    role_title: Option<String>,
    source_route: String,
    marketing_contact_consent: bool,
    phone_contact_consent: bool,
    privacy_policy_version: Option<String>,
    trial_status: String,
    created_user_id: Option<Uuid>,
    duplicate_group_key: String,
}

const TRIAL_LEAD_INSERT_SQL: &str = r#"
    insert into saber_admin_trial_leads (
        id, submitted_email, normalized_email, submitted_phone, normalized_phone,
        display_name, company_name, normalized_company_name, role_title, source_route,
        marketing_contact_consent, phone_contact_consent, privacy_policy_version,
        trial_status, created_user_id, duplicate_group_key
    )
    values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
"#;

#[derive(Clone, Debug, Serialize)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub company_name: Option<String>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub authenticated: bool,
    pub user: Option<AuthUser>,
}

#[derive(Debug, FromRow)]
struct UserRecord {
    id: Uuid,
    email: String,
    display_name: Option<String>,
    company_name: Option<String>,
    password_hash: String,
    disabled: bool,
}

#[derive(Debug, FromRow)]
struct SessionRecord {
    id: Uuid,
    email: String,
    display_name: Option<String>,
    company_name: Option<String>,
    permissions: Vec<String>,
}

async fn login(State(state): State<AppState>, Json(request): Json<LoginRequest>) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let email = request.email.trim().to_lowercase();
    if email.is_empty() || request.password.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_credentials");
    }

    let user = match sqlx::query_as::<_, UserRecord>(
        r#"
        select id, email, display_name, company_name, password_hash, disabled
        from users
        where lower(email) = $1
        limit 1
        "#,
    )
    .bind(&email)
    .fetch_optional(db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return api_error(StatusCode::UNAUTHORIZED, "invalid_credentials"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "login_query_failed"),
    };

    if user.disabled || !verify_password(&request.password, &user.password_hash) {
        return api_error(StatusCode::UNAUTHORIZED, "invalid_credentials");
    }

    let auth_user = match user_with_permissions(
        user.id,
        user.email,
        user.display_name.unwrap_or_default(),
        user.company_name,
        db,
    )
    .await
    {
        Ok(user) => user,
        Err(response) => return response,
    };

    session_response(db, auth_user, state.config.cookie_secure).await
}

async fn register(State(state): State<AppState>, Json(request): Json<RegisterRequest>) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let normalized = match normalize_register_request(request) {
        Ok(normalized) => normalized,
        Err(error) => return registration_error(error),
    };

    let password_hash = match hash_password(&normalized.password) {
        Ok(hash) => hash,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "password_hash_failed"),
    };

    let user_id = Uuid::new_v4();
    let trial_expires = trial_expires_at(Utc::now());

    let mut transaction = match db.begin().await {
        Ok(transaction) => transaction,
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "registration_begin_failed",
            )
        }
    };

    let inserted = sqlx::query(
        r#"
        insert into users (
            id, email, display_name, password_hash, company_name, phone, trial_expires_at
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        on conflict (email) do nothing
        "#,
    )
    .bind(user_id)
    .bind(&normalized.email)
    .bind(&normalized.display_name)
    .bind(password_hash)
    .bind(&normalized.company_name)
    .bind(&normalized.phone)
    .bind(trial_expires)
    .execute(&mut *transaction)
    .await;

    let rows_inserted = match inserted {
        Ok(result) => result.rows_affected(),
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "registration_insert_failed",
            )
        }
    };

    if rows_inserted == 0 {
        let existing_user_id =
            match fetch_existing_user_id_by_email(&mut transaction, &normalized.email).await {
                Ok(user_id) => user_id,
                Err(_) => {
                    return api_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "registration_duplicate_lookup_failed",
                    )
                }
            };

        let lead = registration_lead_input(&normalized, existing_user_id, "duplicate_account");
        if insert_registration_lead(&mut transaction, &lead)
            .await
            .is_err()
        {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "registration_lead_capture_failed",
            );
        }

        if transaction.commit().await.is_err() {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "registration_lead_commit_failed",
            );
        }

        return api_error(StatusCode::CONFLICT, "account_exists");
    }

    if sqlx::query(
        r#"
        insert into user_roles (user_id, role_id)
        select $1, roles.id
        from roles
        where roles.name = $2
        on conflict (user_id, role_id) do nothing
        "#,
    )
    .bind(user_id)
    .bind(normalized.trial_role)
    .execute(&mut *transaction)
    .await
    .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "trial_role_assign_failed",
        );
    }

    let lead = registration_lead_input(&normalized, Some(user_id), "trial_created");
    if insert_registration_lead(&mut transaction, &lead)
        .await
        .is_err()
    {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "registration_lead_capture_failed",
        );
    }

    if transaction.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "registration_commit_failed",
        );
    }

    let auth_user = match user_with_permissions(
        user_id,
        normalized.email,
        normalized.display_name,
        Some(normalized.company_name),
        db,
    )
    .await
    {
        Ok(user) => user,
        Err(response) => return response,
    };

    session_response(db, auth_user, state.config.cookie_secure).await
}

async fn session_response(db: &sqlx::PgPool, auth_user: AuthUser, cookie_secure: bool) -> Response {
    let session_token = Uuid::new_v4().to_string();
    let session_hash = hash_session_token(&session_token);
    let expires_at = Utc::now() + chrono::Duration::from_std(SESSION_TTL).expect("valid ttl");

    if sqlx::query(
        r#"
        insert into user_sessions (id, user_id, token_hash, expires_at)
        values ($1, $2, $3, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(auth_user.id)
    .bind(session_hash)
    .bind(expires_at)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "session_create_failed");
    }

    let mut response = Json(SessionResponse {
        authenticated: true,
        user: Some(auth_user),
    })
    .into_response();

    response.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie(&session_token, cookie_secure),
    );

    response
}

async fn session(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match current_user(&state, &headers).await {
        Ok(Some(user)) => Json(SessionResponse {
            authenticated: true,
            user: Some(user),
        })
        .into_response(),
        Ok(None) => Json(SessionResponse {
            authenticated: false,
            user: None,
        })
        .into_response(),
        Err(response) => response,
    }
}

pub(super) async fn require_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthUser, Response> {
    match current_user(state, headers).await {
        Ok(Some(user)) => Ok(user),
        Ok(None) => Err(api_error(
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        )),
        Err(response) => Err(response),
    }
}

async fn current_user(state: &AppState, headers: &HeaderMap) -> Result<Option<AuthUser>, Response> {
    let Some(db) = &state.db else {
        return Ok(None);
    };

    let Some(token) = read_session_cookie(headers) else {
        return Ok(None);
    };

    let token_hash = hash_session_token(token);
    let record = sqlx::query_as::<_, SessionRecord>(
        r#"
        select users.id, users.email, users.display_name, users.company_name,
               coalesce(array_remove(array_agg(distinct role_permissions.permission), null), array[]::text[]) as permissions
        from user_sessions
        join users on users.id = user_sessions.user_id
        left join user_roles on user_roles.user_id = users.id
        left join role_permissions on role_permissions.role_id = user_roles.role_id
        where user_sessions.token_hash = $1
          and user_sessions.revoked_at is null
          and user_sessions.expires_at > now()
          and users.disabled = false
        group by users.id, users.email, users.display_name, users.company_name
        limit 1
        "#,
    )
    .bind(token_hash)
    .fetch_optional(db)
    .await;

    match record {
        Ok(Some(user)) => Ok(Some(AuthUser {
            id: user.id,
            email: user.email,
            display_name: user.display_name.unwrap_or_default(),
            company_name: user.company_name,
            permissions: user.permissions,
        })),
        Ok(None) => Ok(None),
        Err(_) => Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "session_query_failed",
        )),
    }
}

async fn user_with_permissions(
    id: Uuid,
    email: String,
    display_name: String,
    company_name: Option<String>,
    db: &sqlx::PgPool,
) -> Result<AuthUser, Response> {
    let permissions = sqlx::query_scalar::<_, String>(
        r#"
        select distinct role_permissions.permission
        from user_roles
        join role_permissions on role_permissions.role_id = user_roles.role_id
        where user_roles.user_id = $1
        order by role_permissions.permission
        "#,
    )
    .bind(id)
    .fetch_all(db)
    .await;

    match permissions {
        Ok(permissions) => Ok(AuthUser {
            id,
            email,
            display_name,
            company_name,
            permissions,
        }),
        Err(_) => Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "permission_query_failed",
        )),
    }
}

async fn fetch_existing_user_id_by_email(
    transaction: &mut Transaction<'_, Postgres>,
    email: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        r#"
        select id
        from users
        where lower(email) = $1
        limit 1
        "#,
    )
    .bind(email)
    .fetch_optional(&mut **transaction)
    .await
}

async fn insert_registration_lead(
    transaction: &mut Transaction<'_, Postgres>,
    lead: &RegistrationLeadInput,
) -> Result<(), sqlx::Error> {
    sqlx::query(TRIAL_LEAD_INSERT_SQL)
        .bind(Uuid::new_v4())
        .bind(&lead.submitted_email)
        .bind(&lead.normalized_email)
        .bind(&lead.submitted_phone)
        .bind(&lead.normalized_phone)
        .bind(&lead.display_name)
        .bind(&lead.company_name)
        .bind(&lead.normalized_company_name)
        .bind(&lead.role_title)
        .bind(&lead.source_route)
        .bind(lead.marketing_contact_consent)
        .bind(lead.phone_contact_consent)
        .bind(&lead.privacy_policy_version)
        .bind(&lead.trial_status)
        .bind(lead.created_user_id)
        .bind(&lead.duplicate_group_key)
        .execute(&mut **transaction)
        .await?;

    Ok(())
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let (Some(db), Some(token)) = (&state.db, read_session_cookie(&headers)) {
        let token_hash = hash_session_token(token);
        let _ = sqlx::query(
            r#"
            update user_sessions
            set revoked_at = now()
            where token_hash = $1 and revoked_at is null
            "#,
        )
        .bind(token_hash)
        .execute(db)
        .await;
    }

    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, expired_session_cookie());
    response
}

pub(super) fn api_error(status: StatusCode, code: &'static str) -> Response {
    api_error_body(status, code, None)
}

pub(super) fn api_error_with_correlation(
    status: StatusCode,
    code: &'static str,
    correlation_id: Option<&str>,
) -> Response {
    api_error_body(status, code, correlation_id)
}

fn api_error_body(
    status: StatusCode,
    code: &'static str,
    correlation_id: Option<&str>,
) -> Response {
    let correlation_id = if let Some(correlation_id) = correlation_id
        .map(str::trim)
        .filter(|correlation_id| !correlation_id.is_empty())
    {
        Some(correlation_id.to_string())
    } else {
        Some(Uuid::new_v4().to_string())
    };

    let body = serde_json::json!({
        "error": code,
        "code": code,
        "message": api_error_message(status, code),
        "correlation_id": correlation_id,
    });

    (status, Json(body)).into_response()
}

fn api_error_message(status: StatusCode, code: &str) -> &'static str {
    match code {
        "authentication_required" | "invalid_session" | "invalid_credentials" => "Sign in again.",
        "forbidden" | "missing_company_scope" => "Not permitted.",
        "not_found" => "Not found.",
        "database_unconfigured" => "Service unavailable.",
        "rate_limited" => "Too many requests. Retry shortly.",
        _ if status.is_client_error() => "Request could not be processed.",
        _ => "Service unavailable.",
    }
}

fn verify_password(password: &str, password_hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(password_hash) else {
        return false;
    };

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

fn hash_password(password: &str) -> Result<String, password_hash::Error> {
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes())?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
}

fn normalize_register_request(
    request: RegisterRequest,
) -> Result<NormalizedRegistration, RegistrationValidationError> {
    let email = request.email.trim().to_lowercase();
    if email.is_empty() {
        return Err(RegistrationValidationError::MissingEmail);
    }
    if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        return Err(RegistrationValidationError::InvalidEmail);
    }

    let display_name = request.display_name.trim().to_string();
    if display_name.is_empty() {
        return Err(RegistrationValidationError::MissingDisplayName);
    }

    let company_name = request.company_name.trim().to_string();
    if company_name.is_empty() {
        return Err(RegistrationValidationError::MissingCompanyName);
    }

    if request.password.chars().count() < 8 {
        return Err(RegistrationValidationError::PasswordTooShort);
    }

    let phone = request.phone.trim();
    let role_title = normalize_optional_text(request.role_title);
    let privacy_policy_version = normalize_optional_text(request.privacy_policy_version);

    Ok(NormalizedRegistration {
        email,
        display_name,
        company_name,
        phone: (!phone.is_empty()).then(|| phone.to_string()),
        role_title,
        source_route: normalize_registration_source_route(request.source_route),
        marketing_contact_consent: request.marketing_contact_consent,
        phone_contact_consent: request.phone_contact_consent,
        privacy_policy_version,
        password: request.password,
        trial_role: "search_admin",
    })
}

fn registration_lead_input(
    registration: &NormalizedRegistration,
    created_user_id: Option<Uuid>,
    trial_status: &str,
) -> RegistrationLeadInput {
    let normalized_phone = registration
        .phone
        .as_deref()
        .map(normalize_phone_digits)
        .filter(|value| !value.is_empty());
    let normalized_company_name = normalize_search_text(&registration.company_name);
    let duplicate_group_key = registration_duplicate_group_key(
        &registration.email,
        normalized_phone.as_deref(),
        &normalized_company_name,
    );

    RegistrationLeadInput {
        submitted_email: registration.email.clone(),
        normalized_email: registration.email.clone(),
        submitted_phone: registration.phone.clone(),
        normalized_phone,
        display_name: registration.display_name.clone(),
        company_name: registration.company_name.clone(),
        normalized_company_name,
        role_title: registration.role_title.clone(),
        source_route: registration.source_route.clone(),
        marketing_contact_consent: registration.marketing_contact_consent,
        phone_contact_consent: registration.phone_contact_consent,
        privacy_policy_version: registration.privacy_policy_version.clone(),
        trial_status: trial_status.trim().to_string(),
        created_user_id,
        duplicate_group_key,
    }
}

fn normalize_optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn normalize_registration_source_route(value: Option<String>) -> String {
    let Some(value) = normalize_optional_text(value) else {
        return "/signup".to_string();
    };

    if value.starts_with('/') && !value.starts_with("//") {
        value
    } else {
        "/signup".to_string()
    }
}

fn normalize_phone_digits(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_digit()).collect()
}

fn normalize_search_text(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn registration_duplicate_group_key(
    normalized_email: &str,
    normalized_phone: Option<&str>,
    normalized_company_name: &str,
) -> String {
    format!(
        "email:{normalized_email}|phone:{}|company:{normalized_company_name}",
        normalized_phone.unwrap_or("")
    )
}

fn registration_error(error: RegistrationValidationError) -> Response {
    let code = match error {
        RegistrationValidationError::MissingEmail => "missing_email",
        RegistrationValidationError::InvalidEmail => "invalid_email",
        RegistrationValidationError::MissingDisplayName => "missing_display_name",
        RegistrationValidationError::MissingCompanyName => "missing_company_name",
        RegistrationValidationError::PasswordTooShort => "password_too_short",
    };

    api_error(StatusCode::BAD_REQUEST, code)
}

fn trial_expires_at(start: chrono::DateTime<Utc>) -> chrono::DateTime<Utc> {
    start + chrono::Duration::days(7)
}

fn hash_session_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn read_session_cookie(headers: &HeaderMap) -> Option<&str> {
    let cookie = headers.get(header::COOKIE)?.to_str().ok()?;
    cookie.split(';').find_map(|part| {
        let (name, value) = part.trim().split_once('=')?;
        (name == SESSION_COOKIE).then_some(value)
    })
}

fn session_cookie(token: &str, secure: bool) -> HeaderValue {
    let secure_part = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{}",
        SESSION_TTL.as_secs(),
        secure_part
    ))
    .expect("valid session cookie")
}

fn expired_session_cookie() -> HeaderValue {
    HeaderValue::from_static("sabertms_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_token_hash_is_sha256_hex() {
        assert_eq!(hash_session_token("token").len(), 64);
        assert_eq!(hash_session_token("token"), hash_session_token("token"));
    }

    #[test]
    fn session_cookie_uses_httponly_samesite_and_path() {
        let cookie = session_cookie("abc", true);
        let value = cookie.to_str().unwrap();
        assert!(value.contains("sabertms_session=abc"));
        assert!(value.contains("HttpOnly"));
        assert!(value.contains("SameSite=Lax"));
        assert!(value.contains("Secure"));
    }

    #[test]
    fn reads_session_cookie_from_cookie_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("theme=dark; sabertms_session=abc; other=1"),
        );

        assert_eq!(read_session_cookie(&headers), Some("abc"));
    }

    #[test]
    fn api_error_messages_are_stable_and_terse() {
        assert_eq!(
            api_error_message(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
            "Service unavailable."
        );
        assert_eq!(
            api_error_message(StatusCode::FORBIDDEN, "forbidden"),
            "Not permitted."
        );
        assert_eq!(
            api_error_message(StatusCode::BAD_REQUEST, "carrier_name_required"),
            "Request could not be processed."
        );
    }

    #[test]
    fn registration_normalizes_basic_trial_identity() {
        let request = RegisterRequest {
            email: "  TRIAL@Example.COM  ".to_string(),
            display_name: "  Trial Operator  ".to_string(),
            company_name: "  Saber Test Desk  ".to_string(),
            phone: " 555-0100 ".to_string(),
            role_title: Some("Dispatcher".to_string()),
            source_route: Some("/signup".to_string()),
            marketing_contact_consent: true,
            phone_contact_consent: false,
            privacy_policy_version: Some("2026-06".to_string()),
            password: "correct-horse-battery".to_string(),
        };

        let normalized = normalize_register_request(request).unwrap();

        assert_eq!(normalized.email, "trial@example.com");
        assert_eq!(normalized.display_name, "Trial Operator");
        assert_eq!(normalized.company_name, "Saber Test Desk");
        assert_eq!(normalized.phone.as_deref(), Some("555-0100"));
        assert_eq!(normalized.role_title.as_deref(), Some("Dispatcher"));
        assert_eq!(normalized.source_route, "/signup");
        assert!(normalized.marketing_contact_consent);
        assert!(!normalized.phone_contact_consent);
        assert_eq!(
            normalized.privacy_policy_version.as_deref(),
            Some("2026-06")
        );
        assert_eq!(normalized.trial_role, "search_admin");
    }

    #[test]
    fn registration_rejects_short_passwords() {
        let request = RegisterRequest {
            email: "trial@example.com".to_string(),
            display_name: "Trial Operator".to_string(),
            company_name: "Saber Test Desk".to_string(),
            phone: String::new(),
            role_title: None,
            source_route: None,
            marketing_contact_consent: false,
            phone_contact_consent: false,
            privacy_policy_version: None,
            password: "short".to_string(),
        };

        assert_eq!(
            normalize_register_request(request).unwrap_err(),
            RegistrationValidationError::PasswordTooShort
        );
    }

    #[test]
    fn trial_window_is_seven_days() {
        let start = Utc::now();
        let expires_at = trial_expires_at(start);

        assert_eq!(expires_at - start, chrono::Duration::days(7));
    }

    #[test]
    fn registration_lead_capture_normalizes_search_values_and_consent() {
        let normalized = normalize_register_request(RegisterRequest {
            email: " Lead@Example.COM ".to_string(),
            display_name: " Lead User ".to_string(),
            company_name: " XYZ Xpress LTD ".to_string(),
            phone: " (555) 010-7788 ".to_string(),
            role_title: Some(" Operations Manager ".to_string()),
            source_route: Some(" /signup?utm=site ".to_string()),
            marketing_contact_consent: true,
            phone_contact_consent: true,
            privacy_policy_version: Some(" privacy-v3 ".to_string()),
            password: "correct-horse-battery".to_string(),
        })
        .unwrap();

        let lead = registration_lead_input(&normalized, Some(Uuid::nil()), "trial_created");

        assert_eq!(lead.submitted_email, "lead@example.com");
        assert_eq!(lead.normalized_email, "lead@example.com");
        assert_eq!(lead.submitted_phone.as_deref(), Some("(555) 010-7788"));
        assert_eq!(lead.normalized_phone.as_deref(), Some("5550107788"));
        assert_eq!(lead.normalized_company_name, "xyz xpress ltd");
        assert_eq!(lead.role_title.as_deref(), Some("Operations Manager"));
        assert_eq!(lead.source_route, "/signup?utm=site");
        assert!(lead.marketing_contact_consent);
        assert!(lead.phone_contact_consent);
        assert_eq!(lead.privacy_policy_version.as_deref(), Some("privacy-v3"));
        assert_eq!(lead.trial_status, "trial_created");
        assert_eq!(lead.created_user_id, Some(Uuid::nil()));
    }

    #[test]
    fn registration_lead_duplicate_history_uses_link_key_without_uniqueness() {
        let normalized = normalize_register_request(RegisterRequest {
            email: " Lead@Example.COM ".to_string(),
            display_name: " Lead User ".to_string(),
            company_name: " XYZ Xpress LTD ".to_string(),
            phone: "555.010.7788".to_string(),
            role_title: None,
            source_route: None,
            marketing_contact_consent: false,
            phone_contact_consent: false,
            privacy_policy_version: None,
            password: "correct-horse-battery".to_string(),
        })
        .unwrap();

        let first = registration_lead_input(&normalized, Some(Uuid::nil()), "trial_created");
        let duplicate =
            registration_lead_input(&normalized, Some(Uuid::nil()), "duplicate_account");

        assert_eq!(first.duplicate_group_key, duplicate.duplicate_group_key);
        assert_eq!(duplicate.trial_status, "duplicate_account");
        assert!(
            !TRIAL_LEAD_INSERT_SQL
                .to_ascii_lowercase()
                .contains("on conflict"),
            "lead history must append instead of overwriting duplicate attempts"
        );
    }

    #[test]
    fn session_user_serializes_company_name() {
        let user = AuthUser {
            id: Uuid::nil(),
            email: "ops@example.com".to_string(),
            display_name: "Operator".to_string(),
            company_name: Some("Saber Logistics".to_string()),
            permissions: vec!["search.read".to_string()],
        };

        let json = serde_json::to_value(user).unwrap();

        assert_eq!(json["company_name"], "Saber Logistics");
    }

    #[test]
    fn trial_lead_migration_is_admin_owned_company_safe_and_idempotent() {
        let migration =
            include_str!("../../migrations/0281_saber_admin_trial_leads.sql").to_ascii_lowercase();

        for required in [
            "create table if not exists saber_admin_trial_leads",
            "submitted_email text not null",
            "normalized_email text not null",
            "normalized_phone text",
            "normalized_company_name text not null",
            "role_title text",
            "source_route text not null",
            "marketing_contact_consent boolean not null default false",
            "phone_contact_consent boolean not null default false",
            "privacy_policy_version text",
            "created_user_id uuid references users(id) on delete set null",
            "duplicate_group_key text not null",
            "trial_status text not null",
            "saber_admin_trial_leads_normalized_email_idx",
            "saber_admin_trial_leads_normalized_phone_idx",
            "saber_admin_trial_leads_company_status_idx",
            "rollback:",
        ] {
            assert!(migration.contains(required), "missing {required}");
        }

        assert!(
            !migration.contains("unique (normalized_email"),
            "lead history cannot enforce unique normalized email"
        );
    }

    #[test]
    fn registration_lead_insert_sql_persists_required_capture_fields() {
        let sql = TRIAL_LEAD_INSERT_SQL.to_ascii_lowercase();

        for required in [
            "insert into saber_admin_trial_leads",
            "submitted_email",
            "normalized_email",
            "submitted_phone",
            "normalized_phone",
            "display_name",
            "company_name",
            "normalized_company_name",
            "role_title",
            "source_route",
            "marketing_contact_consent",
            "phone_contact_consent",
            "privacy_policy_version",
            "trial_status",
            "created_user_id",
            "duplicate_group_key",
        ] {
            assert!(sql.contains(required), "missing {required}");
        }
    }
}
