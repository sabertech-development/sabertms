# Enterprise Production Tasks

This file is planning scope for Saber TMS production readiness across the customer shell, operations, loads, and related product surfaces. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

Command Center scope is frozen as of 2026-06-12. The freeze evidence is `docs/command-center-scope-freeze.md`; Command Center feature changes after this point require production-blocker, security, stenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, compliance, rollback, or live-stability classification.

Search scope is frozen as of 2026-06-13. The freeze evidence is `docs/search-scope-freeze.md`; Search feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, compliance, migration-checksum, rollback, or live-stability classification.

Dashboard scope is frozen as of 2026-06-16. The freeze evidence is `docs/dashboard-scope-freeze.md`; Dashboard feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, compliance, migration-checksum, rollback, visual-regression, accessibility, or live-stability classification.

Tasks scope is frozen as of 2026-06-16. The freeze evidence is `docs/tasks-scope-freeze.md`; Tasks feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, import, queue-workflow, compliance, migration-checksum, rollback, STLoads-safety, or live-stability classification.

Load Boards scope is frozen as of 2026-06-16. The freeze evidence is `docs/loadboards-scope-freeze.md`; Load Boards feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, data-loss, audit, export, webhook, provider-boundary, compliance, migration-checksum, rollback, STLoads-safety, visual-regression, accessibility, or live-stability classification.

Loads scope is frozen as of 2026-06-17. The freeze evidence is `docs/loads-scope-freeze.md`; Loads feature changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, concurrency, data-loss, audit, export, import, document, tracking, accounting, STLoads-safety, compliance, migration-checksum, rollback, visual-regression, accessibility, performance, or live-stability classification.

Starter TMS Build Load / New Load workflow scope is frozen as of 2026-06-18. The freeze evidence is `docs/starter-tms-scope-freeze.md`; Build Load workflow changes after this point require production-blocker, security, tenant-isolation, auth, permission, CSRF, idempotency, subscription-enforcement, data-loss, audit, observability, redaction, compliance, provider-boundary, migration-checksum, rollback, visual-regression, accessibility, responsive-layout, no-overlap, or live-stability classification. Later Starter product-shell tasks remain outside this Build Load workflow freeze until separately completed.

Loads planning coverage note:
- Loads is complete at the planning level and should not receive more Loads planning tasks unless implementation exposes a concrete production gap.
- Covered areas: real route-backed lifecycle, detail page, stops, carrier assignment, rate confirmation, accessorials, exceptions, appointments, generated documents, bulk operations, conflict handling, visibility/redaction, financial readiness, tracking readiness, STLoads readiness, audit timeline, filters/search, export review, route failure matrix, visual contract, templates, draft recovery, amendments, cancellation, closeout, reference governance, commodity/equipment validation, customer/facility rules, messaging/notifications, claims/OS&D, retention/legal hold, analytics, import quality, customer portal contract, tablet check, and final production gate.
- Do not add duplicate Loads tasks for these items; continue by implementing existing Loads defects or adding only newly discovered defects.
- Loads scope is now frozen by the separate Loads freeze decision. New Loads work must be classified under the freeze exception categories above before it is added.

## Starter TMS Production Readiness Tasks

These tasks cover the remaining work required before the Starter TMS customer shell can be considered production-ready. Complete each item end to end, remove the item when it is complete, update `apiroutes.md` with every browser/API route touched, and run focused frontend/backend tests for the item. Do not expose hidden Feature Library routes to normal customers unless the task explicitly enables a customer-safe handoff. Batches 01-08 make the Build Load / New Load workflow production-ready; Batches 09-16 cover the surrounding sellable Starter TMS product shell.

Starter TMS production-release status: ready for production-release review. Evidence is recorded in `docs/starter-tms-production-launch-gate.md`, `docs/starter-push-incident-runbook.md`, `docs/starter-production-seed-data-policy.md`, `scripts/starter-tms-live-smoke.ps1`, `scripts/starter-tms-launch-gate-check.ps1`, and `apiroutes.md` under `Starter Production Launch Gate`. This status assumes the focused Starter backend/frontend tests, launch-gate checker, live smoke checklist, and desktop/mobile browser smoke remain passing.
