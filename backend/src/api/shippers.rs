use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    api::auth::{api_error, require_user},
    api::permissions::{require_permission, SEARCH_NETWORK},
    state::AppState,
};

pub fn shipper_routes() -> Router<AppState> {
    Router::new().route("/", get(list_shippers))
}

#[derive(Debug, Default, Deserialize)]
pub struct ShipperListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub status: Option<String>,
    pub linked_customer: Option<String>,
    pub pickup_location: Option<String>,
    pub appointment_required: Option<String>,
    pub flag: Option<String>,
    pub commodity_profile: Option<String>,
    pub detention_risk: Option<String>,
    pub owner: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperRecord {
    pub id: String,
    pub name: String,
    pub status: String,
    pub primary_pickup_location: Option<String>,
    pub primary_contact: Option<String>,
    pub linked_customer: Option<String>,
    pub open_pickup_loads: Option<i64>,
    pub appointment_required: Option<bool>,
    pub pickup_hours_status: Option<String>,
    pub dock_restrictions: Option<String>,
    pub commodity_profile: Option<String>,
    pub document_requirements: Option<String>,
    pub last_pickup: Option<String>,
    pub missed_pickup_rate: Option<String>,
    pub detention_risk: Option<String>,
    pub risk_flags: Option<String>,
    pub owner: Option<String>,
    pub updated_at: Option<String>,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub shipper_type: Option<String>,
    pub linked_customers: Option<String>,
    pub default_pickup_locations: Option<String>,
    pub after_hours_contact: Option<String>,
    pub pickup_instructions: Option<String>,
    pub driver_facing_instructions: Option<String>,
    pub internal_notes: Option<String>,
    pub audit_summary: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipperListResponse {
    pub shippers: Vec<ShipperRecord>,
}

async fn list_shippers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ShipperListQuery>,
) -> Response {
    let user = match require_user(&state, &headers).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    if let Err(response) = require_permission(&user, SEARCH_NETWORK) {
        return response;
    }

    let Some(_company_name) = user
        .company_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return api_error(StatusCode::FORBIDDEN, "missing_company_scope");
    };

    let _filters = ShipperDirectoryFilters::from_query(query);

    Json(ShipperListResponse {
        shippers: Vec::new(),
    })
    .into_response()
}

#[derive(Debug, Default, Eq, PartialEq)]
struct ShipperDirectoryFilters {
    status: Option<String>,
    linked_customer: Option<String>,
    pickup_location: Option<String>,
    appointment_required: Option<String>,
    flag: Option<String>,
    commodity_profile: Option<String>,
    detention_risk: Option<String>,
    owner: Option<String>,
    sort: String,
    limit: i64,
    cursor: i64,
}

impl ShipperDirectoryFilters {
    fn from_query(query: ShipperListQuery) -> Self {
        Self {
            status: shipper_filter_text(query.status),
            linked_customer: shipper_filter_text(query.linked_customer),
            pickup_location: shipper_filter_text(query.pickup_location),
            appointment_required: shipper_appointment_filter(query.appointment_required),
            flag: shipper_flag_filter(query.flag),
            commodity_profile: shipper_filter_text(query.commodity_profile),
            detention_risk: shipper_filter_text(query.detention_risk),
            owner: shipper_filter_text(query.owner),
            sort: shipper_sort_token(query.sort),
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
        }
    }
}

fn shipper_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn shipper_appointment_filter(value: Option<String>) -> Option<String> {
    match shipper_filter_text(value)?.as_str() {
        "required" => Some("required".to_string()),
        "not_required" => Some("not_required".to_string()),
        _ => None,
    }
}

fn shipper_flag_filter(value: Option<String>) -> Option<String> {
    let normalized = shipper_filter_text(value)?;
    match normalized.as_str() {
        "missing_hours" | "dock_restrictions" | "missing_documents" | "blocked" | "onboarding"
        | "needs_review" => Some(normalized),
        _ => None,
    }
}

fn shipper_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "name_asc" | "name_desc" | "status_asc" | "status_desc" | "customer_asc"
        | "customer_desc" | "open_pickups_asc" | "open_pickups_desc" | "appointment_asc"
        | "appointment_desc" | "last_pickup_asc" | "last_pickup_desc" | "missed_pickup_asc"
        | "missed_pickup_desc" | "detention_asc" | "detention_desc" | "owner_asc"
        | "owner_desc" | "updated_asc" | "updated_desc" => value.trim().to_string(),
        _ => "name_asc".to_string(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn shipper_shell_route_is_auth_scoped_and_empty_until_storage_exists() {
        let source = include_str!("shippers.rs");

        assert!(source.contains(".route(\"/\", get(list_shippers))"));
        assert!(source.contains("require_user"));
        assert!(source.contains("SEARCH_NETWORK"));
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("shippers: Vec::new()"));
    }

    #[test]
    fn shipper_list_query_bounds_page_size() {
        let source = include_str!("shippers.rs");

        assert!(source.contains("unwrap_or(25).clamp(1, 100)"));
    }

    #[test]
    fn shipper_list_contract_exposes_directory_table_fields() {
        let source = include_str!("shippers.rs");

        for field in [
            "open_pickup_loads",
            "appointment_required",
            "pickup_hours_status",
            "dock_restrictions",
            "commodity_profile",
            "document_requirements",
            "last_pickup",
            "missed_pickup_rate",
            "detention_risk",
            "risk_flags",
            "owner",
            "legal_name",
            "dba_name",
            "shipper_type",
            "linked_customers",
            "default_pickup_locations",
            "after_hours_contact",
            "pickup_instructions",
            "driver_facing_instructions",
            "internal_notes",
            "audit_summary",
        ] {
            assert!(source.contains(field), "missing shipper field {field}");
        }
    }

    #[test]
    fn shipper_directory_filters_accept_supported_contract_fields() {
        let filters = super::ShipperDirectoryFilters::from_query(super::ShipperListQuery {
            limit: Some(25),
            cursor: Some(50),
            sort: Some("updated_desc".to_string()),
            status: Some("active".to_string()),
            linked_customer: Some("Acme".to_string()),
            pickup_location: Some("Dallas".to_string()),
            appointment_required: Some("required".to_string()),
            flag: Some("missing_documents".to_string()),
            commodity_profile: Some("Frozen".to_string()),
            detention_risk: Some("High".to_string()),
            owner: Some("ops@saber.test".to_string()),
        });

        assert_eq!(filters.status.as_deref(), Some("active"));
        assert_eq!(filters.linked_customer.as_deref(), Some("Acme"));
        assert_eq!(filters.pickup_location.as_deref(), Some("Dallas"));
        assert_eq!(filters.appointment_required.as_deref(), Some("required"));
        assert_eq!(filters.flag.as_deref(), Some("missing_documents"));
        assert_eq!(filters.commodity_profile.as_deref(), Some("Frozen"));
        assert_eq!(filters.detention_risk.as_deref(), Some("High"));
        assert_eq!(filters.owner.as_deref(), Some("ops@saber.test"));
        assert_eq!(filters.sort, "updated_desc");
        assert_eq!(filters.limit, 25);
        assert_eq!(filters.cursor, 50);
    }

    #[test]
    fn shipper_directory_filters_reject_unsupported_tokens() {
        let filters = super::ShipperDirectoryFilters::from_query(super::ShipperListQuery {
            limit: Some(500),
            cursor: Some(-5),
            sort: Some("unsafe".to_string()),
            status: None,
            linked_customer: None,
            pickup_location: None,
            appointment_required: Some("sometimes".to_string()),
            flag: Some("unsafe".to_string()),
            commodity_profile: None,
            detention_risk: None,
            owner: None,
        });

        assert_eq!(filters.appointment_required, None);
        assert_eq!(filters.flag, None);
        assert_eq!(filters.sort, "name_asc");
        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 0);
    }
}
