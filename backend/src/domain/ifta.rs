use std::collections::BTreeMap;

use bigdecimal::BigDecimal;
use serde_json::{json, Value};
use uuid::Uuid;

pub struct IftaDomain;

pub const FINANCE_IFTA_READ: &str = "finance.ifta.read";
pub const FINANCE_IFTA_WRITE: &str = "finance.ifta.write";
pub const FINANCE_IFTA_RECALCULATE: &str = "finance.ifta.recalculate";
pub const FINANCE_IFTA_CLOSE: &str = "finance.ifta.close";
pub const FINANCE_IFTA_EXPORT: &str = "finance.ifta.export";
pub const FINANCE_IFTA_RESTRICTED: &str = "finance.ifta.restricted";
pub const FINANCE_IFTA_SUPPORT: &str = "finance.ifta.support";

#[derive(Clone, Debug)]
pub struct IftaPeriodEvidence {
    pub period_id: Uuid,
    pub jurisdiction_miles: Vec<IftaJurisdictionInput>,
    pub fuel_purchases: Vec<Uuid>,
    pub unit_ids: Vec<Uuid>,
    pub trip_evidence_refs: Vec<String>,
    pub closed: bool,
}

#[derive(Clone, Debug)]
pub struct IftaJurisdictionInput {
    pub jurisdiction: String,
    pub miles: BigDecimal,
    pub taxable_gallons: BigDecimal,
    pub tax_rate: BigDecimal,
}

#[derive(Clone, Debug)]
pub struct IftaJurisdictionSummary {
    pub jurisdiction: String,
    pub miles: BigDecimal,
    pub taxable_gallons: BigDecimal,
    pub tax_due: BigDecimal,
}

#[derive(Clone, Debug)]
pub struct IftaPeriodPresentation {
    pub period_id: Uuid,
    pub period_key: String,
    pub unit_count: i32,
    pub driver_count: i32,
    pub total_miles: BigDecimal,
    pub total_fuel_gallons: BigDecimal,
    pub status: String,
}

pub fn finance_ifta_contract() -> String {
    [
        "Browser route: /ifta",
        "Route function: finance_ifta_routes",
        "GET /api/finance/ifta",
        "GET /api/finance/ifta/periods/:period_id",
        "POST /api/finance/ifta/periods",
        "PATCH /api/finance/ifta/periods/:period_id",
        "GET /api/finance/ifta/periods/:period_id/versions",
        "GET /api/finance/ifta/periods/:period_id/support",
        "GET /api/finance/ifta/periods/:period_id/evidence",
        "GET /api/finance/ifta/periods/:period_id/recalculate/preview",
        "GET /api/finance/ifta/periods/:period_id/close/preview",
        "GET /api/finance/ifta/periods/:period_id/filing-package",
        "POST /api/finance/ifta/periods/:period_id/recalculate",
        "POST /api/finance/ifta/periods/:period_id/close",
        "GET /api/finance/ifta/periods/:period_id/export",
        FINANCE_IFTA_READ,
        FINANCE_IFTA_WRITE,
        FINANCE_IFTA_RECALCULATE,
        FINANCE_IFTA_CLOSE,
        FINANCE_IFTA_EXPORT,
        FINANCE_IFTA_RESTRICTED,
        FINANCE_IFTA_SUPPORT,
        "finance.v1",
        "idempotency-key",
        "expected_version",
        "next_cursor",
        "finance_ifta_idempotency_conflict",
        "finance_ifta_idempotency_replay",
        "finance_ifta_invalid_date_range",
        "finance_ifta_period_evidence",
        "finance_ifta_recalculate_preview",
        "finance_ifta_close_preview",
        "finance_ifta_filing_package",
        "finance_ifta_export_empty",
        "export_id",
        "generated_at",
        "large_file",
        "source_counts",
        "skipped_sources",
        "safe_next_action",
        "ifta_evidence_lookup_denied",
        "ifta_role_matrix",
        "normal_operator",
        "finance_manager",
        "compliance_reviewer",
        "restricted_data_user",
        "support_admin",
        "read_only_auditor",
        "finance_ifta_rate_limited",
        "finance_ifta_permission_denied",
        "finance_ifta_support_denied",
        "tenant_isolation_verified",
        "ifta_observability_signals",
        "ifta_runbook_sections",
        "ifta_recovery_workflows",
        "ifta_migration_backfill_readiness_checks",
        "ifta_release_smoke_matrix",
        "ifta_freeze_evidence_matrix",
        "docs/ifta-scope-freeze.md",
        "owner_signoff_required",
        "fuel_transaction",
        "trip_evidence",
        "asset_unit",
        "driver_reference",
        "document_reference",
        "task_reference",
        "exception_queue",
        "finance_ifta_period_amend",
        "finance_ifta_period_duplicate",
        "finance_ifta_period_closed",
        "finance_ifta_period_stale",
        "ifta_restricted",
    ]
    .join("\n")
}

pub fn ifta_period_blockers(period: &IftaPeriodEvidence) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if period.jurisdiction_miles.is_empty()
        || period
            .jurisdiction_miles
            .iter()
            .all(|line| line.miles <= BigDecimal::from(0))
    {
        blockers.push("missing_jurisdiction_miles");
    }
    if period.fuel_purchases.is_empty() {
        blockers.push("missing_fuel_purchases");
    }
    if period.unit_ids.is_empty() {
        blockers.push("missing_vehicle_unit");
    }
    if period
        .trip_evidence_refs
        .iter()
        .all(|value| value.trim().is_empty())
    {
        blockers.push("missing_trip_evidence");
    }
    blockers
}

pub fn ifta_jurisdiction_summary(lines: &[IftaJurisdictionInput]) -> Vec<IftaJurisdictionSummary> {
    let mut summary: BTreeMap<String, (BigDecimal, BigDecimal, BigDecimal)> = BTreeMap::new();
    for line in lines {
        let entry = summary.entry(line.jurisdiction.clone()).or_insert_with(|| {
            (
                BigDecimal::from(0),
                BigDecimal::from(0),
                BigDecimal::from(0),
            )
        });
        entry.0 += line.miles.clone();
        entry.1 += line.taxable_gallons.clone();
        entry.2 += line.taxable_gallons.clone() * line.tax_rate.clone();
    }
    summary
        .into_iter()
        .map(
            |(jurisdiction, (miles, taxable_gallons, tax_due))| IftaJurisdictionSummary {
                jurisdiction,
                miles,
                taxable_gallons,
                tax_due,
            },
        )
        .collect()
}

pub fn redact_ifta_period_for_restricted_permission(
    period: &IftaPeriodPresentation,
    can_view_restricted: bool,
) -> Value {
    json!({
        "period_id": period.period_id,
        "period_key": period.period_key,
        "unit_count": if can_view_restricted { json!(period.unit_count) } else { Value::Null },
        "driver_count": if can_view_restricted { json!(period.driver_count) } else { Value::Null },
        "total_miles": period.total_miles.to_string(),
        "total_fuel_gallons": period.total_fuel_gallons.to_string(),
        "status": period.status,
        "redaction_state": if can_view_restricted { "full" } else { "ifta_restricted" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use uuid::Uuid;

    #[test]
    fn ifta_period_closeout_blocks_missing_trip_fuel_and_vehicle_evidence() {
        let period = IftaPeriodEvidence {
            period_id: Uuid::from_u128(1),
            jurisdiction_miles: vec![],
            fuel_purchases: vec![],
            unit_ids: vec![],
            trip_evidence_refs: vec![],
            closed: false,
        };

        assert_eq!(
            ifta_period_blockers(&period),
            vec![
                "missing_jurisdiction_miles",
                "missing_fuel_purchases",
                "missing_vehicle_unit",
                "missing_trip_evidence"
            ]
        );
    }

    #[test]
    fn ifta_jurisdiction_summary_aggregates_miles_fuel_and_tax_due() {
        let summary = ifta_jurisdiction_summary(&[
            IftaJurisdictionInput {
                jurisdiction: "TX".to_string(),
                miles: BigDecimal::from(100),
                taxable_gallons: BigDecimal::from(10),
                tax_rate: BigDecimal::from(2),
            },
            IftaJurisdictionInput {
                jurisdiction: "TX".to_string(),
                miles: BigDecimal::from(50),
                taxable_gallons: BigDecimal::from(5),
                tax_rate: BigDecimal::from(2),
            },
            IftaJurisdictionInput {
                jurisdiction: "OK".to_string(),
                miles: BigDecimal::from(25),
                taxable_gallons: BigDecimal::from(4),
                tax_rate: BigDecimal::from(1),
            },
        ]);

        assert_eq!(summary.len(), 2);
        assert_eq!(summary[0].jurisdiction, "OK");
        assert_eq!(summary[0].tax_due.to_string(), "4");
        assert_eq!(summary[1].jurisdiction, "TX");
        assert_eq!(summary[1].miles.to_string(), "150");
        assert_eq!(summary[1].tax_due.to_string(), "30");
    }

    #[test]
    fn ifta_redaction_hides_driver_and_unit_without_restricted_permission() {
        let period = IftaPeriodPresentation {
            period_id: Uuid::from_u128(7),
            period_key: "2026-Q2".to_string(),
            unit_count: 4,
            driver_count: 3,
            total_miles: BigDecimal::from(1200),
            total_fuel_gallons: BigDecimal::from(180),
            status: "open".to_string(),
        };

        let redacted = redact_ifta_period_for_restricted_permission(&period, false);
        let full = redact_ifta_period_for_restricted_permission(&period, true);

        assert_eq!(redacted["unit_count"], serde_json::Value::Null);
        assert_eq!(redacted["driver_count"], serde_json::Value::Null);
        assert_eq!(redacted["redaction_state"], "ifta_restricted");
        assert_eq!(full["unit_count"], 4);
        assert_eq!(full["driver_count"], 3);
    }

    #[test]
    fn finance_ifta_contract_lists_routes_permissions_and_closeout_guards() {
        let contract = finance_ifta_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/ifta",
            "GET /api/finance/ifta",
            "GET /api/finance/ifta/periods/:period_id",
            "POST /api/finance/ifta/periods",
            "PATCH /api/finance/ifta/periods/:period_id",
            "GET /api/finance/ifta/periods/:period_id/versions",
            "GET /api/finance/ifta/periods/:period_id/support",
            "GET /api/finance/ifta/periods/:period_id/evidence",
            "GET /api/finance/ifta/periods/:period_id/recalculate/preview",
            "GET /api/finance/ifta/periods/:period_id/close/preview",
            "GET /api/finance/ifta/periods/:period_id/filing-package",
            "POST /api/finance/ifta/periods/:period_id/recalculate",
            "POST /api/finance/ifta/periods/:period_id/close",
            "GET /api/finance/ifta/periods/:period_id/export",
            "finance.ifta.read",
            "finance.ifta.write",
            "finance.ifta.recalculate",
            "finance.ifta.close",
            "finance.ifta.export",
            "finance.ifta.restricted",
            "finance.ifta.support",
            "expected_version",
            "next_cursor",
            "finance_ifta_idempotency_conflict",
            "finance_ifta_idempotency_replay",
            "finance_ifta_invalid_date_range",
            "finance_ifta_period_evidence",
            "finance_ifta_recalculate_preview",
            "finance_ifta_close_preview",
            "finance_ifta_filing_package",
            "finance_ifta_export_empty",
            "export_id",
            "generated_at",
            "large_file",
            "source_counts",
            "skipped_sources",
            "safe_next_action",
            "ifta_evidence_lookup_denied",
            "ifta_role_matrix",
            "normal_operator",
            "finance_manager",
            "compliance_reviewer",
            "restricted_data_user",
            "support_admin",
            "read_only_auditor",
            "finance_ifta_rate_limited",
            "finance_ifta_permission_denied",
            "finance_ifta_support_denied",
            "tenant_isolation_verified",
            "ifta_observability_signals",
            "ifta_runbook_sections",
            "ifta_recovery_workflows",
            "ifta_migration_backfill_readiness_checks",
            "ifta_release_smoke_matrix",
            "ifta_freeze_evidence_matrix",
            "docs/ifta-scope-freeze.md",
            "owner_signoff_required",
            "fuel_transaction",
            "trip_evidence",
            "asset_unit",
            "driver_reference",
            "document_reference",
            "task_reference",
            "exception_queue",
            "finance_ifta_period_amend",
            "finance_ifta_period_duplicate",
            "finance_ifta_period_closed",
            "finance_ifta_period_stale",
            "ifta_restricted",
        ] {
            assert!(
                contract.contains(required),
                "missing IFTA contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing IFTA docs contract {required}"
            );
        }
    }
}
