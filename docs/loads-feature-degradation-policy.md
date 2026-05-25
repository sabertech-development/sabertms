# Loads Feature Degradation Policy

Loads feature degradation policy keeps unaffected workflows remain usable when an optional dependency is unavailable.

## Accounting Unavailable

When accounting is unavailable, accounting-only read models and controls return `accounting_unavailable` or a section-scoped unavailable state. Loads list, load detail, status updates, documents, tracking, alerts, notes, appointments, exceptions, and STLoads handoff remain usable.

Affected routes:

- `GET /api/loadboard/loads/:id/accounting`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`

UI behavior:

- Mark only the Accounting inspector section unavailable.
- Keep table rows, selected load, pagination, and non-accounting inspector sections visible.
- Disable accounting mutation controls with terse unavailable copy.

## STLoads Unavailable

When STLoads is unavailable, Saber-owned load workflows remain database-backed. Search and handoff routes return `stloads_unavailable` or queue local audit state without blanking Loads.

Affected routes:

- `GET /api/loadboard/search`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/loads/reconciliation/failures`

UI behavior:

- Mark only the STLoads inspector section unavailable.
- Keep Loads table, status, documents, tracking, accounting, tasks, alerts, notes, and audit sections visible.
- Retry scope is `Retry STLoads`.

## Documents Unavailable

When document storage or document metadata is unavailable, document-only surfaces return `documents_unavailable` or a section-scoped unavailable state. Loads list, load detail, status updates, STLoads state, accounting, tracking, tasks, alerts, notes, and audit remain usable.

Affected routes:

- `GET /api/loadboard/loads/:id/documents`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`
- `GET /api/loadboard/loads/:id/attachments`
- `POST /api/loadboard/loads/:id/attachments`
- `PATCH /api/loadboard/loads/:id/attachments/:attachment_id`
- `DELETE /api/loadboard/loads/:id/attachments/:attachment_id`
- `GET /api/loadboard/loads/:id/print-outputs`
- `POST /api/loadboard/loads/:id/print-outputs`

UI behavior:

- Mark only Documents, Attachments, and Print output controls unavailable.
- Keep non-document mutation actions visible when their own requirements are met.
- Disable document upload, replace, remove, and generated output controls with terse unavailable copy.

## Production Rules

- Degradation must be section-scoped whenever existing load rows are available.
- Initial hard failure may show Loads unavailable only when no usable rows exist.
- Error messages must not expose credentials, tokens, connection strings, database hostnames, or provider internals.
- Retry controls must target the failed dependency, not the whole workspace, when the table remains usable.
- Release is blocked if accounting, STLoads, or documents failure blanks unrelated Loads workflows.
