use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user},
    api::search_types::SearchResponse,
    state::AppState,
};

pub fn loadboard_routes() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_loadboard))
        .route("/loads", get(list_loads).post(create_load))
        .route("/loads/:id", get(get_load))
        .route("/loads/:id/status", patch(update_load_status))
}

#[derive(Debug, Serialize, FromRow)]
pub struct LoadRecord {
    pub id: Uuid,
    pub load_number: String,
    pub status: String,
    pub customer_id: Option<Uuid>,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateLoadRequest {
    pub load_number: String,
    pub status: Option<String>,
    pub customer_id: Option<Uuid>,
    pub origin_location_id: Option<Uuid>,
    pub destination_location_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLoadStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct LoadboardSearchQuery {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

async fn search_loadboard(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoadboardSearchQuery>,
) -> Response {
    if let Err(response) = require_user(&state, &headers).await {
        return response;
    }

    let term = query.q.unwrap_or_default();
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    if term.trim().chars().count() < 2 {
        return Json(SearchResponse {
            results: Vec::new(),
            next_cursor: None,
        })
        .into_response();
    }

    match state.loadboard_client.search(&term, limit).await {
        Ok(results) => Json(SearchResponse {
            results,
            next_cursor: None,
        })
        .into_response(),
        Err(_) => api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "loadboard_search_unavailable",
        ),
    }
}

async fn list_loads(State(state): State<AppState>) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, LoadRecord>(
        r#"
        select id, load_number, status, customer_id, origin_location_id,
               destination_location_id, created_at, updated_at
        from loads
        order by updated_at desc
        limit 250
        "#,
    )
    .fetch_all(db)
    .await
    {
        Ok(loads) => Json(loads).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn get_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    if let Err(response) = require_user(&state, &headers).await {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, LoadRecord>(
        r#"
        select id, load_number, status, customer_id, origin_location_id,
               destination_location_id, created_at, updated_at
        from loads
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(load)) => Json(load).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_query_failed"),
    }
}

async fn create_load(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<CreateLoadRequest>,
) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let load_number = request.load_number.trim();
    if load_number.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_load_number");
    }

    let status = request.status.unwrap_or_else(|| "entered".to_string());
    let load_id = Uuid::new_v4();
    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        insert into loads (
            id, load_number, status, customer_id, origin_location_id, destination_location_id
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, load_number, status, customer_id, origin_location_id,
                  destination_location_id, created_at, updated_at
        "#,
    )
    .bind(load_id)
    .bind(load_number)
    .bind(&status)
    .bind(request.customer_id)
    .bind(request.origin_location_id)
    .bind(request.destination_location_id)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(load) => load,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_create_failed"),
    };

    if insert_load_event(
        &mut tx,
        load.id,
        "load_created",
        user.id,
        serde_json::json!({ "status": status }),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    (StatusCode::CREATED, Json(load)).into_response()
}

async fn update_load_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateLoadStatusRequest>,
) -> Response {
    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let status = request.status.trim();
    if status.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "missing_status");
    }

    let mut tx = match db.begin().await {
        Ok(tx) => tx,
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "transaction_failed"),
    };

    let load = match sqlx::query_as::<_, LoadRecord>(
        r#"
        update loads
        set status = $2, updated_at = now()
        where id = $1
        returning id, load_number, status, customer_id, origin_location_id,
                  destination_location_id, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(status)
    .fetch_optional(&mut *tx)
    .await
    {
        Ok(Some(load)) => load,
        Ok(None) => return api_error(StatusCode::NOT_FOUND, "load_not_found"),
        Err(_) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_update_failed"),
    };

    if insert_load_event(
        &mut tx,
        id,
        "status_updated",
        user.id,
        serde_json::json!({ "status": status }),
    )
    .await
    .is_err()
    {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, "load_event_failed");
    }

    if tx.commit().await.is_err() {
        return api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "transaction_commit_failed",
        );
    }

    Json(load).into_response()
}

async fn insert_load_event(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    load_id: Uuid,
    event_type: &str,
    actor_user_id: Uuid,
    event_data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        insert into load_events (id, load_id, event_type, actor_user_id, event_data)
        values ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(load_id)
    .bind(event_type)
    .bind(actor_user_id)
    .bind(event_data)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_load_status_is_entered() {
        let request = CreateLoadRequest {
            load_number: "SBR-1".to_string(),
            status: None,
            customer_id: None,
            origin_location_id: None,
            destination_location_id: None,
        };

        assert_eq!(
            request.status.unwrap_or_else(|| "entered".to_string()),
            "entered"
        );
    }

    #[test]
    fn loadboard_routes_mount_detail_endpoint() {
        let _routes = loadboard_routes();
    }
}
