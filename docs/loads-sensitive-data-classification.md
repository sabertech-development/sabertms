# Loads Sensitive Data Classification

Saber TMS classifies load-owned data before redaction, permission checks, audit persistence, and CSV export.

## Classifications

| Classification | Fields | Handling |
| --- | --- | --- |
| Operational | Load number, status, lane, schedule, equipment, tracking state, STLoads state, owner | Visible to permitted load readers and exportable. |
| Contact | Customer contact, carrier contact, after-hours contact, contact history | Visible to permitted load readers and exportable when included in the load read model. |
| Driver | Driver name, phone, email, driver contact details | Redacted from event and audit payloads and excluded from unrestricted export fields. |
| Note | Internal notes, private notes, note bodies, handling instructions | Internal note bodies are redacted unless the note route grants visibility; private note fields are not exported. |
| Document | Document status, document requirements, filenames, attachment references | Requires document route permission for document-specific routes and is exportable only as document readiness/status, not raw file content. |
| Financial | Rate, revenue, customer rate, carrier cost, margin, accessorials, invoice and billing state, profit | Requires accounting permission for event visibility and export. Users without accounting permission receive redacted financial fields. |
| Claim | Claims, damage, shortage, overage, incident descriptions, claim amounts | Treated as restricted operational/financial data and redacted from event payloads without accounting or admin permission. |
| Export | Selected ids, max rows, export filters, CSV/download metadata | Requires export permission on export routes and is audit-only metadata. |
| Secret | Tokens, passwords, cookies, authorization headers, API keys, credentials, sessions | Always redacted from route filters, audit payloads, event payloads, and exports. |

## Route Impact

No new HTTP route is added. The `LoadSensitiveClassification` policy governs:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/notes`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/:id/claims`
- `GET /api/loadboard/loads/export`
- load mutation audit payloads for `POST /api/loadboard/loads`, `PATCH /api/loadboard/loads/:id/status`, `POST /api/loadboard/loads/bulk`, and load-owned mutation routes

The classification drives redaction, permission checks, and export controls. It must be updated before adding new load fields that contain contacts, driver data, notes, documents, financials, claims, export metadata, or secrets.
