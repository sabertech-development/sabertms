# Reporting Enterprise Production Readiness Tasks

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:subagent-driven-development` or `superpowers:executing-plans` to complete these tasks one at a time. Keep checkboxes updated as work lands.

**Goal:** Bring the `/reporting` finance reporting workspace from route-backed scaffold to enterprise production readiness.

**Architecture:** Reporting must become a first-class finance workspace with an operable frontend, authoritative backend report definitions, durable run lifecycle, real exports, mandatory audit, governance controls, and release evidence. Backend APIs remain the source of truth for authentication, company scope, permissions, CSRF, idempotency, redaction, audit, and stable errors.

**Tech Stack:** Rust backend with Axum, SQLx, PostgreSQL migrations, Rust/Leptos frontend, PowerShell readiness gates, Playwright E2E, Cargo tests.

---

## Current Gaps To Close

- [ ] Reporting UI only renders the shared `FeaturePage` shell and does not let an operator choose a report, enter required filters, run a report, inspect a run, or export a run.
- [ ] Backend report snapshots use placeholder formulas based on row counts instead of finance-grade source data.
- [ ] XLSX and PDF exports are advertised but are not real XLSX/PDF files.
- [ ] Idempotency replay uses unrestricted redaction state.
- [ ] Reporting lacks smoke tests, reconciliation evidence, and production acceptance gates.

---

## Files Expected To Change

- `frontend/src/pages/reporting.rs`: replace the generic page shell with a real reporting workspace.
- `frontend/src/page_frame.rs`: remove reporting-specific expectations from the generic feature page if no longer needed.
- `backend/src/api/finance_reports.rs`: implement authoritative report execution, run lifecycle, export behavior, audit enforcement, stable errors, pagination, and redaction fixes.
- `backend/src/domain/reporting.rs`: define report contracts, stable errors, metric definitions, source lineage, export formats, and redaction policy.
- `backend/src/api/permissions.rs`: confirm least-privilege reporting permission constants and role mapping.
- `backend/migrations/0290_finance_reporting_workspace.sql`: preserve existing table.
- `backend/migrations/04xx_finance_reporting_hardening.sql`: add reporting hardening constraints and lifecycle metadata.
- `docs/finance-reporting-production-readiness.md`: create production readiness runbook and acceptance criteria.
- `docs/finance-reporting-metric-dictionary.md`: create report metric/source dictionary.
- `docs/finance-reporting-role-matrix.md`: create role and permission matrix.
- `docs/finance-reporting-post-deploy-smoke.md`: create deployed smoke procedure.
- `scripts/finance-reporting-production-ready-check.ps1`: create static readiness gate.
- `scripts/finance-reporting-post-deploy-smoke.ps1`: create live smoke gate.
- `e2e/reporting_smoke.spec.ts`: create browser smoke for run and export workflow.
- `apiroutes.md`: update route contract when API, error, export, or evidence behavior changes.
- `docs/migration-rollback-classification.md`: add rollback guidance for the hardening migration.
- `docs/migration-manifest.sha256`: refresh after migration changes.

## Completion Definition

Reporting is enterprise production ready only when all of the following are true:

- [ ] Operators can run and export reports from `/reporting` without using raw API calls.
- [ ] Every report uses authoritative, documented source data.
- [ ] Every advertised export format is a valid file of that format.
- [ ] Every export has mandatory audit evidence.
- [ ] Every restricted field is redacted consistently across UI, API, history, replay, and export.
- [ ] Cross-company access is blocked by tests.
- [ ] Reporting run storage has lifecycle, retention, legal hold, and rollback documentation.
- [ ] Dedicated reporting docs and scripts pass.
- [ ] Browser smoke passes on desktop, tablet, and mobile.
- [ ] Backend and frontend reporting tests pass.
- [ ] Release evidence includes owner signoff and no unresolved reporting blockers.

---

## UI/UX Cleanup Tasks

### Task 1 - Remove Production-Visible Scaffold Badges

- Remove normal-user badges and proof-of-wiring copy such as Route-backed workspace, Company-scoped reports, Permission-aware exports, route-safe, raw-copy, and internal readiness labels.
- Move implementation proof to docs, targeted checks, or permission-gated support diagnostics.
- Ensure the normal Reporting page uses business workflow language only.

Routes:
- Browser: `/reporting`
- API: no new API route required.

Targeted checks:
- Non-support users do not see route-backed, company-scoped, permission-aware, raw-copy, route-safe, or implementation-proof badges.
- Support/admin diagnostics remain permission-gated and collapsed.

### Task 2 - Make The Report Runner Workflow Obvious

- Restructure the first viewport around the primary workflow: choose report, set filters, run report, review/export result.
- Make Report Catalog, Filters, Preview/Run History, and Export feel like one coherent report-running flow.
- Keep the selected report context visible without forcing users to inspect metadata tables.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`
- API: `POST /api/finance/reports/run`

Targeted checks:
- A user can understand the next step without reading technical metadata.
- Report selection, required filters, run action, and export action are visible in a logical order.

### Task 3 - Move Run Report Into The Filter Workflow

- Move the primary Run Report action into the report filter panel footer near Reset, Save Preset, and Export actions.
- Show inline disabled reasons next to missing or invalid required fields.
- Keep the page-level command bar for refresh and secondary workspace actions only.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/run`

Targeted checks:
- Run Report is close to the fields it depends on.
- Disabled Run Report states explain missing filters, permission denial, export restrictions, running state, failure, and completion.

### Task 4 - Replace Internal-State Tabs With Report Workspace Layout

- Replace tabs such as Catalog, Required Filters, Run History, Export Ready, and Restricted with a simpler workspace layout.
- Use a central report picker/filter area, a compact right-side metadata panel, and a run/export history section below.
- Keep tabs only where they represent real user workflow choices.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`
- API: `GET /api/finance/reports/runs`

Targeted checks:
- Internal-state tabs are removed from normal operator workflow.
- Catalog, filters, run history, and export history remain accessible and keyboard reachable.

### Task 5 - Simplify Report Metadata Panel

- Convert the right metadata table into a compact summary panel.
- Show report name, description or business purpose, data source, required filters, export formats, availability, and relevant restrictions.
- Hide technical keys such as `load_revenue` unless the user has support/admin diagnostics permission.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`

Targeted checks:
- Normal users see business-readable metadata, not technical report keys.
- Restricted/export/permission information remains visible only when actionable.

### Task 6 - Replace Optional Filter JSON With Real Controls

- Replace the optional JSON filter input with explicit controls such as Customer, Carrier, Load Status, Mode, Office/Team, Include Archived, and other report-defined filters.
- Keep advanced JSON or raw filter editing only in support/admin mode if still needed.
- Validate filter values inline before run.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/run`

Targeted checks:
- Operators can set optional filters without writing JSON.
- Raw JSON filters are not shown to normal users.
- Invalid filter values produce inline, route-safe messages.

### Task 7 - Improve Required Date Filter UX

- Add required markers, inline validation, and accessible error text for Date From and Date To.
- Add date shortcuts such as Today, This Week, This Month, Last 30 Days, Quarter, and Year To Date where report policy allows.
- Keep invalid date ranges from running silently.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/run`

Targeted checks:
- Missing or invalid dates are explained next to the relevant field.
- Run Report remains disabled until required date filters are valid.

### Task 8 - Make The Report Catalog Useful

- Redesign the catalog as a useful list or card/table surface with report name, category, description, required filters, last run, favorite/star, availability, and run action.
- Avoid showing an empty catalog table under validation errors.
- Support search/filtering by report category and common report name.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`

Targeted checks:
- Report catalog helps users choose a report without technical keys.
- Catalog empty, denied, loading, and failed states are clear and route-safe.

### Task 9 - Add Saved Report Presets

- Add saved filter presets for repeat reporting workflows.
- Support naming, updating, deleting, ownership, optional sharing, and last-used metadata.
- Keep presets permission-aware and company-scoped.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/presets`
- API: `POST /api/finance/reports/presets`
- API: `PATCH /api/finance/reports/presets/:preset_id`
- API: `DELETE /api/finance/reports/presets/:preset_id`

Targeted checks:
- Saved presets restore report, filters, format, and visibility state.
- Cross-company preset access is blocked.

### Task 10 - Make Run History First-Class

- Add a run history surface with report, run time, actor, filters summary, status, duration, export availability, download action, rerun action, and route-safe failure reason.
- Support empty, loading, running, failed, expired, restricted, and complete states.
- Keep restricted fields redacted in history and replay.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/runs`
- API: `GET /api/finance/reports/runs/:run_id`
- API: `POST /api/finance/reports/runs/:run_id/rerun`

Targeted checks:
- Run history is useful without raw API copy.
- Failed run reasons are business-readable and do not expose SQL, stack traces, credentials, tokens, or provider payloads.

### Task 11 - Add Clear Report Run State Model

- Define and display clear report states: Ready, Missing Required Filters, Permission Denied, Export Restricted, Running, Failed, Complete, Expired, and Retained.
- Make state transitions visible without confusing disabled controls.
- Use consistent state labels across catalog, filter panel, metadata, run history, exports, and inspector.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/run`
- API: `GET /api/finance/reports/runs/:run_id`

Targeted checks:
- Every state has clear copy and expected actions.
- Disabled and restricted states fail closed without hidden partial work.

### Task 12 - Apply Reporting Visual Density And Spacing Pass

- Reduce excessive bordered rectangles, tall panels, large empty areas, and table-like metadata chrome.
- Tighten form spacing, tab/button sizing, catalog rows, metadata rows, and run history rows.
- Keep contrast, focus states, readable text, and minimum target sizes intact.

Routes:
- Browser: `/reporting`

Targeted checks:
- First viewport focuses on report selection and run workflow.
- No text overlaps, clipped labels, nested cards, or inaccessible hit targets.

### Task 13 - Define Responsive Reporting Behavior

- Define layout behavior for desktop, laptop, narrow, tablet, and mobile-adjacent widths.
- Collapse metadata below filters or into a drawer on tight widths.
- Avoid double-scroll traps between sidebar, main content, metadata, catalog, and run history.
- Preserve focus and form state when drawers or panels open and close.

Routes:
- Browser: `/reporting`

Targeted checks:
- Responsive Reporting layout is usable without overlapping panels or inaccessible controls.
- Metadata and run history remain reachable on narrow widths.

### Task 14 - Rename Technical Labels For Operators

- Replace technical labels such as Key, raw source identifiers, and implementation labels with business-readable labels.
- Use labels such as Data Source, Required Dates, Available Exports, Access, Last Run, Owner, and Retention.
- Keep technical IDs visible only in support/admin diagnostics.

Routes:
- Browser: `/reporting`

Targeted checks:
- Normal users do not see report keys, raw route names, or implementation identifiers unless support mode is active.
- Labels remain consistent across catalog, metadata, filters, run history, and exports.

### Task 15 - Add Useful Empty And Incomplete States

- Add useful states when no report is selected, filters are incomplete, catalog is empty, run history is empty, exports are unavailable, or permissions are denied.
- Avoid showing large empty tables below validation errors.
- Provide next actions such as Select Report, Clear Filters, Save Preset, Run Report, or Request Access where appropriate.

Routes:
- Browser: `/reporting`

Targeted checks:
- Empty and incomplete states are business-readable, actionable, and route-safe.
- No fake/demo report rows are added.

### Task 16 - Add Reporting Interaction Accessibility QA

- Verify keyboard report selection, date shortcuts, filter controls, Run Report, export actions, run history, rerun, saved presets, metadata drawer, focus restore, escape behavior, and screen-reader announcements for async updates.
- Add accessible names for icon buttons and status chips.
- Keep reduced-motion, high-contrast, and zoom behavior usable.

Routes:
- Browser: `/reporting`

Targeted checks:
- Interaction accessibility covers normal, empty, incomplete, loading, running, failed, denied, restricted, export-ready, expired, and retained states.

### Task 17 - Define Report Builder And Custom Report Policy

- Decide whether users can create custom reports, clone existing reports, or only run fixed catalog reports.
- If custom reports are allowed, define permissions, allowed data sources, safe fields, validation, approval, versioning, and audit.
- If custom reports are not allowed, make that limitation clear in the catalog and support runbook.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`
- API: custom report routes only if explicitly implemented and documented.

Targeted checks:
- Custom report behavior is explicit and cannot bypass source, permission, redaction, or audit policy.

### Task 18 - Add Report Categories And Navigation

- Group reports into business categories such as Finance, Operations, Customers, Carriers, Loads, Compliance, Exceptions, and Executive.
- Add category filtering, search, favorites, and recently used reports.
- Keep category labels business-readable and permission-aware.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`

Targeted checks:
- Report catalog is navigable without knowing technical report keys.
- Restricted categories are hidden or safely disabled by permission.

### Task 19 - Add Preview Before Export

- Add a safe preview or sample result before exporting large reports.
- Show row count, selected columns, filter summary, redaction state, and export risk where available.
- Prevent large or restricted exports from running without review.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/run`
- API: `GET /api/finance/reports/runs/:run_id`
- API: `POST /api/finance/reports/runs/:run_id/export`

Targeted checks:
- Preview never leaks restricted fields.
- Large and restricted exports require an explicit review step.

### Task 20 - Add Column Selection Per Report

- Allow users to choose visible and exported columns where report policy allows.
- Define required, optional, restricted, hidden, and calculated columns per report.
- Persist column choices in presets when allowed.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`
- API: `GET /api/finance/reports/presets`
- API: `POST /api/finance/reports/presets`

Targeted checks:
- Restricted columns cannot be selected or exported without permission.
- Column order, labels, and export behavior remain stable.

### Task 21 - Add Scheduled Reports

- Add scheduled report runs with recurrence, timezone, recipients, delivery format, owner, and failure handling.
- Support pause, resume, edit, delete, run now, and schedule audit.
- Enforce recipient permissions and export governance.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/schedules`
- API: `POST /api/finance/reports/schedules`
- API: `PATCH /api/finance/reports/schedules/:schedule_id`
- API: `DELETE /api/finance/reports/schedules/:schedule_id`

Targeted checks:
- Scheduled reports cannot send restricted data to unauthorized recipients.
- Timezone, recurrence, and failure behavior are explicit.

### Task 22 - Add Subscriptions And Alerts

- Add subscriptions for report-ready, failed, threshold-exceeded, anomaly, and export-expiring events.
- Support user, team, and role-based subscriptions where policy allows.
- Preserve notification audit and unsubscribe behavior.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/subscriptions`
- API: `POST /api/finance/reports/subscriptions`
- API: `PATCH /api/finance/reports/subscriptions/:subscription_id`
- API: `DELETE /api/finance/reports/subscriptions/:subscription_id`

Targeted checks:
- Subscriptions respect company scope, permissions, and redaction.
- Alert thresholds and anomaly definitions are documented per report.

### Task 23 - Improve Long-Running Report UX

- Add queued, running, progress, canceling, canceled, timed-out, failed, and complete states for expensive reports.
- Show safe progress details without exposing SQL, stack traces, or raw execution internals.
- Support cancel and rerun where backend policy allows.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/runs/:run_id`
- API: `POST /api/finance/reports/runs/:run_id/cancel`
- API: `POST /api/finance/reports/runs/:run_id/rerun`

Targeted checks:
- Long-running reports do not freeze the UI.
- Cancel/rerun behavior is permissioned, audited, and idempotent.

### Task 24 - Add Export File Management

- Add export retention, download expiry, revoke download, regenerate export, and download audit.
- Show file format, size, generated timestamp, expiry, actor, and redaction state.
- Prevent expired or revoked downloads from succeeding.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/exports`
- API: `GET /api/finance/reports/exports/:export_id/download`
- API: `POST /api/finance/reports/exports/:export_id/revoke`
- API: `POST /api/finance/reports/exports/:export_id/regenerate`

Targeted checks:
- Export downloads are permissioned, audited, expirable, revocable, and redacted.

### Task 25 - Add Sensitive Export Review

- Require approval or review for high-risk exports, restricted fields, bulk exports, external recipients, unusually large row counts, or cross-functional datasets.
- Show risk reasons and approval status before export.
- Preserve reviewer, decision, reason, timestamp, and audit evidence.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/runs/:run_id/export-review`
- API: `POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve`
- API: `POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject`

Targeted checks:
- High-risk exports cannot bypass review.
- Review output is stable, permissioned, and audit-backed.

### Task 26 - Add Sharing And Permissions UX

- Support sharing presets, report runs, and exports with users, teams, or roles where policy allows.
- Show owner, shared-with, inherited permissions, expiration, and access review state.
- Add revoke sharing and transfer ownership behavior.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/shares`
- API: `POST /api/finance/reports/shares`
- API: `PATCH /api/finance/reports/shares/:share_id`
- API: `DELETE /api/finance/reports/shares/:share_id`

Targeted checks:
- Sharing cannot expose restricted fields or cross-company data.
- Revoked sharing immediately blocks access.

### Task 27 - Surface Metric Definitions In The UI

- Add a metric glossary/source lineage drawer for each report.
- Show business definition, calculation rule, source tables or systems, freshness, owner, and caveats.
- Keep raw SQL and implementation details hidden from normal users.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`
- API: `GET /api/finance/reports/:report_key/metrics`

Targeted checks:
- Users can understand metric meaning without opening docs.
- Metric definitions do not expose raw SQL or restricted internals.

### Task 28 - Add Reconciliation And Trust Indicators

- Show last reconciled timestamp, source freshness, row counts, variance warnings, source cutoff, and confidence state.
- Add warning states for stale data, partial source availability, or reconciliation drift.
- Preserve support-safe details for investigating trust issues.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/runs/:run_id`
- API: `GET /api/finance/reports/reconciliation`

Targeted checks:
- Users can see whether a report is fresh, reconciled, partial, stale, or suspect.
- Trust indicators are business-readable and do not expose raw internals.

### Task 29 - Add Drilldown From Report Rows

- Allow permitted users to open related loads, invoices, customers, carriers, documents, or audit records from report rows.
- Use route-backed links with permission checks and redaction.
- Preserve row context when navigating out and back.

Routes:
- Browser: `/reporting`
- Related browser routes: `/loads`, `/customers`, `/carriers`, `/documents`, finance detail routes where available.
- API: `GET /api/finance/reports/runs/:run_id`

Targeted checks:
- Drilldown links only appear when the user has access.
- Cross-company and restricted drilldowns are blocked safely.

### Task 30 - Add Audit Timeline Per Report Run

- Show run created, filters used, report executed, export generated, export downloaded, shared, revoked, retained, expired, rerun, canceled, and failed events.
- Keep audit timeline redacted and permissioned.
- Include actor, timestamp, route/action, correlation id, and safe reason where available.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/runs/:run_id/audit`

Targeted checks:
- Report run audit is complete enough for support and compliance review.
- Audit output never exposes credentials, tokens, SQL, stack traces, or restricted values.

### Task 31 - Add Failure Recovery Actions

- Add Retry, Rerun With Same Filters, Edit Filters, Contact Support, Copy Support ID, and Download Safe Error Summary where appropriate.
- Keep recovery actions permissioned and idempotent.
- Ensure support IDs correlate to audit/diagnostic records without exposing internals.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/runs/:run_id/retry`
- API: `POST /api/finance/reports/runs/:run_id/rerun`
- API: `GET /api/finance/reports/runs/:run_id/error-summary`

Targeted checks:
- Failed reports give safe next actions.
- Recovery does not duplicate billable or exported artifacts without idempotency.

### Task 32 - Add Data Freshness And Cutoff Handling

- Show accounting cutoff, timezone, as-of timestamp, source refresh timestamp, closed-period status, and period lock rules.
- Block or warn on reports that cross closed-period or incomplete-source boundaries.
- Preserve historical run context.

Routes:
- Browser: `/reporting`
- API: `POST /api/finance/reports/run`
- API: `GET /api/finance/reports/runs/:run_id`

Targeted checks:
- Users can tell what time period and data freshness a report represents.
- Closed-period and incomplete-source rules are enforced consistently.

### Task 33 - Add Print And PDF Layout QA

- Ensure PDF and print exports include headers, footers, page numbers, report title, filters summary, generated timestamp, actor/company, totals, and branding.
- Verify multi-page table behavior, page breaks, repeated headers, and redacted fields.
- Keep PDF output a valid PDF file.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/exports/:export_id/download`

Targeted checks:
- PDF/print output is readable, branded, paginated, and redacted.
- Restricted fields are not present in PDF output without permission.

### Task 34 - Improve CSV And XLSX Usability

- Standardize column order, header names, date formats, currency formats, totals, encoding, file names, sheet names, and metadata sheets.
- Ensure XLSX exports are valid XLSX files, not renamed CSV.
- Include filter summary and generated metadata where policy allows.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/exports/:export_id/download`

Targeted checks:
- CSV opens cleanly in spreadsheet tools.
- XLSX is a valid workbook with stable sheets, headers, formatting, and redaction.

### Task 35 - Add Report Ownership And Support Metadata

- Assign each report an owner, steward, approver, SLA, support contact, escalation path, and deprecation policy.
- Surface owner/support metadata in the report metadata panel where useful.
- Keep internal support notes permission-gated.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`

Targeted checks:
- Every report has owner, steward, approver, SLA, support contact, and deprecation policy.
- Support metadata does not expose private notes to normal users.

### Task 36 - Add Governed Report Versioning And Deprecation

- Add report version history, replacement report, migration notes, compatibility window, deprecation warning, and retirement state.
- Preserve historical run behavior by report version.
- Prevent breaking changes without owner approval and route documentation.

Routes:
- Browser: `/reporting`
- API: `GET /api/finance/reports/catalog`
- API: `GET /api/finance/reports/:report_key/versions`

Targeted checks:
- Users receive clear deprecation and replacement guidance.
- Historical runs preserve the report version used at execution time.

### Task 37 - Add Credit Memo Workflow Coverage

- Add credit memo create, approve, apply, void, and audit workflows where Accounting and Reporting intersect.
- Tie credit memos to invoices, customers, disputes, payments, AR aging, statements, and closed-period rules.
- Preserve credit memo visibility in report catalog, report runs, exports, and drilldowns.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/credit-memos`
- Related API: `POST /api/finance/accounting/credit-memos`
- Related API: `POST /api/finance/accounting/credit-memos/:credit_memo_id/apply`

Targeted checks:
- Credit memo reporting is permissioned, redacted, audited, and closed-period aware.

### Task 38 - Add Customer Statement Workflow Coverage

- Add customer statement generation by customer and date range.
- Include open invoices, payments, credits, aging, disputes, statement balance, generated timestamp, and statement actor.
- Support PDF/export visibility and retention rules.

Routes:
- Browser: `/reporting`
- Related API: `POST /api/finance/accounting/statements`
- Related API: `GET /api/finance/accounting/statements/:statement_id`
- Related API: `GET /api/finance/accounting/statements/:statement_id/download`

Targeted checks:
- Customer statements are company-scoped, permissioned, redacted, and reconcile to AR totals.

### Task 39 - Add Dunning And Collections Cadence Coverage

- Add reporting visibility for automated reminder stages, templates, promised-pay tracking, escalation, pause rules, and customer contact history.
- Show collections cadence state in AR, aging, customer, and overdue reports.
- Preserve permissioned collections notes and communication history.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/collections`
- Related API: `GET /api/finance/accounting/customers/:customer_id/collections`

Targeted checks:
- Collections cadence reporting is route-backed, permissioned, and safe for restricted notes.

### Task 40 - Add Tax And Fee Governance Coverage

- Add explicit tax/fee handling to accounting reports and exports.
- Define unsupported, exempt, taxable, fee-included, fee-excluded, jurisdiction, and fail-closed states.
- Keep unsupported tax/fee behavior visible to operators without partial or ambiguous totals.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/tax-fee-policy`

Targeted checks:
- Tax/fee reporting fails closed when unsupported or ambiguous.
- Exemption and jurisdiction states are preserved in report output where policy allows.

### Task 41 - Add Multi-Currency Accounting Policy Coverage

- Define USD-only or supported multi-currency behavior for invoices, payments, statements, exports, PDFs, and accounting sync reports.
- If multi-currency is supported, include FX source, FX timestamp, conversion policy, rounding policy, and historical rate snapshot.
- If unsupported, expose stable unsupported-currency states.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/currency-policy`

Targeted checks:
- Accounting reports do not mix currencies silently.
- FX or unsupported-currency behavior is stable, auditable, and export-safe.

### Task 42 - Add Revenue Recognition And Accrual Boundary Coverage

- Clarify invoice date, service date, ship date, delivery date, closeout date, accounting period, and revenue recognition rules in accounting reports.
- Show accrual boundary and period assignment in AR, revenue, invoice, and closeout reports.
- Preserve historical period context for reruns.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/revenue-recognition-policy`

Targeted checks:
- Revenue/accrual reports show the date basis and period policy used.
- Closed-period and historical rerun behavior are consistent.

### Task 43 - Add GL Coding And Account Mapping Coverage

- Add GL account, department, cost center, entity, location, product/service code, and external accounting code visibility where permission allows.
- Map invoice line items, adjustments, credits, payments, and write-offs to accounting dimensions.
- Preserve redaction and export governance for internal accounting mappings.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/gl-mapping`

Targeted checks:
- GL/account mapping reports are permissioned and reconcile to exported accounting data.

### Task 44 - Add Invoice Numbering Policy Coverage

- Document and expose company-scoped invoice numbering policy in reporting where relevant.
- Include prefixes, gaps, manual overrides, collision handling, voided invoice behavior, external numbering, and audit state.
- Surface numbering exceptions in data quality and audit reports.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/invoice-numbering-policy`

Targeted checks:
- Invoice numbering exceptions are visible without exposing cross-company data.

### Task 45 - Add Customer Billing Profile Coverage

- Add reporting visibility for customer terms, billing contact, delivery method, invoice format, PO requirements, required documents, dispute contact, credit hold, and portal visibility.
- Surface missing/invalid billing profile fields in readiness and data quality reports.
- Keep restricted contacts and internal notes permissioned.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/customers/:customer_id/billing-profile`

Targeted checks:
- Billing profile reports explain invoice blockers and customer-specific requirements.

### Task 46 - Add Remittance And Payment Instruction Coverage

- Add ACH, wire, check, lockbox, remittance email, masked bank detail, and remittance instruction visibility policy to reporting.
- Ensure PDFs, statements, exports, and portal reports use approved visibility rules.
- Keep bank details masked and permissioned.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/remittance-policy`

Targeted checks:
- Remittance reporting never exposes unmasked banking data to unauthorized users.

### Task 47 - Add Adjustment Approval Workflow Coverage

- Add reporting coverage for write-offs, discounts, rebills, corrections, tax changes, closed-period changes, and manual line item edits.
- Include approval state, approver, reason, amount, source invoice, and audit evidence.
- Keep adjustment queues and history exportable where permission allows.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/adjustments`

Targeted checks:
- Adjustment approval reports cannot hide pending or rejected governed changes.

### Task 48 - Add Rebill And Revised Invoice Flow Coverage

- Add reporting support for void-and-reissue, corrected invoice, revised invoice, revision history, customer communication, and external accounting sync reversal.
- Preserve original invoice and revision lineage.
- Surface rebill state in invoice, AR, customer, dispute, and audit reports.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/invoices/:invoice_id/revisions`

Targeted checks:
- Revised invoice reports preserve lineage and do not double-count original and replacement invoices.

### Task 49 - Add Refund Workflow Coverage

- Add reporting visibility for customer overpayment, unapplied cash refund, refund approval, method, status, GL impact, and audit.
- Connect refunds to payment, customer, AR, statement, and reconciliation reports.
- Keep payment method details redacted.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/refunds`
- Related API: `POST /api/finance/accounting/refunds`

Targeted checks:
- Refund reporting is permissioned, audited, and reconciles to AR/payment state.

### Task 50 - Add Customer Portal Exposure Coverage

- Add reporting coverage for customer portal invoice list, PDF download, payment status, disputes, statement download, and restricted field rules.
- Include portal visibility state and access audit where available.
- Ensure portal-facing reports cannot expose internal-only accounting fields.

Routes:
- Browser: `/reporting`
- Related API: customer portal invoice/report routes where implemented.

Targeted checks:
- Portal exposure reports clearly show what customers can and cannot see.

### Task 51 - Add Accounting Dashboard Coverage

- Add dashboard reporting for AR summary, aging totals, overdue trend, dispute exposure, cash applied today, billing blockers, sync failures, collections queue, and high-risk exports.
- Keep dashboard metrics source-backed and reconciled to accounting reports.
- Add drilldowns to underlying invoices, payments, disputes, and sync failures where permitted.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/dashboard`

Targeted checks:
- Dashboard numbers reconcile to route-backed accounting reports.

### Task 52 - Add Accounting Data Quality Queue Coverage

- Add reporting for missing customer terms, missing billing contact, invalid invoice address, missing documents, mismatched totals, duplicate candidates, failed sync, stale invoices, and closed-period conflicts.
- Include issue owner, severity, age, safe next action, and affected record route.
- Keep support-only details redacted.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/data-quality`

Targeted checks:
- Data quality reports are actionable and do not expose raw diagnostics.

### Task 53 - Add Load Closeout Dependency Coverage

- Show the relationship between load closeout and invoice readiness in accounting reports.
- Include closeout state, blockers, required documents, rating snapshot, accounting period, and safe next action.
- Block or flag reports that treat non-closeout-ready loads as invoice-ready.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/loads/:load_id/billing-readiness`

Targeted checks:
- Invoice readiness reporting aligns with load closeout policy.

### Task 54 - Add Reconciliation Workspace Coverage

- Add reporting coverage for TMS invoice/payment data compared to external accounting system records.
- Identify mismatches, missing external IDs, stale sync, failed sync, duplicate external records, amount variance, and status variance.
- Support retry/reconcile links where permission allows.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/sync/reconciliation`

Targeted checks:
- Reconciliation reports are support-safe, permissioned, and audit-backed.

### Task 55 - Add Accounting Notification Center Coverage

- Add reporting visibility for billing ready, invoice sent, payment applied, dispute opened, sync failed, overdue, promised-pay missed, approval needed, and export-ready notifications.
- Include notification owner, route, state, delivery channel, and audit state.
- Keep notification preferences and restricted recipients permissioned.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/notifications`

Targeted checks:
- Notification reports are tenant-scoped and do not reveal unauthorized recipients.

### Task 56 - Add Role-Based Accounting Views Coverage

- Add reporting views for AR clerk, billing specialist, accounting manager, collections, controller, support, and read-only executive roles.
- Tailor visible metrics, actions, restricted fields, exports, and diagnostics by role.
- Preserve least-privilege defaults.

Routes:
- Browser: `/reporting`
- Related API: `GET /api/finance/accounting/role-views`

Targeted checks:
- Role-based accounting reports and dashboards match backend permissions and redaction policy.
