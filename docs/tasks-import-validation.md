# Tasks Import Validation

Tasks import validation supports bulk intake only as a validation-only workflow before any task records are created.

## Routes

| Route | Purpose |
| --- | --- |
| `POST /api/tasks/import/validate` | Validate proposed bulk task intake rows and return row-level errors. |
| `POST /api/tasks` | Single-task creation route; import validation does not call this route automatically. |
| `GET /api/tasks` | Read route used after a separate successful creation workflow refreshes the task list. |
| `GET /api/dashboard/tasks` | Compatibility task table route used by the current `/tasks` browser surface. |

## Access Control

`POST /api/tasks/import/validate` requires authentication, non-empty company scope, `tasks.create` or task admin permission, the Tasks write rate-limit bucket, and `x-sabertms-csrf: tasks.v1`.

The route does not require an idempotency key because it is validation only and creates no task records. Any future import-create route must be separate, idempotent, audited, company-scoped, and explicitly documented before production use.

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

Invalid rows return row-level errors with row number, field, and machine code. The response reports `valid`, `accepted_count`, `rejected_count`, `created_count`, and `errors[]`.

## No Partial Tasks

The route is validation only and must not create tasks. Rows are either accepted for a later explicit creation workflow or rejected with row-level errors. Failed validation must avoid partial unsafe tasks, hidden inserts, queued mutations, and mixed creation state.

The response always reports `created_count: 0`.

## Audit

Every validation attempt writes `search_audit_log` with route `POST /api/tasks/import/validate`, operation `task_import_validate`, company, actor, row count, accepted count, rejected count, error count, `created_count` set to `0`, and `validation_only: true`.

Audit failures return `task_import_audit_failed`. Validation attempts must not silently bypass audit.

## Production Gate

Production release is blocked when task import validation lacks company scope, CSRF, permission enforcement, row-level errors, no partial unsafe tasks behavior, or audit evidence.

STLoads remains the loadboard of record. Task import validation may reference STLoads-origin task metadata as a related entity, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
