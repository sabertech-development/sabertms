# Load Boards Aged Posting Cleanup

Document: `docs/loadboards-aged-posting-cleanup.md`

Identify stale posted, queued, failed, refreshed, and webhook-pending records that need withdraw, refresh, close, retry, or manager review.

This adds no backend route. Aged posting cleanup uses existing Load Boards list, event, bulk review, task, notification, and lifecycle routes.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/events`
- `POST /api/loadboard/loads/bulk`
- `POST /api/dashboard/actions/create-task`
- `GET /api/loadboard/loads/notifications`

## Cleanup Rules

Support filtered cleanup queues and safe bulk review without automatically mutating risky records. Cleanup suggestions must identify the reason, stale age, recommended safe action, blocked cleanup reason, and whether manager review is required.

Coverage must include stale detection, cleanup suggestions, bulk review, blocked cleanup, permissions, notifications, and audit events.

Audit events are `loadboard_aged_posting_cleanup_suggested`, `loadboard_aged_posting_cleanup_blocked`, and `loadboard_aged_posting_cleanup_reviewed`.

STLoads remains the load board of record.
