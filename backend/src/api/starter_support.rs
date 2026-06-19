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

const STARTER_SUPPORT_SOURCE: &str = "starter_tms";
const STARTER_SUPPORT_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_SUPPORT_API_ROUTE: &str = "GET /api/starter-tms/support";
const STARTER_SUPPORT_STORAGE_STATE: &str = "contact_instructions_only";
const STARTER_SUPPORT_VALIDATION_STATE: &str = "local_contact_instructions";
const STARTER_SUPPORT_RATE_LIMIT_STATE: &str = "not_applicable";
const STARTER_SUPPORT_AUDIT_EVIDENCE: &str = "session_company_scoped_support_instructions";
const STARTER_SUPPORT_PRODUCTION_EMAIL: &str = "development@sabertechlogistics.com";

pub fn starter_support_routes() -> Router<AppState> {
    Router::new().route("/support", get(get_starter_support))
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSupportResponse {
    source: &'static str,
    customer_route: &'static str,
    contact: StarterSupportContact,
    categories: Vec<StarterSupportCategory>,
    load_reference: StarterSupportLoadReference,
    storage_state: &'static str,
    message_create_enabled: bool,
    validation_state: &'static str,
    rate_limit_state: &'static str,
    next_step: &'static str,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSupportContact {
    label: &'static str,
    email: &'static str,
    contact_method: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSupportCategory {
    key: &'static str,
    label: &'static str,
    load_reference_recommended: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterSupportLoadReference {
    label: &'static str,
    hint: &'static str,
    required: bool,
}

async fn get_starter_support(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    match starter_support_response_for_user(&user) {
        Ok(response) => Json(response).into_response(),
        Err(code) => api_error(StatusCode::FORBIDDEN, code),
    }
}

fn starter_support_response_for_user(
    user: &AuthUser,
) -> Result<StarterSupportResponse, &'static str> {
    let Some(_) = starter_company_scope(user) else {
        return Err("starter_tms_company_scope_required");
    };

    Ok(StarterSupportResponse {
        source: STARTER_SUPPORT_SOURCE,
        customer_route: STARTER_SUPPORT_CUSTOMER_ROUTE,
        contact: StarterSupportContact {
            label: "Saber Launch support",
            email: STARTER_SUPPORT_PRODUCTION_EMAIL,
            contact_method: "email",
        },
        categories: starter_support_categories(),
        load_reference: StarterSupportLoadReference {
            label: "Load reference",
            hint: "Load number, customer reference, or draft reference",
            required: false,
        },
        storage_state: STARTER_SUPPORT_STORAGE_STATE,
        message_create_enabled: false,
        validation_state: STARTER_SUPPORT_VALIDATION_STATE,
        rate_limit_state: STARTER_SUPPORT_RATE_LIMIT_STATE,
        next_step: "Email support with the selected category and load reference.",
        audit_evidence: STARTER_SUPPORT_AUDIT_EVIDENCE,
    })
}

fn starter_support_categories() -> Vec<StarterSupportCategory> {
    vec![
        StarterSupportCategory {
            key: "load_question",
            label: "Load question",
            load_reference_recommended: true,
        },
        StarterSupportCategory {
            key: "mileage_help",
            label: "Mileage help",
            load_reference_recommended: true,
        },
        StarterSupportCategory {
            key: "billing_contact",
            label: "Billing contact",
            load_reference_recommended: false,
        },
        StarterSupportCategory {
            key: "account_access",
            label: "Account access",
            load_reference_recommended: false,
        },
        StarterSupportCategory {
            key: "other",
            label: "Other",
            load_reference_recommended: false,
        },
    ]
}

fn starter_company_scope(user: &AuthUser) -> Option<String> {
    user.company_name
        .as_deref()
        .map(str::trim)
        .filter(|company_name| !company_name.is_empty())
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
            id: Uuid::from_u128(77),
            email: "operator@saber.example".to_string(),
            display_name: "Operator One".to_string(),
            company_name: company_name.map(str::to_string),
            permissions: vec!["sabertech.admin.access".to_string()],
        }
    }

    #[test]
    fn starter_support_instructions_are_customer_safe_and_logged() {
        let routes = include_str!("../../../apiroutes.md");
        let response = starter_support_response_for_user(&starter_user(Some("Saber Logistics")))
            .expect("support response");
        let payload = serde_json::to_string(&response).expect("support json");

        assert_eq!(STARTER_SUPPORT_CUSTOMER_ROUTE, "/tms");
        assert_eq!(STARTER_SUPPORT_API_ROUTE, "GET /api/starter-tms/support");
        assert_eq!(response.contact.email, "development@sabertechlogistics.com");
        assert_eq!(response.storage_state, "contact_instructions_only");
        assert!(!response.message_create_enabled);
        assert_eq!(response.validation_state, "local_contact_instructions");
        assert_eq!(response.rate_limit_state, "not_applicable");
        assert_eq!(
            response.audit_evidence,
            "session_company_scoped_support_instructions"
        );
        assert!(response.categories.iter().any(|category| {
            category.key == "load_question" && category.load_reference_recommended
        }));
        assert!(routes.contains("Starter TMS Batch 13 route contract"));
        assert!(routes.contains("GET /api/starter-tms/support"));

        for forbidden in [
            "ticket",
            "queue",
            "private_note",
            "provider_payload",
            "diagnostic",
            "Feature Library",
            "permission",
            "sabertech.admin.access",
            "/api/admin",
            "/api/starter-tms/support/messages",
            "raw_payload",
            "company_name",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter support response leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_support_rejects_missing_company_scope() {
        assert_eq!(
            starter_support_response_for_user(&starter_user(None)).unwrap_err(),
            "starter_tms_company_scope_required"
        );
        assert_eq!(
            starter_support_response_for_user(&starter_user(Some("  "))).unwrap_err(),
            "starter_tms_company_scope_required"
        );
    }

    #[test]
    fn starter_support_has_no_storage_or_mutation_routes() {
        let source = include_str!("starter_support.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        assert!(production_source.contains("require_user"));
        for forbidden in [
            ".post(",
            ".patch(",
            ".put(",
            ".delete(",
            "/support/messages",
            "/support/tickets",
            "starter_tms_support_messages",
            "starter_tms_support_tickets",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "Starter support exposed storage or mutation surface {forbidden}"
            );
        }
    }

    #[tokio::test]
    async fn starter_support_route_requires_authenticated_session() {
        let app = starter_support_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/support")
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
