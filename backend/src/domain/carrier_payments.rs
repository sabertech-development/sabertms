use bigdecimal::BigDecimal;
use serde_json::{json, Value};
use uuid::Uuid;

pub struct CarrierPaymentDomain;

pub const FINANCE_CARRIER_PAYMENTS_READ: &str = "finance.carrier_payments.read";
pub const FINANCE_CARRIER_PAYMENTS_WRITE: &str = "finance.carrier_payments.write";
pub const FINANCE_CARRIER_PAYMENTS_APPROVE: &str = "finance.carrier_payments.approve";
pub const FINANCE_CARRIER_PAYMENTS_RELEASE: &str = "finance.carrier_payments.release";
pub const FINANCE_CARRIER_PAYMENTS_EXPORT: &str = "finance.carrier_payments.export";
pub const FINANCE_CARRIER_PAYMENTS_RESTRICTED: &str = "finance.carrier_payments.restricted";

#[derive(Clone, Debug)]
pub struct CarrierPaymentEligibilityPacket {
    pub payment_id: Uuid,
    pub carrier_name: String,
    pub load_id: Option<Uuid>,
    pub payment_amount: BigDecimal,
    pub pod_required: bool,
    pub pod_received: bool,
    pub rate_confirmation_required: bool,
    pub rate_confirmation_received: bool,
    pub carrier_invoice_matched: bool,
    pub hold_reason: Option<String>,
}

#[derive(Clone, Debug)]
pub struct CarrierPaymentPresentation {
    pub payment_id: Uuid,
    pub run_id: Option<Uuid>,
    pub carrier_name: String,
    pub load_number: Option<String>,
    pub payment_amount: BigDecimal,
    pub deduction_amount: BigDecimal,
    pub payment_state: String,
}

pub fn finance_carrier_payment_contract() -> String {
    [
        "Browser route: /carrier-payments",
        "Route function: finance_carrier_payment_routes",
        "GET /api/finance/carrier-payments",
        "GET /api/finance/carrier-payments/:payment_id",
        "POST /api/finance/carrier-payments/payment-runs",
        "GET /api/finance/carrier-payments/payment-runs/:run_id",
        "POST /api/finance/carrier-payments/payment-runs/:run_id/approve",
        "POST /api/finance/carrier-payments/payment-runs/:run_id/release",
        "GET /api/finance/carrier-payments/export",
        FINANCE_CARRIER_PAYMENTS_READ,
        FINANCE_CARRIER_PAYMENTS_WRITE,
        FINANCE_CARRIER_PAYMENTS_APPROVE,
        FINANCE_CARRIER_PAYMENTS_RELEASE,
        FINANCE_CARRIER_PAYMENTS_EXPORT,
        FINANCE_CARRIER_PAYMENTS_RESTRICTED,
        "finance.v1",
        "idempotency-key",
        "finance_carrier_payment_duplicate",
        "finance_carrier_payment_release",
    ]
    .join("\n")
}

pub fn carrier_payment_blockers(packet: &CarrierPaymentEligibilityPacket) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if packet.pod_required && !packet.pod_received {
        blockers.push("missing_pod");
    }
    if packet.rate_confirmation_required && !packet.rate_confirmation_received {
        blockers.push("missing_rate_confirmation");
    }
    if !packet.carrier_invoice_matched {
        blockers.push("carrier_invoice_unmatched");
    }
    if packet
        .hold_reason
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        blockers.push("payment_hold");
    }
    if packet.payment_amount <= BigDecimal::from(0) {
        blockers.push("missing_payment_amount");
    }
    blockers
}

pub fn redact_carrier_payment_for_restricted_permission(
    payment: &CarrierPaymentPresentation,
    can_view_restricted: bool,
) -> Value {
    json!({
        "payment_id": payment.payment_id,
        "run_id": payment.run_id,
        "carrier_name": payment.carrier_name,
        "load_number": payment.load_number,
        "payment_amount": if can_view_restricted { json!(payment.payment_amount.to_string()) } else { Value::Null },
        "deduction_amount": if can_view_restricted { json!(payment.deduction_amount.to_string()) } else { Value::Null },
        "payment_state": payment.payment_state,
        "redaction_state": if can_view_restricted { "full" } else { "payables_restricted" }
    })
}

pub fn validate_payment_run_approval_separation(
    approver_id: Uuid,
    created_by_user_id: Option<Uuid>,
) -> Result<(), &'static str> {
    if created_by_user_id.is_some_and(|creator| creator == approver_id) {
        return Err("finance_carrier_payment_segregation_required");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use uuid::Uuid;

    #[test]
    fn carrier_payment_eligibility_blocks_missing_docs_holds_and_amounts() {
        let packet = CarrierPaymentEligibilityPacket {
            payment_id: Uuid::from_u128(1),
            carrier_name: "Blue Line".to_string(),
            load_id: Some(Uuid::from_u128(2)),
            payment_amount: BigDecimal::from(0),
            pod_required: true,
            pod_received: false,
            rate_confirmation_required: true,
            rate_confirmation_received: false,
            carrier_invoice_matched: false,
            hold_reason: Some("Rate dispute".to_string()),
        };

        assert_eq!(
            carrier_payment_blockers(&packet),
            vec![
                "missing_pod",
                "missing_rate_confirmation",
                "carrier_invoice_unmatched",
                "payment_hold",
                "missing_payment_amount"
            ]
        );
    }

    #[test]
    fn carrier_payment_redaction_hides_costs_and_deductions_without_permission() {
        let payment = CarrierPaymentPresentation {
            payment_id: Uuid::from_u128(7),
            run_id: Some(Uuid::from_u128(8)),
            carrier_name: "Blue Line".to_string(),
            load_number: Some("LD-7".to_string()),
            payment_amount: BigDecimal::from(1800),
            deduction_amount: BigDecimal::from(125),
            payment_state: "approved".to_string(),
        };

        let redacted = redact_carrier_payment_for_restricted_permission(&payment, false);
        let full = redact_carrier_payment_for_restricted_permission(&payment, true);

        assert_eq!(redacted["payment_amount"], serde_json::Value::Null);
        assert_eq!(redacted["deduction_amount"], serde_json::Value::Null);
        assert_eq!(redacted["redaction_state"], "payables_restricted");
        assert_eq!(full["payment_amount"], "1800");
        assert_eq!(full["deduction_amount"], "125");
    }

    #[test]
    fn carrier_payment_approval_separation_blocks_creator_approval() {
        let actor = Uuid::from_u128(10);
        assert_eq!(
            validate_payment_run_approval_separation(actor, Some(actor)),
            Err("finance_carrier_payment_segregation_required")
        );
        assert!(validate_payment_run_approval_separation(actor, Some(Uuid::from_u128(11))).is_ok());
    }

    #[test]
    fn finance_carrier_payment_contract_lists_routes_permissions_and_audit_guards() {
        let contract = finance_carrier_payment_contract();
        let docs = include_str!("../../../apiroutes.md");

        for required in [
            "/carrier-payments",
            "GET /api/finance/carrier-payments",
            "GET /api/finance/carrier-payments/:payment_id",
            "POST /api/finance/carrier-payments/payment-runs",
            "GET /api/finance/carrier-payments/payment-runs/:run_id",
            "POST /api/finance/carrier-payments/payment-runs/:run_id/approve",
            "POST /api/finance/carrier-payments/payment-runs/:run_id/release",
            "GET /api/finance/carrier-payments/export",
            "finance.carrier_payments.read",
            "finance.carrier_payments.write",
            "finance.carrier_payments.approve",
            "finance.carrier_payments.release",
            "finance.carrier_payments.export",
            "finance.carrier_payments.restricted",
            "finance_carrier_payment_duplicate",
            "finance_carrier_payment_release",
        ] {
            assert!(
                contract.contains(required),
                "missing carrier payment contract {required}"
            );
            assert!(
                docs.contains(required),
                "missing carrier payment docs contract {required}"
            );
        }
    }
}
