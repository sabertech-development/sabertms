# Load Boards Repost Workflow

Document: `docs/loadboards-repost-workflow.md`

Support safe repost after withdrawn, expired, failed, closed, or booked-canceled states when the source load and posting profile still allow it.

This adds no backend route. Repost uses existing Load Boards list, duplicate-prevention, push, queue, requeue, export, and audit surfaces.

## Route Surface

- `GET /api/loadboard/loads`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Review

Require review of changed lane, rate, carrier, customer, appointment, document, and visibility data before reposting. Allowed repost requires a still-valid source load, permitted posting profile, non-active duplicate key, idempotency key, and matching permission. Blocked repost returns plain-English reasons without creating STLoads side effects.

Coverage must include allowed repost, blocked repost, changed-data review, duplicate prevention, idempotency, permissions, and audit events.

Audit events are `loadboard_repost_reviewed`, `loadboard_repost_blocked`, and `loadboard_repost_requested`.

STLoads remains the load board of record.
