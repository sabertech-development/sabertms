# Tasks Queue Management

## Scope

Tasks queue management defines the production queue set, queue move controls, audit expectations, and queue reporting surface for the `/tasks` workflow. `GET /api/tasks/queues` is the task-owned queue summary contract; the task list, dashboard compatibility routes, exports, and the existing Tasks table/filter surface use the same queue definitions.

## Operational Queues

The supported operational queues are:

- dispatch
- tracking
- documents
- billing
- compliance
- customer service
- STLoads exceptions

The supported v1 queue views are:

- My Tasks
- Team Queue
- Due Soon
- Overdue
- Blocked
- Unassigned
- Escalated
- Completed
- Archived

`GET /api/tasks/queues` returns these views with `id`, `label`, `description`, `api_route`, `browser_route`, empty-state title/action copy, and company-scoped counts. Counts are computed from `tasks` only for the authenticated company and never fall back to demo, sample, placeholder, or cross-company rows.

Task-owned create and update routes normalize aliases such as `Accounting` to `billing`, `document` to `documents`, `customer-service` to `customer_service`, and `STLoads exceptions` to `stloads_exceptions`. Unknown or blank queue values return `invalid_task_queue`.

## Queue Moves

Authorized users with task assignment authority may move tasks between queues through `PATCH /api/tasks/:id` by sending the `queue` field. Queue moves require the same company scope, CSRF token, idempotency key, rate-limit bucket, concurrency guard, and audit behavior as other protected task mutations. Users without assignment authority cannot move tasks between queues.

## Audit And Reporting

Queue changes are tracked in the audit log with route `PATCH /api/tasks/:id`, operation `task_queue_move`, actor, company, task id, before queue, after queue, related entity, correlation id, and redacted before/after task snapshots. Ordinary updates that do not change queue continue to use `task_update`.

Filter and report by queue through the task list, dashboard compatibility list, and export routes. Queue filters must remain company-scoped and must not include users or queue records outside the current company.

## Route Impact

Queue management uses the queue summary route plus existing task list, dashboard, export, and mutation routes:

```text
/tasks?queue={queue}
GET /api/tasks/queues
GET /api/dashboard/tasks?queue={queue}
GET /api/tasks?queue={queue}
PATCH /api/tasks/:id
GET /api/dashboard/export?section=tasks&queue={queue}
POST /api/dashboard/actions/assign
POST /api/dashboard/bulk
```

## Release Rule

A queue-management task is not production complete until queue filters work on list/export surfaces, authorized users can move tasks between queues, unauthorized users are blocked, queue changes are audited, and release evidence records route coverage in `apiroutes.md`.

STLoads remains the loadboard of record. Tasks queue management may route Saber TMS follow-up work for STLoads exceptions, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
