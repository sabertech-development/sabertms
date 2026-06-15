# Tasks archival policy

Define when completed and canceled tasks become archived. Task rows with status `completed`, `cancelled`, `closed`, or `done` are treated as archived for operational views once they enter that terminal state; retention cleanup remains a separate reviewed process.

Keep archived tasks searchable for authorized users. `GET /api/tasks?archive_scope={active|archived|all}` defaults to `active`; `archived` and `all` require archive permission so supervisors or compliance users can find closed work without returning it to dispatcher queues.

Exclude archived tasks from active operational views by default. The task list route applies `archive_scope=active` when the query omits the parameter, so completed and cancelled tasks do not appear in active queues, workload views, SLA widgets, or saved operational views unless a route explicitly requests an archived scope.

Preserve audit history after archival. Archival changes list visibility only; task mutation audit rows, comments, escalation history, related entity links, and notification evidence remain queryable under existing permission and retention rules.

Route impact: `GET /api/tasks`, `GET /api/tasks/:id`, `GET /api/tasks/:id/comments`, `GET /api/tasks/:id/activity`, `GET /api/dashboard/tasks`, and `GET /api/dashboard/export?section=tasks`. This policy adds no STLoads mutation route.

Task-owned archive and restore controls are `POST /api/tasks/:id/archive` and `POST /api/tasks/:id/restore`. Both routes require archive authority, CSRF, an operator reason, company scope, and optional stale-write protection before writing `task_archive` or `task_restore` audit evidence. Archived tasks remain governed by `GET /api/tasks/retention-policy`, `PUT /api/tasks/:id/legal-hold`, and `POST /api/tasks/:id/delete-attempt`; legal hold blocks cleanup and unauthorized hard-delete attempts write `task_delete_denied`.

STLoads remains the loadboard of record. Task archival governs local Saber TMS task workflow visibility only and does not publish, withdraw, close, requeue, or mutate STLoads board records.
