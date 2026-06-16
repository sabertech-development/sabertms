# Load Boards Booked-To-Load Handoff

Document: `docs/loadboards-booked-to-load-handoff.md`

When a board response is booked, update load assignment, carrier context, rate context, documents, tracking readiness, tasks, and audit safely and idempotently.

This adds no backend route. Booked-to-load handoff uses existing carrier response, task, notification, tracking readiness, document, and audit routes.

## Route Surface

- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/handoffs/:id`
- `POST /api/loadboard/stloads/carrier-responses/:id/accept`
- `POST /api/dashboard/actions/create-task`
- `GET /api/loadboard/loads/notifications`

## Safety Rules

Prevent double assignment, stale booking, restricted carrier assignment, or unsafe overwrite of existing dispatch work. Idempotent handoff must preserve the first accepted booking, record duplicate booking evidence, and block canceled booking or stale load transitions.

Coverage must include booked handoff, duplicate booking, canceled booking, stale load, existing carrier conflict, permissions, notifications, and audit events.

Audit events are `loadboard_booked_to_load_handoff_requested`, `loadboard_booked_to_load_handoff_blocked`, and `loadboard_booked_to_load_handoff_completed`.

STLoads remains the load board of record.
