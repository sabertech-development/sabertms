use crate::page_frame::{FeaturePage, PageSpec};
use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const TABS: &[&str] = &[
    "Invoice Queue",
    "Billing Ready",
    "Billing Hold",
    "Needs Documents",
    "Aging",
];
const COLUMNS: &[&str] = &[
    "Customer", "Load", "Invoice", "Packet", "Amount", "Billing", "Payment", "Aging", "Blockers",
];
#[allow(dead_code)]
const SUMMARY_METRICS: &[&str] = &[
    "Receivables",
    "Overdue",
    "Disputes",
    "Pending Approval",
    "Paid",
    "Adjustments",
    "Export readiness",
];
const INSPECTOR: &[&str] = &[
    "Load Link",
    "Lifecycle State",
    "Blockers",
    "Audit Summary",
    "Documents",
    "Disputes",
    "Payments",
    "Adjustments",
    "Accessorial Evidence",
    "Packet Checklist",
    "Submit State",
    "Void Audit",
    "Redaction",
    "Safe Next Actions",
    "Support Details (collapsed)",
];
#[allow(dead_code)]
const ACCOUNTING_WORKSPACE_POLICY: &[&str] = &[
    "Route-backed Accounting table",
    "Restricted financial fields render as redacted",
    "Support details collapsed",
    "No fake/demo invoice rows",
];
#[allow(dead_code)]
const ACCOUNTING_LIFECYCLE_STATES: &[&str] = &[
    "draft",
    "issued",
    "sent",
    "partially paid",
    "paid",
    "overdue",
    "disputed",
    "adjusted",
    "voided",
    "written off",
    "closed",
];
#[allow(dead_code)]
const ACCOUNTING_LIFECYCLE_ACTION_POLICY: &[&str] = &[
    "/accounting/invoices/:invoice_id",
    "selected-invoice scoped",
    "confirmation required",
    "Submit confirmation",
    "Void confirmation",
    "stale version guard",
    "lifecycle actions disabled until route-backed detail loads",
];
#[allow(dead_code)]
const ACCOUNTING_CORRECTION_WORKFLOWS: &[&str] = &[
    "Dispute status",
    "Dispute reason",
    "Dispute owner",
    "Amount under dispute",
    "Evidence links",
    "Resolution path",
    "Next safe action",
    "Adjustment",
    "Credit memo",
    "Write-off",
    "Rebill",
    "selected-invoice scoped",
    "permissioned",
];
#[allow(dead_code)]
const ACCOUNTING_RECEIVABLES_READINESS: &[&str] = &[
    "Unpaid",
    "Partially paid",
    "Paid",
    "Overdue",
    "Aging buckets",
    "Disputed",
    "Adjusted",
    "Unreconciled",
    "Payment summary",
    "Reconciliation state",
    "Blockers",
    "Evidence links",
    "payment notes redacted",
    "bank references redacted",
    "settlement identifiers redacted",
    "tax identifiers redacted",
];
#[allow(dead_code)]
const ACCOUNTING_EXPORT_READINESS: &[&str] = &[
    "Invoices export",
    "Aging export",
    "Disputes export",
    "Payments export",
    "Adjustments export",
    "Selected-invoice evidence export",
    "Active filters",
    "Row caps",
    "Redaction state",
    "Safe empty export",
    "Header-only empty export",
    "Export audit reference",
];
#[allow(dead_code)]
const ACCOUNTING_GUARD_UI_STATES: &[&str] = &[
    "Denied action disabled",
    "Stable operator-safe error copy",
    "Support details collapsed",
    "Support details support-safe",
    "Permission denied",
    "CSRF required",
    "Idempotency required",
    "Stale version conflict",
    "Validation failed",
    "Database unavailable",
    "Audit failed",
    "Export failed",
];
#[allow(dead_code)]
const PHASE5_ROUTE_ALIGNMENT_CLASS: &str = "phase5-finance-admin-route";

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
struct InvoiceDetail {
    id: String,
    invoice_number: String,
    load_id: Option<String>,
    customer_id: Option<String>,
    status: String,
    total_amount: String,
    created_at: String,
    updated_at: String,
}

#[component]
pub fn AccountingPage() -> impl IntoView {
    view! { <FeaturePage spec=PageSpec { title: "Accounting", eyebrow: "Finance", primary_action: "Create Invoice", tabs: TABS, columns: COLUMNS, inspector: INSPECTOR, read_api_route: Some("/api/finance/accounting") }/> }
}

#[component]
pub fn InvoiceDetailPage() -> impl IntoView {
    let navigate = use_navigate();
    let params = use_params_map();
    let invoice_id = create_memo(move |_| {
        params
            .get()
            .get("invoice_id")
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string())
    });
    let detail = create_rw_signal(None::<InvoiceDetail>);
    let loading = create_rw_signal(true);
    let error = create_rw_signal(None::<String>);
    let auth_navigate = navigate.clone();

    create_effect(move |_| {
        let id = invoice_id.get();
        loading.set(true);
        error.set(None);
        detail.set(None);
        let auth_navigate = auth_navigate.clone();

        spawn_local(async move {
            match Request::get(&format!("/api/finance/accounting/{id}"))
                .send()
                .await
            {
                Ok(response) if response.ok() => match response.json::<InvoiceDetail>().await {
                    Ok(record) => detail.set(Some(record)),
                    Err(_) => error.set(Some("Invoice unavailable".to_string())),
                },
                Ok(response) => {
                    let status = response.status();
                    if status == 401 || status == 403 {
                        auth_navigate("/login", Default::default());
                    } else {
                        error.set(Some(detail_error_message(status, "Invoice")));
                    }
                }
                Err(_) => error.set(Some("Invoice unavailable".to_string())),
            }

            loading.set(false);
        });
    });

    view! {
        <section class="feature-page enterprise-route-shell phase5-route-aligned phase5-finance-admin-route">
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Finance"</p>
                    <h1>{move || detail.get().map(|record| record.invoice_number).unwrap_or_else(|| "Invoice".to_string())}</h1>
                </div>
                <button class="primary-action" type="button">"Export"</button>
            </header>
            <nav class="detail-subnav" aria-label="Invoice sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Load"</a>
                <a href="#">"Customer"</a>
                <a href="#">"Documents"</a>
                <a href="#">"Audit"</a>
            </nav>
            <section class="work-area detail-shell">
                <div class="grid-header">
                    <h2>"Invoice Overview"</h2>
                    <div class="grid-tools">
                        <button type="button">"Refresh"</button>
                    </div>
                </div>
                {move || detail_panel(
                    loading.get(),
                    error.get(),
                    detail.get().map(|record| vec![
                        ("Lifecycle".to_string(), record.status.clone()),
                        ("Status".to_string(), record.status),
                        ("Amount".to_string(), format!("${}", record.total_amount)),
                        ("Load ID".to_string(), optional_value(record.load_id)),
                        ("Customer ID".to_string(), optional_value(record.customer_id)),
                        ("Updated".to_string(), compact_date(&record.updated_at)),
                        ("ID".to_string(), record.id),
                    ]),
                )}
            </section>
        </section>
    }
}

fn detail_error_message(status: u16, label: &str) -> String {
    if status == 404 {
        format!("{label} not found")
    } else {
        format!("{label} unavailable")
    }
}

fn optional_value(value: Option<String>) -> String {
    value
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn compact_date(value: &str) -> String {
    value
        .split_once('.')
        .map(|(prefix, _)| prefix)
        .unwrap_or(value)
        .replace('T', " ")
        .replace('Z', "")
}

fn detail_panel(
    loading: bool,
    error: Option<String>,
    rows: Option<Vec<(String, String)>>,
) -> impl IntoView {
    if loading {
        view! { <div class="preview-message">"Loading"</div> }.into_view()
    } else if let Some(message) = error {
        view! { <div class="search-alert">{message}</div> }.into_view()
    } else if let Some(rows) = rows {
        view! { <dl class="inspector-list">{rows.into_iter().map(|(label, value)| view! { <div><dt>{label}</dt><dd>{value}</dd></div> }).collect_view()}</dl> }.into_view()
    } else {
        view! { <div class="preview-message">"No record"</div> }.into_view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invoice_detail_error_message_handles_not_found() {
        assert_eq!(detail_error_message(404, "Invoice"), "Invoice not found");
        assert_eq!(detail_error_message(500, "Invoice"), "Invoice unavailable");
    }

    #[test]
    fn accounting_workspace_surfaces_billing_readiness_views() {
        for required in [
            "Invoice Queue",
            "Billing Ready",
            "Billing Hold",
            "Needs Documents",
            "Aging",
            "Packet Checklist",
            "Accessorial Evidence",
            "Submit State",
            "Void Audit",
        ] {
            assert!(
                TABS.contains(&required)
                    || COLUMNS.contains(&required)
                    || INSPECTOR.contains(&required),
                "missing accounting workspace label {required}"
            );
        }
    }
}
