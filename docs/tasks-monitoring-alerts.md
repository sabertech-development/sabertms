# Task monitoring alerts

Task monitoring alerts cover production health for the Saber TMS Tasks workspace.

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

## Alert policy

| Signal | Metric | Owner | Severity | Threshold | Response |
| --- | --- | --- | --- | --- | --- |
| `high_error_rate` | `tasks_mutation_failures_total` | backend owner | critical | 15 failed task mutations in 10 minutes or task route 5xx over 2% for 5 minutes. | Check task route errors, database connectivity, migration state, permission drift, idempotency conflicts, and audit-write failures before retrying unsafe mutations. |
| `slow_task_queries` | `tasks_query_latency_ms` | database owner | high | p95 over 750ms for 10 minutes or p95 over 1500ms for 5 minutes. | Review task query plans, task indexes, broad filters, database locks, Code Engine CPU, and export volume. |
| `escalation_spike` | `tasks_escalation_count` | operations owner | high | 10 active escalated tasks for 10 minutes or 5 new escalations in 5 minutes. | Review escalated queues, SLA state, blocked STLoads follow-up tasks, assignment gaps, and duplicate escalation attempts. |
| `overdue_spike` | `tasks_overdue_count` | operations owner | high | Overdue count increases by 25% in 15 minutes or exceeds 50 active tasks. | Review overdue queues, due-date filters, owner coverage, blocked related workflows, and task assignment rules. |
| `failed_exports` | `tasks_export_failures_total` | ops owner | medium | 3 failed task exports in 30 minutes or repeated exports reaching configured row caps. | Check export audit rows, task filters, CSV generation, browser download behavior, export permission, and row-cap pressure. |
| `auth_failures` | `auth_session_failures_total` | security owner | critical | 5 unexpected 401 or 403 responses per task route in 10 minutes for authenticated operators. | Check session cookies, auth middleware, task permission policy, CSRF headers, company scope, and possible credential or permission incidents. |

## Release gate

Release is blocked when any required Tasks alert signal lacks an owner, severity, threshold, response step, or route coverage. Alert evidence must be reviewed with `docs/tasks-observability.md` before production signoff.

STLoads remains the loadboard of record. Task monitoring alerts may report STLoads-origin follow-up task pressure, but they do not create, publish, withdraw, close, requeue, or mutate STLoads board records.
