# Tasks Team Workload View

## Scope

Tasks team workload view gives operations a live backend count of open work by owner, queue, priority, overdue state, and due-today state. It is an enterprise workload report for the `/tasks` workflow, not a demo widget or browser-only aggregate.

## Workload Counts

`GET /api/tasks/workload` returns task counts by owner, queue, and priority. Each row includes:

- owner
- queue
- priority
- total count
- overdue state count
- due-today state count
- route target back to the filtered `/tasks` view

Counts are computed from live backend counts in the `tasks` table for the authenticated company. Owner joins are constrained to the current company so the response can Exclude users and queues outside the current company.

## Filter Links

Link workload rows back to filtered task views with route targets in this shape:

```text
/tasks?owner={owner}&queue={queue}&priority={priority}
```

The same filters are supported by the task-owned list route and dashboard compatibility list route:

```text
GET /api/tasks?owner={owner}&queue={queue}&priority={priority}
GET /api/dashboard/tasks?owner={owner}&queue={queue}&priority={priority}
```

## Route Impact

The workload view adds one task-owned read route and reuses existing list/filter routes:

```text
/tasks
/tasks?owner={owner}&queue={queue}&priority={priority}
GET /api/tasks/workload
GET /api/tasks?owner={owner}&queue={queue}&priority={priority}
GET /api/dashboard/tasks?owner={owner}&queue={queue}&priority={priority}
```

`GET /api/tasks/workload` is authenticated, permission-gated with task read access, company-scoped, rate-limited in the Tasks read bucket, and returns no cross-company users or queues.

## Release Rule

A team workload view task is not production complete unless workload counts come from live backend counts, users and queues outside the current company are excluded, workload rows link back to filtered task views, and route coverage is recorded in `apiroutes.md`.

STLoads remains the loadboard of record. Tasks team workload view may count Saber TMS follow-up work for STLoads exceptions, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
