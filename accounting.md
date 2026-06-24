# Accounting Enterprise Production Backlog

## Purpose

Bring `/accounting` from a scaffolded finance screen to a polished enterprise AR/invoicing workspace. The first implementation pass must include UI/UX polish, backend accounting contracts, and middleware/policy controls together. Do not expose raw API copy, SQL, stack traces, tokens, credentials, route internals, provider payloads, unauthorized tenant data, margin, internal notes, or unrestricted restricted payment details.

## Completion Rules

- Complete tasks in order unless explicitly reprioritized.
- Remove a task only after implementation and targeted verification pass.
- Record every browser route and API route touched, added, changed, or confirmed in `apiroutes.md`.
- Use route-backed data only; no local-only business rows or fake accounting rows.
- Preserve tenant boundaries, authenticated session requirements, permissions, CSRF, idempotency, stale-write guards, audit, redaction, stable errors, rate limits, and support-safe diagnostics.
- Do not add tests or scripts to this backlog unless explicitly requested later.
- Do not run broad builds, full suites, deploys, commits, pushes, or IBM work unless explicitly approved.

## Current Known Surface

- Browser route: `/accounting`
- Current visible action: `Create Invoice`
- Current intended workspace: invoice queue, billing readiness, holds, documents, aging, disputes, payments, exports, and accounting sync.

## Tasks

### Task 1 - Remove Production-Visible Scaffold And Status Badges

- Remove normal-user scaffold/status badges from `/accounting`, including route-backed workspace, viewport checked, keyboard ready, no raw copy, route safe, and other implementation-proof labels.
- Move readiness/proof details to support diagnostics or documentation, not the operator workflow.
- Keep normal UI language business-oriented.

Routes:
- Browser: `/accounting`
- API: no new API route required.

Targeted checks:
- Normal users do not see scaffold, route-safety, raw-copy, or QA badge language.
- Support diagnostics remain permission-gated and collapsed.

### Task 2 - Replace Filter Stack With Compact Accounting Toolbar

- Replace the tall filter stack with a compact toolbar containing search, status, customer, date range, amount, and a More Filters drawer.
- Preserve filters for invoice number, due date, dispute state, payment state, documents, owner, aging bucket, and sync state.
- Show active filters as removable chips.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices`

Targeted checks:
- Default toolbar is compact and does not push the invoice queue below the first useful viewport.
- Advanced filters remain keyboard accessible and route-backed.

### Task 3 - Add Accounting KPI Summary Row

- Add compact KPIs for Billing Ready, On Hold, Needs Docs, Aging, Overdue, Disputed, and Paid Today.
- Keep KPI cards actionable and tied to queue filters.
- Do not expose API route text or implementation metadata in KPI cards.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/summary`

Targeted checks:
- KPI row is compact and scan-friendly at desktop, laptop, narrow, and mobile-adjacent widths.
- KPI selection maps to route-backed filters.

### Task 4 - Make Invoice Queue The Primary Surface

- Replace the current scaffolded filter-centered layout with a real invoice queue table.
- Include invoice number, customer, load link, lifecycle state, amount, balance, due date, aging bucket, owner, blockers, payment state, dispute state, document state, and sync state.
- Support row selection, sorting, pagination, density, and visible column management.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices`

Targeted checks:
- Invoice queue appears in the first useful viewport.
- Table remains stable with empty, loading, large-list, and permission-restricted states.

### Task 5 - Add Polished Invoice Row States

- Add row states for selected, hover, keyboard focus, overdue, disputed, held, missing documents, partially paid, paid, voided, failed sync, stale, and restricted.
- Ensure state styling does not rely on color alone.
- Use safe business labels for blockers and restricted states.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices`

Targeted checks:
- Row states are visible, accessible, and stable under mouse and keyboard navigation.
- Restricted and failed-sync states do not expose internal details.

### Task 6 - Redesign No-Selection And Empty Inspector States

- Replace the large dash-filled inspector with a compact no-selection state or collapse the inspector until an invoice is selected.
- Provide useful next actions such as Select Invoice, Create Invoice, Clear Filters, or Request Access where appropriate.
- Avoid fake/demo data.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices`

Targeted checks:
- No-selection inspector does not dominate the page.
- Empty/no-results/denied/failed states are actionable and route-safe.

### Task 7 - Build Enterprise Invoice Inspector

- When an invoice is selected, show invoice summary, customer, load link, lifecycle, blockers, line items, documents, disputes, payments, audit summary, accounting handoff, sync state, and retention/legal hold state.
- Put highest-value accounting sections first.
- Collapse support/governance sections behind permission-gated panels.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices/:invoice_id`
- API: `GET /api/finance/accounting/invoices/:invoice_id/activity`
- API: `GET /api/finance/accounting/invoices/:invoice_id/documents`

Targeted checks:
- Inspector is useful for AR/invoicing decisions.
- Restricted payment, margin, and internal-note fields remain redacted without permission.

### Task 8 - Create Guided Invoice Creation Drawer

- Replace the loose Create Invoice action with a guided drawer or modal.
- Steps must include select load/customer, validate billing readiness, preview charges, review required documents, create draft, and optionally send where permitted.
- Preserve draft state and safe recovery if the drawer closes unexpectedly.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/billing-readiness`
- API: `POST /api/finance/accounting/invoices`
- API: `POST /api/finance/accounting/invoices/:invoice_id/send`

Targeted checks:
- Invoice creation validates readiness before creation.
- Duplicate, missing-document, closed-period, and permission-blocked states are shown before mutation.

### Task 9 - Add Bulk Invoice Review UX

- Add checkbox selection, selected-count feedback, clear selection, and a bulk action review drawer.
- Bulk actions must include eligible, skipped, blocked, restricted, high-risk, and approval-required counts before approve, send, export, hold, release hold, or assign owner.
- Require confirmation for governed bulk actions.

Routes:
- Browser: `/accounting`
- API: `POST /api/finance/accounting/invoices/bulk`

Targeted checks:
- Bulk actions preserve tenant scope, permissions, audit, and safe disabled reasons.
- No bulk action mutates blocked or restricted invoices silently.

### Task 10 - Add Consistent Accounting Feedback UX

- Add inline validation and toast feedback for create, refresh, hold, release hold, send, void, payment apply, dispute update, export, sync retry, and diagnostics failure.
- Use route-safe, business-readable errors.
- Keep field errors next to fields and workflow-level results in toast/live-region feedback.

Routes:
- Browser: `/accounting`
- API: all `/api/finance/accounting*` mutation routes.

Targeted checks:
- Feedback never exposes SQL, stack traces, credentials, tokens, provider payloads, database URLs, or route internals.
- Success, warning, failed, denied, stale, and degraded states are visually consistent.

### Task 11 - Add Aging And Collections UX

- Add aging buckets, overdue flags, due-date filters, promised-pay date, collections owner, collections notes, and follow-up state.
- Support aging views by customer, owner, due date, and invoice state.
- Keep collections notes permissioned and redacted as needed.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/aging`
- API: `PATCH /api/finance/accounting/invoices/:invoice_id/collections`

Targeted checks:
- Aging and collections workflows are visible without cluttering the invoice queue.
- Collections notes never leak to unauthorized users.

### Task 12 - Add Accounting Document Workflow UI

- Add document status for invoice PDF, POD, BOL, rate confirmation, lumper receipt, accessorial backup, customer approval, and other required evidence.
- Show missing documents as blockers with clear owner and next action.
- Support document review and safe navigation to Documents where route-backed evidence exists.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices/:invoice_id/documents`
- API: `POST /api/finance/accounting/invoices/:invoice_id/documents`

Targeted checks:
- Missing required documents block send where policy requires.
- Document links are permissioned, tenant-scoped, and redacted.

### Task 13 - Add Payment Application UX

- Show applied payments, partial payments, unapplied cash, balance remaining, payment method, payment date, reversal state, write-off request, and adjustment request.
- Support payment application and reversal workflows where permission allows.
- Preserve audit and closed-period controls.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices/:invoice_id/payments`
- API: `POST /api/finance/accounting/payments/apply`
- API: `POST /api/finance/accounting/payments/:payment_id/reverse`

Targeted checks:
- Payment application cannot over-apply, cross-company apply, or bypass closed-period policy.
- Partial and unapplied payments are clear to operators.

### Task 14 - Add Invoice Dispute UX

- Add dispute reason, disputed amount, owner, status, evidence, resolution, customer communication, and audit.
- Support opening, updating, resolving, rejecting, and reopening disputes.
- Keep dispute state visible in queue, inspector, and customer/accounting summaries.

Routes:
- Browser: `/accounting`
- API: `GET /api/finance/accounting/invoices/:invoice_id/disputes`
- API: `POST /api/finance/accounting/invoices/:invoice_id/disputes`
- API: `PATCH /api/finance/accounting/disputes/:dispute_id`

Targeted checks:
- Dispute changes are permissioned, audited, and version-guarded.
- Disputed amounts and evidence are redacted where required.

### Task 15 - Add Complete Accounting Response States

- Add loading/skeleton, empty, no-results, denied, failed, degraded, stale, support-denied, accounting-period-closed, duplicate-invoice, missing-documents, sync-failed, payment-restricted, and legal-hold-blocked states.
- Keep dimensions stable to avoid layout shift.
- Use reduced-motion-safe loading.

Routes:
- Browser: `/accounting`

Targeted checks:
- Every response state has clear business copy and next action.
- No state exposes raw internals or fake data.

### Task 16 - Define Responsive Accounting Behavior

- Define behavior for desktop, laptop, narrow, tablet, and mobile-adjacent widths.
- Collapse inspector to a drawer on narrow widths.
- Avoid double-scroll traps between sidebar, queue, filters, drawer, and inspector.
- Preserve selected invoice and focus when panels open or close.

Routes:
- Browser: `/accounting`

Targeted checks:
- Responsive layouts avoid overlap, clipped labels, and inaccessible controls.
- Inspector/drawers remain reachable on narrow widths.

### Task 17 - Implement Invoice Lifecycle Model

- Add authoritative invoice lifecycle states: draft, ready, sent, viewed, partially paid, paid, overdue, disputed, voided, written off.
- Define allowed transitions, blocked transitions, required permissions, required evidence, audit events, and stable errors.
- Preserve lifecycle state consistently in queue, detail, history, exports, and sync.

Routes:
- API: `GET /api/finance/accounting/invoices`
- API: `GET /api/finance/accounting/invoices/:invoice_id`
- API: `PATCH /api/finance/accounting/invoices/:invoice_id`

Targeted checks:
- Invalid lifecycle transitions fail closed.
- Lifecycle state is tenant-scoped, audited, and version-guarded.

### Task 18 - Implement Billing Readiness Endpoint

- Add billing readiness validation for load status, customer, rate, documents, accessorials, closeout, accounting period, duplicate invoice risk, and required approvals.
- Return blockers, warnings, eligible actions, owner, and safe next action.
- Make readiness available before invoice creation and before send.

Routes:
- API: `GET /api/finance/accounting/billing-readiness`
- API: `GET /api/finance/accounting/loads/:load_id/billing-readiness`

Targeted checks:
- Billing readiness blocks unsafe invoice creation or send.
- Readiness output is stable, redacted, and route-safe.

### Task 19 - Implement Invoice Create Update Send And Void Routes

- Add invoice create, update, send, and void routes with version guards, idempotency, audit, stable errors, and closed-period controls.
- Create draft invoices only from tenant-scoped eligible loads/customers.
- Send only when billing readiness and document policy pass.

Routes:
- API: `POST /api/finance/accounting/invoices`
- API: `PATCH /api/finance/accounting/invoices/:invoice_id`
- API: `POST /api/finance/accounting/invoices/:invoice_id/send`
- API: `POST /api/finance/accounting/invoices/:invoice_id/void`

Targeted checks:
- Create/send/void cannot bypass readiness, duplicate, permission, or closed-period checks.
- All mutations require CSRF, idempotency, and audit.

### Task 20 - Implement Invoice Line Item Model

- Add line items for freight, fuel, accessorials, detention, lumper, adjustments, taxes, fees, discounts, and write-offs where policy supports them.
- Preserve amount, quantity, rate, source, taxable status, evidence, and calculation basis.
- Separate customer-billable values from internal or carrier-pay values.

Routes:
- API: `GET /api/finance/accounting/invoices/:invoice_id/line-items`
- API: `POST /api/finance/accounting/invoices/:invoice_id/line-items`
- API: `PATCH /api/finance/accounting/invoice-line-items/:line_item_id`

Targeted checks:
- Line items are auditable, redacted, and immutable after send except through governed adjustment.
- Unsupported tax/fee policies fail closed.

### Task 21 - Implement Customer AR Model

- Add customer AR data: invoice balance, paid amount, unapplied amount, aging bucket, due date, payment terms, credit status, credit hold, collections owner, and dispute exposure.
- Keep AR summaries company-scoped and permission-redacted.
- Support customer-level drilldown.

Routes:
- API: `GET /api/finance/accounting/ar`
- API: `GET /api/finance/accounting/customers/:customer_id/ar`

Targeted checks:
- AR totals reconcile to invoice/payment state.
- Credit hold and restricted financial details are permissioned.

### Task 22 - Implement Payment Application Model

- Add payment records, partial application, unapplied cash, reversal, write-off request, adjustment, and audit.
- Prevent over-application, wrong-company application, duplicate application, and closed-period mutation.
- Preserve payment source, actor, timestamp, and reconciliation state.

Routes:
- API: `GET /api/finance/accounting/payments`
- API: `POST /api/finance/accounting/payments`
- API: `POST /api/finance/accounting/payments/apply`
- API: `POST /api/finance/accounting/payments/:payment_id/reverse`

Targeted checks:
- Payment application is idempotent, audited, and version-guarded.
- Unapplied and reversed payment states are visible and safe.

### Task 23 - Implement Dispute Model

- Add dispute amount, reason, owner, status, evidence, customer communication, resolution, decision, and audit.
- Support dispute lifecycle from open through resolved/rejected/reopened.
- Ensure disputes affect invoice state, aging, collections, and export behavior.

Routes:
- API: `GET /api/finance/accounting/disputes`
- API: `POST /api/finance/accounting/invoices/:invoice_id/disputes`
- API: `PATCH /api/finance/accounting/disputes/:dispute_id`

Targeted checks:
- Dispute state is reflected consistently across queue, detail, AR, aging, exports, and audit.
- Dispute resolution cannot bypass permissions or closed-period rules.

### Task 24 - Implement Invoice Document And Evidence Links

- Add route-backed document/evidence links for invoice PDF, POD, BOL, rate confirmation, accessorial backup, approval evidence, customer communication, and payment evidence.
- Define document requirements by invoice state and customer policy.
- Preserve retention and legal hold behavior.

Routes:
- API: `GET /api/finance/accounting/invoices/:invoice_id/documents`
- API: `POST /api/finance/accounting/invoices/:invoice_id/documents`

Targeted checks:
- Required documents block send where policy requires.
- Evidence is tenant-scoped, permissioned, redacted, retained, and auditable.

### Task 25 - Implement Duplicate Invoice Prevention

- Prevent duplicate invoices by load, customer, company, invoice number, external accounting id, and source snapshot.
- Add duplicate review output with candidate invoices, conflict reason, safe next action, and override policy where allowed.
- Audit duplicate checks before create and send.

Routes:
- API: `POST /api/finance/accounting/invoices/duplicate-check`
- API: `POST /api/finance/accounting/invoices`

Targeted checks:
- Duplicate invoice creation fails closed unless an approved override policy exists.
- Duplicate candidates do not expose cross-company data.

### Task 26 - Implement Accounting Period Controls

- Add accounting period open/closed state, closed-period block, adjustment workflow, reopening policy, owner approval, and audit.
- Prevent create/send/void/payment/reversal/write-off in closed periods without governed adjustment.
- Show accounting-period-closed state in UI and stable errors in API.

Routes:
- API: `GET /api/finance/accounting/periods`
- API: `POST /api/finance/accounting/periods/:period_id/reopen-request`
- API: all accounting mutation routes.

Targeted checks:
- Closed-period mutations fail closed without approved adjustment policy.
- Period state is visible and auditable.

### Task 27 - Implement Accounting Exports

- Add export routes for invoice list, aging, AR, payment applications, dispute queue, and sync/reconciliation output.
- Preserve row caps, filters summary, actor, generated timestamp, company, visible columns, redaction, retention, and audit.
- Support empty and header-only export behavior.

Routes:
- API: `GET /api/finance/accounting/invoices/export`
- API: `GET /api/finance/accounting/aging/export`
- API: `GET /api/finance/accounting/ar/export`
- API: `GET /api/finance/accounting/payments/export`
- API: `GET /api/finance/accounting/disputes/export`

Targeted checks:
- Exports never leak restricted fields without permission.
- Export metadata is complete and audit-backed.

### Task 28 - Implement Real Invoice PDF Generation

- Add invoice PDF generation with valid PDF output, branding, invoice number, customer, remittance, line items, totals, terms, due date, documents/evidence references where allowed, and redaction.
- Preserve generated PDF metadata, version, actor, timestamp, and audit.
- Support regenerate and voided/revised invoice PDF behavior.

Routes:
- API: `POST /api/finance/accounting/invoices/:invoice_id/pdf`
- API: `GET /api/finance/accounting/invoices/:invoice_id/pdf`

Targeted checks:
- Invoice PDF is a valid PDF file.
- Restricted/internal values are not included without permission.

### Task 29 - Implement External Accounting Sync Hooks

- Add integration sync status, external accounting id, provider/system name, last sync timestamp, retry, failure reason, reconciliation status, and dead-letter state.
- Support safe retry and reconcile routes with idempotency and audit.
- Explicitly define external mutation boundaries.

Routes:
- API: `GET /api/finance/accounting/invoices/:invoice_id/sync`
- API: `POST /api/finance/accounting/invoices/:invoice_id/sync`
- API: `POST /api/finance/accounting/invoices/:invoice_id/sync/retry`
- API: `GET /api/finance/accounting/sync/reconciliation`

Targeted checks:
- Sync retries are idempotent and support-safe.
- Provider payloads, credentials, tokens, and raw external errors are never exposed.

### Task 30 - Implement Immutable Invoice Snapshots

- Snapshot load, rate, customer, line items, terms, documents, tax/fee policy, accounting period, and source context at invoice creation.
- Later changes to load/rate/customer must not rewrite the invoice financial basis except through governed adjustment.
- Preserve snapshot version and audit.

Routes:
- API: `GET /api/finance/accounting/invoices/:invoice_id`
- API: `POST /api/finance/accounting/invoices`

Targeted checks:
- Invoice snapshots are immutable after creation except through approved adjustment.
- Snapshot values are redacted consistently.

### Task 31 - Implement Invoice And Payment Audit Timeline

- Add audit timeline for invoice created, updated, readiness checked, sent, viewed, voided, held, hold released, payment applied, payment reversed, disputed, dispute resolved, exported, synced, retry attempted, document linked, and PDF generated.
- Include actor, timestamp, operation, correlation id, safe reason, and redacted payload summary.

Routes:
- API: `GET /api/finance/accounting/invoices/:invoice_id/audit`
- API: `GET /api/finance/accounting/payments/:payment_id/audit`

Targeted checks:
- Audit output is permissioned, tenant-scoped, and redacted.
- Sensitive payment details, provider payloads, SQL, stack traces, tokens, and credentials are never exposed.

### Task 32 - Implement Retention And Legal Hold For Accounting

- Add retention and legal hold policy for invoices, payments, disputes, documents, PDFs, exports, sync records, and audit.
- Block destructive archive, purge, evidence deletion, unsafe redaction, and PDF deletion under legal hold.
- Preserve normal read permissions where policy allows.

Routes:
- API: `POST /api/finance/accounting/invoices/:invoice_id/legal-hold`
- API: `POST /api/finance/accounting/invoices/:invoice_id/release-hold`
- API: `GET /api/finance/accounting/invoices/:invoice_id/retention`

Targeted checks:
- Governed accounting records cannot be hard-deleted.
- Legal hold state is visible, audited, and permissioned.

### Task 33 - Enforce Accounting Permissions

- Add and enforce permissions for accounting read, create, update, send, void, payment apply, payment reverse, dispute manage, export, sync, support, legal hold, and admin.
- Map permissions to role policy and UI action availability.
- Keep denied actions safely disabled with business-readable reasons.

Routes:
- API: all `/api/finance/accounting*` routes.

Targeted checks:
- Forbidden and restricted actions fail closed.
- UI action visibility and backend enforcement match.

### Task 34 - Enforce CSRF And Idempotency

- Require CSRF on every accounting mutation.
- Require idempotency on create invoice, send invoice, payment apply, payment reverse, void, export generation, sync retry, dispute mutation, legal hold, and retryable routes.
- Support safe idempotency replay with proper redaction.

Routes:
- API: all `/api/finance/accounting*` mutation routes.

Targeted checks:
- Missing CSRF and missing idempotency fail closed with stable route-safe errors.
- Idempotency replay does not bypass redaction or audit.

### Task 35 - Enforce Tenant Scope And Redaction Middleware

- Enforce company/tenant scope on every accounting query and mutation.
- Redact margin, internal notes, restricted payment details, support diagnostics, provider payloads, and external accounting raw details before response shaping.
- Prevent cross-company access by invoice, load, customer, payment, dispute, export, and sync identifiers.

Routes:
- API: all `/api/finance/accounting*` routes.

Targeted checks:
- Cross-company access fails closed.
- Redaction is consistent across list, detail, inspector, export, PDF, audit, history, sync, and support diagnostics.

### Task 36 - Enforce Stale-Write And Version Guards

- Add stale-write/version guards for invoice, line item, dispute, payment, document, sync, retention, and legal hold mutations.
- Return stable stale-version errors with safe refresh guidance.
- Preserve optimistic concurrency in UI.

Routes:
- API: all accounting mutation routes.

Targeted checks:
- Stale mutations fail closed.
- Refresh/retry guidance is safe and actionable.

### Task 37 - Add Accounting Rate Limits

- Add rate limits for create invoice, send invoice, payment apply, payment reverse, export generation, PDF generation, sync, sync retry, void, dispute mutation, and support diagnostics.
- Return stable operator-safe rate-limit errors.
- Preserve audit and observability for denials.

Routes:
- API: all high-impact `/api/finance/accounting*` mutation and export routes.

Targeted checks:
- Rate limits fail closed without hidden partial writes.
- Rate-limit responses do not expose internals.

### Task 38 - Add Stable Accounting Error Model

- Add stable operator-safe errors for missing documents, duplicate invoice, closed period, permission denied, stale version, sync failed, payment over-applied, dispute blocked, legal hold blocked, export restricted, and support denied.
- Map backend errors to clear UI states and next actions.
- Avoid raw provider messages and implementation details.

Routes:
- API: all `/api/finance/accounting*` routes.

Targeted checks:
- Error codes and UI states are stable, documented, and route-safe.

### Task 39 - Add Accounting Kill Switches

- Add kill switches for invoice creation, invoice send, payments, payment reversal, exports, PDF generation, external sync, sync retry, voids, disputes, legal hold, bulk actions, and support diagnostics.
- Include owner, permission, blast radius, default state, rollback behavior, audit, observability, route docs, and operator-safe disabled explanation.

Routes:
- API: `GET /api/finance/accounting/kill-switches`
- API: `PATCH /api/finance/accounting/kill-switches/:switch_id`

Targeted checks:
- Disabled states fail closed without hidden partial writes or untracked state drift.

### Task 40 - Enforce Accounting Audit Policy

- Require audit for read-sensitive, create, update, send, void, hold, release hold, payment apply, payment reverse, export, PDF generate, sync, sync retry, dispute mutation, legal hold, retention, support diagnostics, and redaction decisions.
- Include correlation id and redacted payload summary.
- Fail closed where audit is mandatory.

Routes:
- API: all `/api/finance/accounting*` routes.

Targeted checks:
- Mandatory audit failures block governed mutations.
- Audit payloads are redacted and tenant-scoped.

### Task 41 - Add Support Diagnostics Policy

- Add permission-gated support diagnostics for invoice, payment, dispute, export, PDF, and sync failures.
- Keep diagnostics collapsed by default in UI.
- Never expose raw SQL, stack traces, credentials, tokens, provider payloads, database URLs, private notes, or unrestricted restricted values.

Routes:
- API: `GET /api/finance/accounting/observability`
- API: `GET /api/finance/accounting/invoices/:invoice_id/diagnostics`

Targeted checks:
- Support diagnostics are useful but safe.
- Non-support users cannot access diagnostics.

### Task 42 - Define External Accounting Sync Policy

- Define retry policy, dead-letter behavior, idempotent delivery, reconciliation, backfill, external id mapping, provider failure redaction, and external mutation boundaries.
- Ensure inbound/outbound sync cannot rewrite tenant-scoped accounting records without owned routes and audit.
- Preserve support-safe reconciliation status.

Routes:
- API: `GET /api/finance/accounting/sync/policy`
- API: `GET /api/finance/accounting/sync/reconciliation`
- API: `POST /api/finance/accounting/sync/replay`

Targeted checks:
- External accounting sync cannot bypass permissions, idempotency, tenant scope, redaction, or audit.
