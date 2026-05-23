use std::time::Duration;

use argon2::{Argon2, PasswordHash, PasswordVerifier};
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
use sqlx::FromRow;
use uuid::Uuid;

use crate::state::AppState;

const SESSION_COOKIE: &str = "sabertms_session";
const SESSION_TTL: Duration = Duration::from_secs(60 * 60 * 12);

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/session", get(session))
        .route("/login", post(login))
        .route("/logout", post(logout))
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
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
    password_hash: String,
    disabled: bool,
}

#[derive(Debug, FromRow)]
struct SessionRecord {
    id: Uuid,
    email: String,
    display_name: Option<String>,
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
        select id, email, display_name, password_hash, disabled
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
    .bind(user.id)
    .bind(session_hash)
    .bind(expires_at)
    .execute(db)
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "session_create_failed");
    }

    let auth_user = match user_with_permissions(
        user.id,
        user.email,
        user.display_name.unwrap_or_default(),
        db,
    )
    .await
    {
        Ok(user) => user,
        Err(response) => return response,
    };

    let mut response = Json(SessionResponse {
        authenticated: true,
        user: Some(auth_user),
    })
    .into_response();

    response.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie(&session_token, state.config.cookie_secure),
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
        select users.id, users.email, users.display_name,
               coalesce(array_remove(array_agg(distinct role_permissions.permission), null), array[]::text[]) as permissions
        from user_sessions
        join users on users.id = user_sessions.user_id
        left join user_roles on user_roles.user_id = users.id
        left join role_permissions on role_permissions.role_id = user_roles.role_id
        where user_sessions.token_hash = $1
          and user_sessions.revoked_at is null
          and user_sessions.expires_at > now()
          and users.disabled = false
        group by users.id, users.email, users.display_name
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
            permissions,
        }),
        Err(_) => Err(api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "permission_query_failed",
        )),
    }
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
    (status, Json(serde_json::json!({ "error": code }))).into_response()
}

fn verify_password(password: &str, password_hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(password_hash) else {
        return false;
    };

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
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
}
