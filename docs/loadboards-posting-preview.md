# Load Boards Posting Preview

Document: `docs/loadboards-posting-preview.md`

Show exactly what will be visible externally before publish, including lane, equipment, timing, rate visibility, contact visibility, notes, documents, and expiration.

This adds no backend route. Posting preview uses existing Load Boards read, push, queue, requeue, bulk, profile, redaction, and audit routes.

## Route Surface

- `GET /api/loadboard/loads`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/loads/export`

## Preview Contract

Highlight hidden fields, restricted fields, customer-profile rules, and manager-approval blockers before submission. Preview rendering must show external lane, equipment, timing, rate visibility, contact visibility, notes, documents, expiration, hidden fields, restricted fields, profile enforcement results, and approval blockers.

Coverage must include preview rendering, redaction, profile enforcement, approval blockers, stale preview refresh, permissions, and no raw provider payload leakage.

Audit events are `loadboard_posting_preview_rendered`, `loadboard_posting_preview_refreshed`, and `loadboard_posting_preview_blocked`.

STLoads remains the load board of record.
