use std::collections::HashSet;

use bigdecimal::BigDecimal;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

pub struct FuelDomain;

pub const FINANCE_FUEL_READ: &str = "finance.fuel.read";
pub const FINANCE_FUEL_WRITE: &str = "finance.fuel.write";
pub const FINANCE_FUEL_IMPORT: &str = "finance.fuel.import";
pub const FINANCE_FUEL_EXPORT: &str = "finance.fuel.export";
pub const FINANCE_FUEL_RESTRICTED: &str = "finance.fuel.restricted";

#[derive(Clone, Debug)]
pub struct FuelTransactionEvidence {
    pub fuel_id: Uuid,
    pub fuel_card_transaction_id: Option<String>,
    pub unit_id: Option<Uuid>,
    pub driver_id: Option<Uuid>,
    pub load_id: Option<Uuid>,
    pub jurisdiction: Option<String>,
    pub gallons: BigDecimal,
    pub duplicate: bool,
    pub receipt_attached: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelImportRowValidation {
    pub row_number: usize,
    pub transaction_id: Option<String>,
    pub unit_number: Option<String>,
    pub gallons: Option<String>,
    pub jurisdiction: Option<String>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct FuelTransactionPresentation {
    pub fuel_id: Uuid,
    pub transaction_number: String,
    pub unit_number: Option<String>,
    pub driver_name: Option<String>,
    pub fuel_card_last_four: Option<String>,
    pub gallons: BigDecimal,
    pub total_amount: BigDecimal,
    pub status: String,
}

pub fn finance_fuel_contract() -> String {
    [
        "Browser route: /fuel",
        "Route function: finance_fuel_routes",
        "GET /api/finance/fuel",
        "GET /api/finance/fuel/:fuel_id",
        "POST /api/finance/fuel/import/validate",
        "POST /api/finance/fuel/import",
        "PATCH /api/finance/fuel/:fuel_id",
        "GET /api/finance/fuel/export",
        FINANCE_FUEL_READ,
        FINANCE_FUEL_WRITE,
        FINANCE_FUEL_IMPORT,
        FINANCE_FUEL_EXPORT,
        FINANCE_FUEL_RESTRICTED,
        "finance.v1",
        "idempotency-key",
        "finance_fuel_duplicate_transaction",
        "finance_fuel_import_validation_failed",
        "fuel_restricted",
    ]
    .join("\n")
}

pub fn fuel_transaction_blockers(transaction: &FuelTransactionEvidence) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if transaction.duplicate {
        blockers.push("duplicate_fuel_transaction");
    }
    if transaction.unit_id.is_none() {
        blockers.push("missing_unit_match");
    }
    if transaction.load_id.is_none() {
        blockers.push("missing_load_match");
    }
    if transaction
        .jurisdiction
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
    {
        blockers.push("missing_ifta_jurisdiction");
    }
    if transaction.gallons <= BigDecimal::from(0) {
        blockers.push("missing_fuel_gallons");
    }
    if !transaction.receipt_attached {
        blockers.push("missing_receipt_evidence");
    }
    blockers
}

pub fn validate_fuel_import_rows(csv: &str) -> Vec<FuelImportRowValidation> {
    let mut seen = HashSet::new();
    csv.lines()
        .skip(1)
        .enumerate()
        .filter_map(|(index, line)| {
            let cells: Vec<_> = line.split(',').map(str::trim).collect();
            if cells.iter().all(|cell| cell.is_empty()) {
                return None;
            }
            let transaction_id = blank_none(cells.first().copied());
            let unit_number = blank_none(cells.get(1).copied());
            let gallons = blank_none(cells.get(2).copied());
            let jurisdiction = blank_none(cells.get(3).copied());
            let mut errors = Vec::new();
            if let Some(id) = &transaction_id {
                if !seen.insert(id.to_ascii_lowercase()) {
                    errors.push("duplicate_transaction_id".to_string());
                }
            } else {
                errors.push("missing_transaction_id".to_string());
            }
            if unit_number.is_none() {
                errors.push("missing_unit".to_string());
            }
            if gallons
                .as_deref()
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| *value > 0.0)
                .is_none()
            {
                errors.push("missing_gallons".to_string());
            }
            if jurisdiction.is_none() {
                errors.push("missing_jurisdiction".to_string());
            }
            Some(FuelImportRowValidation {
                row_number: index + 2,
                transaction_id,
                unit_number,
                gallons,
                jurisdiction,
                errors,
            })
        })
        .collect()
}

pub fn redact_fuel_transaction_for_restricted_permission(
    transaction: &FuelTransactionPresentation,
    can_view_restricted: bool,
) -> Value {
    json!({
        "fuel_id": transaction.fuel_id,
        "transaction_number": transaction.transaction_number,
        "unit_number": transaction.unit_number,
        "driver_name": if can_view_restricted { json!(transaction.driver_name) } else { Value::Null },
        "fuel_card_last_four": if can_view_restricted { json!(transaction.fuel_card_last_four) } else { Value::Null },
        "gallons": transaction.gallons.to_string(),
        "total_amount": if can_view_restricted { json!(transaction.total_amount.to_string()) } else { Value::Null },
        "status": transaction.status,
        "redaction_state": if can_view_restricted { "full" } else { "fuel_restricted" }
    })
}

fn blank_none(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use uuid::Uuid;

    #[test]
    fn fuel_transaction_blocks_duplicate_unmatched_and_missing_ifta_fields() {
        let transaction = FuelTransactionEvidence {
            fuel_id: Uuid::from_u128(1),
            fuel_card_transaction_id: Some("CARD-1".to_string()),
            unit_id: None,
            driver_id: None,
            load_id: None,
            jurisdiction: None,
            gallons: BigDecimal::from(0),
            duplicate: true,
            receipt_attached: false,
        };

        assert_eq!(
            fuel_transaction_blockers(&transaction),
            vec![
                "duplicate_fuel_transaction",
                "missing_unit_match",
                "missing_load_match",
                "missing_ifta_jurisdiction",
                "missing_fuel_gallons",
                "missing_receipt_evidence"
            ]
        );
    }

    #[test]
    fn fuel_import_validation_reports_rows_without_creating_transactions() {
        let rows = validate_fuel_import_rows("transaction_id,unit,gallons,jurisdiction\nTXN-1,TRK-1,42.5,TX\nTXN-1,TRK-2,12,OK\nTXN-3,,0,");

        assert_eq!(rows.len(), 3);
        assert!(rows[0].errors.is_empty());
        assert!(rows[1]
            .errors
            .contains(&"duplicate_transaction_id".to_string()));
        assert!(rows[2].errors.contains(&"missing_unit".to_string()));
        assert!(rows[2].errors.contains(&"missing_gallons".to_string()));
        assert!(rows[2].errors.contains(&"missing_jurisdiction".to_string()));
    }

    #[test]
    fn fuel_redaction_hides_card_driver_and_amount_without_permission() {
        let presentation = FuelTransactionPresentation {
            fuel_id: Uuid::from_u128(5),
            transaction_number: "TXN-5".to_string(),
            unit_number: Some("TRK-5".to_string()),
            driver_name: Some("Driver One".to_string()),
            fuel_card_last_four: Some("4242".to_string()),
            gallons: BigDecimal::from(50),
            total_amount: BigDecimal::from(225),
            status: "matched".to_string(),
        };

        let redacted = redact_fuel_transaction_for_restricted_permission(&presentation, false);
        let full = redact_fuel_transaction_for_restricted_permission(&presentation, true);

        assert_eq!(redacted["driver_name"], serde_json::Value::Null);
        assert_eq!(redacted["fuel_card_last_four"], serde_json::Value::Null);
        assert_eq!(redacted["total_amount"], serde_json::Value::Null);
        assert_eq!(redacted["redaction_state"], "fuel_restricted");
        assert_eq!(full["driver_name"], "Driver One");
        assert_eq!(full["fuel_card_last_four"], "4242");
        assert_eq!(full["total_amount"], "225");
    }

    #[test]
    fn finance_fuel_contract_lists_routes_permissions_and_import_guards() {
        let contract = finance_fuel_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/fuel",
            "GET /api/finance/fuel",
            "GET /api/finance/fuel/:fuel_id",
            "POST /api/finance/fuel/import/validate",
            "POST /api/finance/fuel/import",
            "PATCH /api/finance/fuel/:fuel_id",
            "GET /api/finance/fuel/export",
            "finance.fuel.read",
            "finance.fuel.write",
            "finance.fuel.import",
            "finance.fuel.export",
            "finance.fuel.restricted",
            "finance_fuel_duplicate_transaction",
            "finance_fuel_import_validation_failed",
            "fuel_restricted",
        ] {
            assert!(
                contract.contains(required),
                "missing Fuel contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing Fuel docs contract {required}"
            );
        }
    }
}
