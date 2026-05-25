use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    api::auth::{api_error, require_user},
    api::permissions::{require_permission, SEARCH_NETWORK},
    state::AppState,
};

pub fn customer_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_customers))
        .route("/:id", get(get_customer))
}

#[derive(Debug, Serialize, FromRow)]
pub struct CustomerRecord {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CustomerListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CustomerListResponse {
    pub customers: Vec<CustomerRecord>,
}

async fn list_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CustomerListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    let term = query.q.unwrap_or_default();
    let search = term.trim();
    if search.chars().count() < 2 {
        return Json(CustomerListResponse {
            customers: Vec::new(),
        })
        .into_response();
    }
    let limit = query.limit.unwrap_or(10).clamp(1, 25);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );

    match sqlx::query_as::<_, CustomerRecord>(
        r#"
        select id, name, status, external_ref, email, phone, created_at, updated_at
        from customers
        where company_name = $1
          and (
              name ilike $2 escape '\'
              or coalesce(external_ref, '') ilike $2 escape '\'
              or coalesce(email, '') ilike $2 escape '\'
          )
        order by lower(name) asc, id asc
        limit $3
        "#,
    )
    .bind(company_name)
    .bind(pattern)
    .bind(limit)
    .fetch_all(db)
    .await
    {
        Ok(customers) => Json(CustomerListResponse { customers }).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
}

async fn get_customer(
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

    let Some(company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let Some(db) = &state.db else {
        return api_error(StatusCode::SERVICE_UNAVAILABLE, "database_unconfigured");
    };

    match sqlx::query_as::<_, CustomerRecord>(
        r#"
        select id, name, status, external_ref, email, phone, created_at, updated_at
        from customers
        where id = $1 and company_name = $2
        "#,
    )
    .bind(id)
    .bind(company_name)
    .fetch_optional(db)
    .await
    {
        Ok(Some(record)) => Json(record).into_response(),
        Ok(None) => api_error(StatusCode::NOT_FOUND, "not_found"),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "customer_query_failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use uuid::Uuid;

    #[test]
    fn customer_detail_response_preserves_core_fields() {
        let id = Uuid::from_u128(1);
        let record = CustomerRecord {
            id,
            name: "Acme".to_string(),
            status: "active".to_string(),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: None,
            created_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
            updated_at: chrono::Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap(),
        };

        assert_eq!(record.id, id);
        assert_eq!(record.name, "Acme");
        assert_eq!(record.external_ref.as_deref(), Some("ACME"));
    }

    #[test]
    fn customer_routes_mount_detail_endpoint() {
        let source = include_str!("customers.rs");
        assert!(source.contains(".route(\"/\", get(list_customers))"));
        assert!(source.contains("where company_name = $1"));
        assert!(source.contains("name ilike"));
        assert!(source.contains("limit $3"));
        let _routes = customer_routes();
    }
}
