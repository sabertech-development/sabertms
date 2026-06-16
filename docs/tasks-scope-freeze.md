# Tasks Scope Freeze

Date: 2026-06-16
Owner: Tasks release owner
Status: frozen

## Freeze Decision

Tasks feature scope is frozen after completion of the Tasks production hardening bundle, production signoff validation, task-owned route coverage, dashboard compatibility coverage, import/export controls, queue workflow documentation, and STLoads safety guardrails.

No additional Tasks feature work should be added to the frozen release unless it is classified as one of:

- production blocker
- security or tenant-isolation fix
- authentication, permission, CSRF, or idempotency fix
- data-loss, audit, export, import, queue-workflow, notification, or compliance fix
- migration checksum, rollback, STLoads-safety, accessibility, or live-stability fix

Search and Dashboard are frozen separately. Loads remains outside this Tasks freeze and must not be frozen until Load Boards/STLoads posting tasks are finalized.

## Freeze Evidence

Fresh verification completed before freeze:

- `powershell -ExecutionPolicy Bypass -File scripts/tasks-production-signoff-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/dashboard-visual-contract-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/dashboard-post-deploy-browser-smoke-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/search-production-acceptance-gate.ps1`

Release evidence:

- `docs/tasks-production-signoff-checklist.md`
- `docs/tasks-final-production-acceptance-gate.md`
- `docs/tasks-production-blockers.md`
- `docs/tasks-route-failure-matrix.md`
- `docs/tasks-runbook.md`
- `docs/tasks-post-deploy-monitoring-checklist.md`
- `docs/tasks-api-contract-versioning.md`
- `apiroutes.md`
- deployed Code Engine app `sabertms`
- deployed revision `sabertms-00210`
- deployed image `us.icr.io/atmp-dispatch/sabertms:release-20260616-85de641`

## Frozen Browser Route

Frozen Tasks browser route:

- `/tasks`

## Frozen API Route Families

Frozen Tasks route families include:

- `GET /api/auth/session`
- `GET /api/dashboard/tasks`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`
- `POST /api/tasks/import/validate`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`
- `GET /api/tasks/performance-targets`
- `GET /api/tasks/degradation-policy`
- `GET /api/tasks/shift-handoff`
- `POST /api/tasks/shift-handoff`

## Frozen Capability Surface

Frozen Tasks capabilities include:

- task list, detail, create, update, comments, activity, import validation, export, queue workflows, bulk review, dashboard compatibility actions, shift handoff, performance targets, and degradation policy
- task source links, related records, retention, redaction, notifications, runbook evidence, route failure matrix, and production signoff evidence
- permission gating, tenant isolation, CSRF/idempotency on mutations, audit evidence, no demo rows, no raw API labels, no blank-screen behavior, and STLoads safety boundaries

## Freeze Blockers

Scope freeze is broken if any of the following occurs:

- Tasks production signoff validation fails.
- Tasks route documentation in `apiroutes.md` becomes stale.
- A visible Tasks action has no route-backed behavior or safe disabled state.
- A Tasks mutation bypasses auth, company scope, permission, CSRF where required, idempotency where required, rate limiting, concurrency protection, or audit.
- Tasks list, detail, comments, activity, import, export, notifications, queue workflows, dashboard compatibility actions, or shift handoff leak restricted data.
- Demo or placeholder data appears for non-demo tenants.
- Raw API codes, stack traces, credentials, tokens, database URLs, private notes, margin, cost, provider payloads, or precise coordinates appear in operator-facing Tasks UI.
- A Tasks workflow creates, publishes, withdraws, closes, requeues, books, chats, or mutates STLoads board records outside explicit STLoads handoff routes documented under Loads.
- A new Tasks API route or browser route is added without updating `apiroutes.md` and this freeze evidence.

## API Impact

This scope freeze adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, or deploy action.
