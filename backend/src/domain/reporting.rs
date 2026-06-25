use chrono::{DateTime, NaiveDate, Utc};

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
    pub source_tables: &'static [&'static str],
    pub metric_fields: &'static [&'static str],
    pub lineage_fields: &'static [&'static str],
    pub lifecycle_statuses: &'static [&'static str],
    pub role_profiles: &'static [FinanceReportingRoleProfile],
    pub retention_class: &'static str,
    pub retention_days: i64,
    pub legal_hold_fields: &'static [&'static str],
    pub governance_audit_operations: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FinanceReportingRoleProfile {
    pub role_key: &'static str,
    pub permissions: &'static [&'static str],
    pub browser_actions: &'static [&'static str],
    pub api_routes: &'static [&'static str],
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
pub const FINANCE_REPORTING_ADMIN: &str = "finance.reporting.admin";
pub const FINANCE_REPORTING_AUDIT_REVIEW: &str = "finance.reporting.audit_review";
pub const FINANCE_REPORT_RETENTION_CLASS: &str = "finance_report_run_7y";
pub const FINANCE_REPORT_RETENTION_DAYS: i64 = 2555;
pub const FINANCE_REPORT_RUN_STATUSES: &[&str] = &[
    "queued",
    "running",
    "canceling",
    "completed",
    "failed",
    "timed_out",
    "expired",
    "cancelled",
];

pub fn finance_reporting_contract() -> FinanceReportingContract {
    FinanceReportingContract {
        browser_route: "/reporting",
        routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "POST /api/finance/reports/presets",
            "PATCH /api/finance/reports/presets/:preset_id",
            "DELETE /api/finance/reports/presets/:preset_id",
            "GET /api/finance/reports/schedules",
            "POST /api/finance/reports/schedules",
            "PATCH /api/finance/reports/schedules/:schedule_id",
            "DELETE /api/finance/reports/schedules/:schedule_id",
            "GET /api/finance/reports/subscriptions",
            "POST /api/finance/reports/subscriptions",
            "PATCH /api/finance/reports/subscriptions/:subscription_id",
            "DELETE /api/finance/reports/subscriptions/:subscription_id",
            "GET /api/finance/reports/shares",
            "POST /api/finance/reports/shares",
            "PATCH /api/finance/reports/shares/:share_id",
            "DELETE /api/finance/reports/shares/:share_id",
            "GET /api/finance/reports/reconciliation",
            "GET /api/finance/reports/:report_key",
            "GET /api/finance/reports/:report_key/metrics",
            "GET /api/finance/reports/:report_key/versions",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/audit",
            "GET /api/finance/reports/runs/:run_id/error-summary",
            "POST /api/finance/reports/runs/:run_id/cancel",
            "POST /api/finance/reports/runs/:run_id/retry",
            "POST /api/finance/reports/runs/:run_id/rerun",
            "GET /api/finance/reports/runs/:run_id/export",
            "POST /api/finance/reports/runs/:run_id/export-review",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject",
            "GET /api/finance/reports/exports",
            "GET /api/finance/reports/exports/:export_id/download",
            "POST /api/finance/reports/exports/:export_id/revoke",
            "POST /api/finance/reports/exports/:export_id/regenerate",
            "GET /api/finance/reports/exports",
            "GET /api/finance/reports/exports/:export_id/download",
            "POST /api/finance/reports/exports/:export_id/revoke",
            "POST /api/finance/reports/exports/:export_id/regenerate",
        ],
        permissions: &[
            FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RUN,
            FINANCE_REPORTING_EXPORT,
            FINANCE_REPORTING_RESTRICTED,
            FINANCE_REPORTING_ADMIN,
            FINANCE_REPORTING_AUDIT_REVIEW,
        ],
        csrf_scope: "finance.v1",
        idempotent_routes: &["POST /api/finance/reports/:report_key/run"],
        audit_operations: &[
            "finance_report_catalog_read",
            "finance_report_detail_read",
            "finance_report_metrics_read",
            "finance_report_versions_read",
            "finance_report_presets_read",
            "finance_report_preset_created",
            "finance_report_preset_updated",
            "finance_report_preset_deleted",
            "finance_report_schedules_read",
            "finance_report_schedule_created",
            "finance_report_schedule_updated",
            "finance_report_schedule_deleted",
            "finance_report_subscriptions_read",
            "finance_report_subscription_created",
            "finance_report_subscription_updated",
            "finance_report_subscription_deleted",
            "finance_report_shares_read",
            "finance_report_share_created",
            "finance_report_share_updated",
            "finance_report_share_revoked",
            "finance_report_reconciliation_read",
            "finance_report_run_audit_read",
            "finance_report_run",
            "finance_report_cancel",
            "finance_report_retry",
            "finance_report_rerun",
            "finance_report_error_summary_read",
            "finance_report_export",
            "finance_report_export_denied",
            "finance_report_export_review_requested",
            "finance_report_export_review_approved",
            "finance_report_export_review_rejected",
            "finance_report_exports_read",
            "finance_report_export_revoked",
            "finance_report_export_regenerated",
            "finance_report_permission_denied",
            "finance_report_purge_evaluated",
            "finance_report_purge_denied",
            "finance_report_retention_override",
            "finance_report_legal_hold_placed",
            "finance_report_legal_hold_released",
        ],
        redacted_fields: &[
            "revenue_amount",
            "cost_amount",
            "margin_amount",
            "margin_percent",
            "fuel_amount",
            "ifta_tax_due",
            "filters",
        ],
        stable_errors: &[
            "authentication_required",
            "missing_company_scope",
            "forbidden",
            "finance_csrf_required",
            "finance_idempotency_required",
            "finance_report_idempotency_conflict",
            "finance_report_not_found",
            "finance_report_run_not_found",
            "finance_report_invalid_date_range",
            "finance_report_date_range_too_broad",
            "finance_report_incomplete_source_boundary",
            "finance_report_restricted",
            "finance_report_filter_invalid",
            "finance_report_preset_invalid",
            "finance_report_preset_conflict",
            "finance_report_preset_not_found",
            "finance_report_preset_unavailable",
            "finance_report_schedule_invalid",
            "finance_report_schedule_conflict",
            "finance_report_schedule_not_found",
            "finance_report_schedule_unavailable",
            "finance_report_subscription_invalid",
            "finance_report_subscription_conflict",
            "finance_report_subscription_not_found",
            "finance_report_subscription_unavailable",
            "finance_report_share_invalid",
            "finance_report_share_conflict",
            "finance_report_share_not_found",
            "finance_report_share_unavailable",
            "finance_report_limit_invalid",
            "finance_report_status_invalid",
            "finance_report_cursor_invalid",
            "finance_report_export_not_permitted",
            "finance_report_export_not_found",
            "finance_report_export_not_ready",
            "finance_report_export_review_required",
            "finance_report_export_review_rejected",
            "finance_report_export_review_not_found",
            "finance_report_export_review_failed",
            "finance_report_export_format_unsupported",
            "finance_report_expired_export_blocked",
            "finance_report_export_management_failed",
            "finance_report_rate_limited",
            "finance_report_timeout",
            "finance_report_row_limit_exceeded",
            "finance_report_source_row_limit_exceeded",
            "finance_report_run_failed",
            "finance_report_cancel_failed",
            "finance_report_retry_not_allowed",
            "finance_report_error_summary_unavailable",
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
        source_tables: &[
            "loads",
            "documents",
            "finance_accounting_invoices",
            "finance_accounting_credit_memos",
            "finance_accounting_statements",
            "finance_accounting_collections",
            "finance_accounting_tax_fee_policy",
            "finance_accounting_currency_policy",
            "finance_accounting_revenue_recognition_policy",
            "finance_accounting_gl_mapping",
            "finance_accounting_invoice_numbering_policy",
            "finance_accounting_customer_billing_profiles",
            "finance_accounting_remittance_policy",
            "finance_accounting_adjustments",
            "finance_accounting_invoice_revisions",
            "finance_accounting_refunds",
            "finance_accounting_customer_portal_exposure",
            "finance_accounting_dashboard",
            "finance_accounting_data_quality",
            "finance_accounting_billing_readiness",
            "finance_accounting_sync_reconciliation",
            "finance_accounting_notifications",
            "finance_accounting_role_views",
            "finance_carrier_payments",
            "finance_fuel_transactions",
            "finance_ifta_periods",
            "search_audit_log",
        ],
        metric_fields: &[
            "load_count",
            "document_count",
            "audit_event_count",
            "invoice_count",
            "billing_ready_invoice_count",
            "billing_hold_invoice_count",
            "carrier_payment_count",
            "fuel_transaction_count",
            "ifta_period_count",
            "revenue_amount",
            "cost_amount",
            "margin_amount",
            "margin_percent",
            "fuel_amount",
            "fuel_gallons",
            "ifta_tax_due",
            "ifta_miles",
            "ifta_gallons",
            "currency_code",
            "input_row_count",
            "included_row_count",
            "excluded_row_count",
            "exclusion_reasons",
        ],
        lineage_fields: &[
            "source_lineage",
            "as_of_timestamp",
            "source_refresh_timestamp",
            "accounting_cutoff",
            "timezone",
            "closed_period_status",
            "period_lock_rules",
            "currency_code",
            "generated_from",
            "freshness",
            "reconciliation",
        ],
        lifecycle_statuses: FINANCE_REPORT_RUN_STATUSES,
        role_profiles: FINANCE_REPORTING_ROLE_PROFILES,
        retention_class: FINANCE_REPORT_RETENTION_CLASS,
        retention_days: FINANCE_REPORT_RETENTION_DAYS,
        legal_hold_fields: &[
            "retention_class",
            "purge_eligible_after",
            "legal_hold_active",
            "legal_hold_reason",
            "legal_hold_placed_at",
            "legal_hold_placed_by_user_id",
            "legal_hold_released_at",
            "legal_hold_released_by_user_id",
        ],
        governance_audit_operations: &[
            "finance_report_purge_evaluated",
            "finance_report_purge_denied",
            "finance_report_retention_override",
            "finance_report_legal_hold_placed",
            "finance_report_legal_hold_released",
        ],
    }
}

pub const FINANCE_REPORTING_ROLE_PROFILES: &[FinanceReportingRoleProfile] = &[
    FinanceReportingRoleProfile {
        role_key: "reporting_read",
        permissions: &[FINANCE_REPORTING_READ],
        browser_actions: &["view_catalog", "view_run_history", "view_run_detail"],
        api_routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "GET /api/finance/reports/:report_key",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/error-summary",
        ],
    },
    FinanceReportingRoleProfile {
        role_key: "reporting_runner",
        permissions: &[FINANCE_REPORTING_READ, FINANCE_REPORTING_RUN],
        browser_actions: &["view_catalog", "view_run_history", "run_report"],
        api_routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "POST /api/finance/reports/presets",
            "PATCH /api/finance/reports/presets/:preset_id",
            "DELETE /api/finance/reports/presets/:preset_id",
            "GET /api/finance/reports/:report_key",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/error-summary",
            "POST /api/finance/reports/runs/:run_id/cancel",
            "POST /api/finance/reports/runs/:run_id/retry",
            "POST /api/finance/reports/runs/:run_id/rerun",
        ],
    },
    FinanceReportingRoleProfile {
        role_key: "reporting_exporter",
        permissions: &[
            FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RUN,
            FINANCE_REPORTING_EXPORT,
        ],
        browser_actions: &["view_catalog", "view_run_history", "run_report", "export_csv"],
        api_routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "POST /api/finance/reports/presets",
            "PATCH /api/finance/reports/presets/:preset_id",
            "DELETE /api/finance/reports/presets/:preset_id",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/error-summary",
            "POST /api/finance/reports/runs/:run_id/cancel",
            "POST /api/finance/reports/runs/:run_id/retry",
            "POST /api/finance/reports/runs/:run_id/rerun",
            "GET /api/finance/reports/runs/:run_id/export",
            "POST /api/finance/reports/runs/:run_id/export-review",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject",
            "GET /api/finance/reports/exports",
            "GET /api/finance/reports/exports/:export_id/download",
            "POST /api/finance/reports/exports/:export_id/revoke",
            "POST /api/finance/reports/exports/:export_id/regenerate",
        ],
    },
    FinanceReportingRoleProfile {
        role_key: "reporting_restricted_finance",
        permissions: &[
            FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RUN,
            FINANCE_REPORTING_EXPORT,
            FINANCE_REPORTING_RESTRICTED,
        ],
        browser_actions: &[
            "view_catalog",
            "view_restricted_reports",
            "run_restricted_report",
            "export_restricted_csv",
        ],
        api_routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "POST /api/finance/reports/presets",
            "PATCH /api/finance/reports/presets/:preset_id",
            "DELETE /api/finance/reports/presets/:preset_id",
            "GET /api/finance/reports/:report_key",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/error-summary",
            "POST /api/finance/reports/runs/:run_id/cancel",
            "POST /api/finance/reports/runs/:run_id/retry",
            "POST /api/finance/reports/runs/:run_id/rerun",
            "GET /api/finance/reports/runs/:run_id/export",
            "POST /api/finance/reports/runs/:run_id/export-review",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject",
            "GET /api/finance/reports/exports",
            "GET /api/finance/reports/exports/:export_id/download",
            "POST /api/finance/reports/exports/:export_id/revoke",
            "POST /api/finance/reports/exports/:export_id/regenerate",
        ],
    },
    FinanceReportingRoleProfile {
        role_key: "reporting_admin",
        permissions: &[
            FINANCE_REPORTING_READ,
            FINANCE_REPORTING_RUN,
            FINANCE_REPORTING_EXPORT,
            FINANCE_REPORTING_RESTRICTED,
            FINANCE_REPORTING_ADMIN,
        ],
        browser_actions: &[
            "view_catalog",
            "run_report",
            "export_csv",
            "manage_retention_policy",
            "review_governance_evidence",
        ],
        api_routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "POST /api/finance/reports/presets",
            "PATCH /api/finance/reports/presets/:preset_id",
            "DELETE /api/finance/reports/presets/:preset_id",
            "GET /api/finance/reports/:report_key",
            "POST /api/finance/reports/:report_key/run",
            "GET /api/finance/reports/runs/:run_id",
            "GET /api/finance/reports/runs/:run_id/error-summary",
            "POST /api/finance/reports/runs/:run_id/cancel",
            "POST /api/finance/reports/runs/:run_id/retry",
            "POST /api/finance/reports/runs/:run_id/rerun",
            "GET /api/finance/reports/runs/:run_id/export",
            "POST /api/finance/reports/runs/:run_id/export-review",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve",
            "POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject",
            "GET /api/finance/reports/exports",
            "GET /api/finance/reports/exports/:export_id/download",
            "POST /api/finance/reports/exports/:export_id/revoke",
            "POST /api/finance/reports/exports/:export_id/regenerate",
        ],
    },
    FinanceReportingRoleProfile {
        role_key: "reporting_audit_reviewer",
        permissions: &[FINANCE_REPORTING_READ, FINANCE_REPORTING_AUDIT_REVIEW],
        browser_actions: &[
            "view_catalog",
            "view_run_history",
            "review_audit_evidence",
            "review_legal_hold_state",
        ],
        api_routes: &[
            "GET /api/finance/reports",
            "GET /api/finance/reports/presets",
            "GET /api/finance/reports/:report_key",
            "GET /api/finance/reports/runs/:run_id",
        ],
    },
];

pub fn finance_report_run_status_is_valid(status: &str) -> bool {
    FINANCE_REPORT_RUN_STATUSES.contains(&status.trim())
}

pub fn finance_report_run_transition_is_valid(from: &str, to: &str) -> bool {
    matches!(
        (from.trim(), to.trim()),
        ("queued", "running")
            | ("queued", "cancelled")
            | ("queued", "canceling")
            | ("canceling", "cancelled")
            | ("running", "completed")
            | ("running", "failed")
            | ("running", "cancelled")
            | ("running", "canceling")
            | ("running", "timed_out")
            | ("completed", "expired")
            | ("failed", "expired")
            | ("timed_out", "expired")
            | ("completed", "completed")
            | ("failed", "failed")
            | ("timed_out", "timed_out")
            | ("expired", "expired")
            | ("cancelled", "cancelled")
    )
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

pub fn finance_report_role_includes_restricted(role_key: &str) -> bool {
    FINANCE_REPORTING_ROLE_PROFILES
        .iter()
        .find(|role| role.role_key == role_key.trim())
        .is_some_and(|role| role.permissions.contains(&FINANCE_REPORTING_RESTRICTED))
}

pub fn finance_report_run_is_expired_for_export(
    status: &str,
    expired_by_policy: bool,
    expires_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> bool {
    status.trim() == "expired" || expired_by_policy || expires_at.is_some_and(|value| value <= now)
}

pub fn finance_report_run_purge_blockers(
    legal_hold_active: bool,
    purge_eligible_after: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if legal_hold_active {
        blockers.push("legal_hold_active");
    }
    if purge_eligible_after.map_or(true, |value| value > now) {
        blockers.push("retention_period_active");
    }
    blockers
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
            "finance.reporting.admin",
            "finance.reporting.audit_review",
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
        assert!(contract.audit_operations.contains(&"finance_report_export_denied"));
        for code in [
            "finance_report_run_not_found",
            "finance_report_export_format_unsupported",
            "finance_report_filter_invalid",
            "finance_report_limit_invalid",
            "finance_report_cursor_invalid",
        ] {
            assert!(
                contract.stable_errors.contains(&code),
                "missing stable reporting error {code}"
            );
        }
        assert!(contract.redacted_fields.contains(&"margin_amount"));
        assert!(contract.redacted_fields.contains(&"fuel_amount"));
        assert!(contract.redacted_fields.contains(&"filters"));
        assert!(contract.source_tables.contains(&"finance_accounting_invoices"));
        assert!(contract.source_tables.contains(&"finance_carrier_payments"));
        assert!(contract.source_tables.contains(&"finance_fuel_transactions"));
        assert!(contract.source_tables.contains(&"finance_ifta_periods"));
        assert!(contract.metric_fields.contains(&"input_row_count"));
        assert!(contract.lineage_fields.contains(&"source_lineage"));
        assert!(contract.lifecycle_statuses.contains(&"queued"));
        assert!(contract.lifecycle_statuses.contains(&"cancelled"));
        assert_eq!(contract.retention_class, "finance_report_run_7y");
        assert_eq!(contract.retention_days, 2555);
        assert!(contract.legal_hold_fields.contains(&"legal_hold_active"));
        assert!(contract.legal_hold_fields.contains(&"purge_eligible_after"));
        assert!(contract
            .governance_audit_operations
            .contains(&"finance_report_purge_denied"));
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

    #[test]
    fn finance_reporting_run_lifecycle_statuses_and_transitions_are_bounded() {
        for status in [
            "queued",
            "running",
            "completed",
            "failed",
            "expired",
            "cancelled",
        ] {
            assert!(finance_report_run_status_is_valid(status));
        }

        assert!(finance_report_run_transition_is_valid("queued", "running"));
        assert!(finance_report_run_transition_is_valid("running", "completed"));
        assert!(finance_report_run_transition_is_valid("completed", "expired"));
        assert!(!finance_report_run_transition_is_valid("completed", "running"));
        assert!(!finance_report_run_status_is_valid("pending"));
        assert!(!finance_report_run_status_is_valid("deleted"));
    }

    #[test]
    fn finance_reporting_governance_roles_do_not_grant_restricted_broadly() {
        let contract = finance_reporting_contract();

        for role_key in [
            "reporting_read",
            "reporting_runner",
            "reporting_exporter",
            "reporting_audit_reviewer",
        ] {
            assert!(
                !finance_report_role_includes_restricted(role_key),
                "{role_key} must not grant restricted finance values"
            );
        }

        assert!(finance_report_role_includes_restricted(
            "reporting_restricted_finance"
        ));
        assert!(finance_report_role_includes_restricted("reporting_admin"));
        assert!(contract
            .role_profiles
            .iter()
            .any(|role| role.role_key == "reporting_audit_reviewer"
                && role.browser_actions.contains(&"review_legal_hold_state")));
    }

    #[test]
    fn finance_reporting_governance_purge_and_expired_export_policy_is_bounded() {
        let now = Utc::now();
        let future = now + chrono::Duration::days(1);
        let past = now - chrono::Duration::days(1);

        assert_eq!(
            finance_report_run_purge_blockers(true, Some(past), now),
            vec!["legal_hold_active"]
        );
        assert_eq!(
            finance_report_run_purge_blockers(false, Some(future), now),
            vec!["retention_period_active"]
        );
        assert!(finance_report_run_purge_blockers(false, Some(past), now).is_empty());

        assert!(finance_report_run_is_expired_for_export(
            "completed",
            false,
            Some(past),
            now
        ));
        assert!(finance_report_run_is_expired_for_export(
            "expired",
            false,
            Some(future),
            now
        ));
        assert!(!finance_report_run_is_expired_for_export(
            "completed",
            false,
            Some(future),
            now
        ));
    }
}
