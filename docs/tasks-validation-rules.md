# Tasks validation rules

Require valid title, status, priority, type, owner or queue, due date rules, and related entity rules for task create and update requests. Validation runs before mutation, audit, notification, or task workflow side effects.

Reject invalid status transitions. Tasks may move between active states, may close from open or in-progress when blockers allow it, and completed or cancelled tasks must be reopened before another terminal transition.

Reject references outside the current company. Assignees and supported related entities are checked inside the authenticated company boundary before a task is created or changed.

Return field-level validation errors. `POST /api/tasks` and `PATCH /api/tasks/:id` return HTTP 400 `task_validation_failed` with `field_errors[]`, where each item includes `field`, `code`, and `message`.

STLoads remains the loadboard of record. Validation protects local Saber TMS task workflow records and does not publish, withdraw, close, requeue, or mutate STLoads board records.
