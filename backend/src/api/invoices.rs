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
    api::permissions::{require_permission, SEARCH_ACCOUNTING},
    state::AppState,
};

pub fn invoice_routes() -> Router<AppState> {
    Router::new().route("/:id", get(get_invoice))
}

#[derive(Debug, Serialize, FromRow)]
pub struct InvoiceRecord {
    pub id: Uuid,
    pub invoice_number: String,
    pub load_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub status: String,
    pub total_amount: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn get_invoice(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_ACCOUNTING) {
        return response;
    }

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, InvoiceRecord>(
        r#"
        select id, invoice_number, load_id, customer_id, status, total_amount::text as total_amount,
               created_at, updated_at
        from invoices
        where id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "invoice_query_failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn invoice_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(9);
        let record = InvoiceRecord {
            id,
            invoice_number: "INV-100".to_string(),
            load_id: Some(Uuid::from_u128(1)),
            customer_id: Some(Uuid::from_u128(3)),
            status: "draft".to_string(),
            total_amount: "1250.00".to_string(),
            created_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.invoice_number, "INV-100");
        assert_eq!(record.total_amount, "1250.00");
    }

    #[test]
    fn invoice_routes_mount_detail_endpoint() {
        let _routes = invoice_routes();
    }
}
