# Load Boards Bulk Posting Review

Document: `docs/loadboards-bulk-posting-review.md`

Load Boards bulk posting review adds a review step before bulk post, retry, withdraw, close, refresh, owner assignment, and export actions. This adds no backend route; it documents the review contract over existing Load Boards bulk, retry, lifecycle, refresh, owner, and export routes.

## Route Surface

- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`

## Review Evidence

The review response must show affected, skipped, blocked, duplicate, stale, unsafe, permission-denied, and provider-degraded records before any mutation or export starts. Bulk preview and bulk preview evidence must preserve the selected ids, current filter scope, operator reason, idempotency key, and expected action.

Bulk execution may produce partial success, but every affected, skipped, blocked rows, duplicate rows, provider outage, idempotency, permissions, and audit logging outcome must be visible to the operator and written as redacted audit evidence.

Audit events are `loadboard_bulk_posting_reviewed`, `loadboard_bulk_posting_partial_success`, `loadboard_bulk_posting_blocked`, and `loadboard_bulk_posting_permission_denied`.

STLoads remains the load board of record. Bulk review does not create STLoads side effects until an existing explicit action route is submitted after review.
