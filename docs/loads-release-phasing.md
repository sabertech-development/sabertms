# Loads Release Phasing

This document defines Loads release phasing for the first production release cut scope. It marks what must ship in v1, what blocks release, and what can remain later hardening without weakening core dispatcher workflows.

## scope: v1 required

- Authenticated, company-scoped Loads list and detail reads through `GET /api/loadboard/loads` and `GET /api/loadboard/loads/:id`.
- Load creation through `POST /api/loadboard/loads` with required customer, lane, schedule, equipment, rate, and reference validation.
- Status lifecycle updates through `PATCH /api/loadboard/loads/:id/status` with audit events, permission checks, CSRF protection, and optimistic conflict handling.
- Dispatcher table, detail inspector, saved filters, visible empty/error states, and no demo or placeholder rows.
- Events, notes, tracking, document readiness, accounting readiness, and exception indicators on the Loads workflow surface.
- STLoads handoff through `POST /api/loadboard/stloads/push?load_id={load_id}` with retryable failure state, audit evidence, and no duplicate external side effects.
- Document review through `GET /api/loadboard/loads/:id/documents` and related document mutation routes required by dispatch, billing, and compliance.
- Export, pagination, sorting, route documentation, production indexes, migration rollback docs, and smoke-test coverage for the route family.

## scope: v1 blocker

- Failed backend or frontend tests for Loads list, detail, create, update, documents, STLoads handoff, auth, tenant isolation, or route documentation coverage.
- Missing `apiroutes.md` coverage for any route used by the Loads tab.
- Broken auth, missing permissions, weak CSRF enforcement, cross-company data exposure, or unsafe operator input.
- Unverified migrations, missing rollback path, failed query-plan evidence, or unbounded list/export behavior.
- Broken `GET /api/loadboard/loads`, `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `GET /api/loadboard/loads/:id/documents`, or `POST /api/loadboard/stloads/push?load_id={load_id}`.
- Demo data, placeholder records, verbose training copy, or UI states that hide production failures.
- Missing feature degradation behavior for accounting, STLoads, documents, attachments, or print-output dependencies.
- Failed local smoke check, failed Code Engine smoke check, missing monitoring owner, missing incident rollback path, or missing production signoff.

## scope: later hardening

- Advanced lane optimization, predictive ETA models, automated carrier recommendation, nonessential bulk automation, and deeper BI analytics.
- Richer print/PDF template editing, custom workflow builders, expanded EDI automation, and customer-specific dashboard variants.
- Additional keyboard shortcuts, dense power-user personalization, and noncritical visual polish after core workflows are stable.
- Automated republish policies beyond safe manual STLoads handoff and recovery.
- Additional external integrations that are not required for the first production Loads workflow.

## first production release cut scope

The first production release includes the authenticated Loads tab, company-scoped list and detail reads, load creation, status lifecycle updates, document readiness, core events/notes/tracking/accounting indicators, STLoads push handoff, exports, required route documentation, rollback documentation, migration safety checks, and smoke-test evidence.

The first production release excludes later hardening items unless they are already complete and verified without increasing release risk. Any excluded hardening item must leave the v1 workflow usable, auditable, and honest about unavailable capabilities.

## Route impact

Loads release phasing adds no backend route. It defines release scope and production gates for existing and planned Loads route families:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/notes`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
