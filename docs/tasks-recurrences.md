# Tasks Recurrences

Tasks recurrences Support daily, weekly, monthly, and custom recurring task schedules for local Saber TMS task workflow. Recurrence schedules are company-scoped and may use task-template fields, but they are not STLoads board records.

## Routes

```text
GET /api/tasks/recurrences
POST /api/tasks/recurrences
PATCH /api/tasks/recurrences/:id
POST /api/tasks/recurrences/:id/pause
POST /api/tasks/recurrences/run-due
```

Recurrence management requires `tasks.recurrence`, `tasks.admin`, or `search.admin`, company scope, the `x-sabertms-csrf: tasks.v1` header for writes, and the Tasks write rate-limit bucket. Reads use the Tasks read bucket.

## Scheduling

Schedules support `daily`, `weekly`, `monthly`, and `custom` frequencies with a positive interval. Custom schedules use `custom_interval_minutes`. Pausing sets `paused_at` and disables future generation; ending recurrence uses `ends_at`.

## Generation

Generate due tasks idempotently through `POST /api/tasks/recurrences/run-due`. Each generated task records a generation key in `task_recurrence_generations` with a unique `(company_name, recurrence_id, generation_key)` constraint, so retries do not create duplicate task instances.

## Audit

Allow pausing and ending recurrence through audited recurrence updates. Audit generated recurring task instances with `task_recurrence_generated`; schedule changes use `task_recurrence_create`, `task_recurrence_update`, and `task_recurrence_pause`.

## STLoads Boundary

STLoads remains the loadboard of record. Recurring tasks may create local Saber TMS follow-up work for STLoads exceptions, but they must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
