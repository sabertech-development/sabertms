# Tasks bulk action review step

Show affected task count before bulk assign, status, priority, queue, due date, or escalation changes. The review is a task-owned preflight step that reads selected task ids from the authenticated company and returns the count of eligible tasks, blocked rows, queue spread, related entity spread, warnings, and the mutation route that would be used after confirmation.

Route:

- `POST /api/tasks/bulk/review`

Existing mutation routes reviewed by the preflight step:

- `POST /api/dashboard/bulk`
- `PATCH /api/tasks/bulk/priority`

Warn when selected tasks cross queues or related entity types. The response includes warning codes such as `cross_queue_bulk_action`, `cross_entity_bulk_action`, `bulk_status_change`, and `bulk_due_date_change` so the browser can show compact operator review chips before the mutation starts.

Require confirmation for high-risk bulk changes. Status, due-date, queue, escalation, cross-queue, cross-entity, and large selected sets return `requires_confirmation=true`; the `/tasks` UI opens a confirmation review panel before it starts the existing bulk mutation flow.

Return per-task success and failure results. The review response includes `per_task[]` rows with `task_id`, eligibility, and failure reason for invalid ids, cross-company or missing rows, and inactive tasks. Final mutation result copy continues to use the existing per-task success and failure result helpers.

STLoads remains the loadboard of record. Bulk task review reads local Saber TMS task state only and must not create, publish, withdraw, close, requeue, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
