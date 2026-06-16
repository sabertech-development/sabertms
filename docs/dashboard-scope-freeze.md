# Dashboard Scope Freeze

Date: 2026-06-16
Owner: Dashboard release owner
Status: frozen

## Freeze Decision

Dashboard feature scope is frozen after completion of the Dashboard production hardening bundle, visual contract cleanup, route failure map, export review, bulk action review, post-deploy browser smoke evidence, and production signoff documentation.

No additional Dashboard feature work should be added to the frozen release unless it is classified as one of:

- production blocker
- security or tenant-isolation fix
- authentication, permission, CSRF, or idempotency fix
- data-loss, audit, export, or compliance fix
- migration checksum, rollback, visual-regression, accessibility, or live-stability fix

Search and Tasks are frozen separately. Loads remains outside this Dashboard freeze and must not be frozen until Load Boards/STLoads posting tasks are finalized.

## Freeze Evidence

Fresh verification completed before freeze:

- `powershell -ExecutionPolicy Bypass -File scripts/dashboard-visual-contract-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/dashboard-post-deploy-browser-smoke-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/search-production-acceptance-gate.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/tasks-production-signoff-check.ps1`

Release evidence:

- `docs/dashboard-production-signoff-checklist.md`
- `docs/dashboard-production-blockers.md`
- `docs/dashboard-post-deploy-browser-smoke.md`
- `docs/dashboard-visual-contract.md`
- `docs/dashboard-route-failure-map.md`
- `docs/dashboard-acceptance-criteria.md`
- `apiroutes.md`
- deployed Code Engine app `sabertms`
- deployed revision `sabertms-00210`
- deployed image `us.icr.io/atmp-dispatch/sabertms:release-20260616-85de641`

## Frozen Browser Route

Frozen Dashboard browser route:

- `/dashboard`

## Frozen API Route Families

Frozen Dashboard route families include:

- `GET /api/auth/session`
- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/health`
- `GET /api/dashboard/activity`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `GET /api/dashboard/stream`
- `GET /api/dashboard/export`
- `POST /api/dashboard/export/review`
- `POST /api/dashboard/bulk/review`
- `POST /api/dashboard/bulk`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/escalate`
- `POST /api/dashboard/actions/shift-handoff`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/actions/pin`
- `GET /api/dashboard/alert-rules`
- `POST /api/dashboard/alert-rules`
- `POST /api/dashboard/alert-rules/evaluate`

## Frozen Capability Surface

Frozen Dashboard capabilities include:

- summary, load-console, task, exception, health, activity, and inspector panels
- role modes, saved preferences, layouts, refresh, stream, selected-row hydration, row aging, in-results search, and pinned critical work
- Dashboard action outcome history, bulk review, export review, alert rules, route failure map, visual contract, and post-deploy browser smoke evidence
- permission gating, tenant isolation, redaction, audit evidence, no demo rows, no raw API labels, no blank-screen behavior, and stable degraded states

## Freeze Blockers

Scope freeze is broken if any of the following occurs:

- Dashboard visual contract or post-deploy smoke evidence fails.
- Dashboard route documentation in `apiroutes.md` becomes stale.
- A visible Dashboard action has no route-backed behavior or safe disabled state.
- A Dashboard mutation bypasses auth, company scope, permission, CSRF where required, idempotency where required, rate limiting, or audit.
- Dashboard exports, bulk actions, preferences, layouts, action routes, alerts, inspector, stream, or pinned work leak restricted data.
- Demo or placeholder data appears for non-demo tenants.
- Raw API codes, stack traces, credentials, tokens, database URLs, private notes, margin, cost, provider payloads, or precise coordinates appear in operator-facing Dashboard UI.
- A new Dashboard API route or browser route is added without updating `apiroutes.md` and this freeze evidence.

## API Impact

This scope freeze adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, or deploy action.
