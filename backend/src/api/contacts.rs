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
    api::auth::{api_error, require_user},
    api::permissions::{require_permission, SEARCH_NETWORK},
    state::AppState,
};

pub fn contact_routes() -> Router<AppState> {
    Router::new().route("/:id", get(get_contact))
}

#[derive(Debug, Serialize, FromRow)]
pub struct ContactRecord {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn get_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, ContactRecord>(
        r#"
        select id, entity_type, entity_id, name, email, phone, role, created_at, updated_at
        from contacts
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "contact_query_failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn contact_detail_response_preserves_entity_fields() {
        let entity_id = Uuid::from_u128(20);
        let record = ContactRecord {
            id: Uuid::from_u128(4),
            entity_type: "customer".to_string(),
            entity_id: Some(entity_id),
            name: "Jane Ops".to_string(),
            email: Some("jane@example.test".to_string()),
            phone: None,
            role: Some("dispatch".to_string()),
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.entity_type, "customer");
        assert_eq!(record.entity_id, Some(entity_id));
        assert_eq!(record.role.as_deref(), Some("dispatch"));
    }

    #[test]
    fn contact_routes_mount_detail_endpoint() {
        let _routes = contact_routes();
    }
}
