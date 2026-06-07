use axum::{http::StatusCode, response::Response};

use crate::api::auth::{api_error, AuthUser};

pub const SEARCH_READ: &str = "search.read";
pub const SEARCH_LOADS: &str = "search.loads";
pub const SEARCH_NETWORK: &str = "search.network";
pub const SEARCH_DOCUMENTS: &str = "search.documents";
pub const SEARCH_ACCOUNTING: &str = "search.accounting";
pub const FINANCE_ADMIN_FOUNDATION_CONTRACT_NAME: &str = "finance_admin_foundation_contract";
pub const FINANCE_FOUNDATION_READ: &str = "finance.foundation.read";
pub const FINANCE_FOUNDATION_WRITE: &str = "finance.foundation.write";
pub const FINANCE_FOUNDATION_EXPORT: &str = "finance.foundation.export";
pub const FINANCE_FOUNDATION_ADMIN: &str = "finance.foundation.admin";
pub const FINANCE_FOUNDATION_CSRF_SCOPE: &str = "finance.v1";
pub const ADMIN_FOUNDATION_READ: &str = "admin.foundation.read";
pub const ADMIN_FOUNDATION_WRITE: &str = "admin.foundation.write";
pub const ADMIN_FOUNDATION_EXPORT: &str = "admin.foundation.export";
pub const ADMIN_FOUNDATION_ADMIN: &str = "admin.foundation.admin";
pub const ADMIN_FOUNDATION_CSRF_SCOPE: &str = "admin.v1";
pub const SABERTECH_ADMIN: &str = "sabertech.admin";
pub const SABERTECH_ADMIN_ACCESS: &str = "sabertech.admin.access";
pub const SABERTECH_LEADS_READ: &str = "sabertech.leads.read";
pub const SABERTECH_LEADS_UPDATE: &str = "sabertech.leads.update";
pub const SABERTECH_LEADS_EXPORT: &str = "sabertech.leads.export";
pub const SABERTECH_IMPERSONATION: &str = "sabertech.impersonation";
pub const SABERTECH_SUPPRESSION: &str = "sabertech.suppression";
pub const SABERTECH_SYSTEM_HEALTH: &str = "sabertech.system_health";

pub const ASSETS_READ: &str = "assets.read";
pub const ASSETS_CREATE: &str = "assets.create";
pub const ASSETS_UPDATE: &str = "assets.update";
pub const ASSETS_ASSIGN: &str = "assets.assign";
pub const ASSETS_MAINTENANCE: &str = "assets.maintenance";
pub const ASSETS_COMPLIANCE: &str = "assets.compliance";
pub const ASSETS_DOCUMENT: &str = "assets.document";
pub const ASSETS_TELEMATICS: &str = "assets.telematics";
pub const ASSETS_COST: &str = "assets.cost";
pub const ASSETS_EXPORT: &str = "assets.export";
pub const ASSETS_RETIRE: &str = "assets.retire";
pub const ASSETS_ADMIN: &str = "assets.admin";

pub const LOCATIONS_READ: &str = "locations.read";
pub const LOCATIONS_CREATE: &str = "locations.create";
pub const LOCATIONS_UPDATE: &str = "locations.update";
pub const LOCATIONS_CONTACT: &str = "locations.contact";
pub const LOCATIONS_HOURS: &str = "locations.hours";
pub const LOCATIONS_APPOINTMENT: &str = "locations.appointment";
pub const LOCATIONS_ACCESS: &str = "locations.access";
pub const LOCATIONS_GEOFENCE: &str = "locations.geofence";
pub const LOCATIONS_RESTRICTED_INSTRUCTIONS: &str = "locations.restricted_instructions";
pub const LOCATIONS_EXPORT: &str = "locations.export";
pub const LOCATIONS_MERGE: &str = "locations.merge";
pub const LOCATIONS_ARCHIVE: &str = "locations.archive";
pub const LOCATIONS_ADMIN: &str = "locations.admin";

pub fn has_permission(user: &AuthUser, permission: &str) -> bool {
    let permission = permission.trim();
    !permission.is_empty()
        && user
            .permissions
            .iter()
            .any(|value| value.trim().eq_ignore_ascii_case(permission))
}

pub fn require_permission(user: &AuthUser, permission: &str) -> Result<(), Response> {
    has_permission(user, permission)
        .then_some(())
        .ok_or_else(|| api_error(StatusCode::FORBIDDEN, "forbidden"))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn permission_matching_is_case_insensitive_and_trimmed() {
        let user = AuthUser {
            id: Uuid::new_v4(),
            email: "ops@saber.test".to_string(),
            display_name: "Ops".to_string(),
            company_name: Some("Saber".to_string()),
            permissions: vec![" Search.Read ".to_string(), "SEARCH.LOADS".to_string()],
        };

        assert!(has_permission(&user, SEARCH_READ));
        assert!(has_permission(&user, SEARCH_LOADS));
        assert!(!has_permission(&user, SEARCH_NETWORK));
        assert!(!has_permission(&user, ""));
    }

    #[test]
    fn finance_admin_foundation_permissions_are_declared_before_routes_ship() {
        let source = include_str!("permissions.rs");
        let route_docs = include_str!("../../../apiroutes.md");

        for required in [
            FINANCE_FOUNDATION_READ,
            FINANCE_FOUNDATION_WRITE,
            FINANCE_FOUNDATION_EXPORT,
            FINANCE_FOUNDATION_ADMIN,
            ADMIN_FOUNDATION_READ,
            ADMIN_FOUNDATION_WRITE,
            ADMIN_FOUNDATION_EXPORT,
            ADMIN_FOUNDATION_ADMIN,
            "finance.v1",
            "admin.v1",
            "finance_admin_foundation_contract",
        ] {
            assert!(
                source.contains(required),
                "missing finance/admin foundation permission source {required}"
            );
            assert!(
                route_docs.contains(required),
                "missing finance/admin foundation route docs {required}"
            );
        }
    }
}
