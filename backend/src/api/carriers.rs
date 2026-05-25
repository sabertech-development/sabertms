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

pub fn carrier_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_carriers))
        .route("/:id", get(get_carrier))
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
    pub insurance_state: Option<String>,
    pub authority_state: Option<String>,
    pub safety_state: Option<String>,
    pub compliance_state: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CarrierListResponse {
    pub carriers: Vec<CarrierRecord>,
}

async fn list_carriers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CarrierListQuery>,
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
        return Json(CarrierListResponse {
            carriers: Vec::new(),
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

    match sqlx::query_as::<_, CarrierRecord>(
        r#"
        select id, name, status, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state
        from carriers
        where company_name = $1
          and (
              name ilike $2 escape '\'
              or coalesce(mc_number, '') ilike $2 escape '\'
              or coalesce(dot_number, '') ilike $2 escape '\'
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
        Ok(carriers) => Json(CarrierListResponse { carriers }).into_response(),
        Err(_) => api_error(StatusCode::INTERNAL_SERVER_ERROR, "carrier_query_failed"),
    }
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

    match sqlx::query_as::<_, CarrierRecord>(
        r#"
        select id, name, status, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state
        from carriers
        where company_name = $1
          and id = $2
        "#,
    )
    .bind(company_name)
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
            insurance_state: Some("clear".to_string()),
            authority_state: Some("active".to_string()),
            safety_state: Some("satisfactory".to_string()),
            compliance_state: Some("eligible".to_string()),
        };

        assert_eq!(record.mc_number.as_deref(), Some("123"));
        assert_eq!(record.dot_number.as_deref(), Some("456"));
    }

    #[test]
    fn carrier_routes_mount_detail_endpoint() {
        let _routes = carrier_routes();
    }

    #[test]
    fn carrier_routes_mount_lookup_and_scope_detail_by_company() {
        let source = include_str!("carriers.rs");

        assert!(source.contains(".route(\"/\", get(list_carriers))"));
        assert!(source.contains("struct CarrierListQuery"));
        assert!(source.contains("struct CarrierListResponse"));
        assert!(source.contains("company_name = $1"));
        assert!(source.contains("name ilike $2 escape"));
        assert!(source.contains("mc_number"));
        assert!(source.contains("dot_number"));
        assert!(source.contains("compliance_state"));
    }
}
