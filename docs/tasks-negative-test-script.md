# Tasks negative test script

Tasks negative test script defines required denial, conflict, and redaction checks before the Tasks tab can be accepted for production. STLoads remains the loadboard of record; negative tests may use STLoads-origin task context, but they must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This script adds no runtime route. No new backend route is introduced for negative testing; the script verifies existing task, dashboard compatibility, escalation, bulk, export, activity, comment, and session routes.

Runnable script:

- `scripts/tasks-negative-tests.ps1`
- `npm run test:tasks:negative`

Covered routes:

- `GET /api/auth/session`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `POST /api/tasks/:id/escalations`
- `POST /api/tasks/bulk/review`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export?section=tasks`

No new STLoads route and no STLoads mutation is introduced.

## Evidence rules

Run negative tests with approved test-company records and permissioned/non-permissioned users. No demo records, No placeholder records, and No browser-invented rows may be used as evidence. The visual contract must remain stable during failures: compact table rows, route-owned errors, preserved filters, no fabricated fallback rows, and no stack traces.

Each test records:

- scenario
- role
- company
- route
- expected result
- actual result
- response status
- response machine code
- expected error envelopes
- correlation IDs
- redaction assertions
- no accidental 500 responses
- audit or activity evidence
- pass/fail decision
- remediation owner for failures

## Cross-company denial

Verify cross-company access fails.

Required checks:

- Attempt `GET /api/tasks/:id` with a task id from another company.
  - expected result: HTTP 404 or a tenant-safe not-found response, no task title, no comments, no activity, no source metadata, and no STLoads-origin data.
- Attempt `PATCH /api/tasks/:id` against a cross-company task.
  - expected result: HTTP 404 or tenant-safe denial before mutation; no audit payload leaks the other company record.
- Attempt `GET /api/tasks/:id/comments` and `GET /api/tasks/:id/activity` for a cross-company task.
  - expected result: HTTP 404 or tenant-safe empty/denied response with no cross-company data.

## Unauthorized denial

Verify unauthorized actions fail.

Required checks:

- Attempt `POST /api/tasks` without create permission.
  - expected result: HTTP 403 with `task_permission_denied` or the route-specific permission error.
- Attempt `PATCH /api/tasks/:id` without update permission.
  - expected result: HTTP 403 with `task_permission_denied`, no status, owner, priority, queue, due date, or title change.
- Attempt `POST /api/tasks/:id/comments` without comment permission.
  - expected result: HTTP 403 with `task_permission_denied`, no comment row.
- Attempt `POST /api/tasks/:id/escalations` without escalation permission.
  - expected result: HTTP 403 with `task_permission_denied`, no escalation state change.
- Attempt `GET /api/dashboard/export?section=tasks` without export permission.
  - expected result: HTTP 403 with `task_permission_denied` or export-forbidden error, no file body.
- Attempt every authenticated route without a session.
  - expected result: HTTP 401 with no task payload.

## Stale write conflict

Verify stale writes fail.

Required checks:

- Read `GET /api/tasks/:id`, retain the original `updated_at`, update the task from another session, then submit `PATCH /api/tasks/:id` with the stale timestamp.
  - expected result: HTTP 409 with `stale_task_update_conflict`, current update metadata, a refresh route, and no lost update.
- Repeat for status, owner, priority, due date, and queue changes where the route supports them.
  - expected result: stale writes fail consistently and activity/audit shows only the successful newer write.

## Invalid transition denial

Verify invalid transitions fail.

Required checks:

- Attempt to move a task into an unsupported or policy-blocked status through `PATCH /api/tasks/:id`.
  - expected result: HTTP 400, HTTP 409, or HTTP 422 with an expected error envelope such as `invalid_task_status`, `invalid_task_transition`, or `task_validation_failed`; no accidental 500 responses and no status change.
- Attempt completion against a task with required checklist, required evidence, legal hold, blocked source record, or unresolved dependency when a fixture is available.
  - expected result: blocked completion fails with `task_completion_blocked`, `task_required_checklist_incomplete`, `task_validation_failed`, or an equivalent stable route-owned code.

## Duplicate bulk submit

Verify duplicate bulk submit fails safely.

Required checks:

- Submit `POST /api/tasks/bulk/review` with a stable `idempotency-key` and the same selected task ids.
  - expected result: duplicate bulk preview returns a deterministic preview, idempotent replay, HTTP 409, or HTTP 422, but never creates duplicate task side effects and never returns an accidental 500 response.
- Submit the related dashboard bulk compatibility route with insufficient permission.
  - expected result: HTTP 401, HTTP 403, HTTP 409, or HTTP 422 with no duplicate mutation and no unrestricted audit payload.

## Source link validation

Verify missing source record fails and invalid source link fails.

Required checks:

- Attempt `POST /api/tasks` with a valid UUID for a source record that does not exist in the company.
  - expected result: HTTP 400, HTTP 404, HTTP 409, or HTTP 422 with `task_source_record_not_found`, `not_found`, `task_validation_failed`, or route-owned equivalent; no dangling task is created.
- Attempt `POST /api/tasks` with an invalid source id or invalid source module linkage.
  - expected result: HTTP 400, HTTP 404, or HTTP 422 with `invalid_task_source_record`, `invalid_entity_id`, `task_source_link_invalid`, or route-owned equivalent; no database internals or stack traces are exposed.

## Duplicate active task conflict

Verify duplicate active task creation is blocked.

Required checks:

- Create an active task with a stable duplicate key through `POST /api/tasks`.
  - expected result: first request succeeds and returns a company-scoped task.
- Submit the same unresolved task condition through `POST /api/tasks`.
  - expected result: HTTP 409 with `duplicate_active_task`, no second active task, no duplicate notification, and no create-audit side effect for a second task.
- Complete or cancel the original task, then test the accepted non-duplicate path when policy allows.
  - expected result: duplicate active task creation is blocked only for unresolved active work, not closed historical records.

## Export redaction

Verify exports redact restricted fields.

Required checks:

- Export as a user with export permission through `GET /api/dashboard/export?section=tasks`.
  - expected result: export contains only company-scoped rows, allowed columns, route audit evidence, and no restricted fields.
- Seed or select records with restricted notes, credentials, contact data, financial data, sensitive related entity fields, raw provider payloads, and STLoads-origin metadata.
  - expected result: restricted fields are removed or redacted according to the allowlist; no credentials, tokens, restricted comments, cross-company values, or raw provider payloads appear.
- Export as a user without permission.
  - expected result: HTTP 403 and no task export body.

## STLoads and release boundary

STLoads remains the loadboard of record. Negative tests must confirm task denial, conflict, redaction, and export behavior without treating task workflow actions as STLoads commands. A negative test failure is a release blocker if Tasks can create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes documented under Loads.
