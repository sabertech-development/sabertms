# Tasks load workflow integration

Saber TMS load workflow tasks are local operator follow-up records linked to the Saber load timeline. STLoads remains the loadboard of record; these routes do not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Routes:

- `GET /api/tasks/loads/:load_id/tasks`
- `POST /api/tasks/loads/:load_id/tasks`
- `GET /api/tasks/loads/:load_id/blockers`

Operator outcomes:

- Create tasks from load exceptions, appointment misses, tracking gaps, tender issues, carrier issues, and closeout blockers.
- Link tasks to the load timeline through `load_events` and durable `task_load_links` rows.
- Surface open blocking tasks on the related load.
- Prevent load closeout when required blocking tasks remain open.

`POST /api/tasks/loads/:load_id/tasks` requires `tasks.create`, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket. Valid issue kinds are `load_exception`, `appointment_miss`, `tracking_gap`, `tender_issue`, `carrier_issue`, and `closeout_blocker`. Created tasks use entity type `load`, task type `load_follow_up`, source `load_workflow`, source record reference equal to the load id, and default queue `dispatch`.

`GET /api/tasks/loads/:load_id/tasks` requires task read permission and returns linked task records plus load link metadata. Missing or cross-company loads fail closed with `task_load_cross_company_forbidden`.

`GET /api/tasks/loads/:load_id/blockers` returns open linked tasks where `blocks_closeout=true`. `PATCH /api/loadboard/loads/:id/status` and bulk status updates reject closeout with `load_closeout_blocked_by_tasks` while those blockers remain open.

Audit and timeline events:

- `task_load_task_created`
- `task_load_link_created`
- `task_load_blocker_listed`

Migration: `backend/migrations/0047_task_load_links.sql`.
