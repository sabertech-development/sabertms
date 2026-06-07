use bigdecimal::BigDecimal;
use serde_json::{json, Value};
use uuid::Uuid;

pub struct AccountingDomain;

pub const FINANCE_ACCOUNTING_READ: &str = "finance.accounting.read";
pub const FINANCE_ACCOUNTING_WRITE: &str = "finance.accounting.write";
pub const FINANCE_ACCOUNTING_SUBMIT: &str = "finance.accounting.submit";
pub const FINANCE_ACCOUNTING_VOID: &str = "finance.accounting.void";
pub const FINANCE_ACCOUNTING_EXPORT: &str = "finance.accounting.export";
pub const FINANCE_ACCOUNTING_RESTRICTED: &str = "finance.accounting.restricted";

#[derive(Clone, Debug)]
pub struct FinanceInvoicePacket {
    pub invoice_id: Uuid,
    pub load_id: Option<Uuid>,
    pub documents_required: Vec<String>,
    pub documents_present: Vec<String>,
    pub accessorial_evidence_required: bool,
    pub accessorial_evidence_present: bool,
    pub submitted: bool,
}

#[derive(Clone, Debug)]
pub struct FinanceInvoicePresentation {
    pub invoice_id: Uuid,
    pub invoice_number: String,
    pub customer_name: String,
    pub load_number: Option<String>,
    pub invoice_amount: BigDecimal,
    pub accessorial_amount: BigDecimal,
    pub payment_state: String,
}

pub fn finance_accounting_contract() -> String {
    [
        "Browser route: /accounting",
        "Route function: finance_accounting_routes",
        "GET /api/finance/accounting",
        "GET /api/finance/accounting/:accounting_id",
        "POST /api/finance/accounting/invoices",
        "PATCH /api/finance/accounting/invoices/:invoice_id",
        "POST /api/finance/accounting/invoices/:invoice_id/submit",
        "POST /api/finance/accounting/invoices/:invoice_id/void",
        "GET /api/finance/accounting/export",
        FINANCE_ACCOUNTING_READ,
        FINANCE_ACCOUNTING_WRITE,
        FINANCE_ACCOUNTING_SUBMIT,
        FINANCE_ACCOUNTING_VOID,
        FINANCE_ACCOUNTING_EXPORT,
        FINANCE_ACCOUNTING_RESTRICTED,
        "finance.v1",
        "idempotency-key",
        "finance_invoice_duplicate",
        "finance_invoice_packet_not_ready",
        "finance_invoice_submitted_immutable",
        "finance_invoice_void_reason_required",
        "finance_accounting_export",
    ]
    .join("\n")
}

pub fn invoice_packet_blockers(packet: &FinanceInvoicePacket) -> Vec<String> {
    let mut blockers = Vec::new();
    if packet.load_id.is_none() {
        blockers.push("missing_load_link".to_string());
    }
    for required in &packet.documents_required {
        let required = required.trim();
        if required.is_empty() {
            continue;
        }
        let present = packet
            .documents_present
            .iter()
            .any(|value| value.trim().eq_ignore_ascii_case(required));
        if !present {
            blockers.push(format!(
                "missing_document_{}",
                required.to_ascii_lowercase().replace([' ', '-'], "_")
            ));
        }
    }
    if packet.accessorial_evidence_required && !packet.accessorial_evidence_present {
        blockers.push("missing_accessorial_evidence".to_string());
    }
    if packet.submitted {
        blockers.push("submitted_invoice_immutable".to_string());
    }
    blockers
}

pub fn redact_invoice_for_restricted_permission(
    invoice: &FinanceInvoicePresentation,
    can_view_restricted: bool,
) -> Value {
    json!({
        "invoice_id": invoice.invoice_id,
        "invoice_number": invoice.invoice_number,
        "customer_name": invoice.customer_name,
        "load_number": invoice.load_number,
        "invoice_amount": if can_view_restricted { json!(invoice.invoice_amount.to_string()) } else { Value::Null },
        "accessorial_amount": if can_view_restricted { json!(invoice.accessorial_amount.to_string()) } else { Value::Null },
        "payment_state": invoice.payment_state,
        "redaction_state": if can_view_restricted { "full" } else { "financial_restricted" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use uuid::Uuid;

    #[test]
    fn invoice_packet_blockers_cover_load_documents_accessorials_and_submitted_state() {
        let packet = FinanceInvoicePacket {
            invoice_id: Uuid::from_u128(1),
            load_id: None,
            documents_required: vec!["pod".to_string(), "rate_confirmation".to_string()],
            documents_present: vec!["pod".to_string()],
            accessorial_evidence_required: true,
            accessorial_evidence_present: false,
            submitted: true,
        };

        let blockers = invoice_packet_blockers(&packet);

        assert_eq!(
            blockers,
            vec![
                "missing_load_link",
                "missing_document_rate_confirmation",
                "missing_accessorial_evidence",
                "submitted_invoice_immutable",
            ]
        );
    }

    #[test]
    fn restricted_invoice_redaction_hides_financial_amounts() {
        let invoice = FinanceInvoicePresentation {
            invoice_id: Uuid::from_u128(7),
            invoice_number: "INV-1007".to_string(),
            customer_name: "Atlas Foods".to_string(),
            load_number: Some("LD-42".to_string()),
            invoice_amount: BigDecimal::from(2500),
            accessorial_amount: BigDecimal::from(175),
            payment_state: "open".to_string(),
        };

        let redacted = redact_invoice_for_restricted_permission(&invoice, false);
        let unrestricted = redact_invoice_for_restricted_permission(&invoice, true);

        assert_eq!(redacted["invoice_amount"], serde_json::Value::Null);
        assert_eq!(redacted["accessorial_amount"], serde_json::Value::Null);
        assert_eq!(redacted["redaction_state"], "financial_restricted");
        assert_eq!(unrestricted["invoice_amount"], "2500");
        assert_eq!(unrestricted["accessorial_amount"], "175");
        assert_eq!(unrestricted["redaction_state"], "full");
    }

    #[test]
    fn finance_accounting_contract_lists_routes_permissions_and_audit_guards() {
        let contract = finance_accounting_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/accounting",
            "GET /api/finance/accounting",
            "GET /api/finance/accounting/:accounting_id",
            "POST /api/finance/accounting/invoices",
            "PATCH /api/finance/accounting/invoices/:invoice_id",
            "POST /api/finance/accounting/invoices/:invoice_id/submit",
            "POST /api/finance/accounting/invoices/:invoice_id/void",
            "GET /api/finance/accounting/export",
            "finance.accounting.read",
            "finance.accounting.write",
            "finance.accounting.submit",
            "finance.accounting.void",
            "finance.accounting.export",
            "finance.accounting.restricted",
            "finance.v1",
            "idempotency-key",
            "finance_invoice_duplicate",
            "finance_invoice_submitted_immutable",
            "finance_invoice_void_reason_required",
            "finance_accounting_export",
        ] {
            assert!(
                contract.contains(required),
                "missing accounting contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing accounting docs contract {required}"
            );
        }
    }
}
