# Loads Rollback Procedure

This procedure defines the required rollback paths for the Loads workspace before production release. A Loads release is a release blocker when rollback evidence is missing, stale, or unable to verify the affected operator workflow.

## Last Known Good

Every Loads deploy record must include:

- last known good image
- last known good Code Engine revision
- commit SHA
- migration set
- rollback owner
- verification timestamp

Use the previous healthy Code Engine revision when the container image, frontend bundle, route behavior, or STLoads handoff changed in the failed release. Do not roll back to an image whose migration requirements are unknown.

## Frontend Regression Rollback

Frontend regression rollback applies when `/loads` renders incorrectly, blocks scrolling, hides required controls, breaks table inspection, or prevents keyboard operation while backend routes remain healthy.

Steps:

1. Confirm `GET /api/auth/session` and `GET /api/loadboard/loads` are healthy.
2. Roll back to the last known good image or last known good Code Engine revision.
3. Keep current database state when no migration changed the frontend contract.
4. Verify the Loads route, saved browser state, table scrolling, inspector behavior, export action visibility, and STLoads action visibility.
5. Record the failed frontend surface and remediation task before redeploy.

## Backend Route Regression Rollback

Backend route regression rollback applies when a Loads API route returns incorrect status, payload shape, tenant scope, permissions, CSRF behavior, or audit behavior after release.

Steps:

1. Identify the failing route and whether it is read-only or mutating.
2. Stop risky operator mutations when the failing route can create, update, export, bulk update, or sync load data.
3. Roll back to the last known good image or last known good Code Engine revision.
4. Verify auth, company scope, permission checks, CSRF behavior, route payload shape, and audit output.
5. Keep the rollback in place until the route contract has a passing regression test.

Affected route coverage:

- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`

## Migration Failure Rollback

Migration failure rollback applies when a migration fails, creates tenant-unsafe behavior, degrades query plans, breaks required indexes, or causes route errors.

Database restore constraints:

- Do not run destructive rollback SQL until the active application revision no longer depends on the changed schema.
- Prefer forward correction for additive indexes when rollback risk exceeds query-plan risk.
- Preserve company-scoped Loads records, documents, events, audit rows, preferences, requirements, and feature flags.
- Record restore point, backup identifier, migration name, and data loss assessment.
- Verify every rollback SQL file in `docs/migration-rollbacks/` before production use.

Steps:

1. Freeze related deploys and identify the first failing migration.
2. Roll application code back first when the current image requires the failed schema.
3. Run rollback SQL only after compatibility is confirmed.
4. Restore from backup only when rollback SQL cannot safely recover the database state.
5. Verify query plans and tenant scope before reopening operator mutations.

## STLoads Sync Failure Rollback

STLoads sync failure rollback applies when Saber TMS remains healthy but push, webhook, reconciliation, or external search behavior fails against STLoads.

Steps:

1. Keep Saber-owned Loads reads and local mutations available when safe.
2. Disable or hide STLoads-dependent actions when repeated push failures risk duplicate external side effects.
3. Verify local audit events still record attempted handoffs.
4. Roll back the application revision when the failure follows a Saber TMS deploy.
5. Escalate to STLoads provider recovery when the failing behavior is external and Saber routes are healthy.

STLoads route coverage:

- `GET /api/loadboard/search`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`

## Post-Rollback Smoke Tests

Post-rollback smoke tests are required before the incident is marked recovered:

1. `GET /api/auth/session` returns the expected authenticated operator state.
2. `GET /api/loadboard/loads` returns company-scoped Loads rows or an empty company-scoped result.
3. `GET /api/loadboard/loads/:id` returns only an authorized company load.
4. `GET /api/loadboard/loads/:id/events` returns event history without cross-company rows.
5. `GET /api/loadboard/loads/:id/documents` returns document metadata without blocked document state.
6. `GET /api/loadboard/loads/export` honors permissions, filters, and row limits.
7. `POST /api/loadboard/loads/bulk` rejects unauthorized work and succeeds for an allowed safe operation.
8. `POST /api/loadboard/stloads/push?load_id={load_id}` records local audit state before external handoff.
9. `POST /api/loadboard/stloads/webhooks/status` accepts only valid webhook payloads and preserves company scope.

## Release Gate

Production release is blocked when rollback cannot identify the last known good image, last known good Code Engine revision, database restore constraints, affected route coverage, STLoads recovery path, and post-rollback smoke tests.
