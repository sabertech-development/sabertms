# Finance Scope Freeze Evidence

Status: in_progress

This evidence file records finance production-freeze scope, route inventory, risk decisions, and owner signoff state under the no-compile constraint.

## Accounting Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell

Status: evidence_complete

### route inventory

Browser routes confirmed:
- `/accounting`
- `/accounting/invoices/:invoice_id`

Backend API routes confirmed:
- `GET /api/finance/accounting`
- `GET /api/finance/accounting/:accounting_id`
- `POST /api/finance/accounting/invoices`
- `PATCH /api/finance/accounting/invoices/:invoice_id`
- `POST /api/finance/accounting/invoices/:invoice_id/submit`
- `POST /api/finance/accounting/invoices/:invoice_id/void`
- `GET /api/finance/accounting/export`

Route owners:
- Frontend browser routes: `frontend/src/app.rs`, `frontend/src/pages/accounting.rs`
- Backend API routes: `backend/src/api/finance_accounting.rs`
- Migration evidence: `backend/migrations/0291_finance_accounting_workspace.sql`

### API contract matrix

The Accounting list/detail contracts expose customer receivables, invoice status, due date or aging bucket, payment state, dispute/blocker state, adjustment/accessorial state, document checklist, packet snapshot, version, audit metadata, and redaction state through company-scoped Accounting routes. Create/update/submit/void writes are route-owned and mutation-scoped to a selected invoice or invoice payload.

### permission matrix

Confirmed permissions:
- `finance.accounting.read`
- `finance.accounting.write`
- `finance.accounting.submit`
- `finance.accounting.void`
- `finance.accounting.export`
- `finance.accounting.restricted`

Every Accounting route requires authenticated Saber session and non-empty company scope. Mutations require `x-sabertms-csrf: finance.v1` and `idempotency-key`.

### redaction matrix

Restricted invoice amount, accessorial amount, private financial notes, bank references, tax identifiers, support diagnostics, provider identifiers, and restricted accounting evidence must stay redacted unless the session has the required Accounting restricted permission. No fake/demo invoice rows are permitted.

### audit matrix

Confirmed audit operations include Accounting list, create, update, submit, void, and export evidence through `search_audit_log`. Audit evidence must include route, company, actor, record, correlation id where available, result count or selected record reference, and redacted filters.

### negative-path matrix

Stable negative paths include authentication required, missing company scope, forbidden, CSRF failure, idempotency required, not found, duplicate invoice, packet not ready, submitted immutable, void reason required, export not permitted, query failed, mutation failed, audit failed, and database unavailable. Error copy must not expose SQL, stack traces, credentials, tokens, provider payloads, account numbers, bank references, tax identifiers, or raw request/response bodies.

### export matrix

`GET /api/finance/accounting/export` is company-scoped, permissioned by `finance.accounting.export`, and redacts restricted values without `finance.accounting.restricted`. Empty exports must remain header-only or no-matching-records safe.

### database readiness

Database readiness remains pending owner-approved runtime checks. Current static evidence confirms the Accounting workspace migration path is named and the backend route uses company-scoped Accounting tables.

### observability

Observability remains evidence-only in this batch. Known required signals include Accounting list/detail health, failed exports, failed mutations, permission denials, redaction decisions, audit write failures, stale/idempotency conflicts, and database readiness blockers.

### owner signoff

Owner signoff is pending for finance/accounting, security/compliance, operations, and database ownership.

## Accounting Batch 2 - Enterprise Accounting Workspace UI/UX Cleanup

Status: evidence_complete

### UI/UX cleanup proof

The `/accounting` workspace uses the shared enterprise finance route shell with `FeaturePage`, eyebrow `Finance`, title `Accounting`, primary action `Create Invoice`, and route-backed read hydration from `GET /api/finance/accounting`.

Confirmed compact summary metrics:
- Receivables
- Overdue
- Disputes
- Pending Approval
- Paid
- Adjustments
- Export readiness

Confirmed route-backed table columns:
- Customer
- Load
- Invoice
- Packet
- Amount
- Billing
- Payment
- Aging
- Blockers

Confirmed filter coverage:
- status, customer, invoice number, date range, due date, amount range, dispute state, payment state, and search text

Confirmed right inspector coverage:
- lifecycle state, blockers, audit summary, documents, disputes, payments, adjustments, and safe next actions

Support details collapsed: support-only Accounting details are represented as collapsed support details and must remain support-safe.

Redaction proof: restricted financial fields render as redacted unless the session has the required `finance.accounting.restricted` permission.

No fake/demo invoice rows: Batch 2 adds no fake/demo business rows and does not add a new Accounting API route.

## Accounting Batch 3 - Invoice Detail And Lifecycle Contracts

Status: evidence_complete.

Invoice detail route:
- Browser route `/accounting/invoices/:invoice_id` is selected-invoice scoped and hydrates from `GET /api/finance/accounting/:accounting_id`.
- The detail payload includes the selected invoice, version history, and lifecycle contract context.
- Missing, denied, or unavailable detail records render safe unavailable or not-found states with no guessed placeholder invoice.

Lifecycle matrix:
- Supported lifecycle states are draft, issued, sent, partially paid, paid, overdue, disputed, adjusted, voided, written off, closed.
- Selected-invoice mutations remain on Accounting-owned routes only: `PATCH /api/finance/accounting/invoices/:invoice_id`, `POST /api/finance/accounting/invoices/:invoice_id/submit`, and `POST /api/finance/accounting/invoices/:invoice_id/void`.
- Closed, paid, voided, and written-off invoices are immutable outside approved adjustment paths and return `finance_invoice_submitted_immutable` when a normal update is attempted.
- Submit is allowed only for a route-backed selected invoice with no packet blockers and billing-ready state; invalid submit returns `finance_invoice_packet_not_ready`.
- Void requires a plain-English reason; missing reason returns `finance_invoice_void_reason_required`.

Mutation controls:
- Financial mutations require `x-sabertms-csrf: finance.v1`, `idempotency-key`, authenticated company scope, and the appropriate Accounting permission.
- Optional `if-match` expected version is supported; stale versions and concurrent writes return `finance_invoice_stale_version`.
- Lifecycle actions are disabled until route-backed detail loads, selected-invoice scoped, and confirmation required in the frontend contract.

Audit and redaction:
- Lifecycle mutations write audit evidence for `finance_invoice_update`, `finance_invoice_submit`, and `finance_invoice_void`.
- Version snapshots are recorded for update, submit, and void paths.
- restricted financial redaction remains controlled by `finance.accounting.restricted`; unauthorized users do not receive unredacted restricted amounts or sensitive evidence.

## Accounting Batch 4 - Customer Disputes, Adjustments, Credits, And Rebill Controls

Status: evidence_complete.

Correction workflow matrix:
- customer dispute, adjustment, credit memo, write-off, and rebill workflows are represented as selected-invoice scoped correction controls on the Accounting detail contract.
- The route-backed detail response `GET /api/finance/accounting/:accounting_id` exposes `correction_contract` evidence so the frontend can show dispute status, dispute reason, dispute owner, amount under dispute, evidence links, resolution path, and next safe action without fake rows.
- Adjustment, credit memo, write-off, and rebill affordances remain permissioned and are blocked unless an explicit future Accounting mutation route owns the write.

Validation and negative paths:
- Correction workflows require reason, audit reference, amount validation, currency validation, customer scope, and immutable prior evidence.
- destructive correction paths are blocked unless a future route documents approval policy, close-period policy, immutable before/after evidence, and audit ownership.
- Stable correction errors are `finance_invoice_correction_route_unsupported`, `finance_invoice_correction_reason_required`, `finance_invoice_correction_amount_invalid`, `finance_invoice_correction_currency_invalid`, and `finance_invoice_correction_prior_evidence_required`.

Permissions, redaction, and audit:
- Disputes, credits, write-offs, and rebills require Accounting write permission today and approval permission when material financial corrections are implemented.
- sensitive notes, customer financial terms, margin, carrier costs, bank references, and tax identifiers remain redacted unless `finance.accounting.restricted` is present.
- Required audit evidence for any future correction route includes actor, company, invoice, action, reason, before/after state, amount, currency, and correlation id where available.

## Accounting Batch 5 - Receivables, Payments, Aging, And Reconciliation Readiness

Status: evidence_complete.

Receivables and aging matrix:
- `GET /api/finance/accounting` and `GET /api/finance/accounting/:accounting_id` expose `receivables_contract` metadata for unpaid, partially paid, paid, overdue, disputed, adjusted, and unreconciled invoice states.
- Aging bucket evidence is current, 1-30, 31-60, 61-90, and 90+.
- The frontend Accounting vocabulary includes unpaid, partially paid, paid, overdue, aging buckets, disputed, adjusted, unreconciled, payment summary, reconciliation state, blockers, and evidence links.

Payment and reconciliation readiness:
- Receivables totals, payment totals, aging buckets, due dates, and reconciliation state must come from company-scoped data.
- Required guards include amount sign validation, currency validation, due date logic, partial payment logic, duplicate payment prevention, overpayment handling, and invoice payment state drift prevention.
- No payment mutation route is implemented in this batch; unsupported payment mutations must fail safely with `finance_payment_route_unsupported`.

Redaction and audit:
- payment notes, bank references, settlement identifiers, tax identifiers, and restricted financial values remain redacted unless `finance.accounting.restricted` is present.
- Stable payment and reconciliation errors include `finance_payment_duplicate`, `finance_payment_overpayment`, `finance_payment_currency_mismatch`, and `finance_reconciliation_failed`.
- Required audit events for future payment/reconciliation mutations include `finance_payment_state_change`, `finance_payment_duplicate_attempt`, and `finance_reconciliation_failed`.

## Accounting Batch 6 - Export, Filing Evidence, And Financial Redaction Safety

Status: evidence_complete.

Export controls:
- `GET /api/finance/accounting/export` is the Accounting export route for invoices, aging, disputes, payments, adjustments, and selected-invoice evidence where supported by the current read model.
- `GET /api/finance/accounting` exposes `export_contract` metadata so the frontend can show active filters, row caps, redaction state, and safe empty export behavior.
- Header-only empty export behavior is the safe empty-export standard.

Filing evidence and audit:
- Export audit evidence includes generated timestamp, actor, company, filters, row count, export id or audit reference, and redaction state.
- `finance_accounting_export` is the export audit operation.
- Export failures must return stable redacted errors and never expose SQL, stack traces, provider payloads, credentials, tokens, bank data, tax identifiers, or private finance values.

Redaction:
- Accounting exports require `finance.accounting.export`.
- Restricted export values require `finance.accounting.restricted`.
- margin, carrier cost, bank references, payment notes, tax identifiers, settlement values, and sensitive customer terms remain redacted unless explicitly permissioned.
- Stable export errors include `finance_accounting_export_failed` and `finance_accounting_export_not_permitted`.

## Accounting Batch 7 - Middleware, Permissions, Audit, Rate Limits, And Stable Errors

Status: evidence_complete.

Permission matrix:
- Required Accounting permissions are `finance.accounting.read`, `finance.accounting.write`, `finance.accounting.approve`, `finance.accounting.export`, `finance.accounting.restricted`, and `finance.accounting.support`.
- Existing route-specific permissions also include submit and void controls for invoice lifecycle actions.
- List, detail, mutations, exports, support diagnostics, and audit evidence preserve tenant isolation and restricted financial redaction.

Guard and audit matrix:
- Mutations require CSRF and idempotency after authenticated company scope and route permission checks.
- Accounting route responses expose `guard_contract` metadata for protected surfaces, stable errors, tenant isolation, support-safe details, and restricted financial redaction.
- support details collapsed and support-safe.

Rate-limit matrix:
- Accounting guard metadata records rate-limit tiers accounting_export, accounting_support_diagnostics, and accounting_financial_mutation for enforcement review.

Stable-error matrix:
- Stable Accounting errors include authentication_required, missing_company_scope, forbidden, finance_csrf_required, finance_idempotency_required, finance_invoice_stale_version, finance_invoice_invalid_transition, finance_invoice_validation_failed, database_unconfigured, finance_accounting_audit_failed, and finance_accounting_export_failed.

## Accounting Batch 8 - Database Readiness, Backfill, And Data Integrity Evidence

Status: blocked_without_approved_database_target.

Readiness evidence:
- `scripts/financial-accounting-db-readiness.ps1` is the non-destructive SELECT-only readiness script.
- `docs/finance-accounting-db-readiness.md` records database readiness results, blocker owner, remediation, and rerun command.
- Current blocker: `DATABASE_URL` is not configured for an approved Accounting SELECT-only readiness target in this workspace.

Readiness scope:
- Checks cover Accounting invoice, version, payment, dispute, adjustment, export/audit, idempotency, and permission data readiness.
- Static readiness coverage includes duplicate invoice numbers per company, invalid date windows, missing customer/load links, orphan payments, orphan adjustments, invalid amount signs, bad currency values, dispute integrity, paid/closed invoice immutability, role grants, tenant company scope, and restricted-field redaction safety.
- The readiness script must not expose database URLs, credentials, tokens, raw SQL errors, restricted financial values, or cross-company data.

Completion evidence:
- No fake/demo rows were added.
- No destructive writes were added.
- Route impact: no browser or API route changed.

## Accounting Batch 9 - Observability Decision And Support-Safe Diagnostics

Status: contract_metadata_sufficient_for_freeze.

Decision:
- `docs/finance-accounting-observability.md` records the Accounting observability decision.
- No new Accounting dashboard, support browser route, diagnostics API route, or middleware route is added in this batch.
- Existing route-backed contract metadata, stable errors, audit evidence, and targeted source checks are sufficient for this freeze pass.
- Real metrics plumbing remains a follow-up for a separately approved observability batch.

Signal coverage:
- Required future observability signals are list/detail health, slow queries, failed exports, failed lifecycle mutations, permission denials, redaction decisions, stale-version conflicts, idempotency conflicts, audit write failures, dispute spikes, overdue aging drift, and reconciliation failures.

Support safety:
- Any future diagnostic route must require `finance.accounting.support`.
- Support details remain collapsed and support-safe.
- Diagnostics must redact SQL, stack traces, database URLs, credentials, tokens, bank references, tax identifiers, restricted financial values, raw request bodies, raw response bodies, and cross-company data.
