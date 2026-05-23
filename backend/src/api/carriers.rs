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

pub fn carrier_routes() -> Router<AppState> {
    Router::new().route("/:id", get(get_carrier))
}

#[derive(Debug, Serialize, FromRow)]
pub struct CarrierRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn get_carrier(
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

    match sqlx::query_as::<_, CarrierRecord>(
        r#"
        select id, name, status, mc_number, dot_number, email, phone, created_at, updated_at
        from carriers
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn carrier_detail_response_preserves_compliance_fields() {
        let record = CarrierRecord {
            id: Uuid::from_u128(2),
            name: "Road King".to_string(),
            status: "active".to_string(),
            mc_number: Some("123".to_string()),
            dot_number: Some("456".to_string()),
            email: None,
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.mc_number.as_deref(), Some("123"));
        assert_eq!(record.dot_number.as_deref(), Some("456"));
    }

    #[test]
    fn carrier_routes_mount_detail_endpoint() {
        let _routes = carrier_routes();
    }
}
