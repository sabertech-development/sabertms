use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user, AuthUser},
    api::permissions::{
        has_permission, require_permission, SEARCH_ACCOUNTING, SEARCH_DOCUMENTS, SEARCH_LOADS,
        SEARCH_READ,
    },
    state::AppState,
};

pub fn task_routes() -> Router<AppState> {
    Router::new().route("/:id", get(get_task))
}

#[derive(Debug, Serialize, FromRow)]
pub struct TaskRecord {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub title: String,
    pub status: String,
    pub task_type: String,
    pub assigned_user_id: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn get_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_READ) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, TaskRecord>(
        r#"
        select id, entity_type, entity_id, title, status, task_type, assigned_user_id, due_at, created_at, updated_at
        from tasks
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => {
            if !task_record_type_is_permitted(&record.task_type, &user) {
                return api_error(StatusCode::FORBIDDEN, "task_type_forbidden");
            }
            Json(record).into_response()
        }
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
    }
}

fn task_record_type_is_permitted(task_type: &str, user: &AuthUser) -> bool {
    if has_permission(user, "search.admin") {
        return true;
    }

    match task_record_type_token(task_type).unwrap_or("load_follow_up") {
        "document_request" => has_permission(user, SEARCH_DOCUMENTS),
        "billing_review" | "claim_osd_follow_up" => has_permission(user, SEARCH_ACCOUNTING),
        "stloads_sync_issue" | "exception_resolution" | "rate_confirmation" => {
            has_permission(user, SEARCH_LOADS)
        }
        "internal_admin" => false,
        _ => has_permission(user, SEARCH_READ),
    }
}

fn task_record_type_token(value: &str) -> Option<&'static str> {
    let token = value
        .trim()
        .to_ascii_lowercase()
        .replace("st loads", "stloads")
        .replace("os&d", "osd")
        .replace("o s d", "osd")
        .replace(|ch: char| !ch.is_ascii_alphanumeric(), "_")
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");

    match token.as_str() {
        "load" | "load_followup" | "load_follow_up" | "follow_up" => Some("load_follow_up"),
        "carrier" | "carrier_call" | "call_carrier" => Some("carrier_call"),
        "customer" | "customer_update" | "customer_follow_up" => Some("customer_update"),
        "tracking" | "tracking_check" | "check_call" | "carrier_check_call" => {
            Some("tracking_check")
        }
        "document" | "document_request" | "documents" | "doc_request" => Some("document_request"),
        "billing" | "billing_review" | "accounting" | "invoice" => Some("billing_review"),
        "rate_confirmation" | "rate_confirm" | "ratecon" => Some("rate_confirmation"),
        "stloads" | "stloads_issue" | "stloads_sync" | "stloads_sync_issue" => {
            Some("stloads_sync_issue")
        }
        "exception" | "exception_resolution" | "resolve_exception" => Some("exception_resolution"),
        "claim" | "osd" | "claim_osd" | "claim_osd_follow_up" | "osd_follow_up" => {
            Some("claim_osd_follow_up")
        }
        "internal" | "internal_admin" | "admin" => Some("internal_admin"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn task_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(10);
        let record = TaskRecord {
            id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(1)),
            title: "Call carrier".to_string(),
            status: "open".to_string(),
            task_type: "carrier_call".to_string(),
            assigned_user_id: None,
            due_at: None,
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.title, "Call carrier");
        assert_eq!(record.status, "open");
    }

    #[test]
    fn task_detail_type_permissions_gate_restricted_task_types() {
        let operator = user(vec!["search.read"]);
        let documents = user(vec!["search.documents"]);
        let accounting = user(vec!["search.accounting"]);
        let loads = user(vec!["search.loads"]);
        let admin = user(vec!["search.admin"]);

        assert!(task_record_type_is_permitted("carrier_call", &operator));
        assert!(!task_record_type_is_permitted(
            "document_request",
            &operator
        ));
        assert!(task_record_type_is_permitted(
            "document_request",
            &documents
        ));
        assert!(task_record_type_is_permitted("billing_review", &accounting));
        assert!(task_record_type_is_permitted("stloads_sync_issue", &loads));
        assert!(!task_record_type_is_permitted("internal_admin", &loads));
        assert!(task_record_type_is_permitted("internal_admin", &admin));
    }

    #[test]
    fn task_routes_mount_detail_endpoint() {
        let _routes = task_routes();
    }

    fn user(permissions: Vec<&str>) -> crate::api::auth::AuthUser {
        crate::api::auth::AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.example".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: permissions.into_iter().map(str::to_string).collect(),
        }
    }
}
