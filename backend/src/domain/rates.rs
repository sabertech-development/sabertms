#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FinanceRatesContract {
    pub browser_route: &'static str,
    pub routes: &'static [&'static str],
    pub permissions: &'static [&'static str],
    pub csrf_scope: &'static str,
    pub idempotent_routes: &'static [&'static str],
    pub audit_operations: &'static [&'static str],
    pub redacted_fields: &'static [&'static str],
    pub stable_errors: &'static [&'static str],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FinanceRateIdentity {
    pub customer: String,
    pub carrier: String,
    pub origin: String,
    pub destination: String,
    pub equipment: String,
    pub effective_date: String,
    pub expiration_date: Option<String>,
    pub approval_state: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinanceRatePresentation {
    pub rate_id: String,
    pub customer: String,
    pub carrier: String,
    pub lane: String,
    pub equipment: String,
    pub sell_amount: Option<String>,
    pub cost_amount: Option<String>,
    pub margin_percent: Option<String>,
    pub approval_state: String,
    pub effective_status: String,
    pub redaction_state: String,
}

pub struct RateDomain;

pub const FINANCE_RATES_READ: &str = "finance.rates.read";
pub const FINANCE_RATES_WRITE: &str = "finance.rates.write";
pub const FINANCE_RATES_APPROVE: &str = "finance.rates.approve";
pub const FINANCE_RATES_MARGIN: &str = "finance.rates.margin";
pub const FINANCE_RATES_EXPORT: &str = "finance.rates.export";

pub fn finance_rates_contract() -> FinanceRatesContract {
    FinanceRatesContract {
        browser_route: "/rates",
        routes: &[
            "GET /api/finance/rates",
            "GET /api/finance/rates/:rate_id",
            "POST /api/finance/rates",
            "PATCH /api/finance/rates/:rate_id",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
            "GET /api/finance/rates/export",
        ],
        permissions: &[
            FINANCE_RATES_READ,
            FINANCE_RATES_WRITE,
            FINANCE_RATES_APPROVE,
            FINANCE_RATES_MARGIN,
            FINANCE_RATES_EXPORT,
        ],
        csrf_scope: "finance.v1",
        idempotent_routes: &["POST /api/finance/rates", "POST /api/finance/rates/import"],
        audit_operations: &[
            "finance_rate_create",
            "finance_rate_update",
            "finance_rate_approve",
            "finance_rate_reject",
            "finance_rate_import",
            "finance_rate_export",
            "finance_rate_archive",
        ],
        redacted_fields: &["cost_amount", "margin_amount", "margin_percent"],
        stable_errors: &[
            "authentication_required",
            "missing_company_scope",
            "forbidden",
            "finance_csrf_required",
            "finance_idempotency_required",
            "finance_rate_not_found",
            "finance_rate_duplicate",
            "finance_rate_overlap",
            "finance_rate_approval_required",
            "finance_rate_stale_version",
            "invalid_rate_cost_amount",
            "unsupported_rate_mode_equipment",
            "finance_rate_export_not_permitted",
            "finance_rate_validation_failed",
            "finance_rate_import_validation_failed",
            "finance_rate_audit_failed",
            "database_unconfigured",
        ],
    }
}

pub fn validate_finance_rate_identity(
    rate: &FinanceRateIdentity,
    existing: &[FinanceRateIdentity],
) -> Vec<String> {
    let mut errors = Vec::new();

    if normalized(&rate.customer).is_empty() {
        errors.push("missing_rate_customer".to_string());
    }
    if normalized(&rate.origin).is_empty() || normalized(&rate.destination).is_empty() {
        errors.push("missing_rate_lane".to_string());
    }
    if !valid_date_window(&rate.effective_date, rate.expiration_date.as_deref()) {
        errors.push("invalid_rate_date_window".to_string());
    }

    for candidate in existing {
        if same_rate_identity(rate, candidate) {
            errors.push("duplicate_lane_rate".to_string());
        }
        if candidate.status.eq_ignore_ascii_case("active")
            && same_lane_scope(rate, candidate)
            && date_windows_overlap(
                &rate.effective_date,
                rate.expiration_date.as_deref(),
                &candidate.effective_date,
                candidate.expiration_date.as_deref(),
            )
        {
            errors.push("overlapping_active_rate".to_string());
        }
    }

    errors.sort();
    errors.dedup();
    errors
}

pub fn redact_finance_rate_for_margin_permission(
    record: &mut FinanceRatePresentation,
    can_view_margin: bool,
) {
    if can_view_margin {
        record.redaction_state = "full".to_string();
    } else {
        record.cost_amount = None;
        record.margin_percent = None;
        record.redaction_state = "financial_restricted".to_string();
    }
}

impl FinanceRatePresentation {
    pub fn example() -> Self {
        Self {
            rate_id: "00000000-0000-0000-0000-000000000001".to_string(),
            customer: "Atlas Foods".to_string(),
            carrier: "Northwind Logistics".to_string(),
            lane: "Dallas, TX -> Atlanta, GA".to_string(),
            equipment: "van".to_string(),
            sell_amount: Some("2400.00".to_string()),
            cost_amount: Some("2000.00".to_string()),
            margin_percent: Some("16.67".to_string()),
            approval_state: "approved".to_string(),
            effective_status: "active".to_string(),
            redaction_state: "full".to_string(),
        }
    }
}

fn same_rate_identity(left: &FinanceRateIdentity, right: &FinanceRateIdentity) -> bool {
    same_lane_scope(left, right)
}

fn same_lane_scope(left: &FinanceRateIdentity, right: &FinanceRateIdentity) -> bool {
    normalized(&left.customer) == normalized(&right.customer)
        && normalized(&left.carrier) == normalized(&right.carrier)
        && normalized(&left.origin) == normalized(&right.origin)
        && normalized(&left.destination) == normalized(&right.destination)
        && normalized(&left.equipment) == normalized(&right.equipment)
}

fn valid_date_window(effective: &str, expiration: Option<&str>) -> bool {
    if effective.trim().is_empty() {
        return false;
    }

    match expiration.map(str::trim).filter(|value| !value.is_empty()) {
        Some(expiration) => effective <= expiration,
        None => true,
    }
}

fn date_windows_overlap(
    left_start: &str,
    left_end: Option<&str>,
    right_start: &str,
    right_end: Option<&str>,
) -> bool {
    let left_end = left_end
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("9999-12-31");
    let right_end = right_end
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("9999-12-31");

    left_start <= right_end && right_start <= left_end
}

fn normalized(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_rates_contract_covers_production_pricing_workspace() {
        let contract = finance_rates_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/finance/rates",
            "GET /api/finance/rates/:rate_id",
            "POST /api/finance/rates",
            "PATCH /api/finance/rates/:rate_id",
            "POST /api/finance/rates/import/validate",
            "POST /api/finance/rates/import",
            "GET /api/finance/rates/export",
        ] {
            assert!(
                contract.routes.contains(&route),
                "missing finance rates contract route {route}"
            );
            assert!(
                route_docs.contains(route),
                "missing finance rates route documentation {route}"
            );
        }

        for permission in [
            "finance.rates.read",
            "finance.rates.write",
            "finance.rates.approve",
            "finance.rates.margin",
            "finance.rates.export",
        ] {
            assert!(
                contract.permissions.contains(&permission),
                "missing finance rates permission {permission}"
            );
            assert!(
                route_docs.contains(permission),
                "missing finance rates permission docs {permission}"
            );
        }

        assert_eq!(contract.csrf_scope, "finance.v1");
        assert!(contract
            .idempotent_routes
            .contains(&"POST /api/finance/rates"));
        assert!(contract
            .idempotent_routes
            .contains(&"POST /api/finance/rates/import"));
        assert!(contract.audit_operations.contains(&"finance_rate_approve"));
        assert!(contract.audit_operations.contains(&"finance_rate_export"));
        assert!(contract.redacted_fields.contains(&"cost_amount"));
        assert!(contract.redacted_fields.contains(&"margin_percent"));
    }

    #[test]
    fn finance_rate_validation_rejects_duplicates_overlaps_and_bad_windows() {
        let existing = vec![FinanceRateIdentity {
            customer: "Atlas Foods".to_string(),
            carrier: "Northwind Logistics".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            equipment: "van".to_string(),
            effective_date: "2026-06-01".to_string(),
            expiration_date: Some("2026-06-30".to_string()),
            approval_state: "approved".to_string(),
            status: "active".to_string(),
        }];

        let duplicate = FinanceRateIdentity {
            customer: "Atlas Foods".to_string(),
            carrier: "Northwind Logistics".to_string(),
            origin: "Dallas, TX".to_string(),
            destination: "Atlanta, GA".to_string(),
            equipment: "van".to_string(),
            effective_date: "2026-06-10".to_string(),
            expiration_date: Some("2026-07-15".to_string()),
            approval_state: "pending".to_string(),
            status: "draft".to_string(),
        };

        let errors = validate_finance_rate_identity(&duplicate, &existing);
        assert!(errors.contains(&"duplicate_lane_rate".to_string()));
        assert!(errors.contains(&"overlapping_active_rate".to_string()));

        let mut invalid_window = duplicate.clone();
        invalid_window.effective_date = "2026-08-01".to_string();
        invalid_window.expiration_date = Some("2026-07-01".to_string());
        assert!(validate_finance_rate_identity(&invalid_window, &[])
            .contains(&"invalid_rate_date_window".to_string()));
    }

    #[test]
    fn finance_rate_redaction_hides_cost_and_margin_without_permission() {
        let mut record = FinanceRatePresentation::example();
        redact_finance_rate_for_margin_permission(&mut record, false);

        assert!(record.cost_amount.is_none());
        assert!(record.margin_percent.is_none());
        assert_eq!(record.redaction_state, "financial_restricted");

        let mut permitted = FinanceRatePresentation::example();
        redact_finance_rate_for_margin_permission(&mut permitted, true);
        assert!(permitted.cost_amount.is_some());
        assert!(permitted.margin_percent.is_some());
        assert_eq!(permitted.redaction_state, "full");
    }
}
