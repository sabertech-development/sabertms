# Tasks data quality checks

Tasks data quality checks define scheduled and operator-visible checks for company-scoped task records. STLoads remains the loadboard of record; data quality checks may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This policy is implemented by the runtime data-quality dashboard route `GET /api/tasks/data-quality`. The route is read-only, company scoped, permission gated, and audit backed. Quality findings use existing task update, assignment, link, attachment, notification delivery, activity, and bulk review routes for remediation; the dashboard does not auto-mutate tasks.

Covered routes:

- `GET /api/tasks`
- `GET /api/tasks/data-quality`
- `GET /api/tasks/data-quality?queue={queue}&rule={rule}`
- `GET /api/tasks?view=data_quality`
- `GET /api/tasks?queue={queue}&quality={rule}`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `PATCH /api/tasks/:id/assignment`
- `POST /api/tasks/:id/links`
- `POST /api/tasks/:id/attachments`
- `POST /api/tasks/:id/duplicate-review`
- `GET /api/tasks/:id/activity`
- `POST /api/tasks/bulk/review`
- `GET /api/tasks/notifications/external-deliveries`
- `GET /api/dashboard/export?section=tasks`
- `GET /api/dashboard/health`

No new STLoads route and no STLoads mutation is introduced.

## Quality rules

Scheduled checks and on-demand reports must detect:

| Rule | Audit code | Detection |
| --- | --- | --- |
| missing owner or queue | `task_data_quality_missing_owner` | Active task has neither an assigned owner nor a supported queue, or queue normalization produces blank or unsupported queue state. |
| missing due date | `task_data_quality_missing_due_date` | Active task has no due date and needs scheduling before handoff. |
| invalid source link | `task_data_quality_invalid_source_link` | Source kind, source id, source reference, import source, automation source, recurrence source, or loadboard source cannot be resolved or violates tenant scope. |
| orphaned task | `task_data_quality_orphaned_task` | Task lacks a source record and source reference, so it needs linking or archival review. |
| stale blocked state | `task_data_quality_stale_blocked_state` | Blocked task has no recent activity, no owner/queue progress, or unresolved blocker beyond the SLA threshold. |
| overdue without owner | `task_data_quality_overdue_without_owner` | Overdue active task is not assigned to an owner. |
| duplicate candidate | `task_data_quality_duplicate_candidate` | Active task shares title and source context with another active task. |
| missing required evidence | `task_data_quality_missing_required_evidence` | Required checklist item demands evidence but no evidence reference is present. |
| failed notification | `task_data_quality_failed_notification` | External task notification delivery is failed, dead-lettered, or retry-exhausted. |

These checks complement request-time validation in `docs/tasks-validation-rules.md`; request validation prevents new invalid records, while data quality checks find legacy, imported, automated, or drifted records already present.

## Reporting

Report data quality issues by company and queue.

Every report row includes:

- company
- queue
- rule code
- task id
- task title
- status
- priority
- owner
- related entity
- source reference
- first detected timestamp
- last detected timestamp
- severity
- correction route
- bulk review action
- false-positive suppression key
- audit reference
- activity route

The `/tasks` workspace shows a data-quality dashboard using `GET /api/tasks/data-quality` and may also show a data-quality saved view using `GET /api/tasks?view=data_quality` or queue/rule filters such as `GET /api/tasks?queue={queue}&quality={rule}`. The dashboard must use backend-owned issue rows, compact table states, and existing inspector sections. It must not create placeholder rows or browser-invented findings.

## Correction workflows

Provide correction workflows for authorized users.

Required permissions:

- `tasks.read` to view quality findings.
- `tasks.update` to correct title, status, priority, due date, type, related entity, source reference, and blocker state.
- `tasks.assign` to correct owner or queue assignment.
- `tasks.escalate` to escalate stale blocked or failed notification states.
- `tasks.archive` to move corrected terminal records out of active views when appropriate.
- `tasks.admin` for all correction workflows and exceptional administrative corrections.

Corrections use `PATCH /api/tasks/:id` where task-owned update supports the field. Dashboard compatibility routes may remain in use for assignment, status, and bulk corrections until task-owned routes replace them. Every correction must record before state, after state, actor, company, route, operation, reason, correlation id, and redacted values in audit/activity evidence.

The data-quality dashboard exposes safe remediation metadata for `assign_owner_or_queue`, `set_due_date`, `repair_source_link`, `link_or_archive`, `review_blocker`, `review_duplicate`, `attach_required_evidence`, and `review_notification_delivery`. Every row carries a `bulk_review_action` that can be submitted to `POST /api/tasks/bulk/review` when the operator has the relevant permission.

## Runtime audit

`GET /api/tasks/data-quality` writes `task_data_quality_dashboard_read`. The audit event records route, scope, issue count, high-severity count, rule counts, bulk-review route, redaction state, and false-positive suppression policy. It omits task titles, raw source values, notification payloads, attachment names, and restricted customer/carrier data.

## Scheduled checks

Add scheduled checks and tests for each quality rule.

The scheduled check runner must:

- run company-scoped checks only
- cap rows per company and queue
- record rule counts and changed finding counts
- avoid writes to STLoads
- avoid task mutation unless an explicit authorized correction workflow is invoked
- emit metrics for findings by rule and queue
- write sanitized audit evidence for check runs
- suppress duplicate open findings for the same task and rule
- clear findings only after the underlying data is corrected

Suggested schedule:

- every 15 minutes for missing owner, overdue without owner, stale blocked state, failed notification, and missing required evidence
- hourly for missing due date, invalid source link, orphaned task, and duplicate candidate
- daily production summary for company, queue, rule, severity, correction backlog, and oldest unresolved finding

## Test coverage

Tests for each quality rule must cover:

- missing owner is flagged with `missing_owner`
- missing due date is flagged with `missing_due_date`
- invalid source link is flagged with `invalid_source_link`
- orphaned task is flagged with `orphaned_task`
- stale blocked state is flagged with `stale_blocked_state`
- overdue without owner is flagged with `overdue_without_owner`
- duplicate candidate is flagged with `duplicate_candidate`
- missing required evidence is flagged with `missing_required_evidence`
- failed notification is flagged with `failed_notification`
- valid rows are not flagged
- cross-company references fail closed
- archived tasks are excluded from active operational reports unless explicitly requested
- correction workflows require the right permission
- audit evidence is written for check runs and corrections
- false-positive suppression keys are stable by task and rule
- bulk review actions are permission-gated and use `POST /api/tasks/bulk/review`
- STLoads references are treated as related context only

Production readiness is blocked until the six rule families, reporting, correction workflows, scheduled checks, route documentation, and STLoads boundary all have fresh verification evidence.
