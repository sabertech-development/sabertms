# Tasks lifecycle state machine tests

Test create, assign, start, pause, complete, cancel, reopen, escalate, and close transitions against the task lifecycle state machine. The covered statuses are `open`, `in_progress`, `blocked`, `completed`, and `cancelled`.

Test invalid transitions. Blocked tasks cannot complete until unblocked, completed tasks cannot be cancelled, cancelled tasks must reopen before completion, and unknown target statuses are rejected as `invalid_task_status` or `invalid_task_status_transition`.

Test permission-restricted transitions. Create requires task create permission, assignment requires task assign permission, status lifecycle changes require task update or status permission, and escalation requires task escalate permission.

Test audit creation for every lifecycle transition. Create writes `task_create`, assignment writes assignment-change audit, status lifecycle actions write `task_update`, and escalation writes `task_escalation_created` through the task escalation history audit path.

Routes covered by the lifecycle test contract include `POST /api/tasks`, `PATCH /api/tasks/:id`, `POST /api/tasks/:id/escalations`, `POST /api/dashboard/actions/status`, and `POST /api/dashboard/bulk`.

STLoads remains the loadboard of record. Task lifecycle tests validate local Saber TMS task workflow only and do not create, publish, withdraw, close, requeue, or mutate STLoads board records.
