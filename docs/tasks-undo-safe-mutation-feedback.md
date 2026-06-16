# Tasks undo-safe mutation feedback

Show clear success and failure states after task actions. The `/tasks` browser route displays route-scoped feedback for successful actions, backend rejections, validation failures, rate limits, conflicts, and network failures instead of silently clearing the table or inspector.

Backend task mutation responses include `mutation_feedback` when a route changes task state. The feedback object contains `feedback_state`, `mutation_kind`, `route`, `changed_fields`, `next_safe_action`, `undo_available`, optional `undo_route`, optional `corrective_action`, and optional `operator_message`. It covers assignment, status change, due-date update, priority update, comment, attachment, and bulk action feedback. `changed_fields` reports safe before/after values for task fields changed by the route; restricted internal, financial, contact, credential, cross-company, or provider payload data must not be included.

Affected mutation routes:

- `PATCH /api/tasks/:id`
- `PATCH /api/tasks/:task_id/assignment`
- `PATCH /api/tasks/:task_id/priority`
- `PATCH /api/tasks/:task_id/due-date`
- `PATCH /api/tasks/:task_id/status`
- `POST /api/tasks/:task_id/comments`
- `POST /api/tasks/:task_id/escalations`
- `POST /api/tasks/:id/undo`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

Roll back optimistic UI updates when the backend rejects the change. Optimistic row state keeps a pre-mutation snapshot of rows and selected task id; rejection restores that snapshot and shows `Action failed` with the route that rejected the change.

`POST /api/tasks/:id/undo` applies safe undo when business rules allow it. The route requires an authenticated Saber session, company scope, task update permission, `x-sabertms-csrf: tasks.v1`, `idempotency-key`, and the Tasks write rate-limit bucket. The request includes `mutation_kind`, `expected_current_updated_at`, `restore_to`, and `reason`. Undo is denied with `task_stale_undo_denied` when the current task row no longer matches the expected timestamp. Undo is denied with `task_undo_denied` when the requested reversal is not safe. Successful undo writes `task_undo_applied`; denied or stale undo attempts write `task_undo_denied` or `task_stale_undo_denied` when audit can be recorded.

Where direct undo is unsafe, feedback returns `undo_available=false` and a `corrective_action`. External publication, provider handoff, or STLoads-like actions require a correction or compensating action rather than silently reverting local state.

Preserve user input on validation failure. Validation feedback keeps the attempted field/value draft attached to the feedback state so operators can correct the rejected value without retyping unrelated context.

Avoid silent failures. Every mutation path must produce one of `Action saved`, `Action failed`, or `Validation failed` feedback and keep the current table, filters, selected task, and inspector context visible.

STLoads remains the loadboard of record. Undo-safe feedback only reflects local Saber TMS task UI state and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
