# Loads Final Production Acceptance Gate

This is the final Loads production acceptance gate for the `/loads` and `/loads/new` release surface. It adds no backend route and does not deploy, build, push, publish to STLoads, or mutate production data.

## Required Coverage

Release evidence must cover routes, actions, lifecycle, detail route, new load, exports, generated documents, permissions, redaction, bulk preview, STLoads readiness, no demo data, no raw API text, no blank screen, and post-deploy smoke.

## Blocking Conditions

Loads release is blocked when route docs, tests, migrations, smoke evidence, visual checks, accessibility, performance, audit, rollback, or signoff are missing, stale, or inconsistent with the implemented route inventory. Evidence older than 30 days is stale unless the release owner explicitly refreshes it.

## Evidence Record

Each evidence item records category, evidence path, age in days, present/missing state, last verified date, responsible owner, and unresolved risk notes. Unresolved risk notes are release blockers until cleared or formally accepted in release documentation.

Required evidence paths include:

- `apiroutes.md`
- `docs/loads-final-production-acceptance-gate.md`
- `docs/loads-post-deploy-smoke-test.md`
- `docs/loads-rollback-procedure.md`
- `docs/loads-production-signoff-checklist.md`

## Route Inventory

The gate covers existing Loads browser and API routes:

- Browser route `/loads`
- Browser route `/loads/new`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/export/review`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads/import/validate`
- `GET /api/loadboard/loads/templates`
- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

## Acceptance Result

The acceptance gate returns `ready=false` with stable blockers when evidence is missing, stale, route documentation is absent, owner is missing, last verified date is missing, or unresolved risk notes remain. It returns `ready=true` only when all required categories are present, current, route-documented, owner-assigned, and free of unresolved risk notes.
