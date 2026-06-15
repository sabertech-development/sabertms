# Tasks legacy migration and import path

Tasks legacy migration and import path defines how open work items from legacy systems are staged, validated, mapped, audited, corrected, and either imported through approved task creation workflows or rejected before production use. STLoads remains the loadboard of record; legacy task migration may reference STLoads-origin follow-up work but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This task adds no runtime route. No new backend route is introduced beyond the existing validation-only route.

Covered routes:

- `POST /api/tasks/import/validate`
- `POST /api/tasks/import`
- `POST /api/tasks`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/tasks`

Route behavior:

- `POST /api/tasks/import/validate` remains validation_only and returns row-level errors with `created_count: 0`.
- `POST /api/tasks/import` executes an approved all-or-none API import only after validation, duplicate detection, tenant-scope checks, lineage, rollback, audit, CSRF, and `idempotency-key` checks pass.
- `POST /api/tasks` remains the approved single-task creation route outside batch import.
- `GET /api/tasks` and `GET /api/dashboard/tasks` verify imported rows through the task list surfaces.
- `GET /api/tasks/:id/activity` verifies audit and migration evidence for imported rows.

No new STLoads route and no STLoads mutation is introduced.

## Accepted source formats

The accepted source formats for open work items from legacy systems are:

- CSV with UTF-8 encoding and a header row.
- JSON Lines with one work item per line.
- XLSX worksheet exports with a single header row and no merged cells.
- legacy API export payloads serialized as JSON arrays or paged JSON objects.

All formats must be converted into a canonical staging shape before validation. Free-form PDF, email screenshots, ad hoc spreadsheets without headers, and database dumps are not accepted import sources without a separate reviewed parser and validation plan.

## Canonical staging fields

Each staged row may include:

- `legacy_id`
- `legacy_source`
- `title`
- `description`
- `legacy_status`
- `legacy_priority`
- `owner`
- `queue`
- `due_date`
- `created_at`
- `updated_at`
- `comments`
- `related_entity_type`
- `related_entity_id`
- `source_reference`
- `tags`

Rows without `legacy_id` must receive a deterministic staging id based on source file name, row number, normalized title, related entity, and due date so correction runs can be compared safely.

## Mapping rules

Map legacy status, legacy priority, owner, due date, comments, and related entity fields into Saber TMS task records as follows:

| Legacy input | Saber TMS field | Rule |
| --- | --- | --- |
| `legacy_status` | `status` | Map open, new, pending, todo, and assigned to `open`; in progress and working to `in_progress`; blocked, waiting, hold, and exception to `blocked`; done, resolved, complete, and closed to `completed`; void, cancelled, canceled, duplicate, and rejected to `cancelled`. Unknown statuses return row-level errors. |
| `legacy_priority` | `priority` | Map urgent, critical, P0, and P1 to `critical`; high and P2 to `high`; normal, medium, and P3 to `normal`; low and P4 to `low`. Unknown priorities return row-level errors. |
| `owner` | `assigned_user_id` or owner lookup | Owner must resolve to an active company operator email or remain blank for queue-owned work. Cross-company owners are rejected. |
| `queue` | `queue` | Queue aliases normalize to supported operational queues. Unknown queues are rejected unless mapped in the approved migration plan. |
| `due_date` | `due_at` | Due date must be RFC3339 with explicit timezone after staging normalization. Ambiguous local dates are rejected. |
| `comments` | `task_comments` | Comments are imported only after the parent task row is valid. Author, timestamp, and body are redacted and validated before insertion. |
| `related_entity_type` and `related_entity_id` | related entity fields | Related entities must be company-scoped and visible to the importing company. STLoads references are stored as task context only. |

Every imported Saber TMS task records `source_kind=legacy_import`, source reference fields, normalized status, normalized priority, queue, owner, due date, and related entity context when present.

## Validation and no partial imports

Every migration run starts with a dry run against `POST /api/tasks/import/validate`. Validation must check:

- required title
- supported task type
- normalized status
- normalized priority
- valid owner
- valid queue
- due date timezone
- related entity existence and company scope
- comment timestamp and author shape
- duplicate active task detection
- maximum row count and payload size
- tenant scope

Invalid rows return row-level errors with row number, field, code, and operator-safe message. The validator must report accepted row count, rejected row count, duplicate count, error count, and `created_count: 0`.

Execution requests must include `migration_run_id`, `source_file`, `source_hash`, and `rollback_plan`. Missing rollback evidence returns `task_import_rollback_plan_required`, unsupported source files return `task_import_source_format_unsupported`, duplicate rows return `task_import_duplicate_row`, active duplicate tasks return `task_import_duplicate_active_task`, cross-company source rows return `task_import_cross_company_row`, cross-company related entities return `task_import_related_entity_cross_company`, and cross-company or missing owners return `task_import_owner_not_found_or_cross_company`. Every row error must preserve the row number and plain-English message.

There must be no unsafe partial imports. A migration batch cannot create any task until every row in the batch passes validation or the batch is explicitly split into approved smaller batches with their own dry-run evidence. Failed validation must not create tasks, comments, notifications, external events, STLoads records, or hidden staging mutations.

## Audit and migration evidence

Every dry run and import execution must write audit evidence with:

- `migration_run_id`
- source file or legacy API export id
- source hash
- actor
- company
- route
- operation
- row count
- accepted count
- rejected count
- created count
- comment count
- duplicate count
- started timestamp
- completed timestamp
- result
- correlation id

Validation uses operation `task_import_validate`. Approved execution uses operation `task_legacy_import_execute` on route `POST /api/tasks/import`. Audit payloads must include `migration_run_id`, `source_file`, `source_hash`, actor, company, created task ids, rollback plan presence, and correlation id, while redacting credentials, tokens, raw provider payloads, financial values, restricted notes, and unredacted comment bodies.

## Rollback and correction procedures

Rollback and correction procedures are required before production import:

- Keep the original source file or export hash immutable.
- Keep a staging row report with every normalized field and every row-level error.
- Require business signoff on the dry run before execution.
- Import in bounded batches with a unique `migration_run_id`.
- Record created task ids, comment ids, audit ids, and related entity ids.
- Prefer correction tasks or cancel/archive workflows over hard deletion.
- If rollback is required before operator use, cancel or archive imported task rows by `migration_run_id` and record the rollback audit event.
- If comments were imported incorrectly, append corrective comments or mark the batch for compliance review before deletion.
- If a related entity mapping is wrong, stop the batch, correct the mapping file, rerun validation, and preserve both failed and corrected run evidence.
- If tenant scope is wrong, block production release, isolate the affected rows, and run incident response before any further import.
- If `task_import_execute_failed` or `task_import_audit_failed` occurs, stop the batch, preserve the source hash and correlation id, rerun validation, and reconcile by `migration_run_id` before retrying.

Hard deletion of imported task rows requires separate compliance approval, verified backup, and a documented cleanup migration or job. Import rollback must never delete or mutate STLoads board records.

## Production readiness

Production readiness requires:

- accepted source formats documented and tested
- staging parser evidence for CSV, JSON Lines, XLSX, and legacy API export inputs
- row-level errors for invalid rows
- no unsafe partial imports
- tenant-scope verification
- duplicate active task detection
- audit evidence for dry run and execution
- rollback evidence
- correction procedures
- route documentation in `apiroutes.md`

Legacy task migration is not production ready until validation, audit, correction, rollback, and route documentation all pass fresh verification.
