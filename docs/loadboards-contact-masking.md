# Load Boards Contact Masking

Document: `docs/loadboards-contact-masking.md`

Protect dispatcher, customer, facility, carrier, driver, and private contact details on public postings and exports unless explicitly permitted.

This adds no backend route. Contact masking applies to existing preview, provider payload, carrier response, webhook, inspector, diagnostic, export, and dispute-evidence surfaces.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`
- `POST /api/loadboard/stloads/webhooks/status`

## Masking

Apply masking to previews, provider payloads, carrier responses, webhook records, inspector, diagnostics, and dispute evidence. Contact details include direct phone, mobile phone, email, private dispatch notes, facility contact names, customer escalation contacts, carrier contact details, driver contact details, and any private contact detail not approved for public posting.

Coverage must include contact masking, allowed contact display, export redaction, provider payload redaction, permission denial, and audit events.

Audit events are `loadboard_contact_masking_applied`, `loadboard_contact_masking_redacted`, and `loadboard_contact_masking_permission_denied`.

STLoads remains the load board of record.
