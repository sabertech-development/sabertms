# Tasks tracking workflow integration

Saber TMS tracking tasks are local operator follow-up records linked to load tracking events. STLoads remains the loadboard of record; these routes do not create, publish, withdraw, close, requeue, or mutate STLoads board records.

Routes:

- `GET /api/tasks/tracking/:tracking_event_id/tasks`
- `POST /api/tasks/tracking/:tracking_event_id/tasks`
- `POST /api/tasks/tracking/:tracking_event_id/sync`

Operator outcomes:

- Create tasks for stale check calls, missing GPS events, late pickup risk, late delivery risk, and unresolved tracking exceptions.
- Link tasks to tracking events stored in `load_events`.
- Update tracking task status when the related exception clears.
- Avoid duplicate tracking tasks for the same active exception.

`POST /api/tasks/tracking/:tracking_event_id/tasks` requires `tasks.create`, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket. Valid issue kinds are `stale_check_call`, `missing_gps_event`, `late_pickup_risk`, `late_delivery_risk`, and `unresolved_tracking_exception`. Created tasks use task type `tracking_check`, source `tracking_workflow`, entity type `load`, and default queue `tracking`.

`GET /api/tasks/tracking/:tracking_event_id/tasks` requires task read permission and returns linked task records plus tracking link metadata for the authenticated company. Missing or cross-company tracking events fail closed with `task_tracking_cross_company_forbidden`.

`POST /api/tasks/tracking/:tracking_event_id/sync` requires `tasks.update`, `x-sabertms-csrf: tasks.v1`, an idempotency key, company scope, and the Tasks write rate-limit bucket. Tracking states `current`, `resolved`, `cleared`, `complete`, and `completed` close linked open tracking tasks and stamp `resolved_at`; unresolved states keep tasks active.

Duplicate active tracking tasks are blocked per company, tracking event, and issue kind through `task_tracking_links_active_dedupe_idx` and the route-level `duplicate_active_tracking_task` response.

Audit events:

- `task_tracking_task_created`
- `task_tracking_link_created`
- `task_tracking_task_synced`

Migration: `backend/migrations/0049_task_tracking_links.sql`.
