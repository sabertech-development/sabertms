use leptos::*;

const WORKFLOW_GROUPS: &[&str] = &[
    "Eligibility",
    "Batch Builder",
    "Submitted",
    "Funded",
    "Rejected",
    "Paid",
    "Exceptions",
];

const QUEUE_COLUMNS: &[&str] = &[
    "Invoice",
    "Customer",
    "Debtor",
    "Carrier / Load",
    "Invoice Amount",
    "Advance %",
    "Reserve",
    "Fee",
    "Net Funding",
    "Eligibility",
    "Documents",
    "Batch",
    "Factor",
    "Status",
];

const FACTORING_KPIS: &[(&str, &str, &str, &str)] = &[
    ("Eligible Invoices", "eligibility_queue", "status", "ready"),
    ("Advance Total", "advance_total", "funding_status", "all"),
    ("Pending Funding", "pending_funding", "funding_status", "submitted"),
    ("Funded Today", "funded_today", "funding_status", "funded_today"),
    ("Rejected Amount", "rejected_amount", "status", "rejected"),
    ("Fees", "fees", "funding_status", "funded"),
    ("Reserve Held", "reserve_held", "funding_status", "reserve_held"),
    ("Exceptions", "exceptions", "status", "exception"),
];

const INSPECTOR_SECTIONS: &[&str] = &[
    "Factor Configuration",
    "Eligibility Blockers",
    "Invoice Evidence",
    "Batch Submission",
    "Funding Status",
    "Rejection Reason",
    "Payments",
    "Reserve Release",
    "Audit Summary",
];

const SUPPORT_DETAIL_COPY: &str =
    "Support diagnostics require permission. Restricted funding terms, bank details, provider responses, and internal notes stay hidden.";

struct FactoringEmptyState {
    workflow: &'static str,
    title: &'static str,
    body: &'static str,
    primary_action: &'static str,
    secondary_action: &'static str,
}

const FACTORING_EMPTY_STATES: &[FactoringEmptyState] = &[
    FactoringEmptyState {
        workflow: "Eligibility",
        title: "No Eligible Invoices",
        body: "Review invoice blockers, clear filters, or create a batch when eligible receivables are available.",
        primary_action: "Review Invoice Blockers",
        secondary_action: "Clear Filters",
    },
    FactoringEmptyState {
        workflow: "Batch Builder",
        title: "Create Batch",
        body: "No batch-ready invoices match the current filters. Clear filters or start a guided batch when invoices qualify.",
        primary_action: "Create Batch",
        secondary_action: "Clear Filters",
    },
    FactoringEmptyState {
        workflow: "Submitted",
        title: "No Submitted Batches",
        body: "Submitted batches appear here after factor handoff and remain tied to audited submission evidence.",
        primary_action: "Clear Filters",
        secondary_action: "Request Access",
    },
    FactoringEmptyState {
        workflow: "Funded",
        title: "No Funded Invoices",
        body: "Funded invoices appear after factor confirmation. Restricted funding details stay hidden without permission.",
        primary_action: "Clear Filters",
        secondary_action: "Request Access",
    },
    FactoringEmptyState {
        workflow: "Rejected",
        title: "No Rejected Amounts",
        body: "Rejected invoices appear here with safe reason summaries when the factor or internal review declines funding.",
        primary_action: "Clear Filters",
        secondary_action: "Review Invoice Blockers",
    },
    FactoringEmptyState {
        workflow: "Paid",
        title: "No Paid Factoring Records",
        body: "Paid factoring records appear after payment and reserve release evidence is available.",
        primary_action: "Clear Filters",
        secondary_action: "Request Access",
    },
    FactoringEmptyState {
        workflow: "Exceptions",
        title: "No Exceptions",
        body: "Invoice blockers, document gaps, factor sync failures, and permission-safe review items appear here.",
        primary_action: "Review Invoice Blockers",
        secondary_action: "Clear Filters",
    },
];

const BATCH_BUILDER_STEPS: &[(&str, &str)] = &[
    ("Select Factor", "Choose the approved factor account for this batch."),
    ("Choose Eligible Invoices", "Select route-backed eligible invoices with no unresolved blockers."),
    ("Review Advance Reserve Fees", "Review advance, reserve, fee, and net funding totals."),
    ("Validate Documents", "Confirm required invoices, rate evidence, and document packets."),
    ("Review Restrictions", "Check restricted terms, redactions, and permission-safe warnings."),
    ("Submit Batch", "Submit the audited batch when all validations pass."),
];

const BATCH_REVIEW_COUNTS: &[&str] = &[
    "Eligible",
    "Skipped",
    "Blocked",
    "Restricted",
    "Duplicate",
    "High Risk",
    "Approval Required",
];

const FUNDING_PREVIEW_FIELDS: &[&str] = &[
    "Gross Invoice Amount",
    "Advance Amount",
    "Reserve",
    "Fees",
    "Net Funding",
    "Expected Reserve Release",
];

const ROW_STATES: &[(&str, &str, &str)] = &[
    ("eligible", "Eligible", "Ready for batch review"),
    ("blocked", "Blocked", "Review blocker"),
    ("missing_documents", "Missing Documents", "Documents required"),
    ("already_submitted", "Already Submitted", "Submitted to factor"),
    ("funded", "Funded", "Funding confirmed"),
    ("rejected", "Rejected", "Safe rejection summary"),
    ("paid", "Paid", "Payment recorded"),
    ("reserve_held", "Reserve Held", "Reserve pending release"),
    ("disputed", "Disputed", "Review dispute"),
    ("sync_failed", "Sync Failed", "Provider sync needs review"),
    ("stale", "Stale", "Refresh evidence"),
    ("selected", "Selected", "Active row"),
    ("hover", "Hover", "Pointer row"),
    ("keyboard_focus", "Keyboard Focus", "Focused row"),
];

const DOCUMENT_PACKET_ITEMS: &[(&str, &str, &str)] = &[
    ("Invoice PDF", "invoice_pdf", "Attach invoice PDF"),
    ("POD", "pod", "Attach proof of delivery"),
    ("BOL", "bol", "Attach bill of lading"),
    ("Rate Confirmation", "rate_confirmation", "Attach rate confirmation"),
    ("Factoring Agreement", "factoring_agreement", "Attach factoring agreement"),
    ("Notice of Assignment", "notice_of_assignment", "Attach notice of assignment"),
    ("Debtor Approval", "debtor_approval", "Attach debtor approval"),
    ("Accessorial Backup", "accessorial_backup", "Attach accessorial backup"),
    ("Remittance Evidence", "remittance_evidence", "Attach remittance evidence"),
];

const NOTICE_ASSIGNMENT_STATES: &[(&str, &str)] = &[
    ("Received", "Debtor received notice"),
    ("Viewed", "Debtor viewed notice"),
    ("Acknowledged", "Acknowledgment captured"),
    ("Rejected", "Rejection requires review"),
    ("Requires Reissue", "Notice must be reissued"),
];

const AGREEMENT_VERSION_FIELDS: &[(&str, &str)] = &[
    ("Advance", "Advance terms versioned"),
    ("Reserve", "Reserve terms versioned"),
    ("Fees", "Fee terms versioned"),
    ("Recourse", "Recourse terms versioned"),
    ("Documents", "Document terms versioned"),
    ("Cutoff", "Cutoff terms versioned"),
    ("Eligibility", "Eligibility terms versioned"),
    ("Reserve Release", "Release terms versioned"),
];

const RECOURSE_POLICY_FIELDS: &[(&str, &str)] = &[
    ("Recourse", "Carrier responsible by policy"),
    ("Non-Recourse", "Factor responsible except exclusions"),
    ("Limited Recourse", "Shared responsibility by condition"),
    ("Dispute Recourse", "Dispute responsibility explicit"),
    ("Chargeback", "Chargeback responsibility visible"),
];

const ASSIGNMENT_CONFLICT_FIELDS: &[(&str, &str)] = &[
    ("Existing Lender", "Restricted lender data redacted"),
    ("Existing Factor", "Prior factor assignment checked"),
    ("UCC Lien", "Lien conflicts block submission"),
    ("Assignment", "Receivable ownership checked"),
    ("Customer Restriction", "Customer restriction checked"),
    ("Debtor Restriction", "Debtor restriction checked"),
    ("Owner Review", "Approved override required"),
];

const EXPOSURE_CONTROL_FIELDS: &[(&str, &str)] = &[
    ("Debtor Limit", "Credit limit checked"),
    ("Customer Exposure", "Customer exposure summarized"),
    ("Factor Exposure", "Factor exposure summarized"),
    ("Available Capacity", "Capacity shown when permitted"),
    ("Over Limit", "Approval required before submit"),
];

const CONCENTRATION_RISK_FIELDS: &[(&str, &str)] = &[
    ("Debtor", "Debtor concentration checked"),
    ("Customer", "Customer concentration checked"),
    ("Lane", "Lane concentration checked"),
    ("Region", "Region concentration checked"),
    ("Commodity", "Commodity concentration checked"),
    ("Vertical", "Vertical concentration checked"),
    ("Factor", "Factor concentration checked"),
    ("Account Group", "Account group concentration checked"),
    ("Threshold", "Threshold and safe disabled reason shown"),
    ("Proposed Impact", "Batch impact shown before submit"),
];

const FEE_RESERVE_EXPLANATIONS: &[(&str, &str)] = &[
    ("Invoice Amount", "Gross invoice value before factoring adjustments."),
    ("Advance Percentage", "Portion of the invoice funded up front."),
    ("Advance Amount", "Estimated cash funded at batch approval."),
    ("Reserve Percentage", "Portion held until reserve release conditions are met."),
    ("Reserve Amount", "Estimated holdback before release."),
    ("Discount Fee", "Factor discount calculated from recorded funding terms."),
    ("Service Fee", "Additional fee when configured by factor policy."),
    ("Other Fees", "Other approved factoring charges."),
    ("Net Funded", "Estimated funding after held reserve and fees."),
    ("Expected Reserve Release", "Reserve expected after debtor payment and reconciliation."),
    ("Calculation Basis", "Source record used for the preview calculation."),
    ("Calculation Version", "Versioned deterministic funding model."),
    ("Agreement Version", "Factor agreement version preserved with the preview."),
];

const REJECTION_FIELDS: &[(&str, &str)] = &[
    ("Reason", "Safe rejection summary"),
    ("Source", "Factor or internal review"),
    ("Factor Response Classification", "Classified without raw provider response"),
    ("Required Fix", "Resolve blocker before resubmit"),
    ("Owner", "Assigned finance owner"),
    ("Resubmission Eligibility", "Eligible after required fix"),
    ("Resubmit Action", "Resubmit with audit"),
    ("Audit", "Rejection and resubmit events"),
];

const FUNDING_TIMELINE_STATES: &[&str] = &[
    "Submitted",
    "Accepted",
    "Funded",
    "Reserve Held",
    "Reserve Released",
    "Paid",
    "Rejected",
    "Canceled",
    "Chargeback",
    "Reconciled",
];

const PAYMENT_RESERVE_STATES: &[(&str, &str)] = &[
    ("Debtor Payment", "Payment evidence"),
    ("Factor Remittance", "Remittance redacted until permitted"),
    ("Reserve Held", "Held reserve"),
    ("Reserve Release", "Reserve release review"),
    ("Short Pay", "Short pay review"),
    ("Chargeback", "Chargeback handling"),
    ("Paid", "Paid state"),
    ("Reconciliation", "Payment and reserve reconciliation"),
];

const RESERVE_LEDGER_FIELDS: &[(&str, &str)] = &[
    ("Reserve Hold", "Initial hold entry"),
    ("Reserve Release", "Release entry"),
    ("Offset", "Offset entry"),
    ("Adjustment", "Governed adjustment"),
    ("Chargeback Offset", "Chargeback offset entry"),
    ("Manual Correction", "Audited correction"),
    ("Closing Balance", "Running balance reconciles"),
    ("Audit Link", "Invoice, batch, factor, and audit linked"),
];

const FEE_LEDGER_FIELDS: &[(&str, &str)] = &[
    ("Discount Fee", "Funding calculation fee"),
    ("Service Fee", "Agreement-backed service fee"),
    ("Adjustment", "Governed adjustment"),
    ("Waiver", "Approved waiver"),
    ("Chargeback Fee", "Chargeback fee entry"),
    ("Correction", "Audited correction"),
    ("Closing Fee Balance", "Running balance reconciles"),
    ("Agreement Version", "Factor terms preserved"),
];

const BANK_RECONCILIATION_FIELDS: &[(&str, &str)] = &[
    ("Unmatched", "Deposit needs match"),
    ("Matched", "Funding matched"),
    ("Partial Match", "Partial funding match"),
    ("Amount Variance", "Amount variance visible"),
    ("Date Variance", "Date variance visible"),
    ("Resolved", "Resolution audited"),
    ("Bank Masking", "Bank detail stays masked"),
    ("Ledger Links", "Fee and reserve ledgers linked"),
];

const FUNDING_VARIANCE_FIELDS: &[(&str, &str)] = &[
    ("Over Advance", "Actual funding exceeds expected advance"),
    ("Under Advance", "Actual funding is below expected advance"),
    ("Tolerance", "Tolerance visible"),
    ("Reason", "Reason required"),
    ("Owner", "Owner assigned"),
    ("Resolution", "Resolution audited"),
    ("Ledger Links", "Reconciliation and ledgers linked"),
    ("Chargeback", "Chargeback workflow linked"),
];

const PARTIAL_FUNDING_FIELDS: &[(&str, &str)] = &[
    ("Funded", "Invoice funded"),
    ("Rejected", "Invoice rejected"),
    ("Pending", "Invoice pending"),
    ("Held", "Invoice held"),
    ("Short Paid", "Short-paid invoice"),
    ("Partially Funded", "Partial funding visible"),
    ("Batch Totals", "Totals reconcile"),
    ("Unfunded", "Unfunded invoices stay unfunded"),
];

const PAYMENT_DIRECTION_FIELDS: &[(&str, &str)] = &[
    ("Factor", "Pay factor"),
    ("Lockbox", "Pay lockbox"),
    ("Customer", "Pay customer"),
    ("Broker", "Pay broker"),
    ("Approved Destination", "Approved alternate destination"),
    ("Notice", "Visible in notice"),
    ("Documents", "Visible in document packet"),
    ("Masked", "Bank details masked"),
];

const FACTORING_NOTIFICATION_FIELDS: &[(&str, &str)] = &[
    ("Eligible", "Invoice eligible"),
    ("Submitted", "Batch submitted"),
    ("Rejected", "Batch rejected"),
    ("Funded", "Batch funded"),
    ("Reserve Released", "Reserve released"),
    ("Chargeback", "Chargeback opened"),
    ("Sync Failed", "Sync failed"),
    ("Document Missing", "Document missing"),
    ("Approval Needed", "Approval needed"),
    ("Recipients", "Owner, watcher, team, and role routing"),
];

const FACTOR_HANDOFF_FIELDS: &[(&str, &str)] = &[
    ("Portal Upload", "Upload packet to factor portal"),
    ("Email Packet", "Send controlled document packet"),
    ("API", "Submit through approved integration"),
    ("EDI", "Submit through EDI channel"),
    ("SFTP", "Submit through managed transfer"),
    ("Manual", "Manual handoff with audit"),
    ("Unsupported", "Setup-safe blocked state"),
    ("Owner", "Handoff owner visible"),
    ("Required Steps", "Submission steps tracked"),
    ("Safe Failure", "Failure reason is redacted"),
];

const CUTOFF_CALENDAR_FIELDS: &[(&str, &str)] = &[
    ("Cutoff Time", "Factor cutoff visible"),
    ("Business Days", "Eligible days tracked"),
    ("Holidays", "Holiday rules applied"),
    ("Timezone", "Timezone explicit"),
    ("Expected Funding", "Expected funding date calculated"),
    ("Missed Cutoff", "Warning before submit"),
    ("Next Window", "Next eligible submission window"),
    ("Historical Snapshot", "Submitted batch snapshot preserved"),
];

const EXCEPTION_QUEUE_FIELDS: &[(&str, &str)] = &[
    ("Missing Documents", "Document gaps actionable"),
    ("Duplicate Risk", "Duplicate candidates reviewed"),
    ("Lien Conflict", "Assignment conflicts surfaced"),
    ("Debtor Limit", "Exposure blockers visible"),
    ("Concentration Risk", "Concentration approval tracked"),
    ("Rejected Invoice", "Safe rejection summary"),
    ("Sync Failed", "Provider sync retry state"),
    ("Reserve Mismatch", "Reserve ledger mismatch"),
    ("Funding Variance", "Funding variance resolution"),
    ("Chargeback", "Chargeback workflow linked"),
    ("Cutoff Missed", "Next funding window shown"),
    ("Affected Record", "Route-backed record link"),
];

const OVERRIDE_GOVERNANCE_FIELDS: &[(&str, &str)] = &[
    ("Eligibility", "Eligibility override governed"),
    ("Funding Calculation", "Funding math override governed"),
    ("Document Requirement", "Document override governed"),
    ("Duplicate Block", "Duplicate block override governed"),
    ("Concentration Block", "Concentration override governed"),
    ("Cutoff Block", "Cutoff override governed"),
    ("Approver", "Approval required"),
    ("Expiration", "Override expiration tracked"),
    ("Risk Acceptance", "Risk acceptance required"),
    ("Audit Evidence", "Evidence required"),
];

const SETTLEMENT_CLOSEOUT_FIELDS: &[(&str, &str)] = &[
    ("Debtor Paid", "Debtor payment required"),
    ("Reserve Released", "Reserve released or offset"),
    ("Fees Settled", "Fees settled"),
    ("Chargebacks Resolved", "Chargebacks resolved"),
    ("Reconciliation Passed", "Bank reconciliation passed"),
    ("Closeout Actor", "Closeout actor audited"),
    ("Closeout Timestamp", "Closeout timestamp captured"),
    ("Final Balances", "Reserve and fee balances preserved"),
];

const CHARGEBACK_WORKFLOW_FIELDS: &[(&str, &str)] = &[
    ("Open", "Chargeback opened"),
    ("Investigate", "Investigation state"),
    ("Approve", "Approve recovery path"),
    ("Reject", "Reject chargeback"),
    ("Recover", "Recovery recorded"),
    ("Reserve Offset", "Reserve offset linked"),
    ("Write Off", "Write-off governed"),
    ("Recourse Policy", "Recourse policy applied"),
    ("Ledger Links", "Reserve and fee ledgers linked"),
    ("Reconciliation", "Bank reconciliation linked"),
];

const COMMUNICATION_LOG_FIELDS: &[(&str, &str)] = &[
    ("Email", "Email evidence logged"),
    ("Notice", "Notice evidence linked"),
    ("Portal Message", "Portal message logged"),
    ("Call", "Call evidence logged"),
    ("Template", "Template reference preserved"),
    ("Customer", "Customer recipient scoped"),
    ("Debtor", "Debtor recipient scoped"),
    ("Factor", "Factor recipient scoped"),
    ("Chargeback", "Chargeback communication linked"),
    ("Settlement", "Settlement communication linked"),
];

const DUPLICATE_PREVENTION_FIELDS: &[(&str, &str)] = &[
    ("Invoice", "Duplicate invoice check"),
    ("Customer", "Customer scope check"),
    ("Factor", "Factor account check"),
    ("Batch", "Batch identity check"),
    ("Funding Snapshot", "Funding snapshot check"),
    ("Safe Next Action", "Review duplicate candidate"),
];

const FACTOR_SYNC_FIELDS: &[(&str, &str)] = &[
    ("Submission ID", "External submission reference"),
    ("External Status", "Provider status summary"),
    ("Factor Reference", "Redacted factor reference"),
    ("Retry", "Idempotent retry"),
    ("Dead Letter", "Failure review state"),
    ("Reconciliation", "Sync reconciliation state"),
    ("Last Sync", "Last sync timestamp"),
];

const FACTORING_EXPORTS: &[(&str, &str)] = &[
    ("Eligibility Export", "/api/finance/factoring/eligibility/export"),
    ("Batches Export", "/api/finance/factoring/batches/export"),
    ("Funded Export", "/api/finance/factoring/funded/export"),
    ("Rejections Export", "/api/finance/factoring/rejections/export"),
    ("Reserves Export", "/api/finance/factoring/reserves/export"),
];

const RETENTION_POLICY_FIELDS: &[(&str, &str)] = &[
    ("Legal Hold", "Legal hold active state"),
    ("Retention Policy", "Governed factoring record"),
    ("Hard Delete", "Hard delete blocked"),
    ("Archive", "Destructive archive blocked"),
    ("Purge", "Purge blocked"),
    ("Evidence", "Evidence deletion blocked"),
    ("Packet", "Packet deletion blocked"),
];

const FACTORING_PERMISSION_ACTIONS: &[(&str, &str)] = &[
    ("Batch Create", "Factoring write permission"),
    ("Batch Update", "Factoring write permission"),
    ("Submit", "Factoring write permission"),
    ("Cancel", "Factoring write permission"),
    ("Approve", "Factoring write permission"),
    ("Funding View", "Restricted funding permission"),
    ("Reserve Release", "Factoring funding permission"),
    ("Export", "Factoring export permission"),
    ("Sync", "Factoring write permission"),
    ("Support", "Restricted support permission"),
    ("Legal Hold", "Factoring write permission"),
    ("Admin", "Restricted admin permission"),
];

const CSRF_IDEMPOTENCY_ACTIONS: &[(&str, &str)] = &[
    ("CSRF", "Required for every factoring mutation"),
    ("Idempotency", "Required for retryable writes"),
    ("Export Generation", "Requires idempotency key"),
    ("Replay", "Safe replay preserves redaction"),
    ("Errors", "Stable route-safe errors"),
];

const TENANT_REDACTION_RULES: &[(&str, &str)] = &[
    ("Tenant Scope", "Cross-company access fails closed"),
    ("Funding Terms", "Restricted funding terms redacted"),
    ("Internal Notes", "Internal notes redacted"),
    ("Credentials", "Factor credentials redacted"),
    ("Provider Payloads", "Provider payloads redacted"),
    ("Bank Details", "Bank and remittance details redacted"),
    ("Support", "Support diagnostics redacted"),
];

const STALE_WRITE_GUARDS: &[(&str, &str)] = &[
    ("Expected Version", "Required on stateful mutations"),
    ("Refresh Guidance", "Refresh and retry with latest version"),
    ("Batch", "Batch edits use optimistic concurrency"),
    ("Documents", "Document packet updates are guarded"),
    ("Funding", "Funding and reserve changes are guarded"),
    ("Sync", "Sync updates are guarded"),
    ("Legal Hold", "Legal hold updates are guarded"),
];

const RATE_LIMIT_RULES: &[(&str, &str)] = &[
    ("Eligibility Refresh", "Refresh requests are limited"),
    ("Batch Create", "Batch creation is limited"),
    ("Batch Submit", "Submit attempts are limited"),
    ("Invoice Selection", "Selection changes are limited"),
    ("Export", "Export generation is limited"),
    ("Sync Retry", "Sync retries are limited"),
    ("Reserve Release", "Reserve release is limited"),
    ("Chargeback", "Chargeback creation is limited"),
];

const KILL_SWITCH_CONTROLS: &[(&str, &str)] = &[
    ("Eligibility", "Pause eligibility decisions"),
    ("Batch Creation", "Pause new batch creation"),
    ("Submission", "Pause factor submission"),
    ("Invoice Selection", "Pause invoice selection"),
    ("Exports", "Pause factoring exports"),
    ("Factor Sync", "Pause provider sync"),
    ("Reserve Release", "Pause reserve release"),
    ("Chargebacks", "Pause chargebacks"),
    ("Rejections", "Pause rejection updates"),
    ("Legal Hold", "Pause legal hold changes"),
    ("Support Diagnostics", "Pause support diagnostics"),
];

const STABLE_ERROR_MODEL: &[(&str, &str)] = &[
    ("Missing Documents", "Attach required documents"),
    ("Ineligible Invoice", "Review eligibility blockers"),
    ("Duplicate Submission", "Open existing record"),
    ("Stale Batch", "Refresh and retry"),
    ("Sync Failed", "Review sync status"),
    ("Permission Denied", "Request permission"),
    ("Export Restricted", "Request export access"),
    ("Support Denied", "Request support access"),
];

const RESPONSIVE_FACTS: &[&str] = &[
    "desktop table and inspector side by side",
    "laptop keeps compact filters and table-first order",
    "narrow collapses inspector to drawer behavior",
    "tablet stacks panels without double scroll traps",
    "mobile-adjacent preserves selected work and focus",
];

const FACTOR_CONFIG_FIELDS: &[&str] = &[
    "Factor Name",
    "Agreement",
    "Advance Percentage",
    "Reserve Percentage",
    "Fee Schedule",
    "Eligible Customers",
    "Eligible Debtors",
    "Excluded Accounts",
    "Document Requirements",
    "Submission Method",
    "Remittance Rules",
    "External Identifiers",
    "Approval State",
    "Configuration History",
];

const ELIGIBILITY_CHECKS: &[(&str, &str)] = &[
    ("Invoice Status", "Invoice must be open and factorable."),
    ("Customer Debtor", "Customer and debtor must be eligible for the factor."),
    ("Amount", "Invoice amount must be valid and above zero."),
    ("Age", "Invoice must be inside allowed aging rules."),
    ("Documents", "Required packet documents must be attached."),
    ("Disputes", "Disputed invoices require resolution."),
    ("Credit Hold", "Credit holds block submission."),
    ("Duplicate Submission", "Previously submitted invoices are blocked."),
    ("Prior Funding", "Already funded invoices cannot be submitted again."),
    ("Closed Period", "Closed accounting periods block funding changes."),
    ("Factor Exclusions", "Excluded accounts are blocked."),
    ("Required Approvals", "Approval-required invoices need approval before submit."),
];

const BATCH_MODEL_STATES: &[(&str, &str)] = &[
    ("Draft", "Editable batch before readiness checks."),
    ("Ready", "Eligible batch ready for submission."),
    ("Submitted", "Sent to factor."),
    ("Accepted", "Factor accepted batch."),
    ("Funded", "Funds confirmed."),
    ("Rejected", "Rejected with safe reason and resubmit path."),
    ("Paid", "Paid and reconciled."),
    ("Canceled", "Canceled before completion."),
];

const INSPECTOR_STATES: &[(&str, &str, &str)] = &[
    ("none", "No factoring work selected", "Select an invoice, batch, or funding record to review eligibility, documents, funding status, and audit evidence."),
    ("invoice", "Invoice selected", "Review factor configuration, eligibility blockers, invoice evidence, documents, and audit summary."),
    ("batch", "Batch selected", "Review batch submission, skipped invoices, restrictions, funding preview, and submit readiness."),
    ("funding", "Funding selected", "Review funding status, rejection reason, payments, reserve release, and restricted financial details."),
];

#[component]
pub fn FactoringPage() -> impl IntoView {
    let active_workflow = create_rw_signal(WORKFLOW_GROUPS[0]);
    let active_kpi = create_rw_signal("eligibility_queue");
    let active_sort = create_rw_signal("updated_desc");
    let active_density = create_rw_signal("compact");
    let show_batch_builder = create_rw_signal(false);
    let submit_confirmed = create_rw_signal(false);
    let inspector_state = create_rw_signal("none");

    view! {
        <section class="feature-page enterprise-route-shell factoring-workspace">
            <header class="feature-header enterprise-command-header">
                <div>
                    <p class="eyebrow">"Finance"</p>
                    <h1>"Factoring"</h1>
                </div>
                <button class="primary-action" type="button" on:click=move |_| show_batch_builder.set(true)>"Create Batch"</button>
            </header>

            <Show when=move || show_batch_builder.get()>
                <aside
                    class="factoring-batch-builder"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Guided factoring batch builder"
                    data-eligibility-route="/api/finance/factoring/eligibility"
                    data-create-route="/api/finance/factoring/batches"
                    data-draft-route="/api/finance/factoring/batches/:batch_id"
                    data-add-invoice-route="/api/finance/factoring/batches/:batch_id/invoices"
                    data-remove-invoice-route="/api/finance/factoring/batches/:batch_id/invoices/:invoice_id"
                    data-review-route="/api/finance/factoring/batches/:batch_id/review"
                    data-cancel-route="/api/finance/factoring/batches/:batch_id/cancel"
                    data-submit-route="/api/finance/factoring/batches/:batch_id/submit"
                >
                    <header>
                        <div>
                            <p class="eyebrow">"Batch Builder"</p>
                            <h2>"Create factoring batch"</h2>
                        </div>
                        <button class="secondary-action" type="button" on:click=move |_| show_batch_builder.set(false)>"Close"</button>
                    </header>
                    <ol class="factoring-batch-steps">
                        {BATCH_BUILDER_STEPS.iter().copied().map(|(label, copy)| view! {
                            <li>
                                <strong>{label}</strong>
                                <span>{copy}</span>
                            </li>
                        }).collect_view()}
                    </ol>
                    <div class="factoring-batch-recovery" data-draft-recovery="safe">
                        <strong>"Draft recovery ready"</strong>
                        <span>"Closing the drawer keeps the operator in the factoring workspace and preserves safe draft recovery for route-backed batch data."</span>
                    </div>
                    <section class="factoring-batch-review" aria-label="Factoring batch review">
                        <div>
                            <h3>"Batch review"</h3>
                            <p>"Review skipped, blocked, restricted, duplicate, high-risk, and approval-required invoices before submit."</p>
                        </div>
                        <dl class="factoring-review-counts">
                            {BATCH_REVIEW_COUNTS.iter().map(|label| view! {
                                <div>
                                    <dt>{*label}</dt>
                                    <dd>"Awaiting review"</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                        <dl class="factoring-funding-preview" aria-label="Funding preview">
                            {FUNDING_PREVIEW_FIELDS.iter().map(|label| view! {
                                <div>
                                    <dt>{*label}</dt>
                                    <dd>"Restricted until reviewed"</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                        <label class="factoring-submit-confirmation">
                            <input
                                type="checkbox"
                                aria-label="Confirm factoring batch review before submit"
                                on:change=move |event| submit_confirmed.set(event_target_checked(&event))
                            />
                            <span>"I reviewed blockers, restricted invoices, funding preview, and required approvals."</span>
                        </label>
                    </section>
                    <footer>
                        <button class="secondary-action" type="button" data-batch-action="save-draft">"Save Draft"</button>
                        <button class="secondary-action" type="button" data-batch-action="cancel">"Cancel Batch"</button>
                        <button
                            class="primary-action"
                            type="button"
                            data-batch-action="submit"
                            disabled=move || !submit_confirmed.get()
                        >
                            "Submit Batch"
                        </button>
                    </footer>
                </aside>
            </Show>

            <section class="feature-layout">
                <section class="work-area">
                    <nav
                        class="queue-tabs enterprise-saved-view-tabs factoring-workflow-tabs"
                        aria-label="Factoring workflow groups"
                        data-invoices-route="/api/finance/factoring/invoices"
                        data-batches-route="/api/finance/factoring/batches"
                    >
                        {WORKFLOW_GROUPS.iter().copied().map(|group| view! {
                            <button
                                type="button"
                                class:active=move || active_workflow.get() == group
                                aria-pressed=move || active_workflow.get() == group
                                data-workflow-filter=factoring_workflow_filter(group)
                                on:click=move |_| {
                                    active_workflow.set(group);
                                    active_kpi.set(factoring_workflow_filter(group));
                                }
                            >
                                {group}
                            </button>
                        }).collect_view()}
                    </nav>

                    <section
                        class="factoring-kpi-row enterprise-status-strip"
                        aria-label="Factoring KPI summary"
                        data-summary-route="/api/finance/factoring/summary"
                    >
                        {FACTORING_KPIS.iter().copied().map(|(label, filter, param, value)| view! {
                            <button
                                class:active=move || active_kpi.get() == filter
                                type="button"
                                data-kpi-filter=filter
                                data-filter-param=param
                                data-filter-value=value
                                aria-pressed=move || active_kpi.get() == filter
                                on:click=move |_| active_kpi.set(filter)
                            >
                                <span>{label}</span>
                                <strong>"Awaiting data"</strong>
                            </button>
                        }).collect_view()}
                    </section>

                    <div class="enterprise-filter-bar route-filter-row factoring-filter-row" aria-label="Factoring filters">
                        <input type="search" aria-label="Search factoring work" placeholder="Search invoices, customers, debtors, batches" />
                        <select aria-label="Factor">
                            <option>"All factors"</option>
                        </select>
                        <select aria-label="Eligibility">
                            <option>"All eligibility"</option>
                        </select>
                        <select aria-label="Funding status">
                            <option>"All funding"</option>
                        </select>
                        <button class="secondary-action" type="button">"Apply"</button>
                        <button class="secondary-action" type="button">"Clear"</button>
                        <span class="form-field-chip">{move || format!("Workflow: {}", active_workflow.get())}</span>
                        <span class="form-field-chip">{move || format!("KPI filter: {}", active_kpi.get())}</span>
                    </div>

                    <div
                        class="factoring-table-controls"
                        aria-label="Factoring table controls"
                        data-invoices-route="/api/finance/factoring/invoices"
                        data-batches-route="/api/finance/factoring/batches"
                        data-pagination="cursor"
                    >
                        <span class="form-field-chip">"Selected 0"</span>
                        <label>
                            <span>"Sort"</span>
                            <select
                                aria-label="Sort factoring queue"
                                on:change=move |event| active_sort.set(event_target_value(&event).leak())
                            >
                                <option value="updated_desc">"Recently updated"</option>
                                <option value="invoice_amount_desc">"Invoice amount"</option>
                                <option value="advance_amount_desc">"Advance amount"</option>
                                <option value="reserve_amount_desc">"Reserve held"</option>
                                <option value="status_asc">"Status"</option>
                                <option value="factor_asc">"Factor"</option>
                            </select>
                        </label>
                        <label>
                            <span>"Density"</span>
                            <select
                                aria-label="Table density"
                                on:change=move |event| active_density.set(event_target_value(&event).leak())
                            >
                                <option value="compact">"Compact"</option>
                                <option value="comfortable">"Comfortable"</option>
                            </select>
                        </label>
                        <button class="secondary-action" type="button" data-column-manager="factoring">"Columns"</button>
                        <button class="secondary-action" type="button" data-page-action="previous">"Previous"</button>
                        <button class="secondary-action" type="button" data-page-action="next">"Next"</button>
                        <span class="form-field-chip">{move || format!("Sort: {}", active_sort.get())}</span>
                        <span class="form-field-chip">{move || format!("Density: {}", active_density.get())}</span>
                    </div>

                    <div class="factoring-row-state-legend" aria-label="Factoring row states">
                        {ROW_STATES.iter().copied().map(|(state, label, help)| view! {
                            <span data-row-state=state>
                                <strong>{label}</strong>
                                <em>{help}</em>
                            </span>
                        }).collect_view()}
                    </div>

                    <section
                        class="factoring-document-packet"
                        aria-label="Factoring document packet"
                        data-invoice-documents-route="/api/finance/factoring/invoices/:invoice_id/documents"
                        data-attach-document-route="/api/finance/factoring/invoices/:invoice_id/documents"
                        data-batch-packet-route="/api/finance/factoring/batches/:batch_id/document-packet"
                        data-update-batch-packet-route="/api/finance/factoring/batches/:batch_id/document-packet"
                        data-documents-browser-route="/documents"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Documents"</p>
                                <h2>"Factoring packet"</h2>
                            </div>
                            <button class="secondary-action" type="button">"Review Documents"</button>
                        </header>
                        <dl>
                            {DOCUMENT_PACKET_ITEMS.iter().copied().map(|(label, key, next_action)| view! {
                                <div data-document-type=key>
                                    <dt>{label}</dt>
                                    <dd>
                                        <span>"Missing until attached"</span>
                                        <em>{next_action}</em>
                                    </dd>
                                </div>
                            }).collect_view()}
                        </dl>
                        <div class="factoring-packet-policy" aria-label="Packet policy">
                            <span>"Required for submission"</span>
                            <span>"Factor policy"</span>
                            <span>"Retention policy"</span>
                            <span>"Legal hold sensitive"</span>
                        </div>
                    </section>

                    <section
                        class="factoring-fee-reserve-panel"
                        aria-label="Factoring fee and reserve explanation"
                        data-funding-model="deterministic_funding_calculation"
                        data-funding-preview-route="/api/finance/factoring/invoices/:invoice_id/funding-preview"
                        data-review-route="/api/finance/factoring/batches/:batch_id/review"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Funding"</p>
                                <h2>"Fee and reserve preview"</h2>
                            </div>
                            <span class="form-field-chip">"Restricted until permitted"</span>
                        </header>
                        <dl>
                            {FEE_RESERVE_EXPLANATIONS.iter().copied().map(|(label, explanation)| view! {
                                <div title=explanation>
                                    <dt>{label}</dt>
                                    <dd>{explanation}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-notice-panel"
                        aria-label="Notice of assignment workflow"
                        data-notices-route="/api/finance/factoring/notices"
                        data-create-notice-route="/api/finance/factoring/invoices/:invoice_id/notice-of-assignment"
                        data-update-notice-route="/api/finance/factoring/notices/:notice_id"
                        data-submit-blocker="finance_factoring_notice_ack_required"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Notice"</p>
                                <h2>"Notice of assignment"</h2>
                            </div>
                            <span class="form-field-chip">"Acknowledgment required"</span>
                        </header>
                        <dl>
                            {NOTICE_ASSIGNMENT_STATES.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-agreement-panel"
                        aria-label="Factoring agreement versioning"
                        data-factor-agreements-route="/api/finance/factoring/factors/:factor_id/agreements"
                        data-create-factor-agreement-route="/api/finance/factoring/factors/:factor_id/agreements"
                        data-batch-agreement-snapshot-route="/api/finance/factoring/batches/:batch_id/agreement-snapshot"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Agreement"</p>
                                <h2>"Agreement versioning"</h2>
                            </div>
                            <span class="form-field-chip">"Snapshot preserved"</span>
                        </header>
                        <dl>
                            {AGREEMENT_VERSION_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-recourse-panel"
                        aria-label="Factoring recourse policy"
                        data-recourse-policy-route="/api/finance/factoring/factors/:factor_id/recourse-policy"
                        data-update-recourse-policy-route="/api/finance/factoring/factors/:factor_id/recourse-policy"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Risk"</p>
                                <h2>"Recourse policy"</h2>
                            </div>
                            <span class="form-field-chip">"Chargeback visible"</span>
                        </header>
                        <dl>
                            {RECOURSE_POLICY_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-rejection-panel"
                        aria-label="Factoring rejection workflow"
                        data-rejections-route="/api/finance/factoring/rejections"
                        data-update-rejection-route="/api/finance/factoring/rejections/:rejection_id"
                        data-resubmit-route="/api/finance/factoring/batches/:batch_id/resubmit"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Rejections"</p>
                                <h2>"Rejection workflow"</h2>
                            </div>
                            <button class="secondary-action" type="button">"Review Rejections"</button>
                        </header>
                        <dl>
                            {REJECTION_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-timeline-panel"
                        aria-label="Factoring funding timeline"
                        data-batch-timeline-route="/api/finance/factoring/batches/:batch_id/timeline"
                        data-invoice-timeline-route="/api/finance/factoring/invoices/:invoice_id/timeline"
                        data-batch-audit-route="/api/finance/factoring/batches/:batch_id/audit"
                        data-invoice-audit-route="/api/finance/factoring/invoices/:invoice_id/audit"
                        data-funding-audit-route="/api/finance/factoring/funding/:funding_id/audit"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Timeline"</p>
                                <h2>"Audit timeline"</h2>
                            </div>
                            <span class="form-field-chip">"Permission aware"</span>
                        </header>
                        <ol>
                            {FUNDING_TIMELINE_STATES.iter().map(|state| view! {
                                <li>
                                    <strong>{*state}</strong>
                                    <span>"Actor, source, timestamp, safe reason, and related invoice or batch links appear when route data is available."</span>
                                </li>
                            }).collect_view()}
                        </ol>
                    </section>

                    <section
                        class="factoring-payment-reserve-panel"
                        aria-label="Factoring payment and reserve tracking"
                        data-payments-route="/api/finance/factoring/payments"
                        data-reserves-route="/api/finance/factoring/reserves"
                        data-reserve-release-route="/api/finance/factoring/reserves/:reserve_id/release"
                        data-chargebacks-route="/api/finance/factoring/chargebacks"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Payments"</p>
                                <h2>"Payment and reserve tracking"</h2>
                            </div>
                            <span class="form-field-chip">"Remittance redacted"</span>
                        </header>
                        <dl>
                            {PAYMENT_RESERVE_STATES.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-reserve-ledger-panel"
                        aria-label="Reserve ledger"
                        data-reserve-ledger-route="/api/finance/factoring/reserve-ledger"
                        data-invoice-reserve-ledger-route="/api/finance/factoring/invoices/:invoice_id/reserve-ledger"
                        data-reserve-ledger-adjustment-route="/api/finance/factoring/reserve-ledger/adjustments"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Ledger"</p>
                                <h2>"Reserve ledger"</h2>
                            </div>
                            <span class="form-field-chip">"Append only"</span>
                        </header>
                        <dl>
                            {RESERVE_LEDGER_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-fee-ledger-panel"
                        aria-label="Fee ledger"
                        data-fee-ledger-route="/api/finance/factoring/fee-ledger"
                        data-invoice-fee-ledger-route="/api/finance/factoring/invoices/:invoice_id/fee-ledger"
                        data-fee-ledger-adjustment-route="/api/finance/factoring/fee-ledger/adjustments"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Ledger"</p>
                                <h2>"Fee ledger"</h2>
                            </div>
                            <span class="form-field-chip">"Agreement backed"</span>
                        </header>
                        <dl>
                            {FEE_LEDGER_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-bank-reconciliation-panel"
                        aria-label="Bank reconciliation"
                        data-bank-reconciliation-route="/api/finance/factoring/bank-reconciliation"
                        data-bank-reconciliation-match-route="/api/finance/factoring/bank-reconciliation/match"
                        data-bank-reconciliation-resolve-route="/api/finance/factoring/bank-reconciliation/:reconciliation_id/resolve"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Reconciliation"</p>
                                <h2>"Bank reconciliation"</h2>
                            </div>
                            <span class="form-field-chip">"Bank masked"</span>
                        </header>
                        <dl>
                            {BANK_RECONCILIATION_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-funding-variance-panel"
                        aria-label="Funding variances"
                        data-funding-variances-route="/api/finance/factoring/funding-variances"
                        data-funding-variance-resolve-route="/api/finance/factoring/funding-variances/:variance_id/resolve"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Variance"</p>
                                <h2>"Funding variances"</h2>
                            </div>
                            <span class="form-field-chip">"Cannot ignore"</span>
                        </header>
                        <dl>
                            {FUNDING_VARIANCE_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-partial-funding-panel"
                        aria-label="Partial funding"
                        data-funding-results-route="/api/finance/factoring/batches/:batch_id/funding-results"
                        data-update-funding-results-route="/api/finance/factoring/batches/:batch_id/funding-results"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Funding"</p>
                                <h2>"Partial funding"</h2>
                            </div>
                            <span class="form-field-chip">"Invoice accurate"</span>
                        </header>
                        <dl>
                            {PARTIAL_FUNDING_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-payment-direction-panel"
                        aria-label="Payment direction"
                        data-payment-direction-route="/api/finance/factoring/invoices/:invoice_id/payment-direction"
                        data-update-payment-direction-route="/api/finance/factoring/invoices/:invoice_id/payment-direction"
                        data-submit-blocker="finance_factoring_payment_direction_conflict"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Direction"</p>
                                <h2>"Payment direction"</h2>
                            </div>
                            <span class="form-field-chip">"Masked"</span>
                        </header>
                        <dl>
                            {PAYMENT_DIRECTION_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-notification-panel"
                        aria-label="Factoring notifications"
                        data-notifications-route="/api/finance/factoring/notifications"
                        data-create-notification-subscription-route="/api/finance/factoring/notifications/subscriptions"
                        data-update-notification-subscription-route="/api/finance/factoring/notifications/subscriptions/:subscription_id"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Notifications"</p>
                                <h2>"Notification workflow"</h2>
                            </div>
                            <span class="form-field-chip">"Recipient safe"</span>
                        </header>
                        <dl>
                            {FACTORING_NOTIFICATION_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-handoff-panel"
                        aria-label="Factor handoff"
                        data-factor-handoff-route="/api/finance/factoring/factors/:factor_id/handoff"
                        data-batch-handoff-route="/api/finance/factoring/batches/:batch_id/handoff"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Handoff"</p>
                                <h2>"Factor handoff"</h2>
                            </div>
                            <span class="form-field-chip">"Credentials hidden"</span>
                        </header>
                        <dl>
                            {FACTOR_HANDOFF_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-cutoff-panel"
                        aria-label="Funding cutoff calendar"
                        data-cutoff-calendar-route="/api/finance/factoring/factors/:factor_id/cutoff-calendar"
                        data-cutoff-review-route="/api/finance/factoring/batches/:batch_id/cutoff-review"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Cutoff"</p>
                                <h2>"Funding cutoff calendar"</h2>
                            </div>
                            <span class="form-field-chip">"Snapshot required"</span>
                        </header>
                        <dl>
                            {CUTOFF_CALENDAR_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-exception-panel"
                        aria-label="Factoring exception queue"
                        data-exceptions-route="/api/finance/factoring/exceptions"
                        data-update-exception-route="/api/finance/factoring/exceptions/:exception_id"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Exceptions"</p>
                                <h2>"Exception queue"</h2>
                            </div>
                            <span class="form-field-chip">"Support redacted"</span>
                        </header>
                        <dl>
                            {EXCEPTION_QUEUE_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-override-panel"
                        aria-label="Manual override governance"
                        data-create-override-route="/api/finance/factoring/overrides"
                        data-approve-override-route="/api/finance/factoring/overrides/:override_id/approve"
                        data-revoke-override-route="/api/finance/factoring/overrides/:override_id/revoke"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Overrides"</p>
                                <h2>"Manual override governance"</h2>
                            </div>
                            <span class="form-field-chip">"Approval required"</span>
                        </header>
                        <dl>
                            {OVERRIDE_GOVERNANCE_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-settlement-panel"
                        aria-label="Settlement and reserve closeout"
                        data-settlements-route="/api/finance/factoring/settlements"
                        data-settle-invoice-route="/api/finance/factoring/invoices/:invoice_id/settle"
                        data-closeout-batch-route="/api/finance/factoring/batches/:batch_id/closeout"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Settlement"</p>
                                <h2>"Settlement and reserve closeout"</h2>
                            </div>
                            <span class="form-field-chip">"Fails closed"</span>
                        </header>
                        <dl>
                            {SETTLEMENT_CLOSEOUT_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-chargeback-panel"
                        aria-label="Chargeback workflow"
                        data-chargebacks-route="/api/finance/factoring/chargebacks"
                        data-create-chargeback-route="/api/finance/factoring/chargebacks"
                        data-update-chargeback-route="/api/finance/factoring/chargebacks/:chargeback_id"
                        data-resolve-chargeback-route="/api/finance/factoring/chargebacks/:chargeback_id/resolve"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Chargebacks"</p>
                                <h2>"Chargeback workflow"</h2>
                            </div>
                            <span class="form-field-chip">"Recourse linked"</span>
                        </header>
                        <dl>
                            {CHARGEBACK_WORKFLOW_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-communication-panel"
                        aria-label="Customer and debtor communication log"
                        data-communications-route="/api/finance/factoring/communications"
                        data-create-communication-route="/api/finance/factoring/communications"
                        data-invoice-communications-route="/api/finance/factoring/invoices/:invoice_id/communications"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Communications"</p>
                                <h2>"Customer and debtor communication log"</h2>
                            </div>
                            <span class="form-field-chip">"Recipients redacted"</span>
                        </header>
                        <dl>
                            {COMMUNICATION_LOG_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-duplicate-panel"
                        aria-label="Duplicate prevention"
                        data-duplicate-check-route="/api/finance/factoring/duplicate-check"
                        data-add-invoice-route="/api/finance/factoring/batches/:batch_id/invoices"
                        data-submit-route="/api/finance/factoring/batches/:batch_id/submit"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Risk"</p>
                                <h2>"Duplicate prevention"</h2>
                            </div>
                            <span class="form-field-chip">"Fails closed"</span>
                        </header>
                        <dl>
                            {DUPLICATE_PREVENTION_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-assignment-conflict-panel"
                        aria-label="Assignment conflict checks"
                        data-assignment-conflicts-route="/api/finance/factoring/invoices/:invoice_id/assignment-conflicts"
                        data-assignment-conflict-review-route="/api/finance/factoring/assignment-conflicts/review"
                        data-submit-blocker="finance_factoring_assignment_conflict_blocked"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Ownership"</p>
                                <h2>"Assignment conflicts"</h2>
                            </div>
                            <span class="form-field-chip">"Fails closed"</span>
                        </header>
                        <dl>
                            {ASSIGNMENT_CONFLICT_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-exposure-panel"
                        aria-label="Debtor exposure controls"
                        data-exposure-route="/api/finance/factoring/exposure"
                        data-debtor-exposure-route="/api/finance/factoring/debtors/:debtor_id/exposure"
                        data-submit-blocker="finance_factoring_exposure_over_limit"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Exposure"</p>
                                <h2>"Debtor limits"</h2>
                            </div>
                            <span class="form-field-chip">"Permission redacted"</span>
                        </header>
                        <dl>
                            {EXPOSURE_CONTROL_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-concentration-panel"
                        aria-label="Concentration risk controls"
                        data-concentration-risk-route="/api/finance/factoring/concentration-risk"
                        data-concentration-review-route="/api/finance/factoring/batches/:batch_id/concentration-review"
                        data-submit-blocker="finance_factoring_concentration_limit_exceeded"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Concentration"</p>
                                <h2>"Risk thresholds"</h2>
                            </div>
                            <span class="form-field-chip">"Approval required"</span>
                        </header>
                        <dl>
                            {CONCENTRATION_RISK_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-sync-panel"
                        aria-label="Factor sync"
                        data-sync-route="/api/finance/factoring/batches/:batch_id/sync"
                        data-sync-handoff-route="/api/finance/factoring/batches/:batch_id/sync"
                        data-sync-retry-route="/api/finance/factoring/batches/:batch_id/sync/retry"
                        data-sync-reconciliation-route="/api/finance/factoring/sync/reconciliation"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Sync"</p>
                                <h2>"Factor sync"</h2>
                            </div>
                            <span class="form-field-chip">"Provider payloads redacted"</span>
                        </header>
                        <dl>
                            {FACTOR_SYNC_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-export-panel"
                        aria-label="Factoring exports"
                        data-eligibility-export-route="/api/finance/factoring/eligibility/export"
                        data-batches-export-route="/api/finance/factoring/batches/export"
                        data-funded-export-route="/api/finance/factoring/funded/export"
                        data-rejections-export-route="/api/finance/factoring/rejections/export"
                        data-reserves-export-route="/api/finance/factoring/reserves/export"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Exports"</p>
                                <h2>"Factoring exports"</h2>
                            </div>
                            <span class="form-field-chip">"Export metadata"</span>
                        </header>
                        <dl>
                            {FACTORING_EXPORTS.iter().copied().map(|(label, route)| view! {
                                <div data-export-route=route>
                                    <dt>{label}</dt>
                                    <dd>"Header-only when empty"</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-retention-panel"
                        aria-label="Legal hold and retention policy"
                        data-retention-route="/api/finance/factoring/batches/:batch_id/retention"
                        data-legal-hold-route="/api/finance/factoring/batches/:batch_id/legal-hold"
                        data-release-hold-route="/api/finance/factoring/batches/:batch_id/release-hold"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Governance"</p>
                                <h2>"Legal hold"</h2>
                            </div>
                            <span class="form-field-chip">"Deletion blocked"</span>
                        </header>
                        <dl>
                            {RETENTION_POLICY_FIELDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-permission-panel"
                        aria-label="Factoring permissions"
                        data-permission-policy="factoring"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Access"</p>
                                <h2>"Factoring permissions"</h2>
                            </div>
                            <span class="form-field-chip">"Denied actions explain why"</span>
                        </header>
                        <dl>
                            {FACTORING_PERMISSION_ACTIONS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-idempotency-panel"
                        aria-label="CSRF and idempotency"
                        data-idempotency-policy="factoring"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Request Safety"</p>
                                <h2>"CSRF and idempotency"</h2>
                            </div>
                            <span class="form-field-chip">"Fail closed"</span>
                        </header>
                        <dl>
                            {CSRF_IDEMPOTENCY_ACTIONS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-redaction-panel"
                        aria-label="Tenant and redaction"
                        data-redaction-policy="factoring"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Boundaries"</p>
                                <h2>"Tenant and redaction"</h2>
                            </div>
                            <span class="form-field-chip">"Cross-company blocked"</span>
                        </header>
                        <dl>
                            {TENANT_REDACTION_RULES.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-stale-write-panel"
                        aria-label="Stale write guards"
                        data-stale-write-policy="factoring"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Concurrency"</p>
                                <h2>"Stale write guards"</h2>
                            </div>
                            <span class="form-field-chip">"Refresh required"</span>
                        </header>
                        <dl>
                            {STALE_WRITE_GUARDS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-rate-limit-panel"
                        aria-label="Rate limits"
                        data-rate-limit-policy="factoring"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Limits"</p>
                                <h2>"Rate limits"</h2>
                            </div>
                            <span class="form-field-chip">"Retry shortly"</span>
                        </header>
                        <dl>
                            {RATE_LIMIT_RULES.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-kill-switch-panel"
                        aria-label="Factoring kill switches"
                        data-kill-switches-route="/api/finance/factoring/kill-switches"
                        data-update-kill-switch-route="/api/finance/factoring/kill-switches/:switch_id"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Controls"</p>
                                <h2>"Kill switches"</h2>
                            </div>
                            <span class="form-field-chip">"Fail closed"</span>
                        </header>
                        <dl>
                            {KILL_SWITCH_CONTROLS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-error-panel"
                        aria-label="Stable errors"
                        data-error-model="factoring"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Errors"</p>
                                <h2>"Stable errors"</h2>
                            </div>
                            <span class="form-field-chip">"Safe next action"</span>
                        </header>
                        <dl>
                            {STABLE_ERROR_MODEL.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-factor-config-panel"
                        aria-label="Factoring factor company configuration"
                        data-factors-route="/api/finance/factoring/factors"
                        data-create-factor-route="/api/finance/factoring/factors"
                        data-update-factor-route="/api/finance/factoring/factors/:factor_id"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Factors"</p>
                                <h2>"Factor configuration"</h2>
                            </div>
                            <button class="secondary-action" type="button">"Manage Factor"</button>
                        </header>
                        <dl>
                            {FACTOR_CONFIG_FIELDS.iter().map(|field| view! {
                                <div>
                                    <dt>{*field}</dt>
                                    <dd>"Route-backed configuration required"</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-eligibility-panel"
                        aria-label="Factoring invoice eligibility engine"
                        data-eligibility-route="/api/finance/factoring/eligibility"
                        data-invoice-eligibility-route="/api/finance/factoring/invoices/:invoice_id/eligibility"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Eligibility"</p>
                                <h2>"Invoice eligibility"</h2>
                            </div>
                            <span class="form-field-chip">"Stable blockers"</span>
                        </header>
                        <dl>
                            {ELIGIBILITY_CHECKS.iter().copied().map(|(label, copy)| view! {
                                <div>
                                    <dt>{label}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <section
                        class="factoring-batch-model-panel"
                        aria-label="Factoring batch state model"
                        data-batches-route="/api/finance/factoring/batches"
                        data-batch-route="/api/finance/factoring/batches/:batch_id"
                    >
                        <header>
                            <div>
                                <p class="eyebrow">"Batch Model"</p>
                                <h2>"Batch states"</h2>
                            </div>
                            <span class="form-field-chip">"Fail closed"</span>
                        </header>
                        <dl>
                            {BATCH_MODEL_STATES.iter().copied().map(|(state, copy)| view! {
                                <div>
                                    <dt>{state}</dt>
                                    <dd>{copy}</dd>
                                </div>
                            }).collect_view()}
                        </dl>
                    </section>

                    <div class="table-wrap factoring-table-wrap" role="region" aria-label="Factoring invoice and batch queue">
                        <table
                            class="data-table enterprise-work-table factoring-table"
                            data-sort=move || active_sort.get()
                            data-density=move || active_density.get()
                        >
                            <thead>
                                <tr>
                                    <th aria-label="Row selection">"Select"</th>
                                    {QUEUE_COLUMNS.iter().map(|column| view! {
                                        <th>{*column}</th>
                                    }).collect_view()}
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td colspan=(QUEUE_COLUMNS.len() + 1).to_string()>
                                        <div
                                            class="operations-state-standard factoring-empty-state"
                                            data-state="empty"
                                            data-empty-route="/api/finance/factoring/invoices"
                                            data-empty-workflow=move || active_workflow.get()
                                        >
                                            <strong>{move || factoring_empty_state(active_workflow.get()).title}</strong>
                                            <span>{move || factoring_empty_state(active_workflow.get()).body}</span>
                                            <div class="factoring-empty-actions" aria-label="Factoring empty state actions">
                                                <button
                                                    class="secondary-action"
                                                    type="button"
                                                    data-empty-action=move || factoring_empty_state(active_workflow.get()).primary_action
                                                >
                                                    {move || factoring_empty_state(active_workflow.get()).primary_action}
                                                </button>
                                                <button
                                                    class="secondary-action"
                                                    type="button"
                                                    data-empty-action=move || factoring_empty_state(active_workflow.get()).secondary_action
                                                >
                                                    {move || factoring_empty_state(active_workflow.get()).secondary_action}
                                                </button>
                                            </div>
                                        </div>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>

                <aside
                    class="inspector enterprise-right-inspector factoring-inspector"
                    data-invoice-route="/api/finance/factoring/invoices/:invoice_id"
                    data-batch-route="/api/finance/factoring/batches/:batch_id"
                    data-funding-route="/api/finance/factoring/funding/:funding_id"
                >
                    <div class="inspector-header">
                        <p class="eyebrow">"Inspector"</p>
                        <h2>{move || factoring_inspector_state(inspector_state.get()).1}</h2>
                    </div>
                    <p>{move || factoring_inspector_state(inspector_state.get()).2}</p>
                    <div class="factoring-inspector-state-tabs" aria-label="Factoring inspector states">
                        {INSPECTOR_STATES.iter().copied().map(|(key, label, _)| view! {
                            <button
                                type="button"
                                class:active=move || inspector_state.get() == key
                                aria-pressed=move || inspector_state.get() == key
                                data-inspector-state=key
                                on:click=move |_| inspector_state.set(key)
                            >
                                {label}
                            </button>
                        }).collect_view()}
                    </div>
                    <dl class="inspector-list">
                        {INSPECTOR_SECTIONS.iter().map(|section| view! {
                            <div>
                                <dt>{*section}</dt>
                                <dd>{move || factoring_inspector_detail(inspector_state.get(), section)}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                    <details
                        class="enterprise-support-details factoring-support-details"
                        data-observability-route="/api/finance/factoring/observability"
                        data-batch-diagnostics-route="/api/finance/factoring/batches/:batch_id/diagnostics"
                        data-support-diagnostics-policy="collapsed_permissioned_redacted"
                    >
                        <summary>"Support details"</summary>
                        <p>{SUPPORT_DETAIL_COPY}</p>
                    </details>
                </aside>
            </section>
        </section>
    }
}

fn factoring_workflow_filter(group: &str) -> &'static str {
    match group {
        "Eligibility" => "eligibility_queue",
        "Batch Builder" => "batch_builder",
        "Submitted" => "submitted",
        "Funded" => "funded",
        "Rejected" => "rejected",
        "Paid" => "paid",
        "Exceptions" => "exceptions",
        _ => "eligibility_queue",
    }
}

fn factoring_empty_state(workflow: &str) -> &'static FactoringEmptyState {
    FACTORING_EMPTY_STATES
        .iter()
        .find(|state| state.workflow == workflow)
        .unwrap_or(&FACTORING_EMPTY_STATES[0])
}

fn factoring_inspector_state(state: &str) -> (&'static str, &'static str, &'static str) {
    INSPECTOR_STATES
        .iter()
        .copied()
        .find(|(key, _, _)| *key == state)
        .unwrap_or(INSPECTOR_STATES[0])
}

fn factoring_inspector_detail(state: &str, section: &str) -> &'static str {
    match (state, section) {
        ("none", _) => "Select work to review",
        ("invoice", "Eligibility Blockers") => "Invoice blocker summary",
        ("invoice", "Invoice Evidence") => "Invoice documents and load evidence",
        ("batch", "Batch Submission") => "Batch submission readiness",
        ("batch", "Audit Summary") => "Batch audit trail",
        ("funding", "Funding Status") => "Funding status and factor response",
        ("funding", "Payments") => "Payment and reserve release evidence",
        ("funding", "Reserve Release") => "Expected reserve release",
        (_, "Factor Configuration") => "Factor account context",
        (_, "Rejection Reason") => "Safe rejection summary",
        _ => "Permission-safe summary",
    }
}

fn factoring_row_state_label(state: &str) -> &'static str {
    ROW_STATES
        .iter()
        .find(|(key, _, _)| *key == state)
        .map(|(_, label, _)| *label)
        .unwrap_or("Review")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factoring_task1_operator_surface_has_no_scaffold_badges() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for forbidden in [
            "FeaturePage",
            "PageSpec",
            "Route-backed workspace",
            "Viewport checked",
            "Keyboard ready",
            "No raw copy",
            "Route safe",
            "Phase 7 verification",
            "Workspace trust indicators",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "factoring operator UI leaked scaffold marker {forbidden}"
            );
        }
        for required in [
            "Factoring",
            "Create Batch",
            "Factoring workflow groups",
            "Search factoring work",
            "Factoring invoice and batch queue",
            "No factoring work selected",
            "Support details",
            "Support diagnostics require permission",
        ] {
            assert!(
                source.contains(required),
                "factoring operator UI missing business marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task2_workflow_groups_are_distinct_and_route_backed() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(WORKFLOW_GROUPS.len(), 7);
        assert_eq!(
            WORKFLOW_GROUPS.iter().copied().collect::<std::collections::BTreeSet<_>>().len(),
            WORKFLOW_GROUPS.len()
        );
        for (label, token) in [
            ("Eligibility", "eligibility_queue"),
            ("Batch Builder", "batch_builder"),
            ("Submitted", "submitted"),
            ("Funded", "funded"),
            ("Rejected", "rejected"),
            ("Paid", "paid"),
            ("Exceptions", "exceptions"),
        ] {
            assert_eq!(factoring_workflow_filter(label), token);
        }
        for required in [
            "aria-label=\"Factoring workflow groups\"",
            "data-invoices-route=\"/api/finance/factoring/invoices\"",
            "data-batches-route=\"/api/finance/factoring/batches\"",
            "aria-pressed=move || active_workflow.get() == group",
            "data-workflow-filter=factoring_workflow_filter(group)",
            "Workflow: {}",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring workflow guardrail {required}"
            );
        }
    }

    #[test]
    fn factoring_task3_kpis_are_compact_and_filter_backed() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FACTORING_KPIS.len(), 8);
        for (label, filter, param, value) in [
            ("Eligible Invoices", "eligibility_queue", "status", "ready"),
            ("Advance Total", "advance_total", "funding_status", "all"),
            ("Pending Funding", "pending_funding", "funding_status", "submitted"),
            ("Funded Today", "funded_today", "funding_status", "funded_today"),
            ("Rejected Amount", "rejected_amount", "status", "rejected"),
            ("Fees", "fees", "funding_status", "funded"),
            ("Reserve Held", "reserve_held", "funding_status", "reserve_held"),
            ("Exceptions", "exceptions", "status", "exception"),
        ] {
            assert!(
                FACTORING_KPIS.contains(&(label, filter, param, value)),
                "missing factoring KPI {label}"
            );
        }
        for required in [
            "aria-label=\"Factoring KPI summary\"",
            "data-summary-route=\"/api/finance/factoring/summary\"",
            "data-kpi-filter=filter",
            "data-filter-param=param",
            "data-filter-value=value",
            "KPI filter: {}",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring KPI route/filter marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task4_table_controls_are_primary_route_backed_surface() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for required in [
            "Factoring invoice and batch queue",
            "factoring-table-controls",
            "data-invoices-route=\"/api/finance/factoring/invoices\"",
            "data-batches-route=\"/api/finance/factoring/batches\"",
            "data-pagination=\"cursor\"",
            "Sort factoring queue",
            "Table density",
            "data-column-manager=\"factoring\"",
            "data-page-action=\"previous\"",
            "data-page-action=\"next\"",
            "data-sort=move || active_sort.get()",
            "data-density=move || active_density.get()",
            "Advance %",
            "Net Funding",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring table route/control marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task5_empty_states_are_business_specific_and_route_safe() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for (workflow, title) in [
            ("Eligibility", "No Eligible Invoices"),
            ("Batch Builder", "Create Batch"),
            ("Submitted", "No Submitted Batches"),
            ("Funded", "No Funded Invoices"),
            ("Rejected", "No Rejected Amounts"),
            ("Paid", "No Paid Factoring Records"),
            ("Exceptions", "No Exceptions"),
        ] {
            assert_eq!(factoring_empty_state(workflow).title, title);
        }
        for required in [
            "factoring-empty-state",
            "data-empty-route=\"/api/finance/factoring/invoices\"",
            "data-empty-workflow=move || active_workflow.get()",
            "Review Invoice Blockers",
            "Clear Filters",
            "Request Access",
            "Factoring empty state actions",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring empty-state marker {required}"
            );
        }
        for forbidden in ["No records yet", "demo", "fake"] {
            assert!(
                !production_source.contains(forbidden),
                "factoring empty state leaked forbidden copy {forbidden}"
            );
        }
    }

    #[test]
    fn factoring_task6_batch_builder_has_guided_route_contract() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(BATCH_BUILDER_STEPS.len(), 6);
        for (label, _) in [
            ("Select Factor", ""),
            ("Choose Eligible Invoices", ""),
            ("Review Advance Reserve Fees", ""),
            ("Validate Documents", ""),
            ("Review Restrictions", ""),
            ("Submit Batch", ""),
        ] {
            assert!(
                BATCH_BUILDER_STEPS.iter().any(|(step, _)| *step == label),
                "missing batch builder step {label}"
            );
        }
        for required in [
            "Guided factoring batch builder",
            "data-eligibility-route=\"/api/finance/factoring/eligibility\"",
            "data-create-route=\"/api/finance/factoring/batches\"",
            "data-draft-route=\"/api/finance/factoring/batches/:batch_id\"",
            "data-review-route=\"/api/finance/factoring/batches/:batch_id/review\"",
            "data-cancel-route=\"/api/finance/factoring/batches/:batch_id/cancel\"",
            "data-submit-route=\"/api/finance/factoring/batches/:batch_id/submit\"",
            "data-draft-recovery=\"safe\"",
            "data-batch-action=\"save-draft\"",
            "data-batch-action=\"cancel\"",
            "data-batch-action=\"submit\"",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring batch builder marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task7_batch_review_blocks_submit_until_confirmed() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(BATCH_REVIEW_COUNTS.len(), 7);
        assert_eq!(FUNDING_PREVIEW_FIELDS.len(), 6);
        for required in [
            "Factoring batch review",
            "Eligible",
            "Skipped",
            "Blocked",
            "Restricted",
            "Duplicate",
            "High Risk",
            "Approval Required",
            "Gross Invoice Amount",
            "Advance Amount",
            "Reserve",
            "Fees",
            "Net Funding",
            "Expected Reserve Release",
            "Confirm factoring batch review before submit",
            "disabled=move || !submit_confirmed.get()",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring batch review marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task8_inspector_states_are_contextual_and_redacted() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(INSPECTOR_STATES.len(), 4);
        for required in [
            "data-invoice-route=\"/api/finance/factoring/invoices/:invoice_id\"",
            "data-batch-route=\"/api/finance/factoring/batches/:batch_id\"",
            "data-funding-route=\"/api/finance/factoring/funding/:funding_id\"",
            "Factoring inspector states",
            "No factoring work selected",
            "Invoice selected",
            "Batch selected",
            "Funding selected",
            "Factor Configuration",
            "Eligibility Blockers",
            "Invoice Evidence",
            "Batch Submission",
            "Funding Status",
            "Rejection Reason",
            "Payments",
            "Reserve Release",
            "Audit Summary",
            "Support details",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring inspector marker {required}"
            );
        }
        assert_eq!(
            factoring_inspector_detail("funding", "Payments"),
            "Payment and reserve release evidence"
        );
    }

    #[test]
    fn factoring_task9_row_states_have_safe_accessible_labels() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(ROW_STATES.len(), 14);
        for (state, label) in [
            ("eligible", "Eligible"),
            ("blocked", "Blocked"),
            ("missing_documents", "Missing Documents"),
            ("already_submitted", "Already Submitted"),
            ("funded", "Funded"),
            ("rejected", "Rejected"),
            ("paid", "Paid"),
            ("reserve_held", "Reserve Held"),
            ("disputed", "Disputed"),
            ("sync_failed", "Sync Failed"),
            ("stale", "Stale"),
            ("selected", "Selected"),
            ("hover", "Hover"),
            ("keyboard_focus", "Keyboard Focus"),
        ] {
            assert_eq!(factoring_row_state_label(state), label);
        }
        for required in [
            "Factoring row states",
            "data-row-state=state",
            "Provider sync needs review",
            "Safe rejection summary",
            "Keyboard Focus",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring row state marker {required}"
            );
        }
        for forbidden in ["raw provider", "provider payload", "stack trace"] {
            assert!(
                !production_source.to_lowercase().contains(forbidden),
                "row state leaked forbidden detail {forbidden}"
            );
        }
    }

    #[test]
    fn factoring_task10_document_packet_has_required_route_backed_items() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(DOCUMENT_PACKET_ITEMS.len(), 9);
        for (label, key, _) in [
            ("Invoice PDF", "invoice_pdf", ""),
            ("POD", "pod", ""),
            ("BOL", "bol", ""),
            ("Rate Confirmation", "rate_confirmation", ""),
            ("Factoring Agreement", "factoring_agreement", ""),
            ("Notice of Assignment", "notice_of_assignment", ""),
            ("Debtor Approval", "debtor_approval", ""),
            ("Accessorial Backup", "accessorial_backup", ""),
            ("Remittance Evidence", "remittance_evidence", ""),
        ] {
            assert!(
                DOCUMENT_PACKET_ITEMS
                    .iter()
                    .any(|(item_label, item_key, _)| *item_label == label && *item_key == key),
                "missing document packet item {label}"
            );
        }
        for required in [
            "Factoring document packet",
            "data-invoice-documents-route=\"/api/finance/factoring/invoices/:invoice_id/documents\"",
            "data-attach-document-route=\"/api/finance/factoring/invoices/:invoice_id/documents\"",
            "data-batch-packet-route=\"/api/finance/factoring/batches/:batch_id/document-packet\"",
            "data-documents-browser-route=\"/documents\"",
            "Missing until attached",
            "Review Documents",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring document packet marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task11_fee_reserve_explanations_are_route_backed_and_restricted() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FEE_RESERVE_EXPLANATIONS.len(), 13);
        for required in [
            "Factoring fee and reserve explanation",
            "data-funding-model=\"deterministic_funding_calculation\"",
            "data-funding-preview-route=\"/api/finance/factoring/invoices/:invoice_id/funding-preview\"",
            "data-review-route=\"/api/finance/factoring/batches/:batch_id/review\"",
            "Invoice Amount",
            "Advance Percentage",
            "Advance Amount",
            "Reserve Percentage",
            "Reserve Amount",
            "Discount Fee",
            "Service Fee",
            "Other Fees",
            "Net Funded",
            "Expected Reserve Release",
            "Calculation Basis",
            "Calculation Version",
            "Agreement Version",
            "Restricted until permitted",
        ] {
            assert!(
                production_source.contains(required),
                "missing fee/reserve marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task12_rejection_workflow_uses_safe_next_actions() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(REJECTION_FIELDS.len(), 8);
        for required in [
            "Factoring rejection workflow",
            "data-rejections-route=\"/api/finance/factoring/rejections\"",
            "data-update-rejection-route=\"/api/finance/factoring/rejections/:rejection_id\"",
            "data-resubmit-route=\"/api/finance/factoring/batches/:batch_id/resubmit\"",
            "Reason",
            "Source",
            "Factor Response Classification",
            "Required Fix",
            "Owner",
            "Resubmission Eligibility",
            "Resubmit Action",
            "Audit",
            "Safe rejection summary",
            "Review Rejections",
        ] {
            assert!(
                production_source.contains(required),
                "missing rejection workflow marker {required}"
            );
        }
        for forbidden in ["raw factor", "provider payload", "debug"] {
            assert!(
                !production_source.to_lowercase().contains(forbidden),
                "rejection workflow leaked forbidden copy {forbidden}"
            );
        }
    }

    #[test]
    fn factoring_task13_timeline_states_are_route_backed_and_safe() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FUNDING_TIMELINE_STATES.len(), 10);
        for required in [
            "Factoring funding timeline",
            "data-batch-timeline-route=\"/api/finance/factoring/batches/:batch_id/timeline\"",
            "data-invoice-timeline-route=\"/api/finance/factoring/invoices/:invoice_id/timeline\"",
            "Submitted",
            "Accepted",
            "Funded",
            "Reserve Held",
            "Reserve Released",
            "Paid",
            "Rejected",
            "Canceled",
            "Chargeback",
            "Reconciled",
            "Permission aware",
            "safe reason",
        ] {
            assert!(
                production_source.contains(required),
                "missing timeline marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task14_responsive_contract_is_documented_in_source_and_css() {
        let source = include_str!("factoring.rs");
        let styles = include_str!("../../styles.css");
        assert_eq!(RESPONSIVE_FACTS.len(), 5);
        for required in [
            "desktop table and inspector side by side",
            "laptop keeps compact filters and table-first order",
            "narrow collapses inspector to drawer behavior",
            "tablet stacks panels without double scroll traps",
            "mobile-adjacent preserves selected work and focus",
        ] {
            assert!(
                source.contains(required),
                "missing responsive contract {required}"
            );
        }
        for required in [
            ".factoring-workspace .feature-layout",
            "@media (max-width: 1180px)",
            "@media (max-width: 920px)",
            "@media (max-width: 640px)",
            ".factoring-inspector",
            "overscroll-behavior: contain",
        ] {
            assert!(
                styles.contains(required),
                "missing factoring responsive CSS {required}"
            );
        }
    }

    #[test]
    fn factoring_task15_factor_config_surface_lists_required_fields() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FACTOR_CONFIG_FIELDS.len(), 14);
        for required in [
            "Factoring factor company configuration",
            "data-factors-route=\"/api/finance/factoring/factors\"",
            "data-create-factor-route=\"/api/finance/factoring/factors\"",
            "data-update-factor-route=\"/api/finance/factoring/factors/:factor_id\"",
            "Factor Name",
            "Agreement",
            "Advance Percentage",
            "Reserve Percentage",
            "Fee Schedule",
            "Eligible Customers",
            "Eligible Debtors",
            "Excluded Accounts",
            "Document Requirements",
            "Submission Method",
            "Remittance Rules",
            "External Identifiers",
            "Approval State",
            "Configuration History",
            "Manage Factor",
        ] {
            assert!(
                production_source.contains(required),
                "missing factor config marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task16_eligibility_engine_surface_lists_stable_checks() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(ELIGIBILITY_CHECKS.len(), 12);
        for required in [
            "Factoring invoice eligibility engine",
            "data-eligibility-route=\"/api/finance/factoring/eligibility\"",
            "data-invoice-eligibility-route=\"/api/finance/factoring/invoices/:invoice_id/eligibility\"",
            "Invoice Status",
            "Customer Debtor",
            "Amount",
            "Age",
            "Documents",
            "Disputes",
            "Credit Hold",
            "Duplicate Submission",
            "Prior Funding",
            "Closed Period",
            "Factor Exclusions",
            "Required Approvals",
            "Stable blockers",
        ] {
            assert!(
                production_source.contains(required),
                "missing eligibility engine marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task17_batch_model_states_are_visible_and_route_backed() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(BATCH_MODEL_STATES.len(), 8);
        for required in [
            "Factoring batch state model",
            "data-batches-route=\"/api/finance/factoring/batches\"",
            "data-batch-route=\"/api/finance/factoring/batches/:batch_id\"",
            "Draft",
            "Ready",
            "Submitted",
            "Accepted",
            "Funded",
            "Rejected",
            "Paid",
            "Canceled",
            "Fail closed",
        ] {
            assert!(
                production_source.contains(required),
                "missing batch model marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task18_submit_cancel_routes_are_visible_in_batch_drawer() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for required in [
            "data-submit-route=\"/api/finance/factoring/batches/:batch_id/submit\"",
            "data-cancel-route=\"/api/finance/factoring/batches/:batch_id/cancel\"",
            "data-batch-action=\"submit\"",
            "data-batch-action=\"cancel\"",
            "Cancel Batch",
            "Submit Batch",
        ] {
            assert!(
                production_source.contains(required),
                "missing submit/cancel route marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task19_invoice_selection_snapshot_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for required in [
            "data-add-invoice-route=\"/api/finance/factoring/batches/:batch_id/invoices\"",
            "data-remove-invoice-route=\"/api/finance/factoring/batches/:batch_id/invoices/:invoice_id\"",
            "Choose Eligible Invoices",
        ] {
            assert!(
                production_source.contains(required),
                "missing invoice selection snapshot marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task35_kill_switch_routes_are_visible_and_fail_closed() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(KILL_SWITCH_CONTROLS.len(), 11);
        for required in [
            "Factoring kill switches",
            "data-kill-switches-route=\"/api/finance/factoring/kill-switches\"",
            "data-update-kill-switch-route=\"/api/finance/factoring/kill-switches/:switch_id\"",
            "Eligibility",
            "Batch Creation",
            "Submission",
            "Invoice Selection",
            "Exports",
            "Factor Sync",
            "Reserve Release",
            "Chargebacks",
            "Rejections",
            "Legal Hold",
            "Support Diagnostics",
            "Fail closed",
        ] {
            assert!(
                production_source.contains(required),
                "missing kill switch marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task36_support_diagnostics_are_collapsed_and_route_backed() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        for required in [
            "enterprise-support-details factoring-support-details",
            "data-observability-route=\"/api/finance/factoring/observability\"",
            "data-batch-diagnostics-route=\"/api/finance/factoring/batches/:batch_id/diagnostics\"",
            "data-support-diagnostics-policy=\"collapsed_permissioned_redacted\"",
            "Support details",
            "Support diagnostics require permission",
        ] {
            assert!(
                production_source.contains(required),
                "missing support diagnostics marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task37_notice_assignment_routes_are_visible_before_submit() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(NOTICE_ASSIGNMENT_STATES.len(), 5);
        for required in [
            "Notice of assignment workflow",
            "data-notices-route=\"/api/finance/factoring/notices\"",
            "data-create-notice-route=\"/api/finance/factoring/invoices/:invoice_id/notice-of-assignment\"",
            "data-update-notice-route=\"/api/finance/factoring/notices/:notice_id\"",
            "data-submit-blocker=\"finance_factoring_notice_ack_required\"",
            "Acknowledgment required",
            "Received",
            "Viewed",
            "Acknowledged",
            "Rejected",
            "Requires Reissue",
        ] {
            assert!(
                production_source.contains(required),
                "missing notice of assignment marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task38_agreement_version_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(AGREEMENT_VERSION_FIELDS.len(), 8);
        for required in [
            "Factoring agreement versioning",
            "data-factor-agreements-route=\"/api/finance/factoring/factors/:factor_id/agreements\"",
            "data-create-factor-agreement-route=\"/api/finance/factoring/factors/:factor_id/agreements\"",
            "data-batch-agreement-snapshot-route=\"/api/finance/factoring/batches/:batch_id/agreement-snapshot\"",
            "Snapshot preserved",
            "Advance",
            "Reserve",
            "Fees",
            "Recourse",
            "Documents",
            "Cutoff",
            "Eligibility",
            "Reserve Release",
        ] {
            assert!(
                production_source.contains(required),
                "missing agreement version marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task39_recourse_policy_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(RECOURSE_POLICY_FIELDS.len(), 5);
        for required in [
            "Factoring recourse policy",
            "data-recourse-policy-route=\"/api/finance/factoring/factors/:factor_id/recourse-policy\"",
            "data-update-recourse-policy-route=\"/api/finance/factoring/factors/:factor_id/recourse-policy\"",
            "Chargeback visible",
            "Recourse",
            "Non-Recourse",
            "Limited Recourse",
            "Dispute Recourse",
            "Chargeback",
        ] {
            assert!(
                production_source.contains(required),
                "missing recourse policy marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task40_assignment_conflict_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(ASSIGNMENT_CONFLICT_FIELDS.len(), 7);
        for required in [
            "Assignment conflict checks",
            "data-assignment-conflicts-route=\"/api/finance/factoring/invoices/:invoice_id/assignment-conflicts\"",
            "data-assignment-conflict-review-route=\"/api/finance/factoring/assignment-conflicts/review\"",
            "data-submit-blocker=\"finance_factoring_assignment_conflict_blocked\"",
            "Existing Lender",
            "Existing Factor",
            "UCC Lien",
            "Customer Restriction",
            "Debtor Restriction",
            "Approved override required",
        ] {
            assert!(
                production_source.contains(required),
                "missing assignment conflict marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task41_exposure_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(EXPOSURE_CONTROL_FIELDS.len(), 5);
        for required in [
            "Debtor exposure controls",
            "data-exposure-route=\"/api/finance/factoring/exposure\"",
            "data-debtor-exposure-route=\"/api/finance/factoring/debtors/:debtor_id/exposure\"",
            "data-submit-blocker=\"finance_factoring_exposure_over_limit\"",
            "Debtor Limit",
            "Customer Exposure",
            "Factor Exposure",
            "Available Capacity",
            "Over Limit",
        ] {
            assert!(
                production_source.contains(required),
                "missing exposure control marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task42_concentration_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(CONCENTRATION_RISK_FIELDS.len(), 10);
        for required in [
            "Concentration risk controls",
            "data-concentration-risk-route=\"/api/finance/factoring/concentration-risk\"",
            "data-concentration-review-route=\"/api/finance/factoring/batches/:batch_id/concentration-review\"",
            "data-submit-blocker=\"finance_factoring_concentration_limit_exceeded\"",
            "Debtor",
            "Customer",
            "Lane",
            "Region",
            "Commodity",
            "Vertical",
            "Factor",
            "Account Group",
            "Threshold",
            "Proposed Impact",
            "Approval required",
        ] {
            assert!(
                production_source.contains(required),
                "missing concentration risk marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task43_reserve_ledger_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(RESERVE_LEDGER_FIELDS.len(), 8);
        for required in [
            "Reserve ledger",
            "data-reserve-ledger-route=\"/api/finance/factoring/reserve-ledger\"",
            "data-invoice-reserve-ledger-route=\"/api/finance/factoring/invoices/:invoice_id/reserve-ledger\"",
            "data-reserve-ledger-adjustment-route=\"/api/finance/factoring/reserve-ledger/adjustments\"",
            "Reserve Hold",
            "Reserve Release",
            "Offset",
            "Adjustment",
            "Chargeback Offset",
            "Manual Correction",
            "Closing Balance",
            "Append only",
        ] {
            assert!(
                production_source.contains(required),
                "missing reserve ledger marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task44_fee_ledger_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FEE_LEDGER_FIELDS.len(), 8);
        for required in [
            "Fee ledger",
            "data-fee-ledger-route=\"/api/finance/factoring/fee-ledger\"",
            "data-invoice-fee-ledger-route=\"/api/finance/factoring/invoices/:invoice_id/fee-ledger\"",
            "data-fee-ledger-adjustment-route=\"/api/finance/factoring/fee-ledger/adjustments\"",
            "Discount Fee",
            "Service Fee",
            "Waiver",
            "Chargeback Fee",
            "Correction",
            "Closing Fee Balance",
            "Agreement backed",
        ] {
            assert!(
                production_source.contains(required),
                "missing fee ledger marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task45_bank_reconciliation_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(BANK_RECONCILIATION_FIELDS.len(), 8);
        for required in [
            "Bank reconciliation",
            "data-bank-reconciliation-route=\"/api/finance/factoring/bank-reconciliation\"",
            "data-bank-reconciliation-match-route=\"/api/finance/factoring/bank-reconciliation/match\"",
            "data-bank-reconciliation-resolve-route=\"/api/finance/factoring/bank-reconciliation/:reconciliation_id/resolve\"",
            "Unmatched",
            "Matched",
            "Partial Match",
            "Amount Variance",
            "Date Variance",
            "Resolved",
            "Bank masked",
            "Ledger Links",
        ] {
            assert!(
                production_source.contains(required),
                "missing bank reconciliation marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task46_funding_variance_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FUNDING_VARIANCE_FIELDS.len(), 8);
        for required in [
            "Funding variances",
            "data-funding-variances-route=\"/api/finance/factoring/funding-variances\"",
            "data-funding-variance-resolve-route=\"/api/finance/factoring/funding-variances/:variance_id/resolve\"",
            "Over Advance",
            "Under Advance",
            "Tolerance",
            "Reason",
            "Owner",
            "Resolution",
            "Cannot ignore",
            "Chargeback",
        ] {
            assert!(
                production_source.contains(required),
                "missing funding variance marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task47_partial_funding_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(PARTIAL_FUNDING_FIELDS.len(), 8);
        for required in [
            "Partial funding",
            "data-funding-results-route=\"/api/finance/factoring/batches/:batch_id/funding-results\"",
            "data-update-funding-results-route=\"/api/finance/factoring/batches/:batch_id/funding-results\"",
            "Funded",
            "Rejected",
            "Pending",
            "Held",
            "Short Paid",
            "Partially Funded",
            "Batch Totals",
            "Invoice accurate",
        ] {
            assert!(
                production_source.contains(required),
                "missing partial funding marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task48_payment_direction_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(PAYMENT_DIRECTION_FIELDS.len(), 8);
        for required in [
            "Payment direction",
            "data-payment-direction-route=\"/api/finance/factoring/invoices/:invoice_id/payment-direction\"",
            "data-update-payment-direction-route=\"/api/finance/factoring/invoices/:invoice_id/payment-direction\"",
            "data-submit-blocker=\"finance_factoring_payment_direction_conflict\"",
            "Factor",
            "Lockbox",
            "Customer",
            "Broker",
            "Approved Destination",
            "Masked",
        ] {
            assert!(
                production_source.contains(required),
                "missing payment direction marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task49_notification_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FACTORING_NOTIFICATION_FIELDS.len(), 10);
        for required in [
            "Factoring notifications",
            "data-notifications-route=\"/api/finance/factoring/notifications\"",
            "data-create-notification-subscription-route=\"/api/finance/factoring/notifications/subscriptions\"",
            "data-update-notification-subscription-route=\"/api/finance/factoring/notifications/subscriptions/:subscription_id\"",
            "Eligible",
            "Submitted",
            "Rejected",
            "Funded",
            "Reserve Released",
            "Chargeback",
            "Sync Failed",
            "Document Missing",
            "Approval Needed",
            "Recipient safe",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring notification marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task50_handoff_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(FACTOR_HANDOFF_FIELDS.len(), 10);
        for required in [
            "Factor handoff",
            "data-factor-handoff-route=\"/api/finance/factoring/factors/:factor_id/handoff\"",
            "data-batch-handoff-route=\"/api/finance/factoring/batches/:batch_id/handoff\"",
            "Portal Upload",
            "Email Packet",
            "API",
            "EDI",
            "SFTP",
            "Manual",
            "Unsupported",
            "Owner",
            "Required Steps",
            "Safe Failure",
            "Credentials hidden",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring handoff marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task51_cutoff_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(CUTOFF_CALENDAR_FIELDS.len(), 8);
        for required in [
            "Funding cutoff calendar",
            "data-cutoff-calendar-route=\"/api/finance/factoring/factors/:factor_id/cutoff-calendar\"",
            "data-cutoff-review-route=\"/api/finance/factoring/batches/:batch_id/cutoff-review\"",
            "Cutoff Time",
            "Business Days",
            "Holidays",
            "Timezone",
            "Expected Funding",
            "Missed Cutoff",
            "Next Window",
            "Historical Snapshot",
            "Snapshot required",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring cutoff marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task52_exception_queue_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(EXCEPTION_QUEUE_FIELDS.len(), 12);
        for required in [
            "Factoring exception queue",
            "data-exceptions-route=\"/api/finance/factoring/exceptions\"",
            "data-update-exception-route=\"/api/finance/factoring/exceptions/:exception_id\"",
            "Missing Documents",
            "Duplicate Risk",
            "Lien Conflict",
            "Debtor Limit",
            "Concentration Risk",
            "Rejected Invoice",
            "Sync Failed",
            "Reserve Mismatch",
            "Funding Variance",
            "Chargeback",
            "Cutoff Missed",
            "Affected Record",
            "Support redacted",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring exception queue marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task53_override_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(OVERRIDE_GOVERNANCE_FIELDS.len(), 10);
        for required in [
            "Manual override governance",
            "data-create-override-route=\"/api/finance/factoring/overrides\"",
            "data-approve-override-route=\"/api/finance/factoring/overrides/:override_id/approve\"",
            "data-revoke-override-route=\"/api/finance/factoring/overrides/:override_id/revoke\"",
            "Eligibility",
            "Funding Calculation",
            "Document Requirement",
            "Duplicate Block",
            "Concentration Block",
            "Cutoff Block",
            "Approver",
            "Expiration",
            "Risk Acceptance",
            "Audit Evidence",
            "Approval required",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring override governance marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task54_settlement_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(SETTLEMENT_CLOSEOUT_FIELDS.len(), 8);
        for required in [
            "Settlement and reserve closeout",
            "data-settlements-route=\"/api/finance/factoring/settlements\"",
            "data-settle-invoice-route=\"/api/finance/factoring/invoices/:invoice_id/settle\"",
            "data-closeout-batch-route=\"/api/finance/factoring/batches/:batch_id/closeout\"",
            "Debtor Paid",
            "Reserve Released",
            "Fees Settled",
            "Chargebacks Resolved",
            "Reconciliation Passed",
            "Closeout Actor",
            "Closeout Timestamp",
            "Final Balances",
            "Fails closed",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring settlement closeout marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task55_chargeback_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(CHARGEBACK_WORKFLOW_FIELDS.len(), 10);
        for required in [
            "Chargeback workflow",
            "data-chargebacks-route=\"/api/finance/factoring/chargebacks\"",
            "data-create-chargeback-route=\"/api/finance/factoring/chargebacks\"",
            "data-update-chargeback-route=\"/api/finance/factoring/chargebacks/:chargeback_id\"",
            "data-resolve-chargeback-route=\"/api/finance/factoring/chargebacks/:chargeback_id/resolve\"",
            "Open",
            "Investigate",
            "Approve",
            "Reject",
            "Recover",
            "Reserve Offset",
            "Write Off",
            "Recourse Policy",
            "Ledger Links",
            "Reconciliation",
            "Recourse linked",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring chargeback workflow marker {required}"
            );
        }
    }

    #[test]
    fn factoring_task56_communications_routes_are_visible() {
        let source = include_str!("factoring.rs");
        let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert_eq!(COMMUNICATION_LOG_FIELDS.len(), 10);
        for required in [
            "Customer and debtor communication log",
            "data-communications-route=\"/api/finance/factoring/communications\"",
            "data-create-communication-route=\"/api/finance/factoring/communications\"",
            "data-invoice-communications-route=\"/api/finance/factoring/invoices/:invoice_id/communications\"",
            "Email",
            "Notice",
            "Portal Message",
            "Call",
            "Template",
            "Customer",
            "Debtor",
            "Factor",
            "Chargeback",
            "Settlement",
            "Recipients redacted",
        ] {
            assert!(
                production_source.contains(required),
                "missing factoring communication log marker {required}"
            );
        }
    }
}
