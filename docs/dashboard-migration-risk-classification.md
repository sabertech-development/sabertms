# Dashboard Migration Risk Classification

## Scope

This document classifies dashboard-owned migrations by production risk. Each migration is labeled as low risk, medium risk, or high risk, and each entry identifies whether it is a blocking migration, destructive migration, or backfill migration.

Risk classification is required before production deploy. Every dashboard migration must have rollback notes before release.

## Risk Scale

Low risk migrations add isolated indexes, nullable columns, or documentation-backed operational structures without rewriting tenant data.

Medium risk migrations add dashboard-owned tables, route-facing fields, or backfills that require route compatibility during deploy.

High risk migrations alter existing required data, drop data, rewrite large tenant tables, or require application downtime.

## Category Rules

Blocking migration means the application revision cannot safely run until the migration exists.

Destructive migration means the migration drops, truncates, rewrites, or narrows existing production data.

Backfill migration means the migration updates existing rows or derives new values from existing data.

No dashboard migration may be treated as production ready unless rollback notes are present and the affected dashboard routes are named.

## Migration Classifications

### 0018_dashboard_preferences.sql

Risk: medium risk.

Blocking migration: yes for persisted user dashboard preferences and layout restore paths.

Destructive migration: no.

Backfill migration: no.

Affected routes:

- `GET /api/dashboard`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`

0018_dashboard_preferences.sql rollback notes: remove the dashboard preference table or disable preference reads and writes before reverting the application revision. Verify `GET /api/dashboard` still renders with production defaults when persisted preferences are unavailable.

### 0019_dashboard_operational_tables.sql

Risk: medium risk.

Blocking migration: yes for saved layouts, dashboard audit events, and persisted operational health snapshots.

Destructive migration: no.

Backfill migration: no.

Affected routes:

- `GET /api/dashboard`
- `GET /api/dashboard/health`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `PUT /api/dashboard/layouts/:layout_id`
- `DELETE /api/dashboard/layouts/:layout_id`

0019_dashboard_operational_tables.sql rollback notes: stop writes to dashboard saved layouts, dashboard audit events, and dashboard health snapshots before running `docs/migration-rollbacks/0019_dashboard_operational_tables.sql`. Verify dashboard health and layout routes either use live fallback data or return the standard unavailable contract.

### 0020_dashboard_indexes.sql

Risk: low risk.

Blocking migration: no.

Destructive migration: no.

Backfill migration: no.

Affected routes:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/preferences`
- `GET /api/dashboard/layouts`

0020_dashboard_indexes.sql rollback notes: drop only the added dashboard indexes if query plans regress or writes slow down. Verify the affected read routes remain correct, then record any latency regression before production deploy continues.

### 0021_task_source_record_refs.sql

Risk: medium risk.

Blocking migration: yes for dashboard task creation against non-UUID source records.

Destructive migration: no.

Backfill migration: yes.

Affected routes:

- `GET /api/dashboard/tasks`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/actions/create-task`

0021_task_source_record_refs.sql rollback notes: deploy an application revision that does not write `tasks.source_record_ref`, then run `docs/migration-rollbacks/0021_task_source_record_refs.sql`. Verify created task links either resolve through existing `tasks.entity_id` references or return safe unavailable state.

### 0022_load_assignment.sql

Risk: medium risk.

Blocking migration: yes for dashboard load assignment persistence.

Destructive migration: no.

Backfill migration: no.

Affected routes:

- `GET /api/dashboard/loads`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/actions/assign`

0022_load_assignment.sql rollback notes: deploy an application revision that disables dashboard load assignment writes, then run `docs/migration-rollbacks/0022_load_assignment.sql`. Verify assignment controls are hidden or rejected with the standard route error contract.

### 0023_dashboard_idempotency_keys.sql

Risk: medium risk.

Blocking migration: yes for dashboard idempotency on retryable write and export routes.

Destructive migration: no.

Backfill migration: no.

Affected routes:

- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export`

0023_dashboard_idempotency_keys.sql rollback notes: deploy an application revision that no longer requires `idempotency-key` on dashboard write and export routes, then run `docs/migration-rollbacks/0023_dashboard_idempotency_keys.sql`. Verify repeated dashboard actions either remain naturally idempotent or are rejected before side effects.

## Production Gate

Before production deploy, confirm that every dashboard migration has:

- a risk classification
- blocking migration status
- destructive migration status
- backfill migration status
- affected dashboard routes
- rollback notes
- local verification evidence

Any missing item is a release blocker.
