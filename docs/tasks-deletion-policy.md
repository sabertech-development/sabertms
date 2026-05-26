# Tasks deletion policy

Tasks deletion policy defines when tasks can be cancelled, archived, retained, or hard-deleted. STLoads remains the loadboard of record; task deletion policy governs local Saber TMS task workflow evidence only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This policy adds no runtime route. No new backend route is introduced.

Covered routes:

- `PATCH /api/tasks/:id`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`
- `GET /api/tasks?archive_scope={active|archived|all}`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`

No normal operator route may hard-delete a task. No DELETE /api/tasks/:id exists for normal task records. No new STLoads route and no STLoads mutation is introduced.

## Operational removal

Prefer cancel or archive workflows for normal operational removal.

Normal dispatcher, supervisor, accounting, compliance, and support cleanup must use one of these paths:

- cancel the task by moving status to `cancelled`
- complete the task when work is finished
- leave completed or cancelled tasks in the archived scope
- use `GET /api/tasks?archive_scope={active|archived|all}` for authorized archive review
- use retention cleanup only after retention windows and holds allow it

Archival changes visibility; it does not destroy task records, comments, activity evidence, attachments metadata, notifications, audit rows, related entity links, or export evidence.

## Hard deletion

Tasks can be hard-deleted only through authorized administrative or compliance workflows when all of the following are true:

- the task is completed, cancelled, closed, or otherwise terminal
- the retention window has expired or deletion is legally required
- there is no legal hold
- there is no regulatory retention hold
- there is no customer dispute, carrier dispute, claim, billing dispute, invoice issue, document issue, insurance review, settlement review, or STLoads reconciliation need
- related comments, attachments, notifications, activity, audit rows, and export evidence have an approved cleanup plan
- a backup or restore point exists before cleanup
- compliance or administrative approval is recorded
- the cleanup plan names the affected company, task ids, reason, approver, operator, timestamp, and rollback or correction path

Hard deletion is not a dispatcher workflow. It is not a supervisor convenience action. It is not a way to hide mistakes, duplicate work, failed automation, or uncomfortable audit history.

## Audit

audit every delete, cancel, and archive action.

Required audit operation names:

- `task_cancel` for status changes to cancelled
- `task_archive` for archive or archive-scope transition evidence
- `task_unarchive` for approved restore to an active operational scope
- `task_delete_approved_cleanup` for approved administrative or compliance cleanup
- `task_delete_rejected` when a hard-delete request is denied

Audit payloads must include actor, company, route, task id, operation, before state, after state when applicable, reason, approval reference when required, correlation id, and redacted values. Audit rows must not include credentials, tokens, raw provider payloads, restricted notes, unredacted comment bodies, or cross-company data.

## Retention cleanup

Retention cleanup is the only destructive path for retained task records. Cleanup must follow `docs/tasks-retention-policy.md`, use company-scoped predicates, skip active tasks, skip held tasks, preserve required audit evidence, and run outside normal request handling.

Any cleanup that affects task records, task comments, task attachments, task notifications, activity events, mutation audit rows, export evidence, load/accounting/document links, or STLoads reconciliation references requires a reviewed cleanup migration or job plan.

## Production readiness

Production readiness is blocked when:

- cancellation lacks audit evidence
- archive-scope filtering is missing or permissionless
- normal operator routes can hard-delete tasks
- hard deletion lacks administrative or compliance approval
- legal hold or regulatory retention hold checks are missing
- retention cleanup is not company-scoped
- route documentation in `apiroutes.md` is missing
- STLoads side-effect boundaries are unclear

Task deletion policy is complete only when normal operational removal uses cancel or archive workflows, hard deletion is restricted to approved administrative or compliance cleanup, and every delete, cancel, and archive action is auditable.
