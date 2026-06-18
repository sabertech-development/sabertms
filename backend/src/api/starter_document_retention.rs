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

const STARTER_DOCUMENT_RETENTION_SOURCE: &str = "starter_tms";
const STARTER_DOCUMENT_RETENTION_CUSTOMER_ROUTE: &str = "/tms";
const STARTER_DOCUMENT_RETENTION_API_ROUTE: &str = "GET /api/starter-tms/document-retention";
const STARTER_DOCUMENT_RETENTION_DAYS: i64 = 90;
const STARTER_DOCUMENT_RETENTION_AUDIT_EVIDENCE: &str =
    "session_company_scoped_document_retention_policy";

pub fn starter_document_retention_routes() -> Router<AppState> {
    Router::new().route("/document-retention", get(get_starter_document_retention))
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentRetentionResponse {
    source: &'static str,
    customer_route: &'static str,
    mode: &'static str,
    retention: StarterDocumentRetentionPolicy,
    uploads: StarterDocumentUploadPolicy,
    cleanup: StarterDocumentCleanupPolicy,
    stable_errors: Vec<&'static str>,
    audit_evidence: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentRetentionPolicy {
    retention_days: i64,
    retention_window: &'static str,
    retention_metadata_state: &'static str,
    checklist_state: &'static str,
    scope: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentUploadPolicy {
    uploads_enabled: bool,
    upload_state: &'static str,
    file_records_created: bool,
    document_upload_required: bool,
    malware_scan_state: &'static str,
    storage_state: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct StarterDocumentCleanupPolicy {
    delete_enabled: bool,
    restore_enabled: bool,
    cleanup_job_enabled: bool,
    cleanup_state: &'static str,
    legal_hold_state: &'static str,
    cross_company_scope: &'static str,
}

async fn get_starter_document_retention(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    match starter_document_retention_response_for_user(&user) {
        Ok(response) => Json(response).into_response(),
        Err(code) => api_error(StatusCode::FORBIDDEN, code),
    }
}

fn starter_document_retention_response_for_user(
    user: &AuthUser,
) -> Result<StarterDocumentRetentionResponse, &'static str> {
    let Some(_) = starter_company_scope(user) else {
        return Err("starter_tms_company_scope_required");
    };

    Ok(StarterDocumentRetentionResponse {
        source: STARTER_DOCUMENT_RETENTION_SOURCE,
        customer_route: STARTER_DOCUMENT_RETENTION_CUSTOMER_ROUTE,
        mode: "checklist_only",
        retention: StarterDocumentRetentionPolicy {
            retention_days: STARTER_DOCUMENT_RETENTION_DAYS,
            retention_window: "90 days",
            retention_metadata_state: "plan_policy_only",
            checklist_state: "browser_local_until_load_created",
            scope: "session_company_only",
        },
        uploads: StarterDocumentUploadPolicy {
            uploads_enabled: false,
            upload_state: "not_enabled",
            file_records_created: false,
            document_upload_required: false,
            malware_scan_state: "not_applicable_no_uploads",
            storage_state: "no_stored_starter_files",
        },
        cleanup: StarterDocumentCleanupPolicy {
            delete_enabled: false,
            restore_enabled: false,
            cleanup_job_enabled: false,
            cleanup_state: "not_applicable_no_stored_files",
            legal_hold_state: "not_applicable_no_stored_files",
            cross_company_scope: "session_company_only",
        },
        stable_errors: vec![
            "authentication_required",
            "starter_tms_company_scope_required",
        ],
        audit_evidence: STARTER_DOCUMENT_RETENTION_AUDIT_EVIDENCE,
    })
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
            id: Uuid::from_u128(88),
            email: "operator@saber.example".to_string(),
            display_name: "Operator One".to_string(),
            company_name: company_name.map(str::to_string),
            permissions: Vec::new(),
        }
    }

    #[test]
    fn starter_document_retention_policy_is_checklist_only_customer_safe_and_logged() {
        let routes = include_str!("../../../apiroutes.md");
        let response =
            starter_document_retention_response_for_user(&starter_user(Some("Saber Logistics")))
                .expect("retention response");
        let payload = serde_json::to_string(&response).expect("retention json");

        assert_eq!(
            STARTER_DOCUMENT_RETENTION_API_ROUTE,
            "GET /api/starter-tms/document-retention"
        );
        assert_eq!(response.source, "starter_tms");
        assert_eq!(response.customer_route, "/tms");
        assert_eq!(response.mode, "checklist_only");
        assert_eq!(response.retention.retention_days, 90);
        assert_eq!(response.retention.retention_window, "90 days");
        assert_eq!(response.retention.scope, "session_company_only");
        assert!(!response.uploads.uploads_enabled);
        assert!(!response.uploads.file_records_created);
        assert_eq!(response.uploads.storage_state, "no_stored_starter_files");
        assert_eq!(
            response.uploads.malware_scan_state,
            "not_applicable_no_uploads"
        );
        assert!(!response.cleanup.delete_enabled);
        assert!(!response.cleanup.restore_enabled);
        assert!(!response.cleanup.cleanup_job_enabled);
        assert_eq!(
            response.cleanup.legal_hold_state,
            "not_applicable_no_stored_files"
        );
        assert!(response
            .stable_errors
            .contains(&"starter_tms_company_scope_required"));
        assert_eq!(
            response.audit_evidence,
            "session_company_scoped_document_retention_policy"
        );
        assert!(routes.contains("Starter TMS Batch 16 route contract"));
        assert!(routes.contains("GET /api/starter-tms/document-retention"));

        for forbidden in [
            "storage_key",
            "bucket",
            "signed_url",
            "provider_payload",
            "malware_scan_payload",
            "virus_provider",
            "legal_hold_reason",
            "company_name",
            "permission",
            "sabertech.admin.access",
            "/api/documents",
        ] {
            assert!(
                !payload.contains(forbidden),
                "Starter document retention response leaked {forbidden}: {payload}"
            );
        }
    }

    #[test]
    fn starter_document_retention_rejects_missing_company_scope() {
        assert_eq!(
            starter_document_retention_response_for_user(&starter_user(None)).unwrap_err(),
            "starter_tms_company_scope_required"
        );
        assert_eq!(
            starter_document_retention_response_for_user(&starter_user(Some("  "))).unwrap_err(),
            "starter_tms_company_scope_required"
        );
    }

    #[test]
    fn starter_document_retention_has_no_upload_delete_or_cleanup_mutations() {
        let source = include_str!("starter_document_retention.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);

        assert!(production_source.contains("require_user"));
        for forbidden in [
            ".post(",
            ".patch(",
            ".put(",
            ".delete(",
            "/document-retention/cleanup",
            "/document-retention/delete",
            "/documents",
            "storage_key",
            "provider_payload",
            "malware_scan_payload",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "Starter document retention exposed storage or mutation surface {forbidden}"
            );
        }
    }

    #[tokio::test]
    async fn starter_document_retention_route_requires_authenticated_session() {
        let app = starter_document_retention_routes().with_state(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/document-retention")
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
