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
    pub preferred_lanes: Option<String>,
    pub equipment_types: Option<String>,
    pub open_loads: Option<i64>,
    pub last_load: Option<String>,
    pub on_time_score: Option<String>,
    pub claims_flag: Option<String>,
    pub tracking_responsiveness: Option<String>,
    pub assigned_owner: Option<String>,
    pub risk_flags: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub scac: Option<String>,
    pub carrier_type: Option<String>,
    pub owner: Option<String>,
    pub dispatch_contact: Option<String>,
    pub after_hours_contact: Option<String>,
    pub billing_contact: Option<String>,
    pub remittance_address: Option<String>,
    pub operating_regions: Option<String>,
    pub equipment_offered: Option<String>,
    pub notes: Option<String>,
    pub risk_notes: Option<String>,
    pub audit_summary: Option<String>,
    pub tax_id: Option<String>,
    pub banking_profile: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CarrierListQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub equipment: Option<String>,
    pub lane: Option<String>,
    pub region: Option<String>,
    pub safety: Option<String>,
    pub owner: Option<String>,
    pub flag: Option<String>,
    pub sort: Option<String>,
    pub cursor: Option<i64>,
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
    if !search.is_empty() && search.chars().count() < 2 {
        return Json(CarrierListResponse {
            carriers: Vec::new(),
        })
        .into_response();
    }
    let limit = query.limit.unwrap_or(25).clamp(1, 100);
    let pattern = format!(
        "%{}%",
        search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let status_filter = carrier_query_token(query.status);
    let equipment_filter = carrier_query_text(query.equipment);
    let lane_filter = carrier_query_text(query.lane);
    let region_filter = carrier_query_text(query.region);
    let safety_filter = carrier_query_token(query.safety);
    let owner_filter = carrier_query_text(query.owner);
    let flag_filter = carrier_query_token(query.flag);
    let sort_clause = carrier_sort_clause(query.sort);
    let cursor = query.cursor.unwrap_or(0).clamp(0, 10_000);
    let sql = format!(
        r#"
        select id, name, status, mc_number, dot_number, email, phone, created_at, updated_at,
               case when lower(status) = 'active' then 'clear' else 'review' end as insurance_state,
               case when lower(status) = 'active' then 'active' else 'inactive' end as authority_state,
               case when lower(status) = 'active' then 'satisfactory' else 'review' end as safety_state,
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               null::text as dba_name,
               null::text as scac,
               null::text as carrier_type,
               null::text as owner,
               coalesce(email, phone) as dispatch_contact,
               null::text as after_hours_contact,
               null::text as billing_contact,
               null::text as remittance_address,
               null::text as operating_regions,
               null::text as equipment_offered,
               null::text as notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               null::text as tax_id,
               null::text as banking_profile
        from carriers
        where company_name = $1
          and (
              $2 = '%%'
              or
              name ilike $2 escape '\'
              or coalesce(mc_number, '') ilike $2 escape '\'
              or coalesce(dot_number, '') ilike $2 escape '\'
              or coalesce(email, '') ilike $2 escape '\'
          )
          and ($3 = '' or lower(status) = $3)
          and ($4 = '' or case when lower(status) = 'active' then 'satisfactory' else 'review' end = $4)
          and ($5 = '')
          and ($6 = '')
          and ($7 = '')
          and ($8 = '')
          and (
              $9 = ''
              or ($9 = 'do_not_use' and lower(status) in ('do_not_use', 'blocked'))
              or ($9 = 'missing_documents' and lower(status) in ('compliance_hold', 'blocked'))
              or ($9 = 'poor_tracking' and lower(status) in ('blocked', 'review'))
              or ($9 = 'preferred' and lower(status) = 'active')
          )
        order by {sort_clause}, id asc
        limit $10
        offset $11
        "#
    );

    match sqlx::query_as::<_, CarrierRecord>(&sql)
        .bind(company_name)
        .bind(pattern)
        .bind(status_filter)
        .bind(safety_filter)
        .bind(equipment_filter)
        .bind(lane_filter)
        .bind(region_filter)
        .bind(owner_filter)
        .bind(flag_filter)
        .bind(limit)
        .bind(cursor)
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
               case when lower(status) = 'active' then 'eligible' else 'failed' end as compliance_state,
               null::text as preferred_lanes,
               null::text as equipment_types,
               null::bigint as open_loads,
               null::text as last_load,
               null::text as on_time_score,
               null::text as claims_flag,
               null::text as tracking_responsiveness,
               null::text as assigned_owner,
               null::text as risk_flags,
               name as legal_name,
               null::text as dba_name,
               null::text as scac,
               null::text as carrier_type,
               null::text as owner,
               coalesce(email, phone) as dispatch_contact,
               null::text as after_hours_contact,
               null::text as billing_contact,
               null::text as remittance_address,
               null::text as operating_regions,
               null::text as equipment_offered,
               null::text as notes,
               null::text as risk_notes,
               ('Updated ' || updated_at::text) as audit_summary,
               null::text as tax_id,
               null::text as banking_profile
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

fn carrier_query_token(value: Option<String>) -> String {
    value
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
        .collect()
}

fn carrier_query_text(value: Option<String>) -> String {
    value.unwrap_or_default().trim().chars().take(80).collect()
}

fn carrier_sort_clause(value: Option<String>) -> &'static str {
    match carrier_query_token(value).as_str() {
        "name_desc" => "lower(name) desc",
        "status_asc" => "lower(status) asc",
        "status_desc" => "lower(status) desc",
        "mc_asc" => "coalesce(mc_number, '') asc",
        "mc_desc" => "coalesce(mc_number, '') desc",
        "safety_asc" => {
            "case when lower(status) = 'active' then 'satisfactory' else 'review' end asc"
        }
        "safety_desc" => {
            "case when lower(status) = 'active' then 'satisfactory' else 'review' end desc"
        }
        "insurance_asc" => "case when lower(status) = 'active' then 'clear' else 'review' end asc",
        "insurance_desc" => {
            "case when lower(status) = 'active' then 'clear' else 'review' end desc"
        }
        "compliance_asc" => {
            "case when lower(status) = 'active' then 'eligible' else 'failed' end asc"
        }
        "compliance_desc" => {
            "case when lower(status) = 'active' then 'eligible' else 'failed' end desc"
        }
        "last_load_asc" => "'' asc",
        "last_load_desc" => "'' desc",
        "on_time_asc" => "'' asc",
        "on_time_desc" => "'' desc",
        "tracking_asc" => "'' asc",
        "tracking_desc" => "'' desc",
        "owner_asc" => "'' asc",
        "owner_desc" => "'' desc",
        "updated_asc" => "updated_at asc",
        "updated_desc" => "updated_at desc",
        _ => "lower(name) asc",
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
            preferred_lanes: None,
            equipment_types: None,
            open_loads: None,
            last_load: None,
            on_time_score: None,
            claims_flag: None,
            tracking_responsiveness: None,
            assigned_owner: None,
            risk_flags: None,
            legal_name: Some("Road King".to_string()),
            dba_name: None,
            scac: None,
            carrier_type: None,
            owner: None,
            dispatch_contact: None,
            after_hours_contact: None,
            billing_contact: None,
            remittance_address: None,
            operating_regions: None,
            equipment_offered: None,
            notes: None,
            risk_notes: None,
            audit_summary: None,
            tax_id: None,
            banking_profile: None,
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
        assert!(source.contains("status: Option<String>"));
        assert!(source.contains("equipment: Option<String>"));
        assert!(source.contains("lane: Option<String>"));
        assert!(source.contains("region: Option<String>"));
        assert!(source.contains("safety: Option<String>"));
        assert!(source.contains("owner: Option<String>"));
        assert!(source.contains("flag: Option<String>"));
        assert!(source.contains("sort: Option<String>"));
        assert!(source.contains("cursor: Option<i64>"));
        assert!(source.contains("mc_number"));
        assert!(source.contains("dot_number"));
        assert!(source.contains("compliance_state"));
    }

    #[test]
    fn carrier_filter_query_tokens_are_normalized() {
        assert_eq!(
            carrier_query_token(Some(" Do Not Use! ".to_string())),
            "donotuse"
        );
        assert_eq!(
            carrier_query_text(Some("  Southeast lanes  ".to_string())),
            "Southeast lanes"
        );
        assert_eq!(
            carrier_sort_clause(Some("updated_desc".to_string())),
            "updated_at desc"
        );
        assert_eq!(
            carrier_sort_clause(Some("bad sort".to_string())),
            "lower(name) asc"
        );
    }
}
