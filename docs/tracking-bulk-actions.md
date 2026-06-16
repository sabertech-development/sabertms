# Tracking bulk actions

Tracking bulk actions define the review-first workflow for applying safe updates across many Tracking records.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Support bulk request update, assign owner, escalate, mark verified, close verified, create task, export, and notify where permitted.

Require review of affected, skipped, blocked, stale, restricted, unsafe, and permission-denied records before applying changes.

## Route coverage

Bulk actions use existing routes:

- `POST /api/loadboard/loads/tracking/bulk-exception-review`
- `GET /api/loadboard/loads/tracking/export`
- `POST /api/tasks`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `POST /api/loadboard/loads/:id/tracking/closeout`

Bulk request update, assign owner, escalate, mark verified, close verified, create task, export, and notify each require permission checks and review before execution. Unsafe, stale, restricted, blocked, skipped, and permission-denied rows remain visible in the review result with safe reasons.

## Test coverage

Tests cover bulk preview, partial success, blocked rows, stale rows, idempotency, permissions, notifications, and audit logging.

Idempotency is required for mutation batches. Partial success returns per-record results without retrying already-successful rows. Notifications are generated only after customer visibility and redaction checks.

## Audit

Bulk action audit events include:

- `tracking_bulk_action_reviewed`
- `tracking_bulk_action_applied`
- `tracking_bulk_action_partially_applied`

Audit summaries include actor, company, action, affected count, skipped count, blocked count, stale count, restricted count, permission-denied count, idempotency key, timestamp, and correlation id when available.
