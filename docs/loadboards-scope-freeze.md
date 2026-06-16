# Load Boards Scope Freeze

Date: 2026-06-16
Owner: Load Boards release owner
Status: frozen

## Freeze Decision

Load Boards feature scope is frozen after completion of the Load Boards v1 production surface, STLoads integration contract, posting lifecycle, webhook controls, emergency stop, provider outage handling, reconciliation, support diagnostics, export controls, visual contract, accessibility pass, production blockers, production signoff checklist, and post-deploy smoke documentation.

No additional Load Boards feature work should be added to the frozen release unless it is classified as one of:

- production blocker
- security or tenant-isolation fix
- authentication, permission, CSRF, or idempotency fix
- data-loss, audit, export, webhook, provider-boundary, or compliance fix
- migration checksum, rollback, STLoads-safety, accessibility, visual-regression, or live-stability fix

Loads remains a separate scope decision. Freezing Load Boards does not freeze the broader Loads module, generic load CRUD, carrier assignment, stops, appointments, claims, documents, tracking, financial readiness, templates, or customer portal work unless those workflows directly affect the `/load-boards` browser route or STLoads handoff boundary.

## Freeze Evidence

Fresh verification completed for this freeze record:

- `cargo test -p broker-backend load_boards -j1 -- --nocapture` - 114 passed
- `cargo test -p broker-frontend load_boards -j1 -- --nocapture` - 81 passed

Release evidence:

- `docs/loadboards-v1-production-scope.md`
- `docs/loadboards-ready-done-standards.md`
- `docs/loadboards-production-blockers.md`
- `docs/loadboards-production-signoff-checklist.md`
- `docs/loadboards-acceptance-criteria.md`
- `docs/loadboards-stloads-integration-contract.md`
- `docs/loadboards-posting-lifecycle.md`
- `docs/loadboards-webhook-security.md`
- `docs/loadboards-emergency-stop.md`
- `docs/loadboards-provider-outage-mode.md`
- `docs/loadboards-provider-reconciliation.md`
- `docs/loadboards-support-diagnostics.md`
- `docs/loadboards-export-controls.md`
- `docs/loadboards-route-failure-matrix.md`
- `docs/loadboards-visual-contract.md`
- `docs/loadboards-accessibility-pass.md`
- `docs/loadboards-post-deploy-smoke-test.md`
- `scripts/loadboards-post-deploy-smoke.ps1`
- `apiroutes.md`

## Frozen Browser Route

Frozen Load Boards browser route:

- `/load-boards`

## Frozen API Route Families

Frozen Load Boards route families include:

- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id/events?category=stloads`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads/export/review`
- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/stloads/emergency-stop/audit`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`
- `POST /api/loadboard/stloads/backfill/import`
- `POST /api/loadboard/stloads/backfill/import/validate`
- `POST /api/dashboard/actions/create-task` when invoked from Load Boards follow-up workflows

## Frozen Capability Surface

Frozen Load Boards capabilities include:

- route-backed Posted, Queued, Booked, Failed, Withdrawn, Closed, Needs Action, and Webhook Issues views
- selected load inspection, STLoads event history, sync error review, webhook event review, health/degraded/outage banners, provider outage mode, and freshness labels
- STLoads push, queue, withdraw, close, requeue, sync-error retry, resolve, dismiss, reconciliation action, support diagnostics, export, bulk review, and safe follow-up task workflows
- posting readiness, posting lifecycle, duplicate prevention, customer posting profiles, posting rules, rate visibility, contact masking, lane confidentiality, posting preview, posting audit evidence, dispute snapshots, notification routing, board-specific permissions, dangerous override controls, emergency stop, and accessibility behavior
- permission gating, tenant isolation, CSRF/idempotency on mutations, rate limiting, audit evidence, redaction, no demo rows, no raw provider payload exposure, no direct STLoads database writes, and no blank-screen behavior

## Freeze Blockers

Scope freeze is broken if any of the following occurs:

- Load Boards focused backend or frontend tests fail.
- Load Boards route documentation in `apiroutes.md` becomes stale.
- A visible Load Boards action has no route-backed behavior or safe disabled state.
- A Load Boards mutation bypasses auth, company scope, permission, CSRF where required, idempotency where required, rate limiting, validation, or sanitized audit evidence.
- A Load Boards read, export, diagnostics, webhook, health, handoff, sync error, bulk, posting, or follow-up task workflow leaks restricted data.
- Demo rows, placeholder board rows, fake webhook events, fake counters, browser-invented provider state, credentials, tokens, SQL errors, stack traces, private notes, margin, cost, or raw provider payloads appear in operator-facing Load Boards UI or evidence.
- Saber TMS writes directly to STLoads database tables or mutates STLoads board state outside documented handoff routes.
- A new Load Boards API route or browser route is added without updating `apiroutes.md` and this freeze evidence.

## API Impact

This scope freeze adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy action.

STLoads remains the load board of record.
