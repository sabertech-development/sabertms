# EDI Tender Redaction Policy

EDI tender redaction protects Saber TMS tender workflow evidence. STLoads remains the loadboard of record; redaction never publishes, accepts, rejects, withdraws, closes, requeues, retries, or mutates STLoads board records.

Covered sensitive classes:

- credentials, passwords, API keys, bearer values, session cookies, tokens, and authorization headers
- raw payload secrets from EDI envelopes, segments, control envelopes, transport metadata, or partner payload dumps
- restricted instructions, private notes, internal-only comments, and sensitive exception details
- contact data such as email addresses, phone numbers, partner contact values, and sensitive customer contact values
- pricing, rate, margin, revenue, cost, accessorial, settlement, invoice, and other financial fields

Backend route behavior:

- `GET /api/loadboard/loads/tenders` and `GET /api/loadboard/loads/tenders/:tender_id` redact tender rows before response serialization. Rate values require tender pricing, tender margin, accounting, or admin permission. Sensitive notes are returned as `[redacted]`.
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` requires raw-payload permission and does not synthesize placeholder payloads when no persisted raw payload exists.
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` returns operational persisted fields only and does not include raw payload secrets, contacts, pricing, margin, or financial values.
- `GET /api/loadboard/loads/tenders/export` is allowlist-based, streams only permitted CSV columns, and excludes restricted payload, contact, pricing, margin, note, and financial fields.
- Tender mutation audit and export audit metadata run through tender redaction before persistence to `search_audit_log` and before structured route logs are emitted.

Audit evidence must preserve route, operation, actor, company, tender id, partner id when available, result, correlation id, row count, and duration while redacting credentials, raw payload secrets, restricted instructions, contact data, pricing, margin, and financial fields.
