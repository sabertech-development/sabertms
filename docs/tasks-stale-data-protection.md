# Tasks stale data protection

Use version checks or updated-at checks for task updates. `PATCH /api/tasks/:id` requires the caller to submit `expected_updated_at` from the row the operator last reviewed, and comment creation uses `expected_task_updated_at` for the parent task.

Reject stale writes with a conflict response. A mismatched timestamp returns HTTP 409 with `stale_task_update_conflict`, `current_updated_at`, and a `refresh_route` so the browser can refresh the task before retrying.

Let the user refresh and reapply changes. The stale conflict feedback keeps the attempted draft visible, offers a refresh path for the current task, and leaves reapply as an explicit operator action after the refreshed row is visible.

Test concurrent update conflicts through backend source-contract checks for the timestamp guard and response body, plus frontend checks for refresh and reapply feedback.

STLoads remains the loadboard of record. Task stale data protection guards local Saber TMS task workflow writes only; it does not publish, withdraw, close, requeue, or mutate STLoads board records.
