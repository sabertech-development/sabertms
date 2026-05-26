# Tasks undo-safe mutation feedback

Show clear success and failure states after task actions. The `/tasks` browser route displays route-scoped feedback for successful actions, backend rejections, validation failures, rate limits, conflicts, and network failures instead of silently clearing the table or inspector.

Affected mutation routes:

- `PATCH /api/tasks/:id`
- `PATCH /api/tasks/:task_id/assignment`
- `PATCH /api/tasks/:task_id/priority`
- `PATCH /api/tasks/:task_id/due-date`
- `PATCH /api/tasks/:task_id/status`
- `POST /api/tasks/:task_id/comments`
- `POST /api/tasks/:task_id/escalations`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

Roll back optimistic UI updates when the backend rejects the change. Optimistic row state keeps a pre-mutation snapshot of rows and selected task id; rejection restores that snapshot and shows `Action failed` with the route that rejected the change.

Preserve user input on validation failure. Validation feedback keeps the attempted field/value draft attached to the feedback state so operators can correct the rejected value without retyping unrelated context.

Avoid silent failures. Every mutation path must produce one of `Action saved`, `Action failed`, or `Validation failed` feedback and keep the current table, filters, selected task, and inspector context visible.

STLoads remains the loadboard of record. Undo-safe feedback only reflects local Saber TMS task UI state and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
