use crate::page_frame::{FeaturePage, PageSpec};
use leptos::*;

const TABS: &[&str] = &[
    "Payable Queue",
    "Missing Docs",
    "Hold",
    "Approved",
    "Released",
    "Payment Runs",
];
const COLUMNS: &[&str] = &[
    "Carrier",
    "Load",
    "Payment",
    "Amount",
    "Deductions",
    "Documents",
    "Hold",
    "State",
    "Run",
];
const INSPECTOR: &[&str] = &[
    "Carrier",
    "POD",
    "Rate Confirmation",
    "Deductions",
    "Payment Run",
    "Approval",
    "Release",
    "Blockers",
];
const PRIMARY_ACTION: &str = "Create Run";
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[component]
pub fn CarrierPaymentsPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Carrier Payments", eyebrow: "Finance", primary_action: PRIMARY_ACTION, tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/carrier-payments") }/> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carrier_payments_workspace_surfaces_payment_run_controls() {
        for required in [
            "Payable Queue",
            "Missing Docs",
            "Hold",
            "Approved",
            "Released",
            "Payment Runs",
            "Deductions",
            "Payment Run",
            "Approval",
            "Release",
            "Blockers",
            "Create Run",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required)
                    || PRIMARY_ACTION == required,
                "missing carrier payment UI control {required}"
            );
        }
    }
}
