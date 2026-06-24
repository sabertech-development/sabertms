# Factoring Enterprise Production Backlog

## Purpose

Bring `/factoring` from a scaffolded finance screen to a polished enterprise factoring and receivables funding control room. The first implementation pass must include UI/UX polish, backend factoring contracts, and middleware/policy controls together. Do not expose raw API copy, SQL, stack traces, tokens, credentials, route internals, provider payloads, unauthorized tenant data, restricted funding terms, bank/remittance details, internal notes, or raw factor responses.

## Completion Rules

- Complete tasks in order unless explicitly reprioritized.
- Remove a task only after implementation and targeted verification pass.
- Record every browser route and API route touched, added, changed, or confirmed in `apiroutes.md`.
- Use route-backed data only; no local-only business rows or fake factoring rows.
- Preserve tenant boundaries, authenticated session requirements, permissions, CSRF, idempotency, stale-write guards, audit, redaction, stable errors, rate limits, and support-safe diagnostics.
- Do not add tests or scripts to this backlog unless explicitly requested later.
- Do not run broad builds, full suites, deploys, commits, pushes, or IBM work unless explicitly approved.

## Current Known Surface

- Browser route: `/factoring`
- Current visible action: `Create Batch`
- Current intended workflow: eligibility queue, batch builder, submission, funding, rejection, payment, reserve release, exports, and factor sync/reconciliation.

## Tasks

### Task 1 - Remove Production-Visible Scaffold And Status Badges

- Remove normal-user scaffold/status badges from `/factoring`, including route-backed workspace, viewport checked, keyboard ready, no raw copy, route safe, and other implementation-proof labels.
- Move readiness/proof details to support diagnostics or documentation, not the operator workflow.
- Keep normal UI language business-oriented.

Routes:
- Browser: `/factoring`
- API: no new API route required.

Targeted checks:
- Normal users do not see scaffold, route-safety, raw-copy, or QA badge language.
- Support diagnostics remain permission-gated and collapsed.

### Task 2 - Replace Generic Tabs With Factoring Workflow Groups

- Replace generic scaffold tabs with real workflow groups: Eligibility, Batch Builder, Submitted, Funded, Rejected, Paid, and Exceptions.
- Preserve route-backed filtering and selected workflow state.
- Use clear business labels and avoid internal implementation states.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices`
- API: `GET /api/finance/factoring/batches`

Targeted checks:
- Tabs map to factoring workflow state and remain keyboard reachable.
- Workflow groups are distinct and not duplicated.

### Task 3 - Add Factoring KPI Summary Row

- Add compact KPIs for eligible invoices, advance total, pending funding, funded today, rejected amount, fees, reserve held, and exceptions.
- Make KPIs actionable and tied to queue filters.
- Do not expose API route text or implementation metadata.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/summary`

Targeted checks:
- KPI row is compact and scan-friendly across desktop, laptop, narrow, and mobile-adjacent widths.
- KPI selection maps to route-backed filters.

### Task 4 - Make The Factoring Table The Primary Surface

- Make the invoice/batch table the main workspace surface.
- Include invoice, customer, debtor, carrier/load, invoice amount, advance %, reserve, fee, net funding, eligibility state, documents, batch, factor, and status.
- Support row selection, sorting, pagination, density, and column management.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices`
- API: `GET /api/finance/factoring/batches`

Targeted checks:
- Factoring table appears in the first useful viewport.
- Table remains stable with empty, loading, large-list, and permission-restricted states.

### Task 5 - Replace Empty Placeholder With Actionable Empty States

- Replace “No records yet” with actionable empty states such as No Eligible Invoices, Review Invoice Blockers, Create Batch, Clear Filters, or Request Access.
- Avoid fake/demo data.
- Show different empty states by workflow group.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices`

Targeted checks:
- Empty/no-results/denied/failed states are business-readable and route-safe.
- Empty states do not show fake records or implementation copy.

### Task 6 - Create Guided Batch Builder Drawer

- Replace loose Create Batch action with a guided drawer or modal.
- Steps must include select factor, choose eligible invoices, review advance/reserve/fees, validate required documents, review restrictions, and submit batch.
- Preserve draft state and safe recovery if the drawer closes unexpectedly.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/eligibility`
- API: `POST /api/finance/factoring/batches`
- API: `PATCH /api/finance/factoring/batches/:batch_id`
- API: `POST /api/finance/factoring/batches/:batch_id/submit`

Targeted checks:
- Batch creation validates eligibility and documents before submission.
- Duplicate, missing-document, ineligible, and permission-blocked states are shown before mutation.

### Task 7 - Add Batch Review UX

- Add selected-count feedback and a batch review panel with eligible, skipped, blocked, restricted, duplicate, high-risk, and approval-required counts.
- Show funding preview with gross invoice amount, advance amount, reserve, fees, net funding, and expected reserve release.
- Require confirmation before submit.

Routes:
- Browser: `/factoring`
- API: `POST /api/finance/factoring/batches/:batch_id/review`
- API: `POST /api/finance/factoring/batches/:batch_id/submit`

Targeted checks:
- Batch review explains all blocked/skipped/restricted invoices before submit.
- Funding preview never exposes restricted terms without permission.

### Task 8 - Add Useful Factoring Inspector States

- Add compact no-selection, invoice-selected, batch-selected, and funding-selected inspector states.
- For selected invoices/batches, show factor configuration, eligibility blockers, invoice evidence, batch submission, funding status, rejection reason, payments, reserve release, and audit summary.
- Collapse support/governance details behind permission-gated panels.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices/:invoice_id`
- API: `GET /api/finance/factoring/batches/:batch_id`
- API: `GET /api/finance/factoring/funding/:funding_id`

Targeted checks:
- Inspector provides useful funding context without large dash-filled tables.
- Restricted terms, internal notes, and provider details remain redacted.

### Task 9 - Add Polished Factoring Row States

- Add row states for eligible, blocked, missing documents, already submitted, funded, rejected, paid, reserve held, disputed, sync failed, stale, selected, hover, and keyboard focus.
- Ensure state styling does not rely on color alone.
- Use safe business labels for blockers and restrictions.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices`
- API: `GET /api/finance/factoring/batches`

Targeted checks:
- Row states are visible, accessible, and stable under mouse and keyboard navigation.
- Rejected/sync-failed states do not expose raw provider details.

### Task 10 - Add Document Packet UI

- Add document packet status for invoice PDF, POD, BOL, rate confirmation, factoring agreement, notice of assignment, debtor approval, accessorial backup, and remittance evidence.
- Show missing documents as blockers with owner and next action.
- Support route-backed document review and safe navigation to Documents.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices/:invoice_id/documents`
- API: `POST /api/finance/factoring/invoices/:invoice_id/documents`
- API: `GET /api/finance/factoring/batches/:batch_id/document-packet`

Targeted checks:
- Required documents block submission where factor policy requires.
- Document links are permissioned, tenant-scoped, retained, and redacted.

### Task 11 - Add Fee And Reserve Explanation UX

- Show invoice amount, advance percentage, advance amount, reserve percentage, reserve amount, discount fee, service fee, other fees, net funded, expected reserve release, and calculation basis.
- Provide concise tooltip explanations for fee/reserve concepts.
- Preserve restricted terms redaction.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/invoices/:invoice_id/funding-preview`
- API: `POST /api/finance/factoring/batches/:batch_id/review`

Targeted checks:
- Operators can understand the funding calculation before submit.
- Restricted factor terms remain hidden without permission.

### Task 12 - Add Rejection Workflow UX

- Add rejection reason, source, required fix, owner, resubmission eligibility, resubmit action, and audit.
- Show rejected invoices/batches in queue, inspector, and batch history.
- Keep provider/raw rejection payloads hidden.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/rejections`
- API: `POST /api/finance/factoring/batches/:batch_id/resubmit`

Targeted checks:
- Rejection states include safe next actions.
- Raw factor responses are never exposed to normal users.

### Task 13 - Add Funding Timeline UX

- Show a timeline for submitted, accepted, funded, reserve held, reserve released, paid, rejected, canceled, chargeback, and reconciled states.
- Include actor/source, timestamp, safe reason, and related batch/invoice links.
- Keep timeline redacted and permission-aware.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/batches/:batch_id/timeline`
- API: `GET /api/finance/factoring/invoices/:invoice_id/timeline`

Targeted checks:
- Timeline helps operators understand the current funding state.
- Sensitive provider payloads and internal notes remain hidden.

### Task 14 - Define Responsive Factoring Behavior

- Define behavior for desktop, laptop, narrow, tablet, and mobile-adjacent widths.
- Collapse inspector to a drawer on narrow widths.
- Avoid double-scroll traps between sidebar, queue, filters, batch drawer, document packet, and inspector.
- Preserve selected invoice/batch and focus when panels open or close.

Routes:
- Browser: `/factoring`

Targeted checks:
- Responsive layouts avoid overlap, clipped labels, and inaccessible controls.
- Inspector/drawers remain reachable on narrow widths.

### Task 15 - Implement Factor Company Configuration

- Add factor company configuration with factor name, agreement, advance percentage, reserve percentage, fee schedule, eligible customers/debtors, excluded accounts, document requirements, submission method, remittance rules, and external identifiers.
- Preserve configuration history and approval state.
- Redact restricted funding terms where required.

Routes:
- API: `GET /api/finance/factoring/factors`
- API: `POST /api/finance/factoring/factors`
- API: `PATCH /api/finance/factoring/factors/:factor_id`

Targeted checks:
- Factor configuration is tenant-scoped, permissioned, audited, and version-guarded.
- Missing factor configuration blocks batch submission.

### Task 16 - Implement Invoice Eligibility Engine

- Add eligibility checks for invoice status, customer/debtor, amount, age, documents, disputes, credit hold, duplicate submission, prior funding, closed period, factor exclusions, and required approvals.
- Return blockers, warnings, eligibility state, owner, and safe next action.
- Use the same eligibility output in queue, inspector, and batch builder.

Routes:
- API: `GET /api/finance/factoring/eligibility`
- API: `GET /api/finance/factoring/invoices/:invoice_id/eligibility`

Targeted checks:
- Ineligible invoices cannot be submitted silently.
- Eligibility output is stable, redacted, and route-safe.

### Task 17 - Implement Factoring Batch Model

- Add batch states: draft, ready, submitted, accepted, funded, rejected, paid, canceled.
- Define allowed transitions, blocked transitions, required permissions, required evidence, audit events, and stable errors.
- Preserve batch status consistently in queue, detail, history, exports, and sync.

Routes:
- API: `GET /api/finance/factoring/batches`
- API: `GET /api/finance/factoring/batches/:batch_id`
- API: `POST /api/finance/factoring/batches`
- API: `PATCH /api/finance/factoring/batches/:batch_id`

Targeted checks:
- Invalid batch transitions fail closed.
- Batch state is tenant-scoped, audited, and version-guarded.

### Task 18 - Implement Batch Submit And Cancel Routes

- Add submit and cancel routes with eligibility recheck, document validation, duplicate prevention, idempotency, audit, and stable errors.
- Submit must snapshot selected invoices and funding terms.
- Cancel must preserve audit and external sync boundaries.

Routes:
- API: `POST /api/finance/factoring/batches/:batch_id/submit`
- API: `POST /api/finance/factoring/batches/:batch_id/cancel`

Targeted checks:
- Submitted batches cannot include blocked, duplicate, or restricted invoices.
- Cancel cannot orphan submitted invoices or external sync records.

### Task 19 - Implement Invoice Selection Snapshot

- Add immutable invoice funding snapshots when invoices are selected for a batch.
- Snapshot invoice amount, customer/debtor, documents, eligibility, factor terms, advance, reserve, fees, net funding, and selected actor/timestamp.
- Later invoice/customer/factor changes must not rewrite submitted funding basis except through governed correction.

Routes:
- API: `POST /api/finance/factoring/batches/:batch_id/invoices`
- API: `DELETE /api/finance/factoring/batches/:batch_id/invoices/:invoice_id`

Targeted checks:
- Invoice selection snapshots are immutable after submission.
- Snapshot output is redacted consistently.

### Task 20 - Implement Funding Calculation Model

- Add funding calculation for invoice amount, advance, reserve, discount fee, service fee, other fees, net funding, expected reserve release, and calculation basis.
- Preserve calculation version and factor agreement version.
- Fail closed when required terms are missing or unsupported.

Routes:
- API: `GET /api/finance/factoring/invoices/:invoice_id/funding-preview`
- API: `POST /api/finance/factoring/batches/:batch_id/review`

Targeted checks:
- Funding math is deterministic, versioned, audited, and redacted where needed.
- Unsupported fee/reserve policy fails closed.

### Task 21 - Implement Factoring Document Packet Model

- Add required document packet model for invoice PDF, POD, BOL, rate confirmation, factoring agreement, notice of assignment, debtor approval, accessorial backup, and remittance evidence.
- Define document requirements by factor, customer, debtor, invoice, and batch state.
- Preserve retention and legal hold behavior.

Routes:
- API: `GET /api/finance/factoring/batches/:batch_id/document-packet`
- API: `POST /api/finance/factoring/batches/:batch_id/document-packet`

Targeted checks:
- Missing required packet documents block submission where factor policy requires.
- Packet evidence is tenant-scoped, permissioned, retained, and auditable.

### Task 22 - Implement Rejection Model

- Add rejection reason, source, required remediation, owner, resubmission state, factor response classification, and audit.
- Preserve raw provider response redaction.
- Connect rejection state to invoice, batch, document packet, and sync records.

Routes:
- API: `GET /api/finance/factoring/rejections`
- API: `PATCH /api/finance/factoring/rejections/:rejection_id`
- API: `POST /api/finance/factoring/batches/:batch_id/resubmit`

Targeted checks:
- Rejection remediation is auditable and permissioned.
- Raw factor responses are never exposed.

### Task 23 - Implement Payment And Reserve Tracking

- Add debtor payment, factor remittance, reserve held, reserve release, short pay, chargeback, paid, and reconciliation states.
- Support reserve release review and chargeback handling where policy allows.
- Preserve audit and external sync status.

Routes:
- API: `GET /api/finance/factoring/payments`
- API: `GET /api/finance/factoring/reserves`
- API: `POST /api/finance/factoring/reserves/:reserve_id/release`
- API: `POST /api/finance/factoring/chargebacks`

Targeted checks:
- Reserve and payment states reconcile to funded invoices.
- Restricted banking/remittance details are redacted.

### Task 24 - Implement Duplicate Factoring Prevention

- Prevent duplicate factoring by invoice, customer, company, factor, batch, external submission id, and invoice funding snapshot.
- Add duplicate candidate output with conflict reason, safe next action, and override policy where allowed.
- Audit duplicate checks before selection and submission.

Routes:
- API: `POST /api/finance/factoring/duplicate-check`
- API: `POST /api/finance/factoring/batches/:batch_id/invoices`
- API: `POST /api/finance/factoring/batches/:batch_id/submit`

Targeted checks:
- Duplicate factoring submission fails closed unless an approved override exists.
- Duplicate candidates do not expose cross-company data.

### Task 25 - Implement External Factor Sync And Handoff

- Add submission id, external status, external factor reference, retry, failure reason, dead-letter state, reconciliation state, and last sync timestamp.
- Support submission handoff, retry, status refresh, and reconciliation routes.
- Explicitly define external mutation boundaries.

Routes:
- API: `GET /api/finance/factoring/batches/:batch_id/sync`
- API: `POST /api/finance/factoring/batches/:batch_id/sync`
- API: `POST /api/finance/factoring/batches/:batch_id/sync/retry`
- API: `GET /api/finance/factoring/sync/reconciliation`

Targeted checks:
- Factor sync retries are idempotent and support-safe.
- Provider payloads, credentials, tokens, and raw external errors are never exposed.

### Task 26 - Implement Factoring Audit Timeline

- Add audit timeline for eligibility checked, invoice selected, invoice removed, batch created, batch updated, submitted, accepted, funded, rejected, paid, reserve released, chargeback, sync attempted, export generated, document linked, and diagnostics viewed.
- Include actor, timestamp, operation, correlation id, safe reason, and redacted payload summary.

Routes:
- API: `GET /api/finance/factoring/invoices/:invoice_id/audit`
- API: `GET /api/finance/factoring/batches/:batch_id/audit`
- API: `GET /api/finance/factoring/funding/:funding_id/audit`

Targeted checks:
- Audit output is permissioned, tenant-scoped, and redacted.
- Raw provider responses, SQL, stack traces, tokens, credentials, and restricted terms are never exposed.

### Task 27 - Implement Factoring Exports

- Add export routes for eligibility queue, batches, funded invoices, rejected invoices, reserve report, payment/reserve reconciliation, and sync failures.
- Preserve row caps, filter summary, actor, generated timestamp, company, visible columns, redaction, retention, and audit.
- Support empty/header-only export behavior.

Routes:
- API: `GET /api/finance/factoring/eligibility/export`
- API: `GET /api/finance/factoring/batches/export`
- API: `GET /api/finance/factoring/funded/export`
- API: `GET /api/finance/factoring/rejections/export`
- API: `GET /api/finance/factoring/reserves/export`

Targeted checks:
- Exports never leak restricted funding terms or provider payloads without permission.
- Export metadata is complete and audit-backed.

### Task 28 - Implement Retention And Legal Hold For Factoring

- Add retention and legal hold policy for factors, eligibility decisions, batches, submissions, documents, funding records, reserve records, rejections, sync records, exports, and audit.
- Block destructive archive, purge, evidence deletion, unsafe redaction, and packet deletion under legal hold.
- Preserve normal read permissions where policy allows.

Routes:
- API: `POST /api/finance/factoring/batches/:batch_id/legal-hold`
- API: `POST /api/finance/factoring/batches/:batch_id/release-hold`
- API: `GET /api/finance/factoring/batches/:batch_id/retention`

Targeted checks:
- Governed factoring records cannot be hard-deleted.
- Legal hold state is visible, audited, and permissioned.

### Task 29 - Enforce Factoring Permissions

- Add and enforce permissions for factoring read, batch create, batch update, submit, cancel, approve, funding view, reserve release, export, sync, support, legal hold, and admin.
- Map permissions to role policy and UI action availability.
- Keep denied actions safely disabled with business-readable reasons.

Routes:
- API: all `/api/finance/factoring*` routes.

Targeted checks:
- Forbidden and restricted actions fail closed.
- UI action visibility and backend enforcement match.

### Task 30 - Enforce CSRF And Idempotency

- Require CSRF on every factoring mutation.
- Require idempotency on batch create, submit, cancel, invoice selection, sync retry, export generation, reserve release, chargeback, legal hold, and retryable routes.
- Support safe idempotency replay with proper redaction.

Routes:
- API: all `/api/finance/factoring*` mutation routes.

Targeted checks:
- Missing CSRF and missing idempotency fail closed with stable route-safe errors.
- Idempotency replay does not bypass redaction or audit.

### Task 31 - Enforce Tenant Scope And Redaction Middleware

- Enforce company/tenant scope on every factoring query and mutation.
- Redact restricted funding terms, internal notes, factor credentials, provider payloads, bank/remittance details, raw factor responses, and support diagnostics before response shaping.
- Prevent cross-company access by invoice, customer, debtor, factor, batch, funding, reserve, export, and sync identifiers.

Routes:
- API: all `/api/finance/factoring*` routes.

Targeted checks:
- Cross-company access fails closed.
- Redaction is consistent across list, detail, inspector, export, audit, sync, and support diagnostics.

### Task 32 - Enforce Stale-Write And Version Guards

- Add stale-write/version guards for factor configuration, eligibility decisions, batch, invoice selection, document packet, funding status, reserve release, rejection, sync, retention, and legal hold mutations.
- Return stable stale-version errors with safe refresh guidance.
- Preserve optimistic concurrency in UI.

Routes:
- API: all factoring mutation routes.

Targeted checks:
- Stale mutations fail closed.
- Refresh/retry guidance is safe and actionable.

### Task 33 - Add Factoring Rate Limits

- Add rate limits for eligibility refresh, batch create, batch submit, invoice selection, export, sync, sync retry, reserve release, chargeback, and support diagnostics.
- Return stable operator-safe rate-limit errors.
- Preserve audit and observability for denials.

Routes:
- API: all high-impact `/api/finance/factoring*` mutation and export routes.

Targeted checks:
- Rate limits fail closed without hidden partial writes.
- Rate-limit responses do not expose internals.

### Task 34 - Add Stable Factoring Error Model

- Add stable operator-safe errors for missing documents, ineligible invoice, duplicate submission, factor config missing, stale batch, sync failed, permission denied, reserve release blocked, provider unavailable, legal hold blocked, export restricted, and support denied.
- Map backend errors to clear UI states and next actions.
- Avoid raw provider messages and implementation details.

Routes:
- API: all `/api/finance/factoring*` routes.

Targeted checks:
- Error codes and UI states are stable, documented, and route-safe.

### Task 35 - Add Factoring Kill Switches

- Add kill switches for eligibility, batch creation, submission, invoice selection, exports, factor sync, reserve release, chargebacks, rejections, legal hold, and support diagnostics.
- Include owner, permission, blast radius, default state, rollback behavior, audit, observability, route docs, and operator-safe disabled explanation.

Routes:
- API: `GET /api/finance/factoring/kill-switches`
- API: `PATCH /api/finance/factoring/kill-switches/:switch_id`

Targeted checks:
- Disabled states fail closed without hidden partial writes or untracked state drift.

### Task 36 - Add Support Diagnostics Policy

- Add permission-gated support diagnostics for eligibility, batch submission, funding, rejection, reserve release, export, and factor sync failures.
- Keep diagnostics collapsed by default in UI.
- Never expose raw SQL, stack traces, credentials, tokens, provider payloads, database URLs, raw factor responses, private notes, or unrestricted restricted values.

Routes:
- API: `GET /api/finance/factoring/observability`
- API: `GET /api/finance/factoring/batches/:batch_id/diagnostics`

Targeted checks:
- Support diagnostics are useful but safe.
- Non-support users cannot access diagnostics.

### Task 37 - Add Debtor Notice Of Assignment Workflow

- Track whether the customer/debtor received, viewed, acknowledged, rejected, or requires reissue of the factor notice of assignment.
- Link notice evidence to invoice, customer/debtor, factor agreement, batch, and submission.
- Block or warn on submission where notice policy requires acknowledgment.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/notices`
- API: `POST /api/finance/factoring/invoices/:invoice_id/notice-of-assignment`
- API: `PATCH /api/finance/factoring/notices/:notice_id`

Targeted checks:
- Notice of assignment state is tenant-scoped, auditable, and visible before submission.

### Task 38 - Add Factoring Agreement Versioning

- Version factor agreements and snapshot the exact agreement version used for each batch.
- Include advance, reserve, fee, recourse, document, cutoff, eligibility, and reserve-release terms.
- Preserve historical batch behavior when agreements change later.

Routes:
- API: `GET /api/finance/factoring/factors/:factor_id/agreements`
- API: `POST /api/finance/factoring/factors/:factor_id/agreements`
- API: `GET /api/finance/factoring/batches/:batch_id/agreement-snapshot`

Targeted checks:
- Every submitted batch records the factoring agreement version used.
- Later agreement edits do not rewrite historical funding snapshots.

### Task 39 - Add Recourse And Non-Recourse Policy

- Define recourse, non-recourse, limited recourse, dispute recourse, and chargeback responsibility.
- Apply policy to eligibility, reserve, fee, chargeback, reconciliation, and audit behavior.
- Show recourse state in batch review, inspector, exports, and settlement.

Routes:
- API: `GET /api/finance/factoring/factors/:factor_id/recourse-policy`
- API: `PATCH /api/finance/factoring/factors/:factor_id/recourse-policy`

Targeted checks:
- Recourse policy changes are versioned, permissioned, and audit-backed.
- Chargeback risk is visible and cannot be ambiguous.

### Task 40 - Add UCC Lien And Assignment Conflict Checks

- Add conflict checks for existing lender, factor, UCC lien, assignment, customer restriction, or debtor restriction.
- Block invoices where receivable ownership may conflict.
- Preserve evidence, owner review, override policy, and audit.

Routes:
- API: `GET /api/finance/factoring/invoices/:invoice_id/assignment-conflicts`
- API: `POST /api/finance/factoring/assignment-conflicts/review`

Targeted checks:
- Lien/assignment conflict checks fail closed unless an approved override exists.
- Conflict output does not expose restricted lender data to unauthorized users.

### Task 41 - Add Debtor Credit Limit And Exposure Controls

- Track debtor credit limits, customer exposure, factor exposure, available capacity, and over-limit states.
- Apply exposure checks during eligibility and batch review.
- Show safe exposure summaries in queues and inspector.

Routes:
- API: `GET /api/finance/factoring/debtors/:debtor_id/exposure`
- API: `GET /api/finance/factoring/exposure`

Targeted checks:
- Over-limit invoices cannot be submitted without governed approval.
- Exposure summaries are permissioned and redacted.

### Task 42 - Add Concentration Risk Controls

- Prevent excessive funded AR concentration by debtor, customer, lane, region, commodity, vertical, factor, or account group.
- Show concentration thresholds, current exposure, proposed batch impact, and safe disabled reasons.
- Require approval for threshold overrides where policy allows.

Routes:
- API: `GET /api/finance/factoring/concentration-risk`
- API: `POST /api/finance/factoring/batches/:batch_id/concentration-review`

Targeted checks:
- Concentration violations block submission or require approval.
- Batch review shows proposed concentration impact.

### Task 43 - Add Reserve Ledger

- Track reserve holds, reserve releases, offsets, adjustments, chargeback offsets, manual corrections, and closing balance as ledger entries.
- Link ledger entries to invoice, batch, factor, payment, reconciliation, and audit.
- Preserve immutable ledger history.

Routes:
- API: `GET /api/finance/factoring/reserve-ledger`
- API: `GET /api/finance/factoring/invoices/:invoice_id/reserve-ledger`
- API: `POST /api/finance/factoring/reserve-ledger/adjustments`

Targeted checks:
- Reserve balances reconcile to ledger entries.
- Reserve ledger adjustments are permissioned, idempotent, and audited.

### Task 44 - Add Fee Ledger

- Track discount fees, service fees, adjustments, waivers, chargeback fees, correction entries, and closing fee balance as ledger entries.
- Link fees to invoice, batch, factor agreement version, funding event, and audit.
- Preserve fee calculation basis and redaction.

Routes:
- API: `GET /api/finance/factoring/fee-ledger`
- API: `GET /api/finance/factoring/invoices/:invoice_id/fee-ledger`
- API: `POST /api/finance/factoring/fee-ledger/adjustments`

Targeted checks:
- Fees reconcile to funding calculations and ledger entries.
- Fee adjustments are governed and audit-backed.

### Task 45 - Add Funding Reconciliation To Bank

- Match factor remittances to bank deposits, fees, reserve releases, short pays, batch funding, and external accounting sync.
- Show unmatched, matched, partial match, amount variance, date variance, and resolved states.
- Preserve bank-detail masking and permission controls.

Routes:
- API: `GET /api/finance/factoring/bank-reconciliation`
- API: `POST /api/finance/factoring/bank-reconciliation/match`
- API: `POST /api/finance/factoring/bank-reconciliation/:reconciliation_id/resolve`

Targeted checks:
- Bank reconciliation never exposes unmasked bank details to unauthorized users.
- Funding reconciliation ties back to batches and ledger entries.

### Task 46 - Add Over-Advance And Under-Advance Handling

- Detect funding amounts that differ from expected advance calculations.
- Track over-advance, under-advance, tolerance, reason, owner, resolution, and audit.
- Integrate with reconciliation, reserve ledger, fee ledger, and chargeback workflow.

Routes:
- API: `GET /api/finance/factoring/funding-variances`
- API: `POST /api/finance/factoring/funding-variances/:variance_id/resolve`

Targeted checks:
- Funding variances are visible and cannot be silently ignored.
- Variance resolution is permissioned and audited.

### Task 47 - Add Partial Funding Handling

- Support batches where the factor funds only some invoices.
- Track funded, rejected, pending, held, short-paid, and partially funded invoices within the same batch.
- Keep batch totals and invoice states accurate after partial funding.

Routes:
- API: `GET /api/finance/factoring/batches/:batch_id/funding-results`
- API: `POST /api/finance/factoring/batches/:batch_id/funding-results`

Targeted checks:
- Partial funding does not mark unfunded invoices as funded.
- Batch and invoice totals reconcile after partial funding.

### Task 48 - Add Debtor Payment Direction Policy

- Track whether debtor payment should go to factor, lockbox, customer, broker, or another approved destination.
- Show payment direction in notice, invoice, document packet, inspector, and exports where permission allows.
- Block submission if payment direction conflicts with factor policy.

Routes:
- API: `GET /api/finance/factoring/invoices/:invoice_id/payment-direction`
- API: `PATCH /api/finance/factoring/invoices/:invoice_id/payment-direction`

Targeted checks:
- Payment direction conflicts fail closed or require approval.
- Bank/remittance details are masked and permissioned.

### Task 49 - Add Factoring Notification Workflow

- Notify users when invoices become eligible, batch submitted, batch rejected, batch funded, reserve released, chargeback opened, sync failed, cutoff missed, approval needed, or document missing.
- Support owner, watcher, team, and role notification routing.
- Preserve notification audit and preferences.

Routes:
- API: `GET /api/finance/factoring/notifications`
- API: `POST /api/finance/factoring/notifications/subscriptions`
- API: `PATCH /api/finance/factoring/notifications/subscriptions/:subscription_id`

Targeted checks:
- Notifications are tenant-scoped and do not expose restricted data to unauthorized recipients.

### Task 50 - Add Factor Portal And API Handoff UX

- Show submission mode: portal upload, email packet, API, EDI, SFTP, manual, or unsupported.
- Track owner, required steps, handoff status, last submitted timestamp, external reference, and safe failure reason.
- Keep credentials and provider details hidden.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/factors/:factor_id/handoff`
- API: `POST /api/finance/factoring/batches/:batch_id/handoff`

Targeted checks:
- Operators can see how a batch was or will be submitted.
- Handoff UX never exposes credentials, tokens, or raw provider payloads.

### Task 51 - Add Funding Cutoff Calendar

- Add factor-specific cutoff times, business days, holidays, expected funding date, missed cutoff warnings, timezone, and next eligible submission window.
- Apply cutoff checks during eligibility and batch submit.
- Preserve historical cutoff snapshot on submitted batches.

Routes:
- API: `GET /api/finance/factoring/factors/:factor_id/cutoff-calendar`
- API: `POST /api/finance/factoring/batches/:batch_id/cutoff-review`

Targeted checks:
- Missed cutoff states are visible before submission.
- Expected funding date is calculated from the factor cutoff calendar.

### Task 52 - Add Dedicated Factoring Exception Queue

- Add exception queue for missing documents, duplicate risk, lien conflict, debtor limit, concentration risk, rejected invoice, sync failed, reserve mismatch, funding variance, chargeback, and cutoff missed.
- Include issue owner, severity, age, safe next action, and affected record link.
- Keep support-only details redacted.

Routes:
- Browser: `/factoring`
- API: `GET /api/finance/factoring/exceptions`
- API: `PATCH /api/finance/factoring/exceptions/:exception_id`

Targeted checks:
- Exceptions are actionable and route-backed.
- Exception queue does not expose raw diagnostics or restricted provider data.

### Task 53 - Add Manual Override Governance

- Allow override of eligibility, funding calculation, document requirement, duplicate block, concentration block, or cutoff block only with approval and audit.
- Require reason, approver, scope, expiration, risk acceptance, and audit evidence.
- Show override state in inspector, batch review, exports, and audit.

Routes:
- API: `POST /api/finance/factoring/overrides`
- API: `POST /api/finance/factoring/overrides/:override_id/approve`
- API: `POST /api/finance/factoring/overrides/:override_id/revoke`

Targeted checks:
- Overrides cannot bypass approval or tenant scope.
- Override audit is complete and redacted.

### Task 54 - Add Settlement And Reserve Closeout

- Close out funding only after debtor pays, reserve is released or offset, fees are settled, chargebacks are resolved, and reconciliation passes.
- Track settlement state, closeout actor, timestamp, blockers, and audit.
- Preserve reserve and fee ledger final balances.

Routes:
- API: `GET /api/finance/factoring/settlements`
- API: `POST /api/finance/factoring/invoices/:invoice_id/settle`
- API: `POST /api/finance/factoring/batches/:batch_id/closeout`

Targeted checks:
- Settlement cannot complete with unresolved reserves, fees, chargebacks, or reconciliation exceptions.
- Closeout is tenant-scoped and audit-backed.

### Task 55 - Add Chargeback Workflow

- Add chargeback open, investigate, approve, reject, recover, reserve-offset, write-off, and audit states.
- Link chargebacks to invoice, debtor, batch, factor, reserve ledger, fee ledger, and reconciliation.
- Preserve recourse/non-recourse policy behavior.

Routes:
- API: `GET /api/finance/factoring/chargebacks`
- API: `POST /api/finance/factoring/chargebacks`
- API: `PATCH /api/finance/factoring/chargebacks/:chargeback_id`
- API: `POST /api/finance/factoring/chargebacks/:chargeback_id/resolve`

Targeted checks:
- Chargeback workflow follows recourse policy and ledger rules.
- Chargeback decisions are permissioned and audited.

### Task 56 - Add Customer And Debtor Communication Log

- Track emails, notices, portal messages, calls, and templates sent to customers, debtors, and factors.
- Link communication evidence to notices, batches, rejections, disputes, chargebacks, reserve releases, and settlement.
- Keep communication content and recipients permissioned where required.

Routes:
- API: `GET /api/finance/factoring/communications`
- API: `POST /api/finance/factoring/communications`
- API: `GET /api/finance/factoring/invoices/:invoice_id/communications`

Targeted checks:
- Communication log is tenant-scoped, auditable, and redacted.
- Templates and evidence are preserved without exposing restricted recipients.
