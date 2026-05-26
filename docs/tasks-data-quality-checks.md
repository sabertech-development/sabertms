# Tasks data quality checks

Tasks data quality checks define scheduled and operator-visible checks for company-scoped task records. STLoads remains the loadboard of record; data quality checks may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This policy adds no runtime route. No new backend route is introduced for v1 data quality checks; quality findings use existing task list, task update, activity, and export routes until a dedicated durable quality endpoint is approved.

Covered routes:

- `GET /api/tasks`
- `GET /api/tasks?view=data_quality`
- `GET /api/tasks?queue={queue}&quality={rule}`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`
- `GET /api/dashboard/health`

No new STLoads route and no STLoads mutation is introduced.

## Quality rules

Scheduled checks and on-demand reports must detect:

| Rule | Audit code | Detection |
| --- | --- | --- |
| missing owner or queue | `task_data_quality_missing_owner_queue` | Active task has neither an assigned owner nor a supported queue, or queue normalization produces blank or unsupported queue state. |
| impossible due dates | `task_data_quality_impossible_due_date` | Due date is unparsable, outside approved operational bounds, missing timezone, earlier than created time by an impossible margin, or incompatible with recurrence rules. |
| orphaned related entities | `task_data_quality_orphaned_related_entity` | Related load, document, accounting, tracking, message, customer, carrier, or STLoads-origin reference is absent, cross-company, deleted, or no longer visible to the task company. |
| invalid source records | `task_data_quality_invalid_source_record` | Source kind, source id, source reference, import source, automation source, recurrence source, or loadboard source cannot be resolved or violates tenant scope. |
| invalid status values | `task_data_quality_invalid_status` | Status is outside `open`, `in_progress`, `blocked`, `completed`, or `cancelled`, or a terminal task carries active-only state. |
| stale unresolved blockers | `task_data_quality_stale_unresolved_blocker` | Blocked, escalated, dependency-blocked, or critical task has no recent activity, no owner/queue progress, or unresolved blocker beyond the SLA threshold. |

These checks complement request-time validation in `docs/tasks-validation-rules.md`; request validation prevents new invalid records, while data quality checks find legacy, imported, automated, or drifted records already present.

## Reporting

Report data quality issues by company and queue.

Every report row should include:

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
- activity route

The `/tasks` workspace may show a data-quality saved view using `GET /api/tasks?view=data_quality` or queue/rule filters such as `GET /api/tasks?queue={queue}&quality={rule}`. The view must use backend task rows, compact table states, and existing inspector sections. It must not create placeholder rows or browser-invented findings.

## Correction workflows

Provide correction workflows for authorized users.

Required permissions:

- `tasks.read` to view quality findings.
- `tasks.update` to correct title, status, priority, due date, type, related entity, source reference, and blocker state.
- `tasks.assign` to correct owner or queue assignment.
- `tasks.escalate` to escalate stale unresolved blockers.
- `tasks.archive` to move corrected terminal records out of active views when appropriate.
- `tasks.admin` for all correction workflows and exceptional administrative corrections.

Corrections use `PATCH /api/tasks/:id` where task-owned update supports the field. Dashboard compatibility routes may remain in use for assignment, status, and bulk corrections until task-owned routes replace them. Every correction must record before state, after state, actor, company, route, operation, reason, correlation id, and redacted values in audit/activity evidence.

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

- every 15 minutes for missing owner or queue and stale unresolved blockers
- hourly for impossible due dates, invalid status values, invalid source records, and orphaned related entities
- daily production summary for company, queue, rule, severity, correction backlog, and oldest unresolved finding

## Test coverage

Tests for each quality rule must cover:

- valid rows are not flagged
- invalid rows are flagged with the stable rule code
- cross-company references fail closed
- archived tasks are excluded from active operational reports unless explicitly requested
- correction workflows require the right permission
- audit evidence is written for check runs and corrections
- STLoads references are treated as related context only

Production readiness is blocked until the six rule families, reporting, correction workflows, scheduled checks, route documentation, and STLoads boundary all have fresh verification evidence.
