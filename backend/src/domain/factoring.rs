use bigdecimal::BigDecimal;
use serde_json::{json, Value};
use uuid::Uuid;

pub struct FactoringDomain;

pub const FINANCE_FACTORING_READ: &str = "finance.factoring.read";
pub const FINANCE_FACTORING_WRITE: &str = "finance.factoring.write";
pub const FINANCE_FACTORING_FUNDING: &str = "finance.factoring.funding";
pub const FINANCE_FACTORING_EXPORT: &str = "finance.factoring.export";
pub const FINANCE_FACTORING_RESTRICTED: &str = "finance.factoring.restricted";

#[derive(Clone, Debug)]
pub struct FactoringEligibilityPacket {
    pub submission_id: Uuid,
    pub factor_name: Option<String>,
    pub invoice_ids: Vec<Uuid>,
    pub invoice_amount: BigDecimal,
    pub document_packet_refs: Vec<String>,
    pub funding_status: String,
}

#[derive(Clone, Debug)]
pub struct FactoringSubmissionPresentation {
    pub submission_id: Uuid,
    pub batch_key: String,
    pub factor_name: String,
    pub factor_account_ref: Option<String>,
    pub invoice_amount: BigDecimal,
    pub advance_amount: BigDecimal,
    pub reserve_amount: BigDecimal,
    pub funding_status: String,
}

pub fn finance_factoring_contract() -> String {
    [
        "Browser route: /factoring",
        "Route function: finance_factoring_routes",
        "GET /api/finance/factoring",
        "GET /api/finance/factoring/:factoring_id",
        "POST /api/finance/factoring/submissions",
        "PATCH /api/finance/factoring/submissions/:submission_id",
        "POST /api/finance/factoring/submissions/:submission_id/send",
        "GET /api/finance/factoring/export",
        FINANCE_FACTORING_READ,
        FINANCE_FACTORING_WRITE,
        FINANCE_FACTORING_FUNDING,
        FINANCE_FACTORING_EXPORT,
        FINANCE_FACTORING_RESTRICTED,
        "finance.v1",
        "idempotency-key",
        "finance_factoring_duplicate_batch",
        "finance_factoring_funding_state",
    ]
    .join("\n")
}

pub fn factoring_eligibility_blockers(packet: &FactoringEligibilityPacket) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if packet
        .factor_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_none()
    {
        blockers.push("missing_factor_configuration");
    }
    if packet.invoice_ids.is_empty() {
        blockers.push("missing_eligible_invoices");
    }
    if packet.document_packet_refs.is_empty() {
        blockers.push("missing_document_packet");
    }
    if packet.invoice_amount <= BigDecimal::from(0) {
        blockers.push("missing_invoice_amount");
    }
    blockers
}

pub fn redact_factoring_for_restricted_permission(
    submission: &FactoringSubmissionPresentation,
    can_view_restricted: bool,
) -> Value {
    json!({
        "submission_id": submission.submission_id,
        "batch_key": submission.batch_key,
        "factor_name": submission.factor_name,
        "factor_account_ref": if can_view_restricted { json!(submission.factor_account_ref) } else { Value::Null },
        "invoice_amount": submission.invoice_amount.to_string(),
        "advance_amount": if can_view_restricted { json!(submission.advance_amount.to_string()) } else { Value::Null },
        "reserve_amount": if can_view_restricted { json!(submission.reserve_amount.to_string()) } else { Value::Null },
        "funding_status": submission.funding_status,
        "redaction_state": if can_view_restricted { "full" } else { "funding_restricted" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use uuid::Uuid;

    #[test]
    fn factoring_eligibility_blocks_missing_factor_invoices_documents_and_amounts() {
        let packet = FactoringEligibilityPacket {
            submission_id: Uuid::from_u128(1),
            factor_name: None,
            invoice_ids: Vec::new(),
            invoice_amount: BigDecimal::from(0),
            document_packet_refs: Vec::new(),
            funding_status: "draft".to_string(),
        };

        assert_eq!(
            factoring_eligibility_blockers(&packet),
            vec![
                "missing_factor_configuration",
                "missing_eligible_invoices",
                "missing_document_packet",
                "missing_invoice_amount"
            ]
        );
    }

    #[test]
    fn factoring_redaction_hides_funding_and_bank_fields_without_permission() {
        let submission = FactoringSubmissionPresentation {
            submission_id: Uuid::from_u128(7),
            batch_key: "BATCH-7".to_string(),
            factor_name: "Northwind Factor".to_string(),
            factor_account_ref: Some("bank-ref-7".to_string()),
            invoice_amount: BigDecimal::from(10000),
            advance_amount: BigDecimal::from(8500),
            reserve_amount: BigDecimal::from(1500),
            funding_status: "funded".to_string(),
        };

        let redacted = redact_factoring_for_restricted_permission(&submission, false);
        let full = redact_factoring_for_restricted_permission(&submission, true);

        assert_eq!(redacted["factor_account_ref"], serde_json::Value::Null);
        assert_eq!(redacted["advance_amount"], serde_json::Value::Null);
        assert_eq!(redacted["reserve_amount"], serde_json::Value::Null);
        assert_eq!(redacted["redaction_state"], "funding_restricted");
        assert_eq!(full["factor_account_ref"], "bank-ref-7");
        assert_eq!(full["advance_amount"], "8500");
        assert_eq!(full["reserve_amount"], "1500");
    }

    #[test]
    fn finance_factoring_contract_lists_routes_permissions_and_audit_guards() {
        let contract = finance_factoring_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/factoring",
            "GET /api/finance/factoring",
            "GET /api/finance/factoring/:factoring_id",
            "POST /api/finance/factoring/submissions",
            "PATCH /api/finance/factoring/submissions/:submission_id",
            "POST /api/finance/factoring/submissions/:submission_id/send",
            "GET /api/finance/factoring/export",
            "finance.factoring.read",
            "finance.factoring.write",
            "finance.factoring.funding",
            "finance.factoring.export",
            "finance.factoring.restricted",
            "finance.v1",
            "idempotency-key",
            "finance_factoring_duplicate_batch",
            "finance_factoring_funding_state",
        ] {
            assert!(
                contract.contains(required),
                "missing factoring contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing factoring docs contract {required}"
            );
        }
    }
}
