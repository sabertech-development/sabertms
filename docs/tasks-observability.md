# Task observability

Task observability covers the production Saber TMS Tasks workspace and task-owned API routes.

## Route coverage

- `/tasks`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/export?section=tasks`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

## Structured logs

Task route logs use source `saber_tms` and scope `tasks`. Every task route log must include route, operation, company, actor, task id when available, correlation id, result, and duration in milliseconds. Payloads, comment bodies, contact values, credentials, tokens, cookies, authorization headers, rates, margins, invoice values, and restricted notes must be redacted before logging.

Required operation names include `task_list`, `task_detail`, `task_create`, `task_update`, `task_comment_list`, `task_comment_create`, `task_activity_list`, `task_export`, `task_bulk_assign`, `task_bulk_status`, and `task_bulk_priority`.

## Metrics

| Metric | Purpose |
| --- | --- |
| `tasks_query_latency_ms` | Task list, detail, comments, activity, and export read latency. |
| `tasks_mutation_failures_total` | Failed create, update, comment, status, assignment, escalation, and compatible dashboard task mutations. |
| `tasks_overdue_count` | Active overdue task count by company and queue. |
| `tasks_unassigned_count` | Active unassigned task count by company and queue. |
| `tasks_escalation_count` | Active escalated task count by company and queue. |
| `tasks_bulk_action_failures_total` | Failed task bulk assign, status, priority, export, and future queue operations. |
| `tasks_error_rate` | Task route error percentage by route, operation, company, and status class. |
| `tasks_queue_depth` | Task queue depth by company, queue, priority, and SLA state. |
| `tasks_notification_failures_total` | Failed task notification reads, preference writes, due-soon runs, delivery attempts, and unread/read mutations. |
| `tasks_import_failures_total` | Failed validation and execution attempts on `POST /api/tasks/import/validate` and `POST /api/tasks/import`. |
| `tasks_stale_updates_total` | Stale update and stale comment attempts that return `stale_task_update_conflict`. |
| `tasks_permission_denials_total` | Permission denials for authenticated users across task list, detail, mutation, export, notification, import, and bulk routes. |

Dashboard-ready metric payloads include source, scope, company, route, operation, metric, numeric value, correlation id, and `dashboard_ready=true`.

## Route Failure Matrix

The route failure matrix is documented in `docs/tasks-route-failure-matrix.md`. It covers route-level correlation id behavior, retryable failures, degraded section states, normal permitted-user response expectations, dashboard-ready metrics, and operator actions for task list, detail, create, update, comments, activity, export, bulk action, import, and notification routes.

## Alert thresholds

| Signal | Metric | Severity | Threshold | Runbook |
| --- | --- | --- | --- | --- |
| `slow_task_queries` | `tasks_query_latency_ms` | high | p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes. | `slow-task-queries` |
| `mutation_failures` | `tasks_mutation_failures_total` | critical | 15 failed task mutations in 10 minutes or 5xx over 2% for 5 minutes. | `task-mutation-failures` |
| `overdue_spike` | `tasks_overdue_count` | high | Overdue count increases by 25% in 15 minutes or exceeds 50 active tasks. | `overdue-spike` |
| `unassigned_spike` | `tasks_unassigned_count` | medium | Unassigned count exceeds 25 active tasks for 15 minutes. | `unassigned-backlog` |
| `escalation_spike` | `tasks_escalation_count` | high | 10 escalated active tasks for 10 minutes. | `escalation-spike` |
| `bulk_action_failures` | `tasks_bulk_action_failures_total` | high | 3 failed bulk task operations in 30 minutes. | `bulk-action-failures` |

## Runbook anchors

### slow-task-queries

Check `GET /api/dashboard/tasks`, `GET /api/tasks`, comments, activity, and export latency by company and route. Review query plans in `docs/tasks-query-plans.md`, database locks, broad filters, missing indexes, and Code Engine resource saturation.

### task-mutation-failures

Check create, update, comment, status, assignment, and dashboard compatibility action errors. Verify auth, permission, CSRF, idempotency, company scope, validation, and audit-write errors before retrying unsafe mutations.

### overdue-spike

Review queues with rising overdue work, SLA filters, due-date calculations, assignment coverage, and blocked related load or document workflows.

### unassigned-backlog

Review queue assignment rules, missing owners, failed assignment actions, and company-scoped user visibility.

### escalation-spike

Review escalation policy changes, overdue blockers, unassigned critical work, and repeated escalation attempts for the same task condition.

### bulk-action-failures

Check bulk route responses, per-task failures, permission drift, stale rows, validation failures, idempotency state, and audit-write errors.

STLoads remains the loadboard of record. Task observability may reference STLoads-origin task source data, but it must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
