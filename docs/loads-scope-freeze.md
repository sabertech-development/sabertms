# Loads Scope Freeze

Date: 2026-06-17
Owner: Loads release owner
Status: frozen

## Freeze Decision

Loads feature scope is frozen after completion of the broader Loads production surface, including route-backed lifecycle, list, detail, new load, stops, carrier assignment, rate confirmation, accessorials, exceptions, appointments, generated documents, bulk operations, conflict handling, visibility and redaction, financial readiness, tracking readiness, STLoads readiness, audit timeline, filters and search, export review, route failure matrix, visual contract, templates, draft recovery, amendments, cancellation, closeout, reference governance, commodity and equipment validation, customer and facility rules, messaging and notifications, claims and OS&D, retention and legal hold, analytics, import quality, customer portal contract, tablet verification, and final production acceptance gate.

No additional Loads feature work should be added to the frozen release unless it is classified as one of:

- production blocker
- security or tenant-isolation fix
- authentication, permission, CSRF, idempotency, or concurrency fix
- data-loss, audit, export, import, document, tracking, accounting, STLoads-safety, or compliance fix
- migration checksum, rollback, visual-regression, accessibility, performance, or live-stability fix

Load Boards remains frozen separately. This Loads freeze includes the broader `/loads` and `/loads/new` workflows and the load-owned API routes that support them. STLoads remains the load board of record, and Saber TMS must not mutate STLoads outside the documented handoff routes.

## Freeze Evidence

Fresh verification completed for this freeze record:

- `cargo test -p broker-frontend loads_final_production_acceptance_gate_passes_with_current_complete_evidence` - passed
- Deployed `GET /loads` - returned `200`
- Deployed unauthenticated `GET /api/loadboard/loads?limit=1` - returned `401`
- `git status --short` - clean before freeze edits

Release evidence:

- `docs/loads-production-readiness-checklist.md`
- `docs/loads-production-blockers.md`
- `docs/loads-production-signoff-checklist.md`
- `docs/loads-final-production-acceptance-gate.md`
- `docs/loads-acceptance-criteria.md`
- `docs/loads-post-deploy-smoke-test.md`
- `docs/loads-rollback-procedure.md`
- `docs/loads-route-failure-matrix.md`
- `docs/loads-browser-support.md`
- `docs/loads-tablet-dispatcher-verification.md`
- `docs/loads-wcag-target.md`
- `docs/loads-performance-budgets.md`
- `docs/loads-csv-export.md`
- `docs/loads-import-validation.md`
- `docs/loads-idempotency.md`
- `docs/loads-multi-user-conflict-behavior.md`
- `docs/loads-legal-hold.md`
- `docs/loads-retention-policy.md`
- `docs/loads-stloads-contract-tests.md`
- `scripts/loads-post-deploy-smoke.ps1`
- `apiroutes.md`

## Frozen Browser Routes

Frozen Loads browser routes:

- `/loads`
- `/loads/new`
- `/loads/:load_id`
- `/loads/:load_id/documents`
- `/loads/:load_id/accounting`

## Frozen API Route Families

Frozen Loads route families include:

- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `POST /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `PATCH /api/loadboard/loads/:id/status`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/audit-timeline`
- `GET /api/loadboard/loads/:id/documents`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads/export/review`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/loads/import/validate/error-report`
- `GET /api/loadboard/loads/templates`
- `POST /api/loadboard/loads/templates/:template_id/create-load`
- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/:id/tracking/readiness`
- `GET /api/loadboard/loads/:id/financial-readiness`
- `GET /api/loadboard/loads/:id/stloads/readiness`
- `GET /api/loadboard/loads/:id/conflicts`
- `POST /api/loadboard/loads/:id/conflicts/:conflict_id/resolve`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`

## Frozen Capability Surface

Frozen Loads capabilities include:

- company-scoped Loads list, filters, sorting, pagination, saved views, export review, selected-row preservation, and dense operator UI states
- reload-safe detail route, inspector hydration, events, audit timeline, documents, attachments, notes, tracking, accounting, financial readiness, STLoads readiness, and customer portal contract
- New Load manual entry, customer/location/carrier lookup, templates, tender intake, draft recovery, import validation, generated documents, duplicate detection, required references, commodity/equipment validation, customer defaults, and safe create behavior
- lifecycle transitions, required-field gates, status update, bulk preview and confirmed actions, conflict detection, stale-row handling, cancellation, closeout, accessorials, appointments, exceptions, claims and OS&D, rate confirmation, and carrier assignment
- permission gating, tenant isolation, CSRF/idempotency on mutations, concurrency checks where required, rate limiting, audit evidence, redaction, no demo rows, no placeholder records, no raw API labels, no blank-screen behavior, and STLoads handoff boundaries

## Freeze Blockers

Scope freeze is broken if any of the following occurs:

- Loads route documentation in `apiroutes.md` becomes stale.
- Loads final production acceptance evidence becomes stale, incomplete, ownerless, or inconsistent with implemented route inventory.
- A visible Loads action has no route-backed behavior or safe disabled state.
- A Loads mutation bypasses auth, company scope, permission, CSRF where required, idempotency where required, concurrency checks where required, rate limiting, validation, or sanitized audit evidence.
- A Loads read, export, import, document, tracking, accounting, customer portal, bulk, conflict, STLoads, or generated-document workflow leaks restricted data.
- Demo rows, placeholder records, static production rows, fake provider state, credentials, tokens, SQL errors, stack traces, private notes, margin, cost, raw provider payloads, or cross-company data appear in operator-facing Loads UI or evidence.
- Saber TMS writes directly to STLoads database tables or mutates STLoads board state outside documented handoff routes.
- A new Loads API route or browser route is added without updating `apiroutes.md` and this freeze evidence.

## API Impact

This scope freeze adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy action.

STLoads remains the load board of record.
