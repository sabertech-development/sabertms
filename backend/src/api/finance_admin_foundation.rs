use crate::api::permissions::{
    ADMIN_FOUNDATION_ADMIN, ADMIN_FOUNDATION_CSRF_SCOPE, ADMIN_FOUNDATION_EXPORT,
    ADMIN_FOUNDATION_READ, ADMIN_FOUNDATION_WRITE, FINANCE_FOUNDATION_ADMIN,
    FINANCE_FOUNDATION_CSRF_SCOPE, FINANCE_FOUNDATION_EXPORT, FINANCE_FOUNDATION_READ,
    FINANCE_FOUNDATION_WRITE,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FinanceAdminRouteFamily {
    pub area: &'static str,
    pub browser_routes: &'static [&'static str],
    pub api_prefixes: &'static [&'static str],
    pub read_permission: &'static str,
    pub write_permission: &'static str,
    pub export_permission: &'static str,
    pub admin_permission: &'static str,
    pub csrf_scope: &'static str,
    pub stable_errors: &'static [&'static str],
    pub audit_operations: &'static [&'static str],
    pub redacted_fields: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FinanceAdminMiddlewarePolicy {
    pub requires_authentication: bool,
    pub requires_company_scope: bool,
    pub requires_permission: bool,
    pub mutations_require_csrf: bool,
    pub mutations_require_idempotency: bool,
    pub exports_are_rate_limited: bool,
    pub broad_searches_are_rate_limited: bool,
    pub errors_are_operator_safe: bool,
    pub tenant_scope_is_required: bool,
}

pub const FINANCE_ADMIN_FOUNDATION_CONTRACT: &str = "finance_admin_foundation_contract";

pub fn finance_admin_middleware_policy() -> FinanceAdminMiddlewarePolicy {
    FinanceAdminMiddlewarePolicy {
        requires_authentication: true,
        requires_company_scope: true,
        requires_permission: true,
        mutations_require_csrf: true,
        mutations_require_idempotency: true,
        exports_are_rate_limited: true,
        broad_searches_are_rate_limited: true,
        errors_are_operator_safe: true,
        tenant_scope_is_required: true,
    }
}

pub fn finance_admin_route_families() -> &'static [FinanceAdminRouteFamily] {
    &[
        FinanceAdminRouteFamily {
            area: "finance",
            browser_routes: &[
                "/rates",
                "/reporting",
                "/accounting",
                "/factoring",
                "/carrier-payments",
                "/ifta",
                "/fuel",
            ],
            api_prefixes: &[
                "/api/finance/rates",
                "/api/finance/reports",
                "/api/finance/accounting",
                "/api/finance/factoring",
                "/api/finance/carrier-payments",
                "/api/finance/ifta",
                "/api/finance/fuel",
            ],
            read_permission: FINANCE_FOUNDATION_READ,
            write_permission: FINANCE_FOUNDATION_WRITE,
            export_permission: FINANCE_FOUNDATION_EXPORT,
            admin_permission: FINANCE_FOUNDATION_ADMIN,
            csrf_scope: FINANCE_FOUNDATION_CSRF_SCOPE,
            stable_errors: &[
                "authentication_required",
                "missing_company_scope",
                "forbidden",
                "finance_csrf_required",
                "finance_idempotency_required",
                "finance_rate_limited",
                "finance_export_not_permitted",
                "finance_route_not_implemented",
            ],
            audit_operations: &[
                "finance_foundation_read",
                "finance_foundation_write",
                "finance_foundation_export",
                "finance_foundation_permission_denied",
            ],
            redacted_fields: &[
                "margin",
                "cost",
                "banking",
                "tax_id",
                "driver_private_data",
                "raw_provider_payload",
                "credentials",
                "tokens",
            ],
        },
        FinanceAdminRouteFamily {
            area: "admin",
            browser_routes: &[
                "/settings",
                "/integrations",
                "/compliance",
                "/audit",
                "/search-quality",
            ],
            api_prefixes: &[
                "/api/admin/settings",
                "/api/admin/integrations",
                "/api/admin/compliance",
                "/api/admin/audit",
                "/api/admin/search-quality",
            ],
            read_permission: ADMIN_FOUNDATION_READ,
            write_permission: ADMIN_FOUNDATION_WRITE,
            export_permission: ADMIN_FOUNDATION_EXPORT,
            admin_permission: ADMIN_FOUNDATION_ADMIN,
            csrf_scope: ADMIN_FOUNDATION_CSRF_SCOPE,
            stable_errors: &[
                "authentication_required",
                "missing_company_scope",
                "forbidden",
                "admin_csrf_required",
                "admin_idempotency_required",
                "admin_rate_limited",
                "admin_export_not_permitted",
                "admin_route_not_implemented",
            ],
            audit_operations: &[
                "admin_foundation_read",
                "admin_foundation_write",
                "admin_foundation_export",
                "admin_foundation_permission_denied",
            ],
            redacted_fields: &[
                "credentials",
                "tokens",
                "secrets",
                "database_url",
                "raw_provider_payload",
                "private_notes",
                "restricted_audit_payload",
                "impersonation_evidence",
            ],
        },
    ]
}

pub fn finance_admin_route_family_for_browser_path(
    browser_path: &str,
) -> Option<&'static FinanceAdminRouteFamily> {
    let browser_path = browser_path.trim();
    finance_admin_route_families()
        .iter()
        .find(|family| family.browser_routes.contains(&browser_path))
}

pub fn finance_admin_route_family_for_api_path(
    api_path: &str,
) -> Option<&'static FinanceAdminRouteFamily> {
    let api_path = api_path.trim();
    finance_admin_route_families().iter().find(|family| {
        family
            .api_prefixes
            .iter()
            .any(|prefix| api_path.starts_with(prefix))
    })
}

pub fn finance_admin_mutation_requires_protection(method: &str) -> bool {
    matches!(
        method.trim().to_ascii_uppercase().as_str(),
        "POST" | "PATCH" | "PUT" | "DELETE"
    )
}

pub fn finance_admin_export_requires_rate_limit(api_path: &str) -> bool {
    api_path.trim().to_ascii_lowercase().contains("/export")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_admin_foundation_contract_covers_route_families_and_middleware() {
        let route_docs = include_str!("../../../apiroutes.md");
        let families = finance_admin_route_families();
        let policy = finance_admin_middleware_policy();

        assert_eq!(families.len(), 2);
        assert!(policy.requires_authentication);
        assert!(policy.requires_company_scope);
        assert!(policy.requires_permission);
        assert!(policy.mutations_require_csrf);
        assert!(policy.mutations_require_idempotency);
        assert!(policy.exports_are_rate_limited);
        assert!(policy.broad_searches_are_rate_limited);
        assert!(policy.errors_are_operator_safe);
        assert!(policy.tenant_scope_is_required);

        for family in families {
            assert!(!family.browser_routes.is_empty());
            assert!(!family.api_prefixes.is_empty());
            assert!(!family.stable_errors.is_empty());
            assert!(!family.audit_operations.is_empty());
            assert!(!family.redacted_fields.is_empty());
            assert!(family.read_permission.ends_with(".read"));
            assert!(family.write_permission.ends_with(".write"));
            assert!(family.export_permission.ends_with(".export"));
            assert!(family.admin_permission.ends_with(".admin"));
            assert!(family.csrf_scope.ends_with(".v1"));

            let scalar_values = [
                family.read_permission,
                family.write_permission,
                family.export_permission,
                family.admin_permission,
                family.csrf_scope,
            ];
            for value in family
                .browser_routes
                .iter()
                .copied()
                .chain(family.api_prefixes.iter().copied())
                .chain(scalar_values)
            {
                assert!(
                    route_docs.contains(value),
                    "missing finance/admin foundation route doc value {value}"
                );
            }
        }

        assert_eq!(
            finance_admin_route_family_for_browser_path("/rates").map(|family| family.area),
            Some("finance")
        );
        assert_eq!(
            finance_admin_route_family_for_browser_path("/audit").map(|family| family.area),
            Some("admin")
        );
        assert_eq!(
            finance_admin_route_family_for_api_path("/api/finance/rates/export")
                .map(|family| family.area),
            Some("finance")
        );
        assert_eq!(
            finance_admin_route_family_for_api_path("/api/admin/integrations/example/test")
                .map(|family| family.area),
            Some("admin")
        );
        assert!(finance_admin_mutation_requires_protection("POST"));
        assert!(!finance_admin_mutation_requires_protection("GET"));
        assert!(finance_admin_export_requires_rate_limit(
            "/api/finance/reports/runs/r1/export"
        ));
    }
}
