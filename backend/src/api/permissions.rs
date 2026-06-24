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
pub const FINANCE_RATES_READ: &str = "finance.rates.read";
pub const FINANCE_RATES_WRITE: &str = "finance.rates.write";
pub const FINANCE_RATES_APPROVE: &str = "finance.rates.approve";
pub const FINANCE_RATES_MARGIN: &str = "finance.rates.margin";
pub const FINANCE_RATES_EXPORT: &str = "finance.rates.export";
pub const FINANCE_REPORTING_READ: &str = "finance.reporting.read";
pub const FINANCE_REPORTING_RUN: &str = "finance.reporting.run";
pub const FINANCE_REPORTING_EXPORT: &str = "finance.reporting.export";
pub const FINANCE_REPORTING_RESTRICTED: &str = "finance.reporting.restricted";
pub const FINANCE_ACCOUNTING_READ: &str = "finance.accounting.read";
pub const FINANCE_ACCOUNTING_WRITE: &str = "finance.accounting.write";
pub const FINANCE_ACCOUNTING_SUBMIT: &str = "finance.accounting.submit";
pub const FINANCE_ACCOUNTING_VOID: &str = "finance.accounting.void";
pub const FINANCE_ACCOUNTING_APPROVE: &str = "finance.accounting.approve";
pub const FINANCE_ACCOUNTING_EXPORT: &str = "finance.accounting.export";
pub const FINANCE_ACCOUNTING_RESTRICTED: &str = "finance.accounting.restricted";
pub const FINANCE_ACCOUNTING_SUPPORT: &str = "finance.accounting.support";
pub const FINANCE_FACTORING_READ: &str = "finance.factoring.read";
pub const FINANCE_FACTORING_WRITE: &str = "finance.factoring.write";
pub const FINANCE_FACTORING_FUNDING: &str = "finance.factoring.funding";
pub const FINANCE_FACTORING_EXPORT: &str = "finance.factoring.export";
pub const FINANCE_FACTORING_RESTRICTED: &str = "finance.factoring.restricted";
pub const FINANCE_CARRIER_PAYMENTS_READ: &str = "finance.carrier_payments.read";
pub const FINANCE_CARRIER_PAYMENTS_WRITE: &str = "finance.carrier_payments.write";
pub const FINANCE_CARRIER_PAYMENTS_APPROVE: &str = "finance.carrier_payments.approve";
pub const FINANCE_CARRIER_PAYMENTS_RELEASE: &str = "finance.carrier_payments.release";
pub const FINANCE_CARRIER_PAYMENTS_EXPORT: &str = "finance.carrier_payments.export";
pub const FINANCE_CARRIER_PAYMENTS_RESTRICTED: &str = "finance.carrier_payments.restricted";
pub const FINANCE_IFTA_READ: &str = "finance.ifta.read";
pub const FINANCE_IFTA_WRITE: &str = "finance.ifta.write";
pub const FINANCE_IFTA_RECALCULATE: &str = "finance.ifta.recalculate";
pub const FINANCE_IFTA_CLOSE: &str = "finance.ifta.close";
pub const FINANCE_IFTA_EXPORT: &str = "finance.ifta.export";
pub const FINANCE_IFTA_RESTRICTED: &str = "finance.ifta.restricted";
pub const FINANCE_IFTA_SUPPORT: &str = "finance.ifta.support";
pub const FINANCE_FUEL_READ: &str = "finance.fuel.read";
pub const FINANCE_FUEL_WRITE: &str = "finance.fuel.write";
pub const FINANCE_FUEL_IMPORT: &str = "finance.fuel.import";
pub const FINANCE_FUEL_EXPORT: &str = "finance.fuel.export";
pub const FINANCE_FUEL_RESTRICTED: &str = "finance.fuel.restricted";
pub const ADMIN_FOUNDATION_READ: &str = "admin.foundation.read";
pub const ADMIN_FOUNDATION_WRITE: &str = "admin.foundation.write";
pub const ADMIN_FOUNDATION_EXPORT: &str = "admin.foundation.export";
pub const ADMIN_FOUNDATION_ADMIN: &str = "admin.foundation.admin";
pub const ADMIN_FOUNDATION_CSRF_SCOPE: &str = "admin.v1";
pub const ADMIN_SETTINGS_READ: &str = "admin.settings.read";
pub const ADMIN_SETTINGS_WRITE: &str = "admin.settings.write";
pub const ADMIN_INTEGRATIONS_READ: &str = "admin.integrations.read";
pub const ADMIN_INTEGRATIONS_WRITE: &str = "admin.integrations.write";
pub const ADMIN_INTEGRATIONS_TEST: &str = "admin.integrations.test";
pub const ADMIN_INTEGRATIONS_ROTATE_SECRET: &str = "admin.integrations.rotate_secret";
pub const ADMIN_INTEGRATIONS_EVENTS: &str = "admin.integrations.events";
pub const ADMIN_COMPLIANCE_READ: &str = "admin.compliance.read";
pub const ADMIN_COMPLIANCE_WRITE: &str = "admin.compliance.write";
pub const ADMIN_COMPLIANCE_EXPORT: &str = "admin.compliance.export";
pub const ADMIN_COMPLIANCE_RESTRICTED: &str = "admin.compliance.restricted";
pub const ADMIN_AUDIT_READ: &str = "admin.audit.read";
pub const ADMIN_AUDIT_EXPORT: &str = "admin.audit.export";
pub const ADMIN_AUDIT_RESTRICTED: &str = "admin.audit.restricted";
pub const ADMIN_SEARCH_QUALITY_READ: &str = "admin.search_quality.read";
pub const ADMIN_SEARCH_QUALITY_WRITE: &str = "admin.search_quality.write";
pub const ADMIN_SEARCH_QUALITY_REINDEX: &str = "admin.search_quality.reindex";
pub const ADMIN_SEARCH_QUALITY_EXPORT: &str = "admin.search_quality.export";
pub const ADMIN_SEARCH_QUALITY_RESTRICTED: &str = "admin.search_quality.restricted";
pub const SABERTECH_ADMIN: &str = "sabertech.admin";
pub const SABERTECH_ADMIN_ACCESS: &str = "sabertech.admin.access";
pub const SABERTECH_AUDIT_READ: &str = "sabertech.audit.read";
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
            ADMIN_SETTINGS_READ,
            ADMIN_SETTINGS_WRITE,
            ADMIN_INTEGRATIONS_READ,
            ADMIN_INTEGRATIONS_WRITE,
            ADMIN_INTEGRATIONS_TEST,
            ADMIN_INTEGRATIONS_ROTATE_SECRET,
            ADMIN_INTEGRATIONS_EVENTS,
            ADMIN_COMPLIANCE_READ,
            ADMIN_COMPLIANCE_WRITE,
            ADMIN_COMPLIANCE_EXPORT,
            ADMIN_COMPLIANCE_RESTRICTED,
            ADMIN_AUDIT_READ,
            ADMIN_AUDIT_EXPORT,
            ADMIN_AUDIT_RESTRICTED,
            ADMIN_SEARCH_QUALITY_READ,
            ADMIN_SEARCH_QUALITY_WRITE,
            ADMIN_SEARCH_QUALITY_REINDEX,
            ADMIN_SEARCH_QUALITY_EXPORT,
            ADMIN_SEARCH_QUALITY_RESTRICTED,
            "finance.v1",
            "admin.v1",
            "finance_admin_foundation_contract",
            FINANCE_RATES_READ,
            FINANCE_RATES_WRITE,
            FINANCE_RATES_APPROVE,
            FINANCE_RATES_MARGIN,
            FINANCE_RATES_EXPORT,
            FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RUN,
            FINANCE_REPORTING_EXPORT,
            FINANCE_REPORTING_RESTRICTED,
            FINANCE_ACCOUNTING_READ,
            FINANCE_ACCOUNTING_WRITE,
            FINANCE_ACCOUNTING_SUBMIT,
            FINANCE_ACCOUNTING_VOID,
            FINANCE_ACCOUNTING_APPROVE,
            FINANCE_ACCOUNTING_EXPORT,
            FINANCE_ACCOUNTING_RESTRICTED,
            FINANCE_ACCOUNTING_SUPPORT,
            FINANCE_FACTORING_READ,
            FINANCE_FACTORING_WRITE,
            FINANCE_FACTORING_FUNDING,
            FINANCE_FACTORING_EXPORT,
            FINANCE_FACTORING_RESTRICTED,
            FINANCE_CARRIER_PAYMENTS_READ,
            FINANCE_CARRIER_PAYMENTS_WRITE,
            FINANCE_CARRIER_PAYMENTS_APPROVE,
            FINANCE_CARRIER_PAYMENTS_RELEASE,
            FINANCE_CARRIER_PAYMENTS_EXPORT,
            FINANCE_CARRIER_PAYMENTS_RESTRICTED,
            FINANCE_IFTA_READ,
            FINANCE_IFTA_WRITE,
            FINANCE_IFTA_RECALCULATE,
            FINANCE_IFTA_CLOSE,
            FINANCE_IFTA_EXPORT,
            FINANCE_IFTA_RESTRICTED,
            FINANCE_IFTA_SUPPORT,
            FINANCE_FUEL_READ,
            FINANCE_FUEL_WRITE,
            FINANCE_FUEL_IMPORT,
            FINANCE_FUEL_EXPORT,
            FINANCE_FUEL_RESTRICTED,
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
