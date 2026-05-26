# Tasks post-deploy monitoring checklist

Tasks post-deploy monitoring checklist defines the first production observation window after a Tasks release. STLoads remains the loadboard of record; monitoring may report STLoads-origin task pressure, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This checklist adds no runtime route. No new backend route is introduced for post-deploy monitoring; it observes existing task, dashboard compatibility, export, health, comment, escalation, bulk, and session routes.

Covered routes:

- `GET /api/auth/session`
- `GET /api/dashboard/tasks`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `POST /api/tasks/:id/escalations`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export?section=tasks`
- `GET /api/dashboard/health`

No new STLoads route and no STLoads mutation is introduced.

## Metrics to watch

Monitor these signals after release:

| Signal | Metric or evidence | Owner |
| --- | --- | --- |
| task route error rates | route logs, HTTP 4xx/5xx rate, auth/session failures | ops owner |
| query latency | `tasks_query_latency_ms` p95 and p99 for list, detail, comments, activity, widgets, and export reads | backend owner |
| mutation failures | `tasks_mutation_failures_total` for create, update, comment, escalation, and bulk compatibility routes | backend owner |
| queue backlog | `tasks_unassigned_count`, queue depth, oldest unassigned task age, blocked queue count | operations owner |
| overdue spikes | `tasks_overdue_count`, overdue-by-priority counts, due-today drift | operations owner |
| notification failures | `tasks_notification_failures_total`, in-app notification failures, mention delivery failures, external channel failures | notifications owner |
| export failures | `tasks_export_failures_total`, export timeout count, export redaction failure, export audit failure | compliance owner |

All logs and metric samples must redact restricted fields and must not include credentials, tokens, restricted notes, contact data, financial data, raw provider payloads, or cross-company data.

## first-hour review window

Run the first-hour review window immediately after deployment and again at the end of the first hour.

Required checks:

- Confirm `GET /api/auth/session`, `GET /api/dashboard/tasks`, `GET /api/tasks`, and `GET /api/dashboard/health` are healthy.
- Confirm route error rates are within the alert threshold for task list, detail, comment, activity, mutation, bulk, escalation, and export routes.
- Confirm query latency is inside the approved performance target.
- Confirm mutation failures are not elevated above pre-release baseline.
- Confirm queue backlog and overdue spikes are explainable by real production work, not route failure or UI refresh failure.
- Confirm notification failures and export failures have no unresolved critical alert.
- Confirm the `/tasks` visual contract remains stable: No demo records, No placeholder records, No browser-invented rows, compact backend-owned rows, route-owned empty/error states, and no stack traces.
- Record post-deploy findings in release documentation before the first-hour review closes.

## first-day review window

Run the first-day review window at the end of the first business day after deployment.

Required checks:

- Compare task route error rates, query latency, mutation failures, queue backlog, overdue spikes, notification failures, and export failures against first-hour results and pre-release baselines.
- Verify no recurring auth/session failure, tenant-scope warning, redaction warning, export audit failure, notification dead letter, or stale write spike remains unresolved.
- Review `GET /api/tasks/:id/activity` samples for create, update, comment, escalation, bulk, and export evidence.
- Review `GET /api/dashboard/export?section=tasks` redaction evidence with compliance owner.
- Review queue backlog and overdue spikes with operations owner and supervisor owner.
- Record post-deploy findings, accepted risks, follow-up owners, and due dates in release documentation.

## owners for monitoring response

Assign owners for monitoring response before deployment:

- ops owner: route availability, Code Engine health, route error rates, rollback coordination
- backend owner: query latency, mutation failures, stale writes, database health, route logs
- frontend owner: visual contract, table stability, stale/error states, browser-only regressions
- operations owner: queue backlog, overdue spikes, dispatcher impact, supervisor escalation
- notifications owner: notification failures, mentions, external delivery, retry queues
- compliance owner: export failures, redaction evidence, audit evidence, restricted field handling
- release owner: first-hour review window, first-day review window, post-deploy findings, go/no-go follow-up

## Release documentation

Record post-deploy findings in release documentation with:

- deployment identifier
- reviewer
- review window
- route
- signal
- expected threshold
- observed value
- severity
- owner
- mitigation
- accepted risk, if any
- follow-up due date

Unowned critical findings block release closure. Any unresolved route error rate, query latency, mutation failure, queue backlog, overdue spike, notification failure, export failure, redaction failure, cross-company risk, visual contract break, or STLoads boundary concern must stay open until an owner records mitigation and disposition.

## STLoads boundary

STLoads remains the loadboard of record. Post-deploy monitoring may observe local task workflow issues related to STLoads-origin follow-up work, but monitoring actions must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records. Any signal suggesting Tasks mutated STLoads outside explicit loadboard-owned handoff routes is a production incident and release blocker.
