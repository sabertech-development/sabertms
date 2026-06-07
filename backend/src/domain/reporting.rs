use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FinanceReportingContract {
    pub browser_route: &'static str,
    pub routes: &'static [&'static str],
    pub permissions: &'static [&'static str],
    pub csrf_scope: &'static str,
    pub idempotent_routes: &'static [&'static str],
    pub audit_operations: &'static [&'static str],
    pub redacted_fields: &'static [&'static str],
    pub stable_errors: &'static [&'static str],
    pub report_keys: &'static [&'static str],
    pub export_formats: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinanceReportRow {
    pub label: String,
    pub revenue_amount: Option<String>,
    pub cost_amount: Option<String>,
    pub margin_amount: Option<String>,
    pub margin_percent: Option<String>,
    pub load_count: i64,
    pub redaction_state: String,
}

pub struct ReportingDomain;

pub const FINANCE_REPORTING_READ: &str = "finance.reporting.read";
pub const FINANCE_REPORTING_RUN: &str = "finance.reporting.run";
pub const FINANCE_REPORTING_EXPORT: &str = "finance.reporting.export";
pub const FINANCE_REPORTING_RESTRICTED: &str = "finance.reporting.restricted";

pub fn finance_reporting_contract() -> FinanceReportingContract {
    FinanceReportingContract {
        browser_route: "/reporting",
        routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/:report_key",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/export",
        ],
        permissions: &[
            FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RUN,
            FINANCE_REPORTING_EXPORT,
            FINANCE_REPORTING_RESTRICTED,
        ],
        csrf_scope: "finance.v1",
        idempotent_routes: &["POST /api/finance/reports/:report_key/run"],
        audit_operations: &[
            "finance_report_catalog_read",
            "finance_report_detail_read",
            "finance_report_run",
            "finance_report_export",
            "finance_report_permission_denied",
        ],
        redacted_fields: &[
            "revenue_amount",
            "cost_amount",
            "margin_amount",
            "margin_percent",
        ],
        stable_errors: &[
            "authentication_required",
            "missing_company_scope",
            "forbidden",
            "finance_csrf_required",
            "finance_idempotency_required",
            "finance_report_not_found",
            "finance_report_invalid_date_range",
            "finance_report_date_range_too_broad",
            "finance_report_restricted",
            "finance_report_export_not_permitted",
            "finance_report_run_failed",
            "finance_report_export_failed",
            "finance_report_audit_failed",
            "database_unconfigured",
        ],
        report_keys: &[
            "load_revenue",
            "carrier_cost",
            "margin_summary",
            "fuel_ifta",
            "document_billing",
            "audit_activity",
        ],
        export_formats: &["csv", "xlsx", "pdf"],
    }
}

pub fn validate_report_date_range(
    date_from: &str,
    date_to: &str,
    max_days: i64,
) -> Result<(), &'static str> {
    let from = parse_date(date_from).ok_or("finance_report_invalid_date_range")?;
    let to = parse_date(date_to).ok_or("finance_report_invalid_date_range")?;

    if to < from {
        return Err("finance_report_invalid_date_range");
    }

    if (to - from).num_days() > max_days {
        return Err("finance_report_date_range_too_broad");
    }

    Ok(())
}

pub fn report_requires_restricted_permission(report_key: &str) -> bool {
    matches!(
        report_key.trim(),
        "load_revenue" | "carrier_cost" | "margin_summary" | "fuel_ifta"
    )
}

pub fn redact_report_row(row: &mut FinanceReportRow, can_view_restricted: bool) {
    if can_view_restricted {
        row.redaction_state = "full".to_string();
    } else {
        row.revenue_amount = None;
        row.cost_amount = None;
        row.margin_amount = None;
        row.margin_percent = None;
        row.redaction_state = "financial_restricted".to_string();
    }
}

impl FinanceReportRow {
    pub fn example() -> Self {
        Self {
            label: "June Loads".to_string(),
            revenue_amount: Some("12000.00".to_string()),
            cost_amount: Some("9000.00".to_string()),
            margin_amount: Some("3000.00".to_string()),
            margin_percent: Some("25.00".to_string()),
            load_count: 6,
            redaction_state: "full".to_string(),
        }
    }
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finance_reporting_contract_covers_catalog_runs_exports_and_docs() {
        let contract = finance_reporting_contract();
        let route_docs = include_str!("../../../apiroutes.md");

        for route in [
            "GET /api/finance/reports",
            "GET /api/finance/reports/:report_key",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/export",
        ] {
            assert!(contract.routes.contains(&route), "missing route {route}");
            assert!(route_docs.contains(route), "missing route docs {route}");
        }

        for permission in [
            "finance.reporting.read",
            "finance.reporting.run",
            "finance.reporting.export",
            "finance.reporting.restricted",
        ] {
            assert!(
                contract.permissions.contains(&permission),
                "missing permission {permission}"
            );
            assert!(
                route_docs.contains(permission),
                "missing permission docs {permission}"
            );
        }

        assert_eq!(contract.csrf_scope, "finance.v1");
        assert!(contract
            .idempotent_routes
            .contains(&"POST /api/finance/reports/:report_key/run"));
        assert!(contract.audit_operations.contains(&"finance_report_run"));
        assert!(contract.redacted_fields.contains(&"margin_amount"));
    }

    #[test]
    fn finance_reporting_date_bounds_reject_broad_or_reversed_runs() {
        assert!(validate_report_date_range("2026-06-01", "2026-06-30", 366).is_ok());
        assert_eq!(
            validate_report_date_range("2026-07-01", "2026-06-01", 366),
            Err("finance_report_invalid_date_range")
        );
        assert_eq!(
            validate_report_date_range("2025-01-01", "2026-06-07", 366),
            Err("finance_report_date_range_too_broad")
        );
    }

    #[test]
    fn finance_reporting_redacts_restricted_financial_fields_without_permission() {
        let mut row = FinanceReportRow::example();
        redact_report_row(&mut row, false);

        assert!(row.cost_amount.is_none());
        assert!(row.margin_amount.is_none());
        assert_eq!(row.redaction_state, "financial_restricted");

        let mut permitted = FinanceReportRow::example();
        redact_report_row(&mut permitted, true);
        assert!(permitted.cost_amount.is_some());
        assert!(permitted.margin_amount.is_some());
        assert_eq!(permitted.redaction_state, "full");
    }
}
