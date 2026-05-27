# Load Boards Dispute Evidence Snapshots

Document: `docs/loadboards-dispute-evidence-snapshots.md`

Load Boards dispute evidence snapshots preserve posted details at the board lifecycle points most likely to matter in a carrier, customer, billing, or compliance dispute. Backend contract `load_board_dispute_evidence_snapshots(` owns the snapshot points, triggers, storage, fields, and audit events.

This adds no backend route. Dispute evidence snapshots are captured through existing Load Boards lifecycle and task follow-up routes.

## Route Surface

- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/dashboard/actions/create-task`

## Snapshot Points

| Snapshot | Trigger | Storage |
| --- | --- | --- |
| carrier view | posted details viewed | search_audit_log and load_events |
| carrier offer | offer received | search_audit_log and load_events |
| carrier acceptance | offer accepted | search_audit_log and load_events |
| withdrawal | posting withdrawn | search_audit_log and load_events |
| close | posting closed | search_audit_log and load_events |
| dispute creation | dispute opened | search_audit_log and load_events |

Snapshot fields include posted details, carrier identity, visible rate when permitted, lane details, offer amount, accepted offer, message context, booking context, withdrawal reason, close reason, prior board state, dispute reason, related task, operator, and timestamp.

Audit events are `loadboard_dispute_snapshot_recorded`, `loadboard_dispute_snapshot_missing`, and `loadboard_dispute_snapshot_redacted`.

Snapshots must be redacted before storage. They must not store credentials, tokens, cookies, authorization headers, raw provider payloads, raw provider response bodies, internal rate math, private legal notes, or restricted fields the operator is not allowed to view.

STLoads remains the load board of record. Saber TMS owns local dispute evidence snapshots, route documentation, and operator-safe audit labels.
