# Finance Reporting Production Readiness

This document records Reporting production readiness for `/reporting` and `/api/finance/reports`. The readiness gate covers UI, API, report math, export formats, redaction, audit, governance, retention, legal hold, observability, performance, accessibility, post-deploy smoke, and release owner signoff.

## Route Inventory

- Browser route: `/reporting`
- Catalog: `GET /api/finance/reports`
- Report detail: `GET /api/finance/reports/:report_key`
- Run report: `POST /api/finance/reports/:report_key/run`
- Run detail: `GET /api/finance/reports/runs/:run_id`
- Export run: `GET /api/finance/reports/runs/:run_id/export`
- Permissions: `finance.reporting.read`, `finance.reporting.run`, `finance.reporting.export`, `finance.reporting.restricted`, `finance.reporting.admin`, and `finance.reporting.audit_review`.

## Governance Controls

- Required role matrix: `docs/finance-reporting-role-matrix.md`
- Permission boundary: `finance.reporting.restricted` is not granted by broad non-finance roles.
- Restricted report keys: `load_revenue`, `carrier_cost`, `margin_summary`, and `fuel_ifta`.
- Audit reviewer role can inspect governance evidence without restricted finance values.

## Retention And Legal Hold

- Retention class: `finance_report_run_7y`
- Retention period: 2555 days
- Durable fields: `retention_class`, `purge_eligible_after`, `legal_hold_active`, `legal_hold_reason`, `legal_hold_placed_at`, `legal_hold_placed_by_user_id`, `legal_hold_released_at`, and `legal_hold_released_by_user_id`
- Purge is blocked while retention is active or `legal_hold_active=true`.
- Export is blocked for runs with expired status, `expired_by_policy=true`, or `expires_at` in the past.
- Reporting v1 exposes no purge, retention override, legal-hold placement, or legal-hold release mutation route.

## Audit Evidence

Current route audit operations include `finance_report_catalog_read`, `finance_report_detail_read`, `finance_report_run`, `finance_report_export`, `finance_report_export_denied`, and `finance_report_permission_denied`.

Reserved governance audit operations for any future governed mutation are `finance_report_purge_evaluated`, `finance_report_purge_denied`, `finance_report_retention_override`, `finance_report_legal_hold_placed`, and `finance_report_legal_hold_released`.

Audit evidence must include route, company scope, actor, report key or run id, correlation id, operation, outcome, and redacted filters. It must not include raw SQL, stack traces, provider payloads, credentials, tokens, cookies, unrestricted filters, or private finance values.

## Stable Errors

Reporting routes must return only stable, operator-safe error codes: `authentication_required`, `missing_company_scope`, `forbidden`, `finance_csrf_required`, `finance_idempotency_required`, `finance_report_idempotency_conflict`, `finance_report_not_found`, `finance_report_run_not_found`, `finance_report_invalid_date_range`, `finance_report_date_range_too_broad`, `finance_report_restricted`, `finance_report_export_not_permitted`, `finance_report_export_format_unsupported`, `finance_report_expired_export_blocked`, `finance_report_rate_limited`, `finance_report_timeout`, `finance_report_row_limit_exceeded`, `finance_report_source_row_limit_exceeded`, `finance_report_run_failed`, `finance_report_export_failed`, `finance_report_audit_failed`, and `database_unconfigured`.

## Observability And Performance

- Every Reporting route records or returns `duration_ms`: `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `POST /api/finance/reports/:report_key/run`, `GET /api/finance/reports/runs/:run_id`, and `GET /api/finance/reports/runs/:run_id/export`.
- Report execution timeout: 15000 ms. Timeout returns `finance_report_timeout`.
- Standard slow-route alert threshold: 2000 ms with alert `finance_report_slow_routes`.
- Report-run slow alert threshold: 10000 ms with alert `finance_report_slow_runs`.
- Source row limit: 250000 source rows across loads, documents, audit, invoices, carrier payments, fuel transactions, and IFTA periods. Over-limit requests return `finance_report_source_row_limit_exceeded`.
- Output row limit: 5000 report rows. Over-limit requests return `finance_report_row_limit_exceeded`.
- Run route rate-limit bucket: `reporting_run`, returned as `finance_report_rate_limited`.
- Export route rate-limit bucket: `reporting_export`, returned as `finance_report_rate_limited`.
- Required alert names: `finance_report_run_failures`, `finance_report_export_failures`, `finance_report_audit_failures`, `finance_report_timeout_failures`, and `finance_report_redaction_denied_events`.

## Release Acceptance

- Route docs in `apiroutes.md` list all Reporting routes, permissions, stable errors, retention behavior, legal-hold behavior, and audit operations.
- `backend/migrations/0414_finance_reporting_hardening.sql` adds lifecycle, retention, legal-hold, purge eligibility, and supporting indexes.
- Backend static tests cover role isolation, legal-hold purge blockers, expired export denial, and run JSON governance fields.
- Backend static tests cover observability names, timeout/rate-limit wiring, source row limits, output row limits, and audit duration metadata.
- Frontend safe copy includes the expired-export blocker and does not expose backend debug text.
- No STLoads mutation route, IBM deployment route, external publication route, build step, deploy step, commit, or push is added by Reporting governance.

## Production Readiness Criteria

- UI: `/reporting` must render the Reporting workspace, report catalog, required filters, run history, run detail, export controls, unavailable state, permission-limited state, loading state, empty state, and operator-safe error state without blank pages, overlapping controls, raw route/debug text, SQL, stack traces, provider payloads, credentials, tokens, cookies, unrestricted filters, or private finance values.
- API: every Reporting route must enforce authenticated Saber session, company scope, route permission, stable errors, correlation id, bounded inputs, and company-scoped reads/writes.
- Report math: report snapshots must use documented authoritative source tables in `docs/finance-reporting-metric-dictionary.md`; row-count multiplier placeholder math is a release blocker.
- Export formats: Reporting v1 advertises `csv` only. `xlsx` and `pdf` must not be advertised until real workbook/PDF generation exists. Invalid or unsupported exports return `finance_report_export_format_unsupported`.
- Export file behavior: CSV exports must return `Content-Type`, `Content-Disposition`, and `X-SaberTMS-Redaction-State` headers. A mandatory export audit must complete before any export body is returned.
- Redaction: restricted fields `revenue_amount`, `cost_amount`, `margin_amount`, `margin_percent`, `fuel_amount`, `ifta_tax_due`, sensitive `filters`, and the `redacted_fields` evidence list must be redacted or populated consistently across catalog, run detail, run history, idempotency replay, export, logs, audit filters, and error responses unless the session has `finance.reporting.restricted`.
- Audit: export audit is mandatory before bytes are returned. Run, detail, catalog, denied export, permission denial, retention, and legal-hold evidence must never include raw result snapshots, SQL, stack traces, provider payloads, credentials, tokens, cookies, or private finance values.
- Governance: `docs/finance-reporting-role-matrix.md` owns least-privilege roles and confirms broad non-finance roles do not grant `finance.reporting.restricted`.
- Retention: run retention class is `finance_report_run_7y`, default retention is 2555 days, and purge eligibility must respect retention class and `purge_eligible_after`.
- Legal hold: `legal_hold_active=true` blocks purge eligibility and must be visible in run lifecycle metadata without exposing restricted finance values.
- Observability: alert names `finance_report_run_failures`, `finance_report_export_failures`, `finance_report_audit_failures`, `finance_report_timeout_failures`, `finance_report_redaction_denied_events`, `finance_report_slow_routes`, and `finance_report_slow_runs` must remain documented and searchable.
- Performance: run timeout is 15000 ms, source row limit is 250000, output row limit is 5000, run rate-limit tier is `reporting_run`, export rate-limit tier is `reporting_export`, and all Reporting routes must capture `duration_ms`.
- Accessibility: the Reporting browser smoke must cover direct navigation, no blank page, no raw route/debug text, no console panic, report catalog rendering, keyboard-reachable report selection and required filters, disabled Run Report state, run success with mocked backend data, permission-limited restricted report state, CSV export button permission behavior, and desktop/tablet/mobile layouts without overlapping controls.
- Release owner signoff: production readiness requires named owner signoff after static gate, browser E2E, backend reporting tests, frontend reporting tests, migration review, route doc review, and live smoke against a real company-scoped smoke account.

## Final Acceptance Checklist

- UI evidence: `/reporting` operators can select a report, enter required filters, run a report, inspect run detail, and request export without raw API calls.
- API evidence: all Reporting routes enforce authentication, company scope, permission, stable errors, correlation id, bounded inputs, and company-scoped storage.
- Data correctness evidence: every report uses authoritative source data from `docs/finance-reporting-metric-dictionary.md`, includes reconciliation fields, and has no placeholder math.
- Export evidence: every advertised export format is a valid file of that format; Reporting v1 advertises only CSV until real XLSX/PDF generation exists.
- Permission evidence: `finance.reporting.read`, `finance.reporting.run`, `finance.reporting.export`, `finance.reporting.restricted`, `finance.reporting.admin`, and `finance.reporting.audit_review` are mapped to least-privilege roles.
- Redaction evidence: restricted fields are redacted consistently across catalog, run detail, run history, idempotency replay, export, logs, audit filters, and error responses.
- Audit evidence: every export has mandatory audit evidence before bytes are returned, and denied export attempts record safe `finance_report_export_denied` evidence.
- Retention evidence: `finance_report_run_7y`, `purge_eligible_after`, and retention metadata are present in run lifecycle output.
- Legal hold evidence: `legal_hold_active=true` blocks purge eligibility and is visible in run lifecycle metadata without restricted values.
- Observability evidence: duration metadata, rate-limit tiers, timeout behavior, row limits, and alert names are documented and searchable.
- Performance evidence: run timeout, source row limit, output row limit, slow-route threshold, and run/export rate-limit tiers are documented.
- Accessibility evidence: browser smoke covers keyboard reachability and desktop/tablet/mobile non-overlap checks.
- Route docs evidence: `apiroutes.md` documents browser route, API routes, permissions, CSRF/idempotency, metrics, exports, redaction, stable errors, audit, retention, legal hold, smoke, and owner signoff.
- Smoke test evidence: static readiness gate passes, E2E smoke is available through `npm run test:reporting:e2e`, and post-deploy smoke is available through `scripts/finance-reporting-post-deploy-smoke.ps1`.
- Owner signoff evidence: release owner signoff includes release id, date, route results, export result, redaction state, failures, and confirmation that no unresolved Reporting blockers remain.

## Release Blockers

Production readiness is blocked by missing evidence, stale evidence, unresolved bugs, accepted risks without owner signoff, or deferred work that affects Reporting UI, API, data correctness, exports, permissions, redaction, audit, retention, legal hold, observability, performance, accessibility, route docs, smoke tests, or owner signoff.

Production readiness is blocked if any report still uses placeholder math, row-count multipliers, fake source data, demo report rows, or undocumented source lineage.

Production readiness is blocked if any advertised export format is invalid, if XLSX/PDF are advertised before real file generation exists, if CSV headers/body are malformed, or if header-only empty exports stop working.

Production readiness is blocked if export audit is not mandatory before bytes are returned, if denied export attempts are not audited, or if audit failures return export bodies.

Production readiness is blocked if restricted fields leak through catalog, run detail, run history, idempotency replay, export, logs, audit filters, or error responses.

Production readiness is blocked if live smoke has not been run against the deployed environment with a real company-scoped smoke account and sanitized evidence stored outside the repository.

## Static Gate

Run the dedicated static gate from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/finance-reporting-production-ready-check.ps1
```

The gate verifies docs, routes, stable errors, permissions, exports, redaction fields, readiness criteria, observability controls, package scripts, and smoke commands are documented. Package aliases:

- `npm run test:reporting:ready`
- `npm run test:reporting:e2e`
- `npm run test:e2e:post-deploy:reporting`

## Post-Deploy Smoke

Post-deploy smoke is documented in `docs/finance-reporting-post-deploy-smoke.md` and implemented by `scripts/finance-reporting-post-deploy-smoke.ps1`.

Live smoke uses environment-provided credentials only:

- `FINANCE_REPORTING_SMOKE_BASE_URL`
- `FINANCE_REPORTING_SMOKE_EMAIL`
- `FINANCE_REPORTING_SMOKE_PASSWORD`
- Optional `FINANCE_REPORTING_SMOKE_EXPECT_COMPANY`
- Optional `FINANCE_REPORTING_SMOKE_REPORT_KEY`
- Optional `FINANCE_REPORTING_SMOKE_DATE_FROM`
- Optional `FINANCE_REPORTING_SMOKE_DATE_TO`

The live smoke authenticates, verifies `GET /api/finance/reports`, runs one safe report only when the smoke account has `finance.reporting.run`, exports CSV only when the smoke account has `finance.reporting.export`, accepts permission-gated 403 only when responses are safe, and never writes credentials, cookies, tokens, exported private data, or raw report bodies into the repository.

## Required Release Evidence

- Commit: source commit or change identifier reviewed for release.
- Image/deploy id: deployed image, Code Engine revision, or environment deployment id.
- Migration set: applied migration list including `backend/migrations/0414_finance_reporting_hardening.sql` and rollback classification.
- Smoke role: smoke account role names and granted reporting permissions without recording credentials.
- Company scope: verified non-empty company from `GET /api/auth/session`.
- Route results: sanitized statuses for `/reporting`, `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `POST /api/finance/reports/:report_key/run`, `GET /api/finance/reports/runs/:run_id`, and `GET /api/finance/reports/runs/:run_id/export`.
- Export result: CSV status, content type, disposition headers, redaction state header, and row-count summary only.
- Redaction state: whether smoke ran with restricted or redacted visibility, with no private values captured.
- Failures: any failed route, console panic, blank page, unsafe 403, stale route docs, missing audit evidence, missing owner signoff, or accepted risk.
- Owner signoff: named finance/reporting owner approval with date, release id, and no unresolved Reporting blockers.
