# Dashboard Manager Notes

Dashboard manager notes are internal-only annotations tied to load, task, and exception rows. They are intended for escalation and shift-handoff context and are not exported to customer-visible, carrier-visible, public portal, or CSV surfaces.

API behavior:
- `GET /api/dashboard/manager-notes?record_kind=:kind&record_id=:id` lists internal notes for one Dashboard row.
- `POST /api/dashboard/manager-notes` creates an internal note for a load, task, or exception row.
- `PATCH /api/dashboard/manager-notes/:note_id` edits an existing internal note.
- `POST /api/dashboard/manager-notes/:note_id/redact` redacts note body content while preserving audit history.

All mutation routes require authenticated Saber sessions, `search.admin`, CSRF, idempotency, company scope, record scope validation, an audit reference, and an audit event. Non-admin Dashboard responses redact manager notes by clearing `manager_notes` on the response and row objects. Dashboard exports intentionally omit manager-note bodies and note metadata.
