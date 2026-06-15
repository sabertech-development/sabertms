# Tasks Import Validation

Tasks import validation supports bulk intake only as a validation-only workflow before any task records are created.

## Routes

| Route | Purpose |
| --- | --- |
| `POST /api/tasks/import/validate` | Validate proposed bulk task intake rows and return row-level errors. |
| `POST /api/tasks/import` | Execute an approved API task import after validation, lineage, duplicate, tenant-scope, rollback, audit, CSRF, and idempotency checks pass. |
| `POST /api/tasks` | Single-task creation route; import validation does not call this route automatically. |
| `GET /api/tasks` | Read route used after a separate successful creation workflow refreshes the task list. |
| `GET /api/dashboard/tasks` | Compatibility task table route used by the current `/tasks` browser surface. |

## Access Control

`POST /api/tasks/import/validate` requires authentication, non-empty company scope, `tasks.create` or task admin permission, the Tasks write rate-limit bucket, and `x-sabertms-csrf: tasks.v1`.

The validation route does not require an idempotency key because it is validation only and creates no task records. `POST /api/tasks/import` requires `idempotency-key`, authentication, non-empty company scope, `tasks.create` or task admin permission, the Tasks write rate-limit bucket, and `x-sabertms-csrf: tasks.v1`.

## Validation Rules

Each row validates:

- task title
- task type
- owner
- queue
- due date
- priority
- related entity

Task title must be non-empty. Task type must normalize to the supported task taxonomy. Owner, when supplied, must be a valid operator email shape. Queue, when supplied, must not be blank. Due date, when supplied, must be RFC3339 with an explicit timezone. Priority must normalize to `critical`, `high`, `normal`, or `low`. Related entity requires a related type and UUID related id.

Invalid rows return row-level errors with row number, field, machine code, and plain-English message. The response reports `valid`, `accepted_count`, `rejected_count`, `created_count`, `duplicate_count`, and `errors[]`.

Execution metadata must include `migration_run_id`, `source_file`, `source_hash`, and `rollback_plan`. Supported source files are CSV, JSON, JSON Lines, XLSX, and legacy API export payloads represented by JSON source ids. Unsupported source files fail with `task_import_source_format_unsupported`, missing rollback evidence fails with `task_import_rollback_plan_required`, same-batch duplicates fail with `task_import_duplicate_row`, active task duplicates fail with `task_import_duplicate_active_task`, and rows whose `source_company` does not match the current company fail with `task_import_cross_company_row`.

## No Partial Tasks

The validation route is validation only and must not create tasks. Rows are either accepted for `POST /api/tasks/import` or rejected with row-level errors. Failed validation must avoid partial unsafe tasks, hidden inserts, queued mutations, and mixed creation state.

The response always reports `created_count: 0`.

`POST /api/tasks/import` is all-or-none. If any row is incomplete, unsafe, cross-company, duplicated, unsupported, or missing rollback evidence, the route returns row-level errors and creates no tasks. Successful execution inserts tasks with `source = legacy_import`, source lineage, current company scope, source record context, and created task ids for rollback or correction.

## Audit

Every validation attempt writes `search_audit_log` with route `POST /api/tasks/import/validate`, operation `task_import_validate`, company, actor, row count, accepted count, rejected count, error count, `created_count` set to `0`, and `validation_only: true`.

Audit failures return `task_import_audit_failed`. Validation attempts must not silently bypass audit.

Every successful execution writes `search_audit_log` with route `POST /api/tasks/import`, operation `task_legacy_import_execute`, company, actor, `migration_run_id`, `source_file`, `source_hash`, accepted count, rejected count, created count, duplicate count, created task ids, rollback plan presence, and correlation id. Stable execution errors include `task_import_execute_failed`, `task_import_owner_not_found_or_cross_company`, `task_import_related_entity_cross_company`, `task_import_duplicate_lookup_failed`, and `task_import_audit_failed`.

## Rollback

Every execution request must carry a rollback_plan. Rollback plans must describe whether imported rows will be cancelled, archived, corrected, or quarantined by `migration_run_id`, and must preserve audit evidence instead of mutating STLoads. Import audit records include source lineage and correlation id so operators can identify the exact batch and row-level errors before applying correction.

## Production Gate

Production release is blocked when task import validation lacks company scope, CSRF, permission enforcement, row-level errors, no partial unsafe tasks behavior, or audit evidence.

STLoads remains the loadboard of record. Task import validation may reference STLoads-origin task metadata as a related entity, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
