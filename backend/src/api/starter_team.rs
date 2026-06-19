use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    state::AppState,
};

const STARTER_TEAM_SOURCE: &str = "starter_tms";
const STARTER_TEAM_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_TEAM_API_ROUTE: &str = "GET /api/starter-tms/team";
const STARTER_TEAM_MODEL: &str = "single_user";
const STARTER_TEAM_INVITE_STATE: &str = "not_available";
const STARTER_TEAM_AUDIT_EVIDENCE: &str = "session_company_scoped_single_user_access";

pub fn starter_team_routes() -> Router<AppState> {
    Router::new().route("/team", get(get_starter_team))
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTeamResponse {
    source: &'static str,
    customer_route: &'static str,
    model: &'static str,
    seat_limit: u8,
    active_user_count: u8,
    invite_enabled: bool,
    invite_state: &'static str,
    user: StarterTeamUser,
    pending_invites: Vec<StarterTeamInvite>,
    disabled_users: Vec<StarterTeamDisabledUser>,
    audit_evidence: &'static str,
    support_next_step: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTeamUser {
    display_name: String,
    email: String,
    status: &'static str,
    role_label: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTeamInvite {
    email: String,
    status: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterTeamDisabledUser {
    display_name: String,
    email: String,
    status: &'static str,
}

async fn get_starter_team(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    match starter_team_response_for_user(&user) {
        Ok(response) => Json(response).into_response(),
        Err(code) => api_error(StatusCode::FORBIDDEN, code),
    }
}

fn starter_team_response_for_user(user: &AuthUser) -> Result<StarterTeamResponse, &'static str> {
    let Some(_) = starter_company_scope(user) else {
        return Err("starter_tms_company_scope_required");
    };
    let email = user.email.trim().to_string();
    let display_name = clean_optional_text(Some(&user.display_name)).unwrap_or_else(|| {
        clean_optional_text(Some(&email)).unwrap_or_else(|| "Starter user".to_string())
    });

    Ok(StarterTeamResponse {
        source: STARTER_TEAM_SOURCE,
        customer_route: STARTER_TEAM_CUSTOMER_ROUTE,
        model: STARTER_TEAM_MODEL,
        seat_limit: 1,
        active_user_count: 1,
        invite_enabled: false,
        invite_state: STARTER_TEAM_INVITE_STATE,
        user: StarterTeamUser {
            display_name,
            email,
            status: "active",
            role_label: "Account owner",
        },
        pending_invites: Vec::new(),
        disabled_users: Vec::new(),
        audit_evidence: STARTER_TEAM_AUDIT_EVIDENCE,
        support_next_step: "Use this account for Saber Launch access.",
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{
        api::auth::AuthUser, config::AppConfig, loadboard::client::LoadboardClient,
        middleware::rate_limit::RateLimiter, state::AppState,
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

    fn starter_user(company_name: Option<&str>) -> AuthUser {
        AuthUser {
            id: Uuid::from_u128(42),
            email: "operator@saber.example".to_string(),
            display_name: "Operator One".to_string(),
            company_name: company_name.map(str::to_string),
            permissions: vec![
                "sabertech.admin.access".to_string(),
                "loads.create".to_string(),
            ],
        }
    }

    #[test]
    fn starter_team_model_is_single_user_customer_safe_and_logged() {
        let routes = include_str!("../../../apiroutes.md");
        let response = starter_team_response_for_user(&starter_user(Some("Saber Logistics")))
            .expect("team response");
        let payload = serde_json::to_string(&response).expect("team json");

        assert_eq!(STARTER_TEAM_CUSTOMER_ROUTE, "/tms");
        assert_eq!(STARTER_TEAM_API_ROUTE, "GET /api/starter-tms/team");
        assert_eq!(response.model, "single_user");
        assert_eq!(response.seat_limit, 1);
        assert_eq!(response.active_user_count, 1);
        assert!(!response.invite_enabled);
        assert_eq!(response.invite_state, "not_available");
        assert_eq!(response.user.status, "active");
        assert_eq!(response.user.role_label, "Account owner");
        assert!(response.pending_invites.is_empty());
        assert!(response.disabled_users.is_empty());
        assert_eq!(
            response.audit_evidence,
            "session_company_scoped_single_user_access"
        );
        assert!(routes.contains("Starter TMS Batch 12 route contract"));
        assert!(routes.contains("GET /api/starter-tms/team"));

        for forbidden in [
            "sabertech.admin.access",
            "loads.create",
            "permission",
            "admin",
            "role_id",
            "stripe_customer_id",
            "price_",
            "Feature Library",
            "/api/starter-tms/team/invites",
            "/api/admin",
            "company_name",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter team response leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_team_rejects_missing_company_scope() {
        assert_eq!(
            starter_team_response_for_user(&starter_user(None)).unwrap_err(),
            "starter_tms_company_scope_required"
        );
        assert_eq!(
            starter_team_response_for_user(&starter_user(Some("  "))).unwrap_err(),
            "starter_tms_company_scope_required"
        );
    }

    #[test]
    fn starter_team_keeps_disabled_users_auth_denied_and_has_no_mutation_routes() {
        let auth_source = include_str!("auth.rs");
        let source = include_str!("starter_team.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        assert!(production_source.contains("require_user"));
        assert!(auth_source.contains("users.disabled = false"));
        for forbidden in [
            ".post(",
            ".patch(",
            ".put(",
            ".delete(",
            "/team/invites",
            "/team/seats",
            "/team/roles",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "Starter single-user route exposed mutation surface {forbidden}"
            );
        }
    }

    #[tokio::test]
    async fn starter_team_route_requires_authenticated_session() {
        let app = starter_team_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/team")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(body.to_vec()).expect("utf8");
        assert!(body.contains("authentication_required"));
    }
}
