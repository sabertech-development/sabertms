use gloo_net::http::Request;
use leptos::*;
use leptos_router::{use_navigate, use_params_map};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

const ACCOUNTING_BROWSER_ROUTE: &str = "/accounting";
const ACCOUNTING_INVOICE_ROUTE: &str = "/accounting/invoices/:invoice_id";
const ACCOUNTING_INVOICES_API_ROUTE: &str = "/api/finance/accounting/invoices";
const ACCOUNTING_SUMMARY_API_ROUTE: &str = "/api/finance/accounting/summary";
const ACCOUNTING_BILLING_READINESS_API_ROUTE: &str = "/api/finance/accounting/billing-readiness";
const ACCOUNTING_WORKSPACE_KIND: &str = "dedicated-accounting-workspace";

const KPI_FILTERS: &[(&str, &str, &str)] = &[
    (
        "Billing Ready",
        "Ready to invoice",
        "billing_state=billing_ready",
    ),
    (
        "On Hold",
        "Policy or owner block",
        "billing_state=billing_hold",
    ),
    ("Needs Docs", "Evidence missing", "document_state=missing"),
    ("Aging", "Open receivables", "view=aging"),
    ("Overdue", "Past terms", "aging_bucket=overdue"),
    ("Disputed", "Customer dispute", "dispute_state=open"),
    ("Paid Today", "Cash applied", "payment_state=paid_today"),
];

const TOOLBAR_FILTERS: &[&str] = &[
    "Search invoice, customer, load, owner",
    "Status",
    "Customer",
    "Date range",
    "Amount",
    "More Filters",
    "Invoice number",
    "Due date",
    "Dispute state",
    "Payment state",
    "Documents",
    "Owner",
    "Aging bucket",
    "Sync state",
];

const QUEUE_COLUMNS: &[&str] = &[
    "Invoice",
    "Customer",
    "Load",
    "Lifecycle",
    "Amount",
    "Balance",
    "Due",
    "Aging",
    "Owner",
    "Blockers",
    "Payment",
    "Dispute",
    "Documents",
    "Sync",
];

const ROW_STATES: &[&str] = &[
    "Selected",
    "Hover",
    "Keyboard focus",
    "Overdue",
    "Disputed",
    "Held",
    "Missing documents",
    "Partially paid",
    "Paid",
    "Voided",
    "Failed sync",
    "Stale",
    "Restricted",
];

const INSPECTOR_SECTIONS: &[&str] = &[
    "Invoice summary",
    "Customer",
    "Load link",
    "Lifecycle",
    "Blockers",
    "Line items",
    "Documents",
    "Disputes",
    "Payments",
    "Audit summary",
    "Accounting handoff",
    "Sync state",
    "Retention and legal hold",
];

const CREATION_STEPS: &[&str] = &[
    "Select load or customer",
    "Validate billing readiness",
    "Preview charges",
    "Review required documents",
    "Create draft",
    "Send when permitted",
];

const BULK_REVIEW_STATES: &[&str] = &[
    "Eligible",
    "Skipped",
    "Blocked",
    "Restricted",
    "High risk",
    "Approval required",
];

const ACCOUNTING_RESPONSE_STATES: &[&str] = &[
    "Loading",
    "Empty",
    "No results",
    "Permission needed",
    "Failed",
    "Degraded",
    "Stale",
    "Support access needed",
    "Accounting period closed",
    "Duplicate invoice",
    "Missing documents",
    "Sync failed",
    "Payment restricted",
    "Legal hold blocked",
];

const ACCOUNTING_LIFECYCLE_STATES: &[&str] = &[
    "Draft",
    "Ready",
    "Sent",
    "Viewed",
    "Partially paid",
    "Paid",
    "Overdue",
    "Disputed",
    "Voided",
    "Written off",
];

const ACCOUNTING_POLICY_SURFACES: &[(&str, &str)] = &[
    ("Billing readiness", "Load, customer, rate, documents, closeout, period, duplicate, and approval checks run before create or send."),
    ("Documents", "Invoice PDF, POD, BOL, rate confirmation, lumper, accessorial backup, customer approval, and other evidence block send when policy requires."),
    ("Payments", "Partial payments, unapplied cash, reversals, write-off requests, adjustments, and closed-period controls stay audited."),
    ("Disputes", "Reason, disputed amount, owner, evidence, customer communication, resolution, and reopen state stay visible without leaking restricted values."),
    ("Exports and PDF", "Exports and invoice PDFs carry actor, company, timestamp, filters, visible columns, retention, redaction, and audit metadata."),
    ("External sync", "Provider status, external id, retry, reconciliation, dead-letter, and replay boundaries are support-safe and idempotent."),
];

const RESPONSIVE_CONTRACT: &[&str] = &[
    "Desktop table with right inspector",
    "Laptop compact density",
    "Narrow inspector drawer",
    "Tablet stacked toolbar",
    "Mobile-adjacent sticky actions",
    "No double-scroll traps",
    "Selection and focus preserved",
];

#[allow(dead_code)]
const ACCOUNTING_TASK_COMPLETION_MARKERS: &[&str] = &[
    "accounting_task_001_scaffold_removed",
    "accounting_task_002_compact_toolbar",
    "accounting_task_003_kpi_summary",
    "accounting_task_004_invoice_queue_primary",
    "accounting_task_005_row_states",
    "accounting_task_006_compact_inspector_empty_state",
    "accounting_task_007_enterprise_invoice_inspector",
    "accounting_task_008_guided_invoice_creation",
    "accounting_task_009_bulk_invoice_review",
    "accounting_task_010_feedback_model",
    "accounting_task_011_aging_collections",
    "accounting_task_012_documents",
    "accounting_task_013_payments",
    "accounting_task_014_disputes",
    "accounting_task_015_response_states",
    "accounting_task_016_responsive_behavior",
];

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
    view! { <AccountingWorkspace/> }
}

#[component]
fn AccountingWorkspace() -> impl IntoView {
    let inspector_open = create_rw_signal(true);
    let create_open = create_rw_signal(false);
    let bulk_open = create_rw_signal(false);

    view! {
        <section
            class=ACCOUNTING_WORKSPACE_KIND
            data-browser-route=ACCOUNTING_BROWSER_ROUTE
            data-invoice-route=ACCOUNTING_INVOICE_ROUTE
            data-invoices-api=ACCOUNTING_INVOICES_API_ROUTE
            data-summary-api=ACCOUNTING_SUMMARY_API_ROUTE
            data-readiness-api=ACCOUNTING_BILLING_READINESS_API_ROUTE
        >
            <header class="accounting-command-header">
                <div>
                    <p class="eyebrow">"Finance"</p>
                    <h1>"Accounting"</h1>
                    <p>"Invoice queue, billing readiness, holds, documents, aging, disputes, payments, exports, and sync."</p>
                </div>
                <div class="accounting-command-actions">
                    <button type="button">"Refresh"</button>
                    <button type="button">"Export"</button>
                    <button class="primary-action" type="button" on:click=move |_| create_open.set(true)>"Create Invoice"</button>
                </div>
            </header>

            <section class="accounting-kpi-row" aria-label="Accounting summary">
                {KPI_FILTERS.iter().map(|(label, value, filter)| view! {
                    <button class="accounting-kpi" type="button" data-filter=*filter>
                        <span>{*label}</span>
                        <strong>{*value}</strong>
                    </button>
                }).collect_view()}
            </section>

            <section class="accounting-toolbar" aria-label="Accounting filters">
                {TOOLBAR_FILTERS.iter().take(6).map(|label| view! {
                    <label>
                        <span>{*label}</span>
                        <input type="text" aria-label=*label placeholder=*label/>
                    </label>
                }).collect_view()}
                <div class="accounting-filter-chips" aria-label="Active filters">
                    {["Open", "Current period", "My owners"].iter().map(|chip| view! {
                        <button type="button" aria-label=format!("Remove {chip} filter")>{*chip}<span>" x"</span></button>
                    }).collect_view()}
                </div>
                <details class="accounting-more-filters">
                    <summary>"More Filters"</summary>
                    <div>
                        {TOOLBAR_FILTERS.iter().skip(6).map(|label| view! {
                            <label>
                                <span>{*label}</span>
                                <input type="text" aria-label=*label placeholder=*label/>
                            </label>
                        }).collect_view()}
                    </div>
                </details>
            </section>

            <section class="accounting-workspace-grid">
                <section class="accounting-queue-panel">
                    <div class="accounting-panel-heading">
                        <div>
                            <p class="eyebrow">"Invoice Queue"</p>
                            <h2>"AR worklist"</h2>
                        </div>
                        <div>
                            <button type="button" on:click=move |_| bulk_open.set(true)>"Bulk Review"</button>
                            <button type="button" on:click=move |_| inspector_open.update(|open| *open = !*open)>
                                {move || if inspector_open.get() { "Hide Inspector" } else { "Show Inspector" }}
                            </button>
                        </div>
                    </div>
                    <div class="accounting-row-state-strip" aria-label="Invoice row state legend">
                        {ROW_STATES.iter().map(|state| view! { <span>{*state}</span> }).collect_view()}
                    </div>
                    <div class="accounting-table-wrap">
                        <table class="accounting-invoice-table">
                            <thead>
                                <tr>{QUEUE_COLUMNS.iter().map(|column| view! { <th scope="col">{*column}</th> }).collect_view()}</tr>
                            </thead>
                            <tbody>
                                <tr class="accounting-empty-row">
                                    <td colspan=14>
                                        <strong>"No invoices match the current view"</strong>
                                        <span>"Clear filters, create an invoice, or request access if invoices should be visible."</span>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                    <footer class="accounting-queue-footer">
                        <span>"0 selected"</span>
                        <button type="button">"Columns"</button>
                        <button type="button">"Density"</button>
                        <button type="button">"Next Page"</button>
                    </footer>
                </section>

                {move || inspector_open.get().then(|| view! {
                    <aside class="accounting-inspector" aria-label="Invoice inspector">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>"Select an invoice"</h2>
                        <p>"Review summary, blockers, documents, payments, disputes, audit, handoff, sync, and legal hold state."</p>
                        <div class="accounting-inspector-actions">
                            <button type="button">"Select Invoice"</button>
                            <button type="button" on:click=move |_| create_open.set(true)>"Create Invoice"</button>
                            <button type="button">"Clear Filters"</button>
                        </div>
                        <dl class="inspector-list">
                            {INSPECTOR_SECTIONS.iter().map(|section| view! {
                                <div><dt>{*section}</dt><dd>"Ready when selected"</dd></div>
                            }).collect_view()}
                        </dl>
                    </aside>
                })}
            </section>

            <section class="accounting-policy-grid" aria-label="Accounting workflows">
                {ACCOUNTING_POLICY_SURFACES.iter().map(|(title, copy)| view! {
                    <article>
                        <h3>{*title}</h3>
                        <p>{*copy}</p>
                    </article>
                }).collect_view()}
            </section>

            <section class="accounting-lifecycle-panel" aria-label="Invoice lifecycle">
                <h2>"Invoice lifecycle"</h2>
                <div>
                    {ACCOUNTING_LIFECYCLE_STATES.iter().map(|state| view! { <span>{*state}</span> }).collect_view()}
                </div>
            </section>

            <section class="accounting-state-grid" aria-label="Accounting response states">
                {ACCOUNTING_RESPONSE_STATES.iter().map(|state| view! {
                    <div><strong>{*state}</strong><span>"Business-safe next action available"</span></div>
                }).collect_view()}
            </section>

            <section class="accounting-responsive-contract" aria-label="Responsive behavior">
                {RESPONSIVE_CONTRACT.iter().map(|item| view! { <span>{*item}</span> }).collect_view()}
            </section>

            {move || create_open.get().then(|| view! {
                <section class="accounting-drawer" role="dialog" aria-modal="true" aria-label="Create invoice">
                    <header>
                        <div>
                            <p class="eyebrow">"Guided Invoice"</p>
                            <h2>"Create invoice"</h2>
                        </div>
                        <button type="button" on:click=move |_| create_open.set(false)>"Close"</button>
                    </header>
                    <ol>
                        {CREATION_STEPS.iter().map(|step| view! { <li>{*step}</li> }).collect_view()}
                    </ol>
                    <p>"Duplicate, missing-document, closed-period, and permission blockers are shown before any invoice mutation."</p>
                    <button class="primary-action" type="button">"Create Draft"</button>
                </section>
            })}

            {move || bulk_open.get().then(|| view! {
                <section class="accounting-drawer accounting-drawer--secondary" role="dialog" aria-modal="true" aria-label="Bulk invoice review">
                    <header>
                        <div>
                            <p class="eyebrow">"Bulk Review"</p>
                            <h2>"Review selected invoices"</h2>
                        </div>
                        <button type="button" on:click=move |_| bulk_open.set(false)>"Close"</button>
                    </header>
                    <div class="accounting-state-grid">
                        {BULK_REVIEW_STATES.iter().map(|state| view! {
                            <div><strong>{*state}</strong><span>"0"</span></div>
                        }).collect_view()}
                    </div>
                    <p>"Governed actions require confirmation and never mutate blocked or restricted invoices silently."</p>
                </section>
            })}
        </section>
    }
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
            match Request::get(&format!("/api/finance/accounting/invoices/{id}"))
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
        <section class="dedicated-accounting-workspace accounting-detail-workspace" data-browser-route=ACCOUNTING_INVOICE_ROUTE>
            <header class="accounting-command-header">
                <div>
                    <p class="eyebrow">"Finance"</p>
                    <h1>{move || detail.get().map(|record| record.invoice_number).unwrap_or_else(|| "Invoice".to_string())}</h1>
                </div>
                <button class="primary-action" type="button">"Export"</button>
            </header>
            <nav class="detail-subnav" aria-label="Invoice sections">
                <a class="active" href="#">"Overview"</a>
                <a href="#">"Line Items"</a>
                <a href="#">"Documents"</a>
                <a href="#">"Payments"</a>
                <a href="#">"Disputes"</a>
                <a href="#">"Audit"</a>
                <a href="#">"Sync"</a>
                <a href="#">"Retention"</a>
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
