# Tasks loadboard workflow integration

Create tasks for failed STLoads publish, sync mismatch, posting rejection, stale posting, and loadboard response follow-up. The workflow links every task to the loadboard posting or STLoads sync record through `task_loadboard_links`.

Link tasks to the loadboard posting or STLoads sync record. Retry eligible loadboard actions from authorized task actions. Audit all loadboard task actions.

Routes:

- `GET /api/tasks/loadboard/:loadboard_event_id/tasks`
- `POST /api/tasks/loadboard/:loadboard_event_id/tasks`
- `POST /api/tasks/loadboard/:loadboard_event_id/retry`

`GET /api/tasks/loadboard/:loadboard_event_id/tasks` returns company-scoped task records and link metadata for the STLoads/loadboard event. `POST /api/tasks/loadboard/:loadboard_event_id/tasks` requires task create permission, load visibility, `x-sabertms-csrf: tasks.v1`, idempotency, company scope, and the Tasks write rate-limit bucket before writing `task_loadboard_task_created` and `task_loadboard_link_created`.

`POST /api/tasks/loadboard/:loadboard_event_id/retry` retries eligible loadboard actions from authorized task actions by recording a local retry request against the linked task and appending `task_loadboard_retry_requested` to the load timeline. The route requires task update permission, load visibility, CSRF, idempotency, company scope, and a retryable STLoads/loadboard event; non-retryable events return `task_loadboard_retry_not_eligible`.

Audit all loadboard task actions. Task creation, link creation, and retry requests write Tasks audit records, and retry handoff details stay tied to the original STLoads event, task id, remote record id, and correlation id. STLoads remains the loadboard of record; Tasks records operator follow-up and retry intent but does not publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes.
