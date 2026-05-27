# Load Boards pre-action audit evidence

This contract records what the operator saw before an unsafe Load Boards action is accepted. It is evidence for review, support, and compliance; it is not a provider payload store.

Covered routes:

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/loads/bulk`

Required captured fields:

- route
- action
- visible status
- validation state
- selected records
- confirmation text
- operator id
- company
- timestamp
- correlation id

Accepted client evidence fields:

- `visible_status`
- `validation_state`
- `selected_records`
- `confirmation_text`

For single-load push, queue, withdraw, close, and requeue actions, `selected_records` may be supplied as a comma-separated query value. For retry, resolve, and dismiss actions, the same evidence fields may be supplied in the JSON request body. If omitted, the route records the selected Saber load id. For `POST /api/loadboard/loads/bulk`, `selected_records` may be supplied as a JSON string array in the request body. Missing visible status or validation state is recorded as `Not provided` so the audit trail makes incomplete client evidence explicit.

Audit event:

- `loadboard_pre_action_evidence_captured`

Redacted snapshot storage:

- `LoadBoardPreActionSnapshot`
- `load_board_pre_action_snapshot(`
- `"pre_action_snapshot"`
- `"storage": "search_audit_log"`
- `redact_load_audit_value`

The stored snapshot is written inside sanitized `search_audit_log` metadata. It contains only route, action, visible status, validation state, selected records, confirmation text, operator id, company, timestamp, and correlation id. Secret-looking values are replaced with `[redacted]`, selected records are capped, and all values pass through existing Load Boards audit redaction before storage.

The audit evidence must use operator-visible, plain-English values. It must not store raw provider payloads, provider response bodies, credentials, bearer tokens, cookies, passwords, SQL errors, stack traces, or unrestricted internal notes.

This adds no new backend route. It applies to existing Load Boards mutation routes before they publish, queue, withdraw, close, requeue, retry, resolve, dismiss, or perform a bulk mutation. STLoads remains the load board of record.
