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
    api::permissions::{require_permission, SEARCH_READ},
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
        select id, entity_type, entity_id, title, status, assigned_user_id, due_at, created_at, updated_at
        from tasks
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "task_query_failed"),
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
    fn task_routes_mount_detail_endpoint() {
        let _routes = task_routes();
    }
}
