# Enterprise Production Operations Tasks

This file is planning scope for the Saber TMS Operations tab. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

1. [ ] Implement Finance Rates as a production pricing workspace.
   - Backend: add `GET /api/finance/rates`, `GET /api/finance/rates/:rate_id`, `POST /api/finance/rates`, `PATCH /api/finance/rates/:rate_id`, `POST /api/finance/rates/import/validate`, `POST /api/finance/rates/import`, and `GET /api/finance/rates/export` with durable rate records, customer/carrier/lane/equipment/date/effective-status filters, versioning, approval state, margin visibility gates, and company scope.
   - Middleware: require `finance.rates.read` for list/detail, `finance.rates.write` for mutation, elevated approval permission for active-rate promotion, CSRF `finance.v1`, idempotency on imports/creates, and audit operations for create, update, approve, reject, import, export, and archive.
   - Frontend: build `/rates` with dense rate table, search, saved views, effective/expired/pending approval filters, lane/customer/carrier/equipment filters, rate inspector, version history, import validation review, export button, and permission-safe redaction of cost/margin fields.
   - Tests: cover rate validity windows, duplicate detection, overlapping active rates, import validation, approval gating, export redaction, tenant isolation, empty states, and route documentation.

2. [ ] Implement Finance Reporting as a production reporting center.
   - Backend: add `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `POST /api/finance/reports/:report_key/run`, `GET /api/finance/reports/runs/:run_id`, and `GET /api/finance/reports/runs/:run_id/export` using real aggregated data from loads, accounting, carrier payments, fuel, IFTA, documents, and audit-safe snapshots.
   - Middleware: require `finance.reporting.read`, report-specific permissions for restricted revenue/cost/margin reports, CSRF/idempotency for report runs, bounded date ranges, rate limits, and export redaction based on user permission.
   - Frontend: build `/reporting` with report catalog, required filters, run history, scheduled/export-ready states, CSV/XLSX/PDF controls where supported, inspector for run metadata, and clear no-data states without placeholder charts.
   - Tests: cover report filter validation, date bounds, restricted financial fields, long-running run state, export formatting, tenant isolation, and route docs.

3. [ ] Implement Finance Accounting as the production billing and receivables workspace.
   - Backend: add `GET /api/finance/accounting`, `GET /api/finance/accounting/:accounting_id`, `POST /api/finance/accounting/invoices`, `PATCH /api/finance/accounting/invoices/:invoice_id`, `POST /api/finance/accounting/invoices/:invoice_id/submit`, `POST /api/finance/accounting/invoices/:invoice_id/void`, and `GET /api/finance/accounting/export` with invoice packets, load/document links, accessorial evidence, billing holds, aging, payment state, and customer scope.
   - Middleware: require billing/accounting permissions, CSRF/idempotency on invoice mutation, duplicate invoice prevention, immutable submitted invoice audit, void reason requirements, and export gating.
   - Frontend: build `/accounting` with invoice queue, billing-ready/billing-hold/needs-documents/aging views, load-linked inspector, packet checklist, invoice create/review/submit controls, export, and plain-English blockers.
   - Tests: cover invoice packet readiness, document requirements, accessorial evidence, duplicate prevention, submitted invoice immutability, void audit, redaction, and route docs.

4. [ ] Implement Finance Factoring as a production factoring workflow.
   - Backend: add `GET /api/finance/factoring`, `GET /api/finance/factoring/:factoring_id`, `POST /api/finance/factoring/submissions`, `PATCH /api/finance/factoring/submissions/:submission_id`, `POST /api/finance/factoring/submissions/:submission_id/send`, and `GET /api/finance/factoring/export` with factor configuration, eligible invoices, submission batches, reserve/advance status, funding status, rejection reasons, and document packet references.
   - Middleware: require `finance.factoring.read/write`, protect bank/funding data with elevated permission, CSRF/idempotency on submissions, duplicate batch prevention, and audit evidence for funding state changes.
   - Frontend: build `/factoring` with eligibility queue, batch builder, submission inspector, funding/rejected/paid views, document packet checklist, export controls, and restricted funding fields hidden unless permitted.
   - Tests: cover eligibility rules, batch duplicate prevention, funding status transitions, restricted data redaction, export formatting, tenant isolation, and route docs.

5. [ ] Implement Finance Carrier Payments as the production payables workspace.
   - Backend: add `GET /api/finance/carrier-payments`, `GET /api/finance/carrier-payments/:payment_id`, `POST /api/finance/carrier-payments/payment-runs`, `GET /api/finance/carrier-payments/payment-runs/:run_id`, `POST /api/finance/carrier-payments/payment-runs/:run_id/approve`, `POST /api/finance/carrier-payments/payment-runs/:run_id/release`, and `GET /api/finance/carrier-payments/export` with carrier invoice matching, POD/rate-confirmation requirements, deductions, holds, approvals, and payment run state.
   - Middleware: require carrier-payment permissions, elevated approval/release permission, CSRF/idempotency on runs, segregation-of-duties checks, duplicate payment prevention, and audit evidence for every release decision.
   - Frontend: build `/carrier-payments` with payable queue, missing-docs/hold/approved/released views, carrier inspector, payment run builder, approval/release controls, export, and plain-English blocked reasons.
   - Tests: cover payment eligibility, duplicate prevention, approval separation, missing document holds, deduction audit, export redaction, tenant isolation, and route docs.

6. [ ] Implement Finance IFTA as a production fuel-tax workspace.
   - Backend: add `GET /api/finance/ifta`, `GET /api/finance/ifta/periods/:period_id`, `POST /api/finance/ifta/periods`, `POST /api/finance/ifta/periods/:period_id/recalculate`, `POST /api/finance/ifta/periods/:period_id/close`, and `GET /api/finance/ifta/periods/:period_id/export` with jurisdiction miles, fuel purchases, vehicle/unit links, trip evidence, exceptions, and closeout state.
   - Middleware: require IFTA permissions, CSRF/idempotency for recalculation/closeout, immutable closed-period rules, audit for recalculation and close, and redaction of restricted vehicle/driver data.
   - Frontend: build `/ifta` with period selector, jurisdiction summary, exception queue, evidence inspector, recalculation/close controls, export, and clear missing-mile/fuel blockers.
   - Tests: cover jurisdiction aggregation, missing trip/fuel exceptions, closed-period immutability, export totals, tenant isolation, and route docs.

7. [ ] Implement Finance Fuel as a production fuel-management workspace.
   - Backend: add `GET /api/finance/fuel`, `GET /api/finance/fuel/:fuel_id`, `POST /api/finance/fuel/import/validate`, `POST /api/finance/fuel/import`, `PATCH /api/finance/fuel/:fuel_id`, and `GET /api/finance/fuel/export` with fuel card imports, manual fuel receipts, unit/driver/load matching, exceptions, duplicate detection, and IFTA handoff fields.
   - Middleware: require fuel permissions, CSRF/idempotency on import/update, file validation, duplicate protection, restricted card/driver redaction, and audit for import, correction, and export.
   - Frontend: build `/fuel` with transaction table, import validation review, unmatched/duplicate/IFTA-ready views, inspector, correction controls, export, and no placeholder fuel rows.
   - Tests: cover import validation, duplicate detection, unit/load matching, IFTA handoff, restricted data redaction, tenant isolation, and route docs.

8. [ ] Implement Admin Settings as the production tenant configuration center.
   - Backend: add `GET /api/admin/settings`, `PATCH /api/admin/settings`, `GET /api/admin/settings/audit`, and scoped subroutes for company profile, business rules, numbering, timezones, document defaults, notification preferences, and feature flags that are already supported by durable configuration.
   - Middleware: require `admin.settings.read/write`, CSRF/idempotency on settings changes, strict validation for every configurable field, change reason for risky settings, and audit with before/after safe values.
   - Frontend: build `/settings` with sectioned configuration panels, validation messages, unsaved-change protection, reset-to-current controls, audit preview, and no controls for unsupported configuration.
   - Tests: cover validation, permission denial, audit redaction, risky change reason, persistence, tenant isolation, and route docs.

9. [ ] Implement Admin Integrations as the production integration control center.
    - Backend: add `GET /api/admin/integrations`, `GET /api/admin/integrations/:integration_id`, `PATCH /api/admin/integrations/:integration_id`, `POST /api/admin/integrations/:integration_id/test`, `POST /api/admin/integrations/:integration_id/rotate-secret`, and `GET /api/admin/integrations/:integration_id/events` for STLoads, EDI, email, document storage, tracking providers, and accounting/factoring providers that are actually configured.
    - Middleware: require integration permissions, never return raw secrets, CSRF/idempotency on mutations/tests, rate-limit test calls, require rotation reason, and audit configuration/test/rotation events with redacted payloads.
    - Frontend: build `/integrations` with health cards, configuration inspector, redacted credentials, test connection, event log, rotation workflow, degraded/offline states, and clear next actions.
    - Tests: cover secret redaction, provider test handling, rotation audit, permission denial, degraded responses, tenant isolation, and route docs.

10. [ ] Implement Admin Compliance as the production compliance workspace.
    - Backend: add `GET /api/admin/compliance`, `GET /api/admin/compliance/policies`, `PATCH /api/admin/compliance/policies/:policy_id`, `GET /api/admin/compliance/evidence`, `POST /api/admin/compliance/evidence/export`, and `GET /api/admin/compliance/holds` with retention, legal hold, audit evidence, document policy, safety/compliance policy, and exception tracking.
    - Middleware: require compliance permissions, CSRF/idempotency on policy changes and exports, legal-hold mutation safeguards, retention validation, and immutable audit for policy/evidence actions.
    - Frontend: build `/compliance` with policy table, evidence queue, legal hold/retention views, inspector, export controls, and restricted evidence redaction.
    - Tests: cover retention/legal-hold policy validation, evidence export redaction, immutable audit, permission denial, tenant isolation, and route docs.

11. [ ] Implement Admin Audit as the production audit log workspace.
    - Backend: add `GET /api/admin/audit`, `GET /api/admin/audit/:audit_id`, `POST /api/admin/audit/export`, and `GET /api/admin/audit/subjects/:subject_type/:subject_id` with searchable audit events, actor, route, operation, record, company, correlation id, redaction state, and immutable event ordering.
    - Middleware: require audit permissions, rate-limit broad searches and exports, block sensitive payload exposure unless explicitly permitted, validate date ranges, and preserve immutable audit rows.
    - Frontend: build `/audit` with searchable audit table, module/actor/route/date filters, selected event inspector, subject timeline, export, redaction indicators, and no raw secret/provider payload display.
    - Tests: cover search bounds, restricted payload redaction, subject timeline, export formatting, immutable ordering, tenant isolation, and route docs.

12. [ ] Implement Admin Search Quality as the production search-health workspace.
    - Backend: add `GET /api/admin/search-quality`, `GET /api/admin/search-quality/issues`, `PATCH /api/admin/search-quality/issues/:issue_id`, `POST /api/admin/search-quality/reindex-runs`, `GET /api/admin/search-quality/reindex-runs/:run_id`, and `GET /api/admin/search-quality/export` with stale index, failed indexing, duplicate identity, missing searchable fields, search latency, and result quality evidence.
    - Middleware: require search-quality/admin permissions, CSRF/idempotency on issue and reindex mutations, rate-limit reindex runs, require reason for broad reindex, and audit all changes.
    - Frontend: build `/search-quality` with quality summary, issue queue, reindex run panel, affected-record inspector, safe correction links, export, and no direct database/debug payload exposure.
    - Tests: cover issue classification, correction workflow, reindex safeguards, broad-run approval, export redaction, tenant isolation, and route docs.

13. [ ] Wire Finance and Admin navigation to real permissioned routes only.
    - Frontend: ensure Rates, Reporting, Accounting, Factoring, Carrier Payments, IFTA, Fuel, Settings, Integrations, Compliance, Audit, and Search Quality nav items route to implemented browser pages only when the matching feature route exists and user permissions allow access.
    - Backend/middleware: ensure every browser page hydration calls a real session-backed API route or renders a permission-safe unavailable state; no nav item may point to a stub route, fake page, or placeholder-only shell.
    - Add badges only from real route-backed counts such as compliance blockers, audit alerts, search-quality issues, payment holds, billing holds, and integration failures.
    - Tests: cover nav visibility, denied routes, badge count source, hard refresh, direct URL access, and no blank screen after sign-in.

14. [ ] Add Finance and Admin post-deploy smoke coverage before release.
    - Add authenticated smoke checks for every implemented Finance and Admin browser route and core read API using environment-provided credentials only.
    - Smoke checks must verify authenticated session, company scope, permission-safe responses, no demo data in normal accounts, no raw route/debug text, no blank page, no console panic contract where testable, and safe empty states.
    - Add export smoke checks for CSV/XLSX/PDF-capable endpoints using header-only output when no real data exists.
    - Document smoke commands, expected environment variables, allowed permission-gated `403` responses, and failure triage in `apiroutes.md` and the relevant runbook docs.

