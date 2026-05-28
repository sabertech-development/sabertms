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

pub fn asset_routes() -> Router<AppState> {
    Router::new().route("/", get(list_assets))
}

#[derive(Debug, Default, Deserialize)]
pub struct AssetListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<i64>,
    pub sort: Option<String>,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub equipment_type: Option<String>,
    pub terminal: Option<String>,
    pub assigned_state: Option<String>,
    pub maintenance_due: Option<String>,
    pub expired_compliance: Option<bool>,
    pub reefer_capable: Option<bool>,
    pub hazmat_capable: Option<bool>,
    pub available_now: Option<bool>,
    pub out_of_service: Option<bool>,
    pub retired: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct AssetRecord {
    pub id: String,
    pub unit_number: String,
    pub asset_type: Option<String>,
    pub status: Option<String>,
    pub current_location: Option<String>,
    pub assigned_driver: Option<String>,
    pub assigned_carrier: Option<String>,
    pub terminal: Option<String>,
    pub current_load: Option<String>,
    pub equipment_type: Option<String>,
    pub vin_or_serial: Option<String>,
    pub plate: Option<String>,
    pub compliance_flags: Option<String>,
    pub maintenance_due: Option<String>,
    pub last_inspection: Option<String>,
    pub last_movement: Option<String>,
    pub owner: Option<String>,
    pub risk_flags: Option<String>,
    pub updated_at: Option<String>,
    pub plate_state: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub year: Option<String>,
    pub equipment_class: Option<String>,
    pub dimensions: Option<String>,
    pub weight_capacity: Option<String>,
    pub capabilities: Option<String>,
    pub ownership_type: Option<String>,
    pub lessor: Option<String>,
    pub notes: Option<String>,
    pub ownership_cost: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetListResponse {
    pub assets: Vec<AssetRecord>,
}

async fn list_assets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AssetListQuery>,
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

    let _filters = AssetDirectoryFilters::from_query(query);

    Json(AssetListResponse { assets: Vec::new() }).into_response()
}

#[derive(Debug, Default, Eq, PartialEq)]
struct AssetDirectoryFilters {
    limit: i64,
    cursor: i64,
    sort: String,
    asset_type: Option<String>,
    status: Option<String>,
    equipment_type: Option<String>,
    terminal: Option<String>,
    assigned_state: Option<String>,
    maintenance_due: Option<String>,
    expired_compliance: bool,
    reefer_capable: bool,
    hazmat_capable: bool,
    available_now: bool,
    out_of_service: bool,
    retired: bool,
}

impl AssetDirectoryFilters {
    fn from_query(query: AssetListQuery) -> Self {
        Self {
            limit: query.limit.unwrap_or(25).clamp(1, 100),
            cursor: query.cursor.unwrap_or_default().clamp(0, 10_000),
            sort: asset_sort_token(query.sort),
            asset_type: asset_filter_text(query.asset_type),
            status: asset_filter_text(query.status),
            equipment_type: asset_filter_text(query.equipment_type),
            terminal: asset_filter_text(query.terminal),
            assigned_state: asset_assignment_filter(query.assigned_state),
            maintenance_due: asset_maintenance_filter(query.maintenance_due),
            expired_compliance: query.expired_compliance.unwrap_or(false),
            reefer_capable: query.reefer_capable.unwrap_or(false),
            hazmat_capable: query.hazmat_capable.unwrap_or(false),
            available_now: query.available_now.unwrap_or(false),
            out_of_service: query.out_of_service.unwrap_or(false),
            retired: query.retired.unwrap_or(false),
        }
    }
}

fn asset_sort_token(value: Option<String>) -> String {
    let value = value.unwrap_or_default();
    match value.trim() {
        "unit_number_asc"
        | "unit_number_desc"
        | "status_asc"
        | "status_desc"
        | "asset_type_asc"
        | "asset_type_desc"
        | "terminal_asc"
        | "terminal_desc"
        | "maintenance_due_asc"
        | "maintenance_due_desc"
        | "inspection_date_asc"
        | "inspection_date_desc"
        | "last_movement_asc"
        | "last_movement_desc"
        | "owner_asc"
        | "owner_desc"
        | "updated_asc"
        | "updated_desc" => value.trim().to_string(),
        _ => "unit_number_asc".to_string(),
    }
}

fn asset_filter_text(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty() && value.chars().count() <= 80)
}

fn asset_assignment_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "assigned" | "unassigned" => Some(value),
        _ => None,
    }
}

fn asset_maintenance_filter(value: Option<String>) -> Option<String> {
    let value = asset_filter_text(value)?;
    match value.as_str() {
        "due" | "overdue" | "clear" => Some(value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn asset_shell_route_is_auth_scoped_and_empty_until_storage_exists() {
        let source = include_str!("assets.rs");

        assert!(source.contains(".route(\"/\", get(list_assets))"));
        assert!(source.contains("require_user"));
        assert!(source.contains("SEARCH_NETWORK"));
        assert!(source.contains("missing_company_scope"));
        assert!(source.contains("assets: Vec::new()"));
    }

    #[test]
    fn asset_list_query_bounds_page_size() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-5),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
    }

    #[test]
    fn asset_list_contract_exposes_directory_table_fields() {
        let source = include_str!("assets.rs");

        for field in [
            "unit_number",
            "asset_type",
            "status",
            "current_location",
            "assigned_driver",
            "assigned_carrier",
            "terminal",
            "current_load",
            "equipment_type",
            "vin_or_serial",
            "plate",
            "compliance_flags",
            "maintenance_due",
            "last_inspection",
            "last_movement",
            "owner",
            "risk_flags",
            "updated_at",
            "plate_state",
            "make",
            "model",
            "year",
            "equipment_class",
            "dimensions",
            "weight_capacity",
            "capabilities",
            "ownership_type",
            "lessor",
            "notes",
            "ownership_cost",
        ] {
            assert!(source.contains(field), "missing asset field {field}");
        }
    }

    #[test]
    fn asset_directory_filters_accept_supported_contract_fields() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(25),
            asset_type: Some("tractor".to_string()),
            status: Some("available".to_string()),
            equipment_type: Some("53 dry van".to_string()),
            terminal: Some("DFW".to_string()),
            assigned_state: Some("assigned".to_string()),
            maintenance_due: Some("due".to_string()),
            expired_compliance: Some(true),
            reefer_capable: Some(true),
            hazmat_capable: Some(true),
            available_now: Some(true),
            out_of_service: Some(true),
            retired: Some(true),
            ..Default::default()
        });

        assert_eq!(filters.asset_type.as_deref(), Some("tractor"));
        assert_eq!(filters.status.as_deref(), Some("available"));
        assert_eq!(filters.equipment_type.as_deref(), Some("53 dry van"));
        assert_eq!(filters.terminal.as_deref(), Some("DFW"));
        assert_eq!(filters.assigned_state.as_deref(), Some("assigned"));
        assert_eq!(filters.maintenance_due.as_deref(), Some("due"));
        assert!(filters.expired_compliance);
        assert!(filters.reefer_capable);
        assert!(filters.hazmat_capable);
        assert!(filters.available_now);
        assert!(filters.out_of_service);
        assert!(filters.retired);
    }

    #[test]
    fn asset_directory_filters_reject_unsupported_tokens() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            assigned_state: Some("drop table".to_string()),
            maintenance_due: Some("soonish".to_string()),
            terminal: Some("x".repeat(81)),
            ..Default::default()
        });

        assert_eq!(filters.assigned_state, None);
        assert_eq!(filters.maintenance_due, None);
        assert_eq!(filters.terminal, None);
    }

    #[test]
    fn asset_sort_and_cursor_contract_is_bounded() {
        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(500),
            cursor: Some(20_000),
            sort: Some("updated_desc".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 100);
        assert_eq!(filters.cursor, 10_000);
        assert_eq!(filters.sort, "updated_desc");

        let filters = super::AssetDirectoryFilters::from_query(super::AssetListQuery {
            limit: Some(-10),
            cursor: Some(-50),
            sort: Some("drop table".to_string()),
            ..Default::default()
        });

        assert_eq!(filters.limit, 1);
        assert_eq!(filters.cursor, 0);
        assert_eq!(filters.sort, "unit_number_asc");
    }
}
