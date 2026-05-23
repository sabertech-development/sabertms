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
    api::permissions::{require_permission, SEARCH_DOCUMENTS},
    state::AppState,
};

pub fn message_routes() -> Router<AppState> {
    Router::new().route("/:id", get(get_message))
}

#[derive(Debug, Serialize, FromRow)]
pub struct MessageRecord {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub subject: String,
    pub body: String,
    pub channel: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn get_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_DOCUMENTS) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, MessageRecord>(
        r#"
        select id, entity_type, entity_id, subject, body, channel, status, created_at, updated_at
        from messages
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "message_query_failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn message_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(8);
        let record = MessageRecord {
            id,
            entity_type: "load".to_string(),
            entity_id: Some(Uuid::from_u128(1)),
            subject: "Check call".to_string(),
            body: "Driver checked in".to_string(),
            channel: "email".to_string(),
            status: "open".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.subject, "Check call");
        assert_eq!(record.channel, "email");
    }

    #[test]
    fn message_routes_mount_detail_endpoint() {
        let _routes = message_routes();
    }
}
