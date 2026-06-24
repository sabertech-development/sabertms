# Financial Production Freeze

This file tracks the remaining enterprise Finance production-freeze work. Complete batches in order. Each batch is complete only when frontend, backend, middleware/permissions, route docs, evidence docs, and targeted checks for that batch are done together.

Rules:
- Remove each completed batch from this file only after implementation and targeted verification pass.
- Record every browser route and backend API route touched, added, changed, or confirmed in `apiroutes.md` in the same batch.
- Run only targeted checks for the batch. Do not run full builds, full test suites, `cargo check`, `cargo compile`, `npm build`, deploy, commit, or push unless explicitly approved.
- Do not add fake/demo financial rows.
- Preserve tenant boundaries, authenticated session requirements, route permissions, CSRF, idempotency, audit evidence, stable redacted errors, and restricted financial redaction.
- Follow the current enterprise UI/UX hierarchy: dark enterprise UI, compact summaries, route-backed tables, filters, right inspector, collapsed support details, no raw/debug copy, no overlap.

## Definition Of Done

Every Finance batch is done only when:

- The selected batch is implemented or explicitly documented as intentionally unsupported.
- All touched, added, changed, or confirmed browser/API routes are recorded in `apiroutes.md`.
- Evidence is recorded in the Finance freeze evidence artifact.
- Targeted checks for that batch pass or a blocker is documented with owner/remediation.
- No fake/demo financial rows are added.
- Tenant boundaries, permissions, CSRF, idempotency, audit, redaction, stable errors, and support-safe diagnostics are preserved.
- The completed batch is removed from `financial.md`.

## Do Not Build Yet

Do not implement undecided financial writes until the `Finance Write Surface Decision Matrix` marks the surface as `implement_now`.

For undecided, future, unsupported, policy-blocked, or provider-dependent writes:

- Keep browser actions disabled or support-safe.
- Return stable unavailable/unsupported errors from backend routes if a route exists.
- Do not create partial write behavior, fake data, hidden mutations, provider side effects, or cross-module sync side effects.
- Document the decision, route impact, owner, and future trigger in Finance freeze evidence and `apiroutes.md`.

## Route Documentation Rule

Every batch must update `apiroutes.md` with:

- Browser routes touched, added, changed, or confirmed.
- Backend API routes touched, added, changed, or confirmed.
- Mutation requirements: permission, CSRF, idempotency, stale-write guard, audit, and redaction.
- Export requirements: permission, row caps, generated timestamp, export id/audit reference, redaction, and empty-export behavior.
- No-route-impact statement when a batch changes only docs, scripts, source checks, or evidence.

## Evidence Artifact Naming

Use these artifacts unless a batch explicitly documents a different owner-approved path:

- Finance freeze evidence: `docs/finance-scope-freeze.md`
- Finance route/evidence checker: `scripts\finance-freeze-evidence-check.ps1`
- Finance database readiness checker: `scripts\finance-db-readiness-check.ps1`
- Finance observability checker: `scripts\finance-observability-freeze-check.ps1`
- Finance browser smoke evidence: `e2e/finance_visual_smoke.spec.ts`
- Finance authenticated lifecycle smoke: `e2e/finance_authenticated_lifecycle.spec.ts`

## Final Production Readiness Status Fields

Finance final evidence must record:

- `final_freeze_status`
- `owner_signoff_status`
- `database_readiness_status`
- `compile_runtime_status`
- `route_inventory_status`
- `write_surface_decision_status`
- `cross_module_reconciliation_status`
- `provider_boundary_status`
- `permission_redaction_status`
- `audit_evidence_status`
- `export_redaction_status`
- `observability_status`
- `accessibility_browser_status`
- `disaster_recovery_status`

## Finance UI/UX Standards

Finance routes must use a consistent enterprise workspace pattern across `/rates`, `/reporting`, `/accounting`, `/accounting/invoices/:invoice_id`, `/factoring`, `/carrier-payments`, `/ifta`, and `/fuel`.

Required layout:
- Shared finance module header with module status, data freshness, permission state, export readiness, release blockers, and safe next action.
- Compact summary strip with route-backed counts/totals and clear redaction states.
- Route-backed table with stable density, sticky headers where useful, controlled horizontal overflow, loading, empty, denied, degraded, and unavailable states.
- Saved views and filter chips for every finance table where filtering is supported.
- Right inspector for selected records with summary, lifecycle, blockers, audit, documents, related records, support-safe details, and scoped safe next actions.
- Collapsed support diagnostics by default.
- No raw API URLs, SQL labels, stack traces, debug copy, provider payloads, deploy/IBM text, or unrestricted financial values in visible UI.

Financial action patterns:
- Financial mutations must be selected-record scoped, never global or ambiguous.
- Destructive or high-risk actions require confirmation modals with reason, impact, selected record, permission state, and audit reference where required.
- Confirmation modals must be used for approve, reject, void, write-off, release payment, reverse payment, mark funded, funding reversal, close period, approve import, apply correction, and export sensitive data.
- Disabled actions must explain the safe blocker without exposing raw internals.

Redaction display patterns:
- Use consistent `Restricted` or module-specific redaction labels for hidden money, margin, carrier cost, bank data, tax IDs, payment notes, fuel-card/private data, support-only diagnostics, and provider identifiers.
- Do not show blank cells for restricted values unless the table explicitly labels the redaction state.
- Support-only fields remain collapsed and permissioned.

Error-state copy patterns:
- Permission denied, missing company scope, stale version, idempotency conflict, CSRF failure, rate limit, provider unavailable, database unavailable, export failure, audit failure, and unsupported write states must use stable operator-safe copy.
- Error copy must not include SQL, stack trace, database URL, token, cookie, account number, provider payload, or raw request/response body.

Export UI patterns:
- Export controls show row count, active filters, selected ids where relevant, row cap, redaction state, generated timestamp after completion, export id or audit reference, and readiness blockers.
- Empty exports must be clearly labeled as header-only or no matching records.
- Sensitive exports require permission and confirmation.

Responsive behavior:
- Desktop first viewport must show summary, table, and inspector without overlap.
- Laptop width must keep filters compact and tabs usable.
- Tablet width may stack inspector below the table but must keep actions scoped and visible.
- Narrow/mobile width must prevent text/control overlap, preserve horizontal table scroll, and keep support details collapsed.
- Long customer, carrier, invoice, settlement, fuel-card, and provider names must wrap or truncate professionally with accessible labels.

Accessibility:
- Keyboard navigation must reach filters, saved views, table rows, inspector actions, confirmations, exports, and support details.
- Focus states must be visible.
- Modals must trap focus and restore focus on close.
- Money, status, redaction, and action buttons require screen-reader labels.
- Status must not rely on color alone.
- Reduced-motion preferences must be respected.

Visual evidence:
- Capture or document targeted evidence for desktop, laptop, tablet, and narrow/mobile finance routes.
- Authenticated route-backed smoke is required before production freeze when runtime checks are approved.
- Static/no-compile evidence must clearly say what was and was not proven.

## Scope

Browser routes:
- `/rates`
- `/reporting`
- `/accounting`
- `/accounting/invoices/:invoice_id`
- `/factoring`
- `/carrier-payments`
- `/ifta`
- `/fuel`

Primary API route families:
- `GET /api/finance/rates`
- `POST /api/finance/rates`
- `GET /api/finance/reports`
- `GET /api/finance/accounting`
- `GET /api/finance/factoring`
- `GET /api/finance/carrier-payments`
- `GET /api/finance/ifta`
- `GET /api/finance/fuel`

Related route families must be documented when touched or confirmed:
- finance shell and shared finance summary routes
- rates lookup, rates lifecycle, quote/load selection, and rate export routes
- reporting saved views, report export, metric dictionary, and dashboard/report handoff routes
- invoice detail and invoice lifecycle routes
- accounting export routes
- accounting support or diagnostics routes
- customer invoice dispute routes
- factoring eligibility, funding, reserve, fee, exception, and export routes
- carrier payment, settlement, deduction, advance, dispute, approval, and export routes
- fuel purchase, fuel card, unit/driver linkage, MPG, duplicate fuel, IFTA handoff, and export routes
- IFTA routes when financial reporting or fuel evidence references IFTA
- task/accounting handoff routes
- document, load, customer, carrier, asset, reporting, rates, factoring, carrier-payment, fuel, and IFTA routes when referenced by financial evidence

## Finance Module Map

| Module | Browser Route | Primary API Family | Owns Writes | Reads From |
| --- | --- | --- | --- | --- |
| Rates | `/rates` | `/api/finance/rates` | rate masters, versions, approvals, imports, saved views | loads, customers, carriers, lanes, equipment |
| Reporting | `/reporting` | `/api/finance/reports` | report runs, saved views, schedules, annotations when supported | all finance modules, dashboard, operations |
| Accounting / AR | `/accounting`, `/accounting/invoices/:invoice_id` | `/api/finance/accounting` | customer invoices, payments, disputes, adjustments, credits, write-offs | loads, rates, customers, documents, tasks |
| Carrier Payments / AP | `/carrier-payments` | `/api/finance/carrier-payments` | payables, settlements, payment runs, holds, disputes, deductions, advances | loads, carriers, documents, rates, accounting |
| Factoring | `/factoring` | `/api/finance/factoring` | submissions, funding status, reserves, fees, exceptions | invoices, customers, documents, accounting |
| Fuel | `/fuel` | `/api/finance/fuel` | fuel purchases, imports, card links, duplicate review, corrections | assets, drivers, loads, IFTA |
| IFTA | `/ifta` | `/api/finance/ifta` | IFTA periods, recalculation, closeout, filing/export evidence | fuel, loads, assets, drivers, documents |
| Cross-Module Reconciliation | finance support surfaces | documented route family only | handoff decisions, reconciliation blockers, correction logs when supported | all finance modules |

## Finance Status Model

Use these status values in finance evidence docs and release summaries:

- `not_started`: work is identified but no route/evidence pass has started.
- `in_progress`: implementation or evidence is underway.
- `blocked`: progress requires owner decision, approved database target, provider access, policy decision, or explicitly approved compile/runtime check.
- `evidence_complete`: targeted evidence passed under the current constraints, but owner signoff is still pending.
- `owner_signed_off`: required business/security/database owner has approved the evidence.
- `production_ready`: all required evidence, route docs, DB readiness, allowed runtime checks, and owner signoffs are complete.

## Financial Data Ownership

- Rates own rate masters, rate versions, rate approval state, accessorial/fuel surcharge definitions when stored as rate components, rate imports, and rate saved views.
- Reporting reads financial data and owns report runs, saved views, schedules, subscriptions, annotations, and export evidence only when explicitly supported.
- Accounting owns customer invoices, invoice lifecycle state, receivables, payments, disputes, adjustments, credits, write-offs, invoice exports, and customer-facing financial audit evidence.
- Carrier Payments owns carrier payables, settlement statements, deductions, advances, payment runs, payment holds, carrier payment disputes, releases, and carrier-private financial audit evidence.
- Factoring owns factoring submissions, eligibility state, funding state, reserves, fees, recourse/non-recourse state, buybacks, funding exceptions, and factor-facing evidence.
- Fuel owns fuel purchases, fuel imports, fuel-card references, fuel receipt metadata, unit/driver/load linkage, duplicate fuel review, fuel corrections, and IFTA handoff state.
- IFTA owns tax periods, jurisdiction summaries, tax due, closeout, recalculation, filing/export evidence, and restricted IFTA redaction.
- Cross-module reconciliation owns blocker evidence and correction logs only when an explicit route owns the write. It must not silently mutate source financial records.

## Period Close And Locking

- Accounting periods must define whether invoices, payments, disputes, adjustments, credits, write-offs, and exports are mutable after close.
- IFTA periods must remain immutable after close except through explicitly approved correction or adjustment workflows.
- Carrier payment batches must define locking after approval, release, and paid state.
- Factoring submissions must define locking after sent, funded, bought back, closed, or reconciled states.
- Fuel transactions assigned to closed IFTA periods must be correction-controlled.
- Rates used by closed invoices, paid settlements, or issued quotes must preserve historical snapshots and must not silently rewrite downstream records.
- Reopen paths are unsupported unless a route-owned policy explicitly allows them with reason, approval, audit evidence, expected version, and redaction.

## Approval And Separation Of Duties

- Rate creator cannot approve the same rate unless policy explicitly allows self-approval and records the exception.
- Invoice creator cannot approve write-off, void, credit memo, or material adjustment without approval permission and audit reason.
- Carrier payment run creator cannot be the sole approver/releaser when separation of duties is required by owner policy.
- Factoring submission creator cannot mark funded or approve buyback/recourse actions without approval permission.
- Fuel import operator cannot approve duplicate resolution or closed-period reassignment without required permission.
- Reporting saved-view owner cannot grant broader financial visibility than the underlying data permissions allow.
- All approval exceptions must record actor, company, subject, reason, permission, route, timestamp, and correlation id where available.

## External Provider Boundaries

Document each provider boundary before enabling production writes:

- Payment processor or ACH provider: payment initiation, payment confirmation, reversal, returned payment, settlement status, provider identifiers, and provider error redaction.
- Factoring provider: submission, funding decision, reserve, fee, buyback, recourse, exception, document exchange, provider identifiers, and provider payload redaction.
- Bank or treasury export: batch file generation, approval, release, confirmation, reconciliation, and restricted bank data redaction.
- Fuel card provider: card transaction import, duplicate handling, receipt metadata, provider identifiers, and card/private data redaction.
- Accounting system export: invoice/payable export, chart/account mapping, export id, retry/replay, correction path, and downstream-system error redaction.
- Tax or IFTA filing provider: filing package generation, submission if supported, filing status, correction path, and restricted tax data redaction.
- Any provider write must fail closed when credentials, target environment, route permission, company scope, idempotency, audit, or redaction policy is missing.

## Retention And Legal Hold

- Invoices, payments, credits, adjustments, disputes, write-offs, exports, and audit logs require finance retention policy and legal-hold behavior.
- Carrier settlements, deductions, advances, payment runs, releases, remittance evidence, and carrier disputes require retention policy and legal-hold behavior.
- Factoring submissions, funding decisions, reserves, fees, buybacks, exceptions, provider evidence, and funding exports require retention policy and legal-hold behavior.
- Fuel purchases, fuel-card references, receipts, imports, duplicate-review evidence, IFTA handoff evidence, and correction logs require retention policy and legal-hold behavior.
- IFTA periods, closeout evidence, jurisdiction summaries, filing packages, exports, and correction evidence require retention policy and legal-hold behavior.
- Report exports, saved views, schedules, subscriptions, and annotations require retention policy when they contain financial evidence or owner decisions.
- Legal hold must block destructive delete, unsafe purge, evidence deletion, provider-evidence overwrite, and unsupported redaction.

## Correction And Recovery Workflows

- Bad invoice: use adjustment, credit memo, void, write-off, or correction log according to invoice state and close policy.
- Wrong payment: use payment reversal, correction, returned-payment handling, or reconciliation blocker according to payment state and provider boundary.
- Duplicate fuel: use duplicate review, merge, void, or closed-period correction path according to IFTA assignment state.
- Wrong carrier settlement: use settlement adjustment, deduction correction, payment hold, payment reversal, or correction log according to approval/release state.
- Bad rate approval: use expire, supersede, archive, legal hold, rollback/correction log, or downstream snapshot correction according to usage state.
- Factoring funding mistake: use funding exception, buyback, recourse action, reserve/fee correction, reversal, or provider correction path according to funding state.
- Bad report total: use report annotation, metric dictionary correction, source-data correction handoff, or blocked-release evidence. Reporting must not mutate source records unless an explicit route owns the correction.
- Cross-module drift: use reconciliation blocker, source-owner correction, expected-version guard, audit reference, and owner signoff before clearing the blocker.

## Finance Write Surface Decision Matrix

Use this matrix before implementing any missing write surface. Every row must be decided as `implement_now`, `intentionally_unsupported`, `future_release`, `blocked_by_policy_owner`, or `requires_external_provider`.

| Area | Write Surface | Decision | Required Evidence |
| --- | --- | --- | --- |
| Accounting | mark invoice paid / record payment | undecided | payment route, permission, CSRF, idempotency, audit, reconciliation, redaction |
| Accounting | partial payment | undecided | amount validation, remaining balance, audit, reconciliation |
| Accounting | payment reversal | undecided | reversal policy, provider boundary, audit, immutable original evidence |
| Accounting | credit memo | undecided | reason, approval, amount/currency validation, audit |
| Accounting | adjustment | undecided | before/after state, reason, approval, audit |
| Accounting | write-off | undecided | approval, close policy, audit, reporting impact |
| Accounting | dispute create/update/resolve | undecided | dispute lifecycle, owner, evidence, audit |
| Accounting | rebill | undecided | source invoice link, reason, approval, audit |
| Accounting | approve invoice | undecided | separation of duties, approval audit |
| Accounting | reopen invoice | undecided | policy decision, close-state guard, audit |
| Rates | submit for approval | undecided | lifecycle state, actor, audit |
| Rates | approve/reject | undecided | separation of duties, reason, audit |
| Rates | expire/supersede/archive/restore | undecided | version history, downstream snapshot safety |
| Rates | legal hold | undecided | hold owner, blocked actions, audit |
| Rates | spot rate request/approval | undecided | permission, approval, snapshot, audit |
| Rates | rollback/correction | undecided | correction policy, downstream impact, audit |
| Reporting | saved report view writes | undecided | owner, visibility, permission, audit |
| Reporting | schedule or subscription writes | undecided | recipient redaction, owner, audit |
| Reporting | export review/approval | undecided | sensitive export policy, audit |
| Reporting | report annotation/correction | undecided | annotation owner, source correction path |
| Reporting | metric dictionary admin update | undecided | admin permission, versioning, audit |
| Factoring | approve/reject submission | undecided | approval policy, reason, audit |
| Factoring | mark funded | undecided | provider/funding evidence, audit |
| Factoring | reserve/fee record | undecided | amount/currency validation, redaction, audit |
| Factoring | buyback/recourse action | undecided | policy, reason, provider boundary, audit |
| Factoring | exception create/resolve | undecided | owner, blocker, resolution, audit |
| Factoring | funding reversal/correction | undecided | provider boundary, immutable original evidence |
| Carrier Payments | create/update payable | undecided | amount/currency validation, source evidence |
| Carrier Payments | hold/release hold | undecided | reason, permission, audit |
| Carrier Payments | dispute create/resolve | undecided | dispute lifecycle, owner, evidence |
| Carrier Payments | deduction/advance create/approve | undecided | approval, amount validation, audit |
| Carrier Payments | mark paid/payment confirmation | undecided | provider/bank boundary, reconciliation, audit |
| Carrier Payments | payment reversal | undecided | reversal policy, provider boundary, audit |
| Carrier Payments | settlement approval | undecided | separation of duties, statement evidence |
| Fuel | manual fuel purchase create | undecided | receipt evidence, unit/driver scope, audit |
| Fuel | fuel correction | undecided | before/after state, reason, IFTA impact |
| Fuel | duplicate review/merge | undecided | duplicate evidence, merge policy, audit |
| Fuel | fuel card assignment/update | undecided | card/private redaction, permission, audit |
| Fuel | receipt/document attach | undecided | document route, malware/scan state if applicable |
| Fuel | IFTA period assignment/reassignment | undecided | period state, close guard, audit |
| Fuel | void fuel transaction | undecided | policy, IFTA impact, immutable evidence |
| Fuel | approve imported batch | undecided | validation results, duplicate blockers, audit |
| Cross-Module | load to invoice handoff | undecided | source load, rate snapshot, customer scope |
| Cross-Module | rate snapshot to invoice handoff | undecided | immutable snapshot, version, audit |
| Cross-Module | tracking/accessorial to accounting handoff | undecided | evidence package, approval, redaction |
| Cross-Module | fuel to IFTA handoff approval | undecided | period state, fuel evidence, audit |
| Cross-Module | factoring to accounting status sync | undecided | source submission, provider state, audit |
| Cross-Module | carrier settlement to payment handoff | undecided | settlement statement, approval, audit |
| Cross-Module | accounting task create/complete | undecided | task route, blocker state, audit |
| Cross-Module | financial correction log | undecided | correction reason, owner, affected routes |

## Enterprise Financial Controls

These controls must be implemented or explicitly marked unsupported before Finance can be called enterprise production-ready.

### General Ledger And Chart Of Accounts

- Define chart-of-accounts mapping for revenue, accessorial revenue, fuel surcharge revenue, carrier payable expense, fuel expense, factoring fees, reserves, tax liabilities, write-offs, credits, adjustments, and bank clearing accounts.
- Each finance write that affects accounting value must declare whether it creates a ledger-ready event, export-only event, or no ledger event.
- Ledger export must preserve source route, source record, company scope, period, currency, amount, debit/credit direction, redaction state, audit reference, and correction lineage.
- Reporting must not invent ledger mappings; missing mappings are production blockers or explicit unsupported states.

### Bank Reconciliation And Cash Application

- Define cash application for invoice payment, partial payment, overpayment, unapplied cash, returned payment, payment reversal, deposit batch, ACH/check/wire reference, bank fee, and bank reconciliation status.
- Bank references, account details, remittance data, and processor payloads are restricted financial data.
- Reconciliation must prove invoice/payment/bank state does not drift and must expose blockers without mutating source records silently.

### Tax Beyond IFTA

- Define whether Finance supports sales tax, accessorial taxability, exemption handling, fuel tax outside IFTA, jurisdiction rules, tax rounding, and tax export.
- Unsupported tax behavior must fail closed with clear route-safe copy.
- Tax-sensitive exports and reports must preserve jurisdiction, basis amount, rate, tax amount, exemption reason, source document, audit reference, and redaction state when supported.

### Customer Credit And Collections

- Define customer credit limit, credit hold, aging-based hold, manual hold, release override, promised payment, reminder/dunning, escalation, collections handoff, and dispute-to-collections flow.
- Credit decisions must be permissioned, audited, and redacted where customer financial terms are restricted.
- Load creation, invoice issuance, factoring, and reporting must respect credit/collections blockers when the route contract declares that dependency.

### Vendor And Carrier Tax Compliance

- Define W-9/1099 readiness, tax ID redaction, settlement reporting, carrier remittance readiness, withholding where applicable, and tax-document evidence.
- Carrier tax identifiers, banking references, remittance addresses, and private settlement notes are restricted.
- Carrier payment release must expose blockers for missing required tax/remittance readiness where supported.

### Multi-Currency And Rounding

- Define supported currencies, currency mismatch blockers, FX rate source, FX effective date, rounding policy, decimal precision, tax rounding, payment rounding, and reporting presentation currency.
- Currency conversions must preserve source amount, source currency, converted amount, converted currency, FX rate, FX date, rounding delta, and audit reference.
- Unsupported multi-currency routes must fail closed rather than silently converting.

### Ledger Export And Accounting-System Sync

- Define supported export/sync destinations such as CSV, QuickBooks, NetSuite, accounting-system import file, treasury/bank file, or no external sync.
- Every export/sync write must include destination, environment, idempotency key, replay behavior, retry behavior, exported rows, redaction state, audit reference, and stable provider-error redaction.
- Sync must fail closed when credentials, destination, company mapping, chart mapping, period state, idempotency, audit, or redaction policy is missing.

### Financial Document Controls

- Define route ownership for invoice PDFs, remittance advice, settlement statements, credit memos, factoring packets, fuel receipts, tax packages, export files, and audit evidence packages.
- Generated documents must include generated timestamp, actor, company, source route, source record, redaction state, and audit reference.
- Document storage routes must not expose signed URLs, storage keys, malware-provider payloads, or private financial values to unauthorized users.

### Month-End Close

- Define month-end close order across Rates snapshots, Accounting/AR, Carrier Payments/AP, Fuel, IFTA, Factoring, Reporting, exports, and ledger sync.
- Close blockers must include unreconciled payments, unresolved disputes, unapproved credits/write-offs, unreleased carrier payment runs, unfunded factoring exceptions, duplicate fuel, unclosed IFTA periods, missing chart mappings, and failed exports/syncs where applicable.
- Closed periods require immutable state and correction-only paths with approval, reason, audit, and owner signoff.

### SOX-Style Audit Controls

- Define whether SOX-style controls are required. If required, enforce segregation of duties, approval evidence, immutable audit logs, change reason, before/after snapshots, privileged-action review, export review, and owner signoff.
- If not required for the current release, document the decision and the owner.
- Audit logs must not leak restricted financial data when viewed by non-restricted roles.

### Performance Budgets

- Define row caps, pagination limits, export limits, report timeouts, slow-query thresholds, dashboard latency targets, saved-view limits, and provider timeout thresholds for finance routes.
- Slow routes, oversized exports, missing indexes, and report timeouts must be production blockers or explicitly accepted risks.

### Accessibility And Browser Evidence

- Each finance browser route must have targeted evidence for keyboard navigation, focus states, labels, readable contrast, table semantics, modal/confirmation behavior, responsive layout, and no overlap.
- Browser evidence must cover `/rates`, `/reporting`, `/accounting`, `/accounting/invoices/:invoice_id`, `/factoring`, `/carrier-payments`, `/ifta`, and `/fuel`.

### Disaster Recovery And Rollback

- Define recovery paths for bad rate import, bad invoice import/create, bad payment run, bad factoring submission, bad fuel import, bad IFTA closeout, bad report metric, bad ledger export, and bad provider sync.
- Recovery must preserve source evidence, avoid destructive cleanup without owner approval, document affected routes, and record audit/correction evidence.

### Finance Owner Matrix

- Define required owners for finance/accounting, AR, AP, treasury, tax/compliance, security, database, operations, reporting, and provider integrations.
- Final production freeze requires owner signoff for each area that owns release-blocking evidence or accepted risk.

## Enterprise Operating Controls

### Entitlements And Plan Gates

- Define which finance modules are available per tenant, plan, role, or feature entitlement.
- Unauthorized or unavailable modules must show route-safe unavailable states and must not leak financial summaries, counts, route internals, upgrade prompts, provider data, SQL, stack traces, or restricted values.
- Backend route permissions remain the source of truth even when a browser module is hidden or disabled.
- Entitlement changes must be audited when they affect financial visibility or write access.

### Environment Readiness

- Define dev, staging, preview, sandbox, and production behavior for every finance provider boundary.
- Provider writes must fail closed when the configured target is missing, local, preview, staging, ambiguous, or not explicitly approved for the current environment.
- Evidence must record provider environment, route family, redaction state, and owner approval without exposing credentials, database URLs, tokens, secrets, account numbers, or provider payloads.

### Data Import Governance

- Define import templates, required columns, optional columns, row caps, dry-run validation, duplicate handling, skipped-row evidence, approval workflow, rollback plan, and import audit.
- Imports must never create fake/demo financial rows.
- Import apply routes must require permission, CSRF, idempotency, company scope, validation evidence, stable errors, and audit.
- Import rollback must preserve original import evidence and use correction paths rather than destructive cleanup unless explicitly approved.

### Data Quality Dashboard

- Define support-safe data quality signals for missing customer, missing carrier, missing load, missing document, missing chart mapping, bad currency, invalid amount sign, invalid date, duplicate invoice, duplicate payable, duplicate fuel, orphan payment, orphan adjustment, stale rate, unreconciled record, and cross-company blocker.
- Data quality views must be route-backed, permissioned, redacted, and linked to safe correction paths.
- Data quality dashboards are read/support surfaces unless an explicit correction route owns a write.

### Notification Workflows

- Define notification events for invoice sent, invoice overdue, payment received, payment failed, payment reversed, dispute opened, dispute resolved, credit issued, write-off approved, payment run approved, payment released, factoring submitted, factoring funded, factoring exception, fuel import failed, IFTA closeout blocked, report export failed, and ledger sync failed.
- Notifications must respect recipient permissions, customer/vendor visibility, quiet hours if configured, template approval, redaction, delivery audit, retry behavior, and suppression rules.
- Notification failures must not mutate financial source records.

### Customer And Vendor Portal Exposure

- Define which invoice, payment, settlement, remittance, dispute, document, factoring, fuel, tax, and status fields may be exposed externally.
- Customer-visible and vendor-visible payloads must have separate redaction profiles from internal operator views.
- External portal routes must not expose margin, carrier-private costs, bank data, tax IDs, internal notes, provider payloads, support diagnostics, audit internals, or cross-company records.

### API Versioning And Backwards Compatibility

- Define finance contract versions for Rates, Reporting, Accounting, Factoring, Carrier Payments, Fuel, IFTA, and cross-module reconciliation.
- Existing response fields should be additive-only unless a new contract version is introduced.
- Deprecated fields, compatibility aliases, error codes, pagination behavior, idempotency behavior, and export formats must be documented before release.
- Breaking changes require route docs, migration notes, owner approval, and targeted compatibility checks.

### Privacy, PII, And PCI-Adjacent Policy

- Define handling for bank data, tax IDs, card references, remittance data, customer contacts, carrier contacts, funding details, provider references, account numbers, and payment notes.
- Finance must not store or display full payment card data unless a separately approved PCI-compliant provider boundary exists.
- Redaction policy must apply to UI, API responses, logs, audit evidence, exports, notifications, support diagnostics, screenshots, and test artifacts.
- Retention and purge behavior must respect legal hold and regulatory retention.

### Support And Admin Diagnostics

- Define permissioned support/admin diagnostics for correlation ids, route family, provider id, sync id, export id, import batch id, retry history, last failure class, redaction state, and safe next action.
- Diagnostics must redact provider payloads, SQL, stack traces, credentials, tokens, cookies, database URLs, account numbers, bank references, tax IDs, card references, and restricted financial values.
- Diagnostic views must be audited and rate-limited where appropriate.

## Release Sequencing

Use this sequence when completing Finance batches. Do not build later cross-module or provider-write behavior before its source module is route-backed, permissioned, and documented.

1. Foundation:
   - Finance route inventory, evidence shell, shell navigation, module status, permissions, redaction, stable errors, audit, and route docs.
2. Source modules:
   - Rates, Accounting, Carrier Payments, Fuel, and Factoring lifecycle/write surfaces.
3. Read and analysis modules:
   - Reporting, saved views, metric dictionary, exports, and report redaction.
4. Cross-module integrity:
   - Load-to-invoice, rate-to-invoice, carrier settlement-to-payment, fuel-to-IFTA, factoring-to-accounting, task/document evidence, drift blockers, and correction logs.
5. Enterprise operating controls:
   - Entitlements, environment readiness, import governance, data quality dashboard, notifications, portal exposure, API versioning, privacy policy, and diagnostics.
6. Data readiness:
   - Module-specific and finance-wide SELECT-only DB readiness, backfill evidence, role grants, redaction safety, and blocker remediation.
7. Enterprise financial controls:
   - GL/chart mapping, ledger export, accounting-system sync, bank reconciliation, tax, credit/collections, carrier tax compliance, multi-currency, financial documents, retention, legal hold, month-end close, SOX decision, performance budgets, accessibility, and disaster recovery.
8. Final freeze:
   - Observability/runbooks, targeted checks, approved runtime checks if allowed, route docs, evidence docs, owner signoffs, and production-ready status.

## Production Freeze Batches

### Accounting Batch 1 - Route Inventory, Scope Contract, And Freeze Evidence Shell

Goal: establish the Accounting production-freeze source of truth before changing behavior.

Frontend:
- Confirm `/accounting` and `/accounting/invoices/:invoice_id` are registered, reachable, and use the enterprise shell hierarchy.
- Identify all route-backed UI surfaces, local-only controls, disabled controls, raw links, and placeholder states.
- Confirm no fake/demo invoice rows are presented as business data.

Backend:
- Inventory implemented Accounting API routes, route handlers, domain helpers, migrations, tests, and docs.
- Identify which invoice lifecycle actions are implemented, stubbed, missing, or only documented.
- Confirm current list/detail contracts for customer receivables, invoice status, due date, payment state, dispute state, adjustment state, and audit metadata.

Middleware/Permissions:
- Inventory current permissions and gaps for read, write, approve, export, restricted financial data, and support diagnostics.
- Confirm authenticated session and company scope are required for every accounting route.

Docs:
- Create or update the Accounting freeze evidence document with sections for route inventory, API contract matrix, permission matrix, redaction matrix, audit matrix, negative-path matrix, export matrix, database readiness, observability, and owner signoff.
- Update `apiroutes.md` with all confirmed Accounting browser and API routes.

Targeted checks:
- Run targeted source/doc searches for Accounting route inventory.
- Run `git diff --check -- financial.md apiroutes.md docs`.

Completion criteria:
- Accounting route inventory is documented.
- Freeze evidence document exists and names known blockers honestly.
- `apiroutes.md` records all confirmed Accounting routes.
- This batch is removed from `financial.md`.

### Accounting Batch 2 - Enterprise Accounting Workspace UI/UX Cleanup

Goal: make `/accounting` production-grade visually and operationally without relying on fake rows.

Frontend:
- Build or clean the first-viewport Accounting workspace as a compact enterprise surface.
- Add compact summary metrics for receivables, overdue, disputes, pending approval, paid, adjustments, and export readiness.
- Use a route-backed table with filters for status, customer, invoice number, date range, due date, amount range, dispute state, payment state, and search text.
- Add a right inspector for the selected invoice with lifecycle state, blockers, audit summary, documents, disputes, payments, adjustments, and safe next actions.
- Keep support details collapsed and support-safe.
- Remove raw route/debug copy, overlapping controls, oversized marketing layouts, and fake/demo business rows.

Backend:
- Confirm the UI reads only route-backed Accounting data.
- If the list contract lacks required fields for the cleaned UI, add only the minimal additive fields needed for production-safe display.

Middleware/Permissions:
- Ensure restricted financial fields render as redacted unless the session has the required permission.
- Ensure denied actions are disabled or return stable redacted errors, not raw backend details.

Docs:
- Update Accounting freeze evidence with UI/UX cleanup proof.
- Update `apiroutes.md` with `/accounting` route impact and any confirmed API reads.

Targeted checks:
- Run targeted frontend source checks for `/accounting` route-backed table, filters, inspector, collapsed support details, and no raw/debug copy.
- Run targeted formatting/whitespace checks only on touched Accounting files and docs.

Completion criteria:
- `/accounting` follows the enterprise hierarchy and has no obvious first-viewport UI blockers.
- UI route impact is documented in `apiroutes.md`.
- This batch is removed from `financial.md`.

### Accounting Batch 3 - Invoice Detail And Lifecycle Contracts

Goal: make invoice detail and lifecycle behavior explicit, route-backed, permissioned, and auditable.

Frontend:
- Confirm `/accounting/invoices/:invoice_id` loads a real selected invoice, not guessed or placeholder state.
- Surface invoice lifecycle state: draft, issued, sent, partially paid, paid, overdue, disputed, adjusted, voided, written off, and closed where supported.
- Keep lifecycle actions selected-invoice scoped with confirmations for financial mutations.
- Show blockers and safe next actions for unavailable or denied lifecycle actions.

Backend:
- Confirm or implement minimal invoice detail and lifecycle contracts needed for production readiness.
- Lifecycle actions must cover only supported states and reject invalid transitions with stable errors.
- Prevent accidental writes from loads, rates, reports, or lookups unless an explicit Accounting route owns the write.
- Ensure closed, paid, voided, and written-off invoices cannot be mutated outside approved adjustment paths.

Middleware/Permissions:
- Mutations require CSRF and idempotency.
- Writes require accounting write or approve permissions as appropriate.
- Stale writes require expected version or equivalent conflict protection.
- Every lifecycle mutation writes audit evidence.

Docs:
- Update Accounting freeze evidence with lifecycle matrix, supported transitions, invalid transitions, audit events, and stable errors.
- Update `apiroutes.md` with every invoice detail and lifecycle route touched or confirmed.

Targeted checks:
- Run focused lifecycle contract tests or source checks for state transitions, CSRF, idempotency, stale conflicts, audit writes, and stable errors.
- Run `git diff --check` on touched Accounting lifecycle files and docs.

Completion criteria:
- Invoice detail and supported lifecycle actions are route-backed, permissioned, audited, and documented.
- This batch is removed from `financial.md`.

### Accounting Batch 4 - Customer Disputes, Adjustments, Credits, And Rebill Controls

Goal: make dispute and adjustment workflows production-safe.

Frontend:
- Surface dispute status, reason, owner, amount under dispute, evidence links, resolution path, and next safe action.
- Add adjustment and credit memo affordances only where supported and permissioned.
- Keep rebill or correction workflows explicit and selected-invoice scoped.

Backend:
- Confirm or implement dispute create/update/resolve routes only as needed.
- Confirm or implement adjustment, credit memo, write-off, and rebill contracts only as needed.
- Require reason, audit reference, amount validation, currency validation, customer scope, and immutable prior evidence.
- Block destructive correction paths unless explicitly supported by policy.

Middleware/Permissions:
- Disputes, credits, write-offs, and rebills require accounting write or approval permissions.
- Sensitive notes, customer financial terms, margin, carrier costs, bank references, and tax identifiers remain redacted unless permissioned.
- Audit evidence must include actor, company, invoice, action, reason, before/after state, amount, currency, and correlation id where available.

Docs:
- Update Accounting freeze evidence with dispute/adjustment matrix and negative paths.
- Update `apiroutes.md` with all touched or confirmed dispute, adjustment, credit, and rebill routes.

Targeted checks:
- Run focused checks for dispute/adjustment validation, permission denial, redaction, idempotency, and audit evidence.
- Run `git diff --check` on touched files.

Completion criteria:
- Disputes and financial corrections are safe, auditable, permissioned, and documented.
- This batch is removed from `financial.md`.

### Accounting Batch 5 - Receivables, Payments, Aging, And Reconciliation Readiness

Goal: prove Accounting can safely represent receivables, payment state, aging, and reconciliation blockers.

Frontend:
- Add or confirm filters and summaries for unpaid, partially paid, paid, overdue, aging buckets, disputed, adjusted, and unreconciled invoices.
- Inspector must show payment summary, reconciliation state, blockers, and evidence links without exposing restricted values to unauthorized users.

Backend:
- Confirm receivables totals, payment totals, aging buckets, due dates, and reconciliation state come from company-scoped data.
- Validate amount signs, currency, due date logic, partial payment logic, duplicate payment prevention, and overpayment handling.
- Ensure payment records and invoice state changes do not drift.

Middleware/Permissions:
- Payment notes, bank references, settlement identifiers, tax identifiers, and restricted financial values are permission-gated.
- Audit failed reconciliation, duplicate payment attempts, and payment-state changes.

Docs:
- Update Accounting freeze evidence with receivables, payment, aging, and reconciliation matrices.
- Update `apiroutes.md` with all touched or confirmed payment/reconciliation routes.

Targeted checks:
- Run focused checks for amount math, aging buckets, duplicate payment prevention, reconciliation blockers, redaction, and audit evidence.
- Run `git diff --check` on touched files.

Completion criteria:
- Receivables, payments, aging, and reconciliation are route-backed, scoped, and documented.
- This batch is removed from `financial.md`.

### Accounting Batch 6 - Export, Filing Evidence, And Financial Redaction Safety

Goal: make Accounting exports safe for production use.

Frontend:
- Add or confirm export controls for invoices, aging, disputes, payments, adjustments, and selected-invoice evidence where supported.
- Show export readiness, active filters, row caps, redaction state, and safe empty-export behavior.

Backend:
- Confirm or implement export routes only as needed.
- Exports must include generated timestamp, actor, company, filters, row count, export id or audit reference, and redaction state.
- Empty exports return safe header-only output and audit evidence.
- Export failures return stable redacted errors.

Middleware/Permissions:
- Exports require accounting export permission.
- Restricted exports redact margin, carrier cost, bank references, payment notes, tax identifiers, settlement values, and sensitive customer terms unless explicitly permitted.
- Export requests are rate-limited and audited.

Docs:
- Update Accounting freeze evidence with export matrix and redaction matrix.
- Update `apiroutes.md` with all touched or confirmed export routes.

Targeted checks:
- Run focused export checks for permission denial, empty export, restricted redaction, audit write, and stable failure states.
- Run `git diff --check` on touched files.

Completion criteria:
- Accounting exports are permissioned, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Accounting Batch 7 - Middleware, Permissions, Audit, Rate Limits, And Stable Errors

Goal: centralize and prove Accounting route protections.

Frontend:
- Ensure denied actions present safe disabled states or stable operator-safe error copy.
- Keep support details collapsed and support-safe.

Backend:
- Add or confirm route guards for Accounting read, write, approve, export, restricted, and support paths.
- Confirm all mutations require CSRF and idempotency.
- Confirm rate limits for exports, support diagnostics, and financial mutations.
- Confirm stable errors for authentication, company scope, permission denial, CSRF failure, idempotency conflict, stale version, invalid transition, validation failure, database unavailable, audit failure, and export failure.

Middleware/Permissions:
- Required permissions:
  - `finance.accounting.read`
  - `finance.accounting.write`
  - `finance.accounting.approve`
  - `finance.accounting.export`
  - `finance.accounting.restricted`
  - `finance.accounting.support`
- Preserve tenant isolation and restricted financial redaction across list, detail, mutations, exports, support diagnostics, and audit evidence.

Docs:
- Update Accounting freeze evidence with permission matrix, audit matrix, rate-limit matrix, and stable-error matrix.
- Update `apiroutes.md` with guard and middleware route impact.

Targeted checks:
- Run focused source/tests for route guard coverage, CSRF, idempotency, rate limits, redaction, audit evidence, and stable errors.
- Run `git diff --check` on touched files.

Completion criteria:
- Accounting route protections are explicit, tested or source-checked, and documented.
- This batch is removed from `financial.md`.

### Accounting Batch 8 - Database Readiness, Backfill, And Data Integrity Evidence

Goal: prove Accounting data is production-ready without mutating data or creating fake rows.

Frontend:
- No frontend changes unless readiness blockers require support-safe display updates.

Backend:
- Add a non-destructive, SELECT-only readiness script if one does not exist.
- Check migration/table presence for Accounting invoice, payment, dispute, adjustment, export/audit, idempotency, and permission data.
- Check duplicate invoice numbers per company, invalid date windows, missing customer/load links, orphan payments, orphan adjustments, invalid amount signs, bad currency values, dispute integrity, paid/closed invoice immutability, role grants, tenant company scope, and restricted-field redaction safety.

Middleware/Permissions:
- Confirm readiness evidence does not expose database URLs, credentials, tokens, raw SQL errors, restricted financial values, or cross-company data.

Docs:
- Update Accounting freeze evidence with database readiness results, blocker owner, remediation, and rerun command.
- Update `apiroutes.md` with no-route-impact statement if no route changed.

Targeted checks:
- Run only the Accounting database readiness script against an approved target when available.
- If no `DATABASE_URL` is available, record blocked evidence honestly.
- Run `git diff --check` on touched scripts/docs.

Completion criteria:
- Database readiness is passed or blocked with explicit owner/remediation.
- No fake/demo rows or destructive writes are added.
- This batch is removed from `financial.md`.

### Accounting Batch 9 - Observability Decision And Support-Safe Diagnostics

Goal: decide whether contract metadata is enough for freeze or real Accounting observability plumbing is required.

Frontend:
- If a dashboard or support surface is added, keep it collapsed, support-safe, and route-backed.
- Otherwise document that no frontend route was added.

Backend:
- If real metrics are required, add targeted counters/timers for list/detail health, slow queries, failed exports, failed lifecycle mutations, permission denials, redaction decisions, stale-version conflicts, idempotency conflicts, audit write failures, dispute spikes, overdue aging drift, and reconciliation failures.
- If real metrics are not required for freeze, document the decision in the Accounting freeze evidence.

Middleware/Permissions:
- Any observability endpoint or diagnostic surface must be permissioned and redacted.
- Preserve stable errors and no raw internals.

Docs:
- Update Accounting freeze evidence with the observability decision or implementation evidence.
- Update `apiroutes.md` with any new observability route or no-route-impact statement.

Targeted checks:
- Run only observability-specific source/script checks.
- Run `git diff --check` on touched files.

Completion criteria:
- Observability is implemented or explicitly deemed unnecessary for freeze by the owner.
- Route impact is documented.
- This batch is removed from `financial.md`.

### Accounting Batch 10 - Final Freeze Evidence, Approved Checks, And Owner Signoff

Goal: close Accounting production confidence with documented evidence and owner approval.

Frontend:
- Confirm final `/accounting` and `/accounting/invoices/:invoice_id` UI has no unresolved visual, route, or accessibility blockers under the allowed targeted checks.

Backend:
- Confirm no unresolved API, lifecycle, audit, redaction, export, support, database readiness, or data integrity blockers remain.

Middleware/Permissions:
- Confirm final permission matrix, support diagnostics, rate limits, CSRF, idempotency, tenant isolation, stable errors, and restricted financial redaction.

Docs:
- Update Accounting freeze evidence with final browser evidence, API evidence, DB readiness evidence, observability decision, negative-path evidence, export evidence, and owner signoff.
- Update `apiroutes.md` with final route impact.
- If compile/runtime checks are explicitly approved, record exact commands and results.

Targeted checks:
- Run Accounting freeze evidence script if available.
- Run `git diff --check -- financial.md apiroutes.md docs`.
- Run any additional explicitly approved targeted checks only.

Completion criteria:
- Accounting freeze evidence has final owner signoff status.
- All prior Accounting cleanup batches are removed.
- This batch is removed from `financial.md`.

### Finance Batch 11 - Finance Shell, Navigation, And Module Status

Goal: make the finance section coherent as an enterprise product surface, not disconnected pages.

Frontend:
- Confirm `/rates`, `/reporting`, `/accounting`, `/accounting/invoices/:invoice_id`, `/factoring`, `/carrier-payments`, `/ifta`, and `/fuel` render inside the same enterprise UI hierarchy.
- Add or confirm a compact finance status surface that shows each module's readiness, route state, permission state, data freshness, blockers, and safe next action.
- Ensure navigation between finance modules never exposes raw API links, debug copy, provider payloads, SQL, stack traces, IBM/deploy language, margin/cost internals, or unauthorized financial values.

Backend:
- Confirm each finance module has a documented route-backed read contract and a stable unavailable/degraded state.
- Confirm module readiness does not invent business rows or write cross-module records.

Middleware/Permissions:
- Confirm all finance modules require authenticated Saber session and company scope.
- Confirm module-level permissions and restricted financial redaction are enforced consistently.

Docs:
- Update Finance freeze evidence with a finance-shell route inventory and module status matrix.
- Update `apiroutes.md` with all confirmed finance browser routes and primary API route families.

Targeted checks:
- Run targeted source/doc checks for finance route registration, shell navigation, module status copy, and route docs.
- Run `git diff --check` on touched finance shell/docs files.

Completion criteria:
- Finance modules are route-inventoried as one enterprise finance surface.
- Finance shell/module status impact is documented.
- This batch is removed from `financial.md`.

### Finance Batch 12 - Finance UI/UX Evidence And Accessibility Pass

Goal: prove Finance routes follow the enterprise UI/UX hierarchy before deeper production freeze work depends on them.

Frontend:
- Verify `/rates`, `/reporting`, `/accounting`, `/accounting/invoices/:invoice_id`, `/factoring`, `/carrier-payments`, `/ifta`, and `/fuel` use the shared finance workspace pattern.
- Confirm compact headers, summary strips, route-backed tables, filters, saved views, right inspectors, scoped actions, confirmation modals, collapsed support details, stable error states, export readiness states, redaction labels, and no raw/debug copy.
- Confirm desktop, laptop, tablet, and narrow/mobile behavior has no incoherent overlap and preserves usable actions.
- Confirm accessibility for keyboard navigation, focus states, modal focus trap, screen-reader labels, color-independent status, and reduced motion.

Backend:
- Confirm UI state is route-backed or explicitly marked unavailable.
- Confirm denied/degraded/error states map to stable backend contracts and do not rely on fake/demo rows.

Middleware/Permissions:
- Confirm redacted values and denied actions are rendered consistently based on backend permissions.
- Confirm support diagnostics remain collapsed and permissioned.

Docs:
- Update Finance freeze evidence with UI/UX visual evidence, accessibility evidence, viewport coverage, runtime limitations, and unresolved blockers.
- Update `apiroutes.md` with every finance browser route and API route confirmed by the UI/UX pass.

Targeted checks:
- Run focused source checks or approved browser smoke for finance route UI patterns, responsive viewports, accessibility markers, no raw/debug copy, and route docs.
- Run `git diff --check` on touched frontend/docs files.

Completion criteria:
- Finance UI/UX evidence is documented for all finance routes or blockers are explicitly owned.
- Route impact is recorded in `apiroutes.md`.
- This batch is removed from `financial.md`.

### Finance Batch 13 - Rates Production Freeze

Goal: freeze Rates as the source of truth for approved customer sell, carrier buy, accessorial, fuel, and quote/load selection behavior.

Frontend:
- Confirm `/rates` has route-backed table, filters, right inspector, approval state, effective state, version state, and no fake rows.
- Confirm rate lookup/selection surfaces show active/approved, draft, expired, superseded, rejected, conflict, no-match, stale, and permission-redacted states safely.
- Keep customer sell and carrier buy values visibly separated and redacted when not permissioned.

Backend:
- Confirm rate lifecycle: draft, approval requested, approved, rejected, active, expired, superseded, archived, restored, legal hold where supported.
- Confirm load/quote selection uses immutable snapshots and does not create invoices, carrier payments, or fake usage.
- Confirm spot-rate and create-rate-from-load paths are disabled or route-owned, permissioned, audited, CSRF/idempotency protected, and documented.

Middleware/Permissions:
- Enforce rates read/write/approve/export/restricted/support permissions.
- Preserve redaction for cost, margin, carrier pay, support-only values, customer terms, and benchmark values.

Docs:
- Update Finance freeze evidence with Rates lifecycle, selection, redaction, export, recovery, observability, and owner signoff status.
- Update `apiroutes.md` with every Rates route touched or confirmed.

Targeted checks:
- Run focused Rates source/tests/scripts for lifecycle, approval, redaction, selection snapshots, no unintended invoice/payable creation, and route docs.
- Run `git diff --check` on touched Rates files/docs.

Completion criteria:
- Rates are lifecycle-safe, selection-safe, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 14 - Reporting Production Freeze

Goal: freeze Financial Reporting as the permissioned view of finance metrics, exports, and saved analysis.

Frontend:
- Confirm `/reporting` has route-backed reports, filters, saved views, metric definitions, export controls, and right inspector or detail drill-in.
- Include revenue, margin, aging, disputes, carrier pay, fuel, IFTA, factoring, rate, and accounting summaries where supported.
- Prevent one-note dashboards, raw SQL labels, debug metric keys, provider payloads, and unauthorized financial values.

Backend:
- Confirm reporting route contracts, saved view contracts, export contracts, metric dictionary, row caps, and stable degraded states.
- Confirm reports aggregate from route-owned finance data without creating or mutating financial records.
- Confirm report totals reconcile to Accounting/Rates/Carrier Payments/Fuel/IFTA/Factoring source contracts or clearly show blockers.

Middleware/Permissions:
- Enforce reporting read/export/restricted/admin permissions.
- Redact margin, cost, bank, settlement, tax, customer terms, carrier private values, and support-only diagnostics unless permissioned.

Docs:
- Update Finance freeze evidence with reporting metric dictionary, export matrix, saved-view matrix, reconciliation matrix, and owner signoff.
- Update `apiroutes.md` with all Reporting routes touched or confirmed.

Targeted checks:
- Run focused reporting production-readiness scripts/tests for route docs, metric dictionary, saved views, exports, redaction, and reconciliation blockers.
- Run `git diff --check` on touched Reporting files/docs.

Completion criteria:
- Reporting is route-backed, redacted, export-safe, reconciled or explicitly blocked, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 15 - Factoring Production Freeze

Goal: freeze Factoring funding workflows and restricted funding data.

Frontend:
- Confirm `/factoring` has route-backed table, filters, compact summaries, right inspector, funding state, reserve state, fee state, exception state, and safe next actions.
- Show invoice handoff, eligibility, approval, funding, reserve, recourse/non-recourse, buyback, exception, and export readiness only where route-backed.

Backend:
- Confirm factoring eligibility, funding status, reserve, fees, recourse/non-recourse state, invoice handoff, funding evidence, exceptions, and exports.
- Block fake funding rows, unsupported funding mutations, and cross-company invoice handoffs.
- Preserve immutable funding/audit evidence for funded or closed records.

Middleware/Permissions:
- Enforce factoring read/write/approve/export/restricted/support permissions.
- Redact bank, funding, reserve, fee, tax, payment instruction, and factor-provider details unless permissioned.
- Require CSRF/idempotency and audit on mutations.

Docs:
- Update Finance freeze evidence with Factoring route inventory, lifecycle matrix, funding evidence, redaction matrix, export matrix, and owner signoff.
- Update `apiroutes.md` with all Factoring routes touched or confirmed.

Targeted checks:
- Run focused factoring checks for eligibility, funding lifecycle, redaction, exports, audit, idempotency, and route docs.
- Run `git diff --check` on touched Factoring files/docs.

Completion criteria:
- Factoring is funding-safe, redacted, audited, route-documented, and production-blockers are explicit.
- This batch is removed from `financial.md`.

### Finance Batch 16 - Carrier Payments Production Freeze

Goal: freeze Carrier Payments and settlement workflows.

Frontend:
- Confirm `/carrier-payments` has route-backed table, filters, compact summaries, right inspector, settlement state, approval state, payment state, dispute state, deduction state, and safe next actions.
- Show pending, approved, held, paid, disputed, adjusted, deducted, advanced, and closed states where supported.

Backend:
- Confirm carrier payable lifecycle, settlement statements, deductions, advances, lumper/accessorial pass-throughs, disputes, adjustments, exports, and payment evidence.
- Prevent accidental carrier payments from rate lookup, load creation, reports, or quote selection.
- Validate amounts, currencies, duplicate settlements, closed period behavior, and immutable paid-state audit.

Middleware/Permissions:
- Enforce carrier-payments read/write/approve/export/restricted/support permissions.
- Redact carrier-private bank data, tax identifiers, settlement notes, deductions, advances, cost, and support-only values unless permissioned.
- Require CSRF/idempotency and audit on mutations.

Docs:
- Update Finance freeze evidence with Carrier Payments lifecycle, settlement, dispute, export, redaction, and owner signoff matrices.
- Update `apiroutes.md` with all Carrier Payments routes touched or confirmed.

Targeted checks:
- Run focused carrier-payment checks for lifecycle, duplicate prevention, redaction, audit, exports, and route docs.
- Run `git diff --check` on touched Carrier Payments files/docs.

Completion criteria:
- Carrier Payments are settlement-safe, redacted, audited, route-documented, and production-blockers are explicit.
- This batch is removed from `financial.md`.

### Finance Batch 17 - Fuel Production Freeze

Goal: freeze Fuel purchasing, fuel-card, unit/driver linkage, and IFTA handoff readiness.

Frontend:
- Confirm `/fuel` has route-backed table, filters, compact summaries, right inspector, fuel purchase state, duplicate state, unit/driver linkage, card state, MPG/efficiency context, IFTA readiness, and safe next actions.
- Keep fuel-card/private details collapsed and permission-redacted.

Backend:
- Confirm fuel purchases, fuel cards, unit links, driver links, load links, duplicate detection, MPG/efficiency calculations, IFTA handoff, export, and audit evidence.
- Validate gallons, price, currency, odometer, date windows, duplicate cards/receipts, unit/driver scope, and IFTA period assignment.

Middleware/Permissions:
- Enforce fuel read/write/export/restricted/support permissions.
- Redact fuel-card/private data, driver identifiers, unit identifiers, receipt metadata, provider data, and support-only values unless permissioned.
- Require CSRF/idempotency and audit on mutations.

Docs:
- Update Finance freeze evidence with Fuel route inventory, duplicate matrix, IFTA handoff matrix, redaction matrix, export matrix, and owner signoff.
- Update `apiroutes.md` with all Fuel routes touched or confirmed.

Targeted checks:
- Run focused fuel checks for duplicate prevention, amount/gallon validation, IFTA handoff, redaction, audit, exports, and route docs.
- Run `git diff --check` on touched Fuel files/docs.

Completion criteria:
- Fuel is purchase-safe, IFTA-ready, redacted, audited, route-documented, and production-blockers are explicit.
- This batch is removed from `financial.md`.

### Finance Batch 18 - Cross-Module Financial Integrity And Reconciliation

Goal: prove Finance modules agree with each other and do not create financial drift.

Frontend:
- Surface cross-module blockers and safe next actions from route-backed data only.
- Link load, rate, invoice, payment, settlement, fuel, IFTA, factoring, reporting, task, document, customer, carrier, and asset evidence through safe browser routes.

Backend:
- Validate load to rate to invoice to payment flow.
- Validate carrier settlement to carrier payment to reporting flow.
- Validate fuel to IFTA to reporting flow.
- Validate factoring to accounting to reporting flow.
- Validate accounting disputes/tasks/documents/customer/carrier evidence flow.
- Block duplicate writes, orphan records, unsupported reverse mutations, and financial drift.

Middleware/Permissions:
- Preserve the strictest redaction policy when data crosses module boundaries.
- Audit cross-module handoff, reconciliation blockers, correction paths, and denied handoffs.

Docs:
- Update Finance freeze evidence with cross-module dependency map, reconciliation matrix, drift blockers, correction paths, and owner signoff requirements.
- Update `apiroutes.md` with all cross-module routes touched or confirmed.

Targeted checks:
- Run focused source/tests/scripts for cross-module route docs, drift blockers, redaction, audit, and no duplicate writes.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Financial handoffs are route-backed, reconciled or explicitly blocked, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 19 - Unified Financial Permissions, Redaction, And Audit Matrix

Goal: create one finance-wide permission and restricted data contract.

Frontend:
- Ensure denied actions and restricted values render consistently across Rates, Reporting, Accounting, Factoring, Carrier Payments, IFTA, and Fuel.
- Keep support details collapsed and support-safe.

Backend:
- Confirm route guards for finance read/write/approve/export/restricted/support variants across all finance modules.
- Confirm stable errors for authentication, company scope, permission denial, CSRF failure, idempotency conflict, stale conflict, validation failure, database unavailable, audit failure, export failure, and rate-limit failure.

Middleware/Permissions:
- Define and document the unified financial permissions matrix across:
  - rates
  - reporting
  - accounting
  - factoring
  - carrier payments
  - IFTA
  - fuel
- Ensure audit evidence includes actor, company, route, operation, subject, reason where required, before/after state where safe, redaction state, idempotency key where relevant, and correlation id where available.

Docs:
- Update Finance freeze evidence with unified permission, redaction, stable-error, rate-limit, and audit matrices.
- Update `apiroutes.md` with middleware/guard impact for every finance module touched or confirmed.

Targeted checks:
- Run focused permission/redaction/audit source checks or tests for all finance modules.
- Run `git diff --check` on touched files/docs.

Completion criteria:
- Finance-wide permissions, redaction, audit, and stable errors are explicit and documented.
- This batch is removed from `financial.md`.

### Finance Batch 20 - Finance-Wide Database Readiness And Backfill

Goal: prove finance data is safe for production freeze across every finance module without destructive writes.

Frontend:
- No frontend changes unless readiness blockers require support-safe display updates.

Backend:
- Add or update a SELECT-only finance-wide readiness script.
- Check migration/table presence for Rates, Reporting, Accounting, Factoring, Carrier Payments, IFTA, Fuel, idempotency, audit, export, and role grants.
- Check duplicate invoices/rates/payables/fuel purchases, orphan records, bad currency, invalid amount signs, invalid date windows, closed/paid/funded immutable state, cross-company leakage, missing audit references, unsupported provider values, and restricted-field redaction safety.

Middleware/Permissions:
- Readiness evidence must redact database URLs, credentials, tokens, raw SQL errors, restricted financial values, and cross-company data.

Docs:
- Update Finance freeze evidence with readiness results, blocker owner, remediation, and rerun command.
- Update `apiroutes.md` with no-route-impact statement if no route changed.

Targeted checks:
- Run only the finance-wide readiness script against an approved target when available.
- If no `DATABASE_URL` is available, record blocked evidence honestly.
- Run `git diff --check` on touched scripts/docs.

Completion criteria:
- Finance-wide database readiness is passed or blocked with explicit owner/remediation.
- No fake/demo rows or destructive writes are added.
- This batch is removed from `financial.md`.

### Finance Batch 21 - Finance Observability, Runbooks, And Final Owner Signoff

Goal: close enterprise Finance production confidence.

Frontend:
- Confirm all finance browser routes have no unresolved visual, route, or accessibility blockers under allowed targeted checks.
- Confirm support/diagnostic details are collapsed, support-safe, and permissioned.

Backend:
- Confirm no unresolved API, lifecycle, audit, redaction, export, support, database readiness, cross-module reconciliation, or data integrity blockers remain.
- If real observability is required, wire or confirm counters/timers for list/detail health, slow queries, failed exports, failed mutations, permission denials, redaction decisions, stale conflicts, idempotency conflicts, audit write failures, reconciliation failures, duplicate financial records, and database readiness blockers.

Middleware/Permissions:
- Confirm final permission matrix, support diagnostics, rate limits, CSRF, idempotency, tenant isolation, stable errors, and restricted financial redaction across all finance modules.

Docs:
- Update Finance freeze evidence with final browser evidence, API evidence, DB readiness evidence, observability decision, negative-path evidence, export evidence, cross-module reconciliation evidence, and owner signoffs.
- Update `apiroutes.md` with final finance route impact.
- Record exact commands/results for any explicitly approved compile/runtime checks.

Targeted checks:
- Run finance freeze evidence script if available.
- Run `git diff --check -- financial.md apiroutes.md docs`.
- Run any additional explicitly approved targeted checks only.

Completion criteria:
- Finance freeze evidence has final status and owner signoffs for finance/accounting, compliance/security, operations, and database owner where required.
- All prior Finance cleanup batches are removed.
- This batch is removed from `financial.md`.

### Finance Batch 22 - GL Mapping, Ledger Export, And Accounting-System Sync

Goal: define and freeze ledger/accounting-system boundaries.

Frontend:
- Surface ledger/export readiness, missing chart mappings, sync status, retry state, and safe next actions in support-safe finance views.

Backend:
- Confirm or implement ledger-ready event contracts, chart-of-accounts mappings, export/sync routes, replay behavior, retry behavior, and correction lineage only where supported.
- Unsupported ledger/sync destinations must fail closed and be documented.

Middleware/Permissions:
- Ledger export/sync requires finance admin or explicit ledger export permission, CSRF/idempotency on writes, audit evidence, and restricted provider redaction.

Docs:
- Update Finance freeze evidence with GL mapping, ledger export, sync destination, provider boundary, replay/retry, and owner signoff matrices.
- Update `apiroutes.md` with every ledger/export/sync route touched or confirmed.

Targeted checks:
- Run focused checks for chart mapping, export/sync redaction, idempotency, retry/replay, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Ledger/accounting-system boundaries are explicit, route-safe, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 23 - Bank Reconciliation, Cash Application, And Treasury Controls

Goal: freeze cash/payment reconciliation behavior.

Frontend:
- Surface payment, deposit, unapplied cash, returned payment, reversal, bank reference, reconciliation blocker, and treasury review states without leaking bank/private data.

Backend:
- Confirm or implement cash application, partial payment, overpayment, unapplied cash, returned payment, reversal, deposit batch, ACH/check/wire reference, bank fee, and reconciliation state only where supported.
- Unsupported treasury/provider actions must fail closed and be documented.

Middleware/Permissions:
- Bank/treasury fields require restricted finance permission.
- Treasury writes require CSRF, idempotency, audit, separation-of-duties policy where required, and provider-error redaction.

Docs:
- Update Finance freeze evidence with bank reconciliation, cash application, treasury, provider boundary, redaction, and owner signoff matrices.
- Update `apiroutes.md` with every treasury/reconciliation route touched or confirmed.

Targeted checks:
- Run focused checks for cash math, duplicate prevention, returned payments, reversal policy, redaction, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Bank reconciliation and cash application are route-owned or explicitly unsupported, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 24 - Tax, Credit, Collections, And Carrier Tax Compliance

Goal: freeze non-IFTA tax controls, customer credit/collections, and vendor/carrier tax readiness.

Frontend:
- Surface tax blockers, exemption state, credit hold, collections state, promise-to-pay, dunning/escalation, W-9/1099 readiness, and carrier tax/remittance blockers where route-backed.

Backend:
- Confirm or implement taxability, exemption, tax export, credit limit, credit hold, collections handoff, dunning/reminder, W-9/1099 readiness, withholding, and carrier tax document contracts only where supported.
- Unsupported tax/credit/collections behavior must fail closed and be documented.

Middleware/Permissions:
- Tax IDs, exemption documents, credit terms, collections notes, remittance details, and carrier tax data are restricted.
- Holds, releases, overrides, and compliance decisions require permission, audit, reason, and owner policy.

Docs:
- Update Finance freeze evidence with tax, credit, collections, carrier tax compliance, redaction, and owner signoff matrices.
- Update `apiroutes.md` with every tax/credit/collections/compliance route touched or confirmed.

Targeted checks:
- Run focused checks for tax blockers, credit holds, override approvals, tax ID redaction, collections handoff, carrier tax readiness, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Tax, credit, collections, and carrier tax compliance behavior is explicit, permissioned, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 25 - Multi-Currency, Rounding, And Financial Precision

Goal: define currency and rounding behavior across Finance.

Frontend:
- Surface currency, converted amount, FX date, rounding delta, currency mismatch blockers, and safe next actions where supported.

Backend:
- Confirm or implement supported currency list, FX source, FX effective date, conversion persistence, rounding policy, decimal precision, tax rounding, payment rounding, and reporting presentation currency only where supported.
- Unsupported multi-currency behavior must fail closed and be documented.

Middleware/Permissions:
- FX provider details and restricted financial values remain redacted unless permissioned.
- Currency/FX writes require audit and idempotency when persisted.

Docs:
- Update Finance freeze evidence with multi-currency support, rounding policy, FX source, mismatch blockers, and owner signoff.
- Update `apiroutes.md` with every currency/FX route touched or confirmed.

Targeted checks:
- Run focused checks for currency mismatch blockers, rounding, FX metadata, export/report presentation, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Currency and rounding behavior is explicit, safe, documented, and production blockers are clear.
- This batch is removed from `financial.md`.

### Finance Batch 26 - Financial Documents, Retention, Legal Hold, And Evidence Packages

Goal: freeze financial document generation/storage boundaries and retention behavior.

Frontend:
- Surface invoice PDFs, remittance advice, settlement statements, credit memos, factoring packets, fuel receipts, tax packages, export files, legal hold state, and evidence package readiness where route-backed.

Backend:
- Confirm or implement document generation/storage contracts, legal hold behavior, retention policy, evidence package contracts, and destructive-action blockers only where supported.
- Unsupported document generation or storage behavior must fail closed and be documented.

Middleware/Permissions:
- Financial documents require permissioned access and restricted-value redaction.
- Storage keys, signed URLs, malware-provider payloads, provider documents, and private financial data must not leak.

Docs:
- Update Finance freeze evidence with document controls, retention, legal hold, evidence package, redaction, and owner signoff matrices.
- Update `apiroutes.md` with every financial document/retention/legal hold route touched or confirmed.

Targeted checks:
- Run focused checks for document redaction, legal hold blockers, retention policy, export evidence, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Financial documents and retention/legal hold behavior are route-safe, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 27 - Month-End Close, SOX Controls, Performance, Accessibility, And Disaster Recovery

Goal: close enterprise finance governance that determines whether the section is production-ready.

Frontend:
- Confirm month-end close blockers, privileged approvals, support diagnostics, route status, accessibility states, and recovery guidance are visible only through route-backed safe surfaces.

Backend:
- Confirm month-end close order, close blockers, immutable closed-period behavior, correction-only paths, SOX decision, performance budgets, slow-query blockers, recovery workflows, rollback/rehearsal evidence, and owner signoff requirements.

Middleware/Permissions:
- Privileged controls require separation of duties where required, permission checks, audit evidence, stable redacted errors, and restricted financial redaction.

Docs:
- Update Finance freeze evidence with month-end close, SOX decision, performance budget, accessibility/browser evidence, disaster recovery, rollback, and owner matrix.
- Update `apiroutes.md` with every route touched or confirmed.

Targeted checks:
- Run focused checks for close blockers, SOX decision, performance budgets, accessibility/browser evidence if allowed, recovery workflows, rollback docs, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Enterprise finance governance evidence is complete or blockers are explicitly owned.
- This batch is removed from `financial.md`.

### Finance Batch 28 - Entitlements, Environment Readiness, And Provider Boundaries

Goal: prove finance modules fail closed by tenant, role, plan, environment, and provider target.

Frontend:
- Confirm unavailable finance modules show route-safe unavailable states without leaking financial summaries, route internals, upgrade prompts, provider data, SQL, stack traces, or restricted values.
- Show provider/environment readiness only through support-safe, permissioned surfaces.

Backend:
- Confirm backend permissions remain authoritative for every finance route regardless of browser visibility.
- Confirm provider writes fail closed for missing, local, preview, staging, ambiguous, or unapproved production targets.

Middleware/Permissions:
- Entitlement and provider-environment changes that affect financial visibility or writes must be permissioned and audited.
- Redact credentials, tokens, database URLs, account numbers, provider payloads, and provider errors.

Docs:
- Update Finance freeze evidence with entitlement matrix, environment matrix, provider boundary matrix, and owner decisions.
- Update `apiroutes.md` with route impact or no-route-impact statement.

Targeted checks:
- Run focused checks for module unavailable states, backend permission enforcement, provider fail-closed behavior, redaction, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Entitlements, environment readiness, and provider boundaries are explicit, fail-closed, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 29 - Import Governance, Data Quality, Notifications, And Portal Exposure

Goal: freeze high-risk operational surfaces that move financial data into and out of Finance.

Frontend:
- Surface import validation, dry-run results, skipped rows, duplicate blockers, data quality signals, notification states, and portal exposure states through route-backed safe views.
- Keep correction actions explicit and disabled unless a route-owned write exists.

Backend:
- Confirm import templates, row caps, dry-run validation, approval, apply, rollback/correction, duplicate handling, skipped-row evidence, and import audit.
- Confirm data quality signals for missing links, bad currency, invalid dates, duplicate records, orphan records, stale rates, unreconciled records, and cross-company blockers.
- Confirm notification events and portal exposure payloads are route-owned or explicitly unsupported.

Middleware/Permissions:
- Import apply, notification sends, portal exposure changes, and data-quality corrections require permission, CSRF, idempotency where retryable, audit, redaction, and tenant isolation.
- Customer/vendor portal views use external visibility redaction, not internal operator redaction.

Docs:
- Update Finance freeze evidence with import governance, data quality, notifications, portal exposure, redaction, and owner signoff matrices.
- Update `apiroutes.md` with every import/data-quality/notification/portal route touched or confirmed.

Targeted checks:
- Run focused checks for import dry-runs, duplicate handling, rollback/correction policy, data quality blockers, notification redaction, portal visibility, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Import, data quality, notification, and portal exposure controls are route-owned or explicitly unsupported, redacted, audited, and documented.
- This batch is removed from `financial.md`.

### Finance Batch 30 - API Versioning, Privacy, Support Diagnostics, And Compatibility

Goal: freeze finance API contracts, privacy policy, diagnostics, and backwards compatibility.

Frontend:
- Confirm finance UI tolerates additive contract metadata, stable error envelopes, redacted fields, unavailable sections, and versioned export/download responses.
- Keep support diagnostics collapsed and support-safe.

Backend:
- Define or confirm finance contract versions for Rates, Reporting, Accounting, Factoring, Carrier Payments, Fuel, IFTA, and cross-module reconciliation.
- Confirm additive-only response rules, deprecated field handling, compatibility aliases, pagination, idempotency behavior, export format stability, and stable error codes.
- Confirm support diagnostics expose only safe correlation/provider/export/import/retry metadata.

Middleware/Permissions:
- Privacy and PII/PCI-adjacent policy applies to UI, APIs, logs, audit, exports, notifications, diagnostics, screenshots, and test artifacts.
- Diagnostic access is permissioned, audited, and rate-limited where appropriate.

Docs:
- Update Finance freeze evidence with API versioning, backwards compatibility, privacy, PII/PCI-adjacent, diagnostics, and owner signoff matrices.
- Update `apiroutes.md` with versioning/diagnostics route impact.

Targeted checks:
- Run focused checks for contract metadata, compatibility, stable errors, privacy redaction, diagnostics redaction, audit, and route docs.
- Run `git diff --check` on touched files.

Completion criteria:
- Finance API contracts, privacy policy, diagnostics, and compatibility are explicit, safe, and documented.
- This batch is removed from `financial.md`.

## Missing Write Surfaces

These write surfaces must be implemented or explicitly documented as intentionally unsupported before Finance can be production-frozen. Any implemented write must be authenticated, company-scoped, permissioned, CSRF-protected, idempotent where retryable, audited, stable-error-safe, route-documented in `apiroutes.md`, and covered by targeted checks.

### Accounting Writes

- Mark invoice paid or record payment.
- Partial payment.
- Payment reversal.
- Credit memo.
- Adjustment.
- Write-off.
- Dispute create, update, and resolve.
- Rebill.
- Approve invoice.
- Reopen only if policy allows.
- Accounting support note or correction log.

### Rates Writes

- Submit rate for approval.
- Approve or reject rate.
- Expire rate.
- Supersede rate.
- Archive or restore rate.
- Legal hold.
- Spot rate request and approval.
- Rate rollback or correction.
- Accessorial and fuel surcharge mutation if separate from base rate.

### Reporting Writes

- Create, update, and delete saved report views if not already covered by a route-owned saved-view contract.
- Schedule report.
- Subscribe or unsubscribe report recipients.
- Export review or approval for sensitive reports.
- Report correction or annotation.
- Metric dictionary admin updates if supported.

### Factoring Writes

- Approve or reject factoring submission.
- Mark funded.
- Record reserve.
- Record fee.
- Buyback or recourse action.
- Exception create and resolve.
- Funding reversal or correction.
- Factor document attach or review.

### Carrier Payment Writes

- Create or update payable.
- Hold or release hold.
- Dispute create and resolve.
- Deduction create and approve.
- Advance create and approve.
- Adjustment, credit, or debit.
- Mark paid or confirm payment.
- Payment reversal.
- Settlement statement approval.
- Reopen only if policy allows.

### Fuel Writes

- Manual fuel purchase create.
- Fuel purchase correction.
- Duplicate review or merge.
- Fuel card assignment or update.
- Fuel receipt or document attach.
- IFTA period assignment or reassignment.
- Void fuel transaction.
- Approve imported fuel batch.

### Cross-Module Financial Writes

- Load to invoice handoff.
- Rate snapshot to invoice handoff.
- Tracking or accessorial to accounting handoff.
- Fuel to IFTA handoff approval.
- Factoring to accounting status sync.
- Carrier settlement to carrier payment handoff.
- Accounting task create or complete from financial blockers.
- Financial correction log across modules.

## Current Release Blockers

- Finance-wide route inventory and evidence shell are not yet complete.
- Finance shell/navigation and module status are not yet verified.
- Finance UI/UX evidence, responsive behavior, accessibility, and visual smoke are not yet complete.
- Rates lifecycle, approval, selection, export, and redaction evidence are not yet complete.
- Reporting saved views, metric dictionary, exports, reconciliation, and redaction evidence are not yet complete.
- Production Accounting UI/UX has not been verified.
- Invoice detail and lifecycle contracts are not yet frozen.
- Dispute, adjustment, credit, and rebill controls are not yet proven.
- Receivables, payments, aging, and reconciliation readiness are not yet proven.
- Export and restricted financial redaction evidence are not yet complete.
- Factoring eligibility, funding, reserve, fee, exception, export, and redaction evidence are not yet complete.
- Carrier Payments settlement, approval, payment, dispute, deduction, export, and redaction evidence are not yet complete.
- Fuel purchase, fuel-card, duplicate detection, unit/driver linkage, IFTA handoff, export, and redaction evidence are not yet complete.
- Cross-module financial reconciliation and drift prevention are not yet proven.
- Unified finance permissions, audit, rate limits, and stable errors need targeted proof.
- Finance-wide database readiness and backfill evidence are not yet complete.
- Finance observability decision is not yet recorded.
- General ledger mapping, ledger export, and accounting-system sync boundaries are not yet complete.
- Bank reconciliation, cash application, and treasury controls are not yet complete.
- Tax beyond IFTA, customer credit, collections, and carrier tax compliance are not yet complete.
- Multi-currency, FX, rounding, and financial precision policy are not yet complete.
- Financial document controls, retention, legal hold, and evidence packages are not yet complete.
- Month-end close, SOX decision, performance budgets, accessibility evidence, disaster recovery, and rollback evidence are not yet complete.
- Entitlements, plan gates, environment readiness, and provider fail-closed behavior are not yet complete.
- Import governance, data quality dashboards, notification workflows, and customer/vendor portal exposure are not yet complete.
- API versioning, backwards compatibility, privacy/PII/PCI-adjacent policy, and support/admin diagnostics are not yet complete.
- Finance/accounting, compliance/security, operations, and database owner signoffs are not yet recorded.

## Production Freeze Caveats

- No fake/demo financial rows.
- No raw SQL, stack traces, provider payloads, credentials, tokens, cookies, database URLs, or debug copy.
- No unrestricted margin, carrier cost, payment note, bank reference, tax identifier, settlement value, customer financial term, invoice total, dispute note, or adjustment reason leakage.
- No broad compile/build/full-suite test unless explicitly requested.
- Real finance/accounting owner signoff is required before production freeze.
