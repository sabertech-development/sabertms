# Load Boards Posting Audit Evidence

Document: `docs/loadboards-posting-audit-evidence.md`

Preserve immutable evidence of what was posted, when, by whom, to which provider, with what redacted payload summary, result, response, and correlation ID. Posting audit evidence must be searchable and linked to load, carrier response, tasks, disputes, and exports where permitted.

This adds no backend route. The evidence is written through existing Load Boards lifecycle routes and stored in `search_audit_log` and related load event evidence.

## Route Surface

- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`

## Evidence Rules

Coverage must include evidence creation, redaction, search, linking, permission denial, retention, and audit immutability. Immutable records must retain the original route, operator, company scope, provider, redacted payload summary, result, response summary, correlation ID, source load, linked carrier response when present, linked task when present, linked dispute when present, and export reference when permitted.

Audit events are `loadboard_posting_audit_evidence_recorded`, `loadboard_posting_audit_evidence_redacted`, `loadboard_posting_audit_evidence_linked`, and `loadboard_posting_audit_evidence_permission_denied`.

STLoads remains the load board of record.
