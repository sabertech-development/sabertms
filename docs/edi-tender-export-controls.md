# EDI Tender Export Controls

EDI tender export controls apply to CSV, Excel, and PDF exports from the EDI / Tenders surface. The implemented backend CSV route is `GET /api/loadboard/loads/tenders/export`; Excel and PDF exports must use the same permission, redaction, filter, and audit contract before release.

STLoads remains the loadboard of record. Exports are read-only and do not publish, withdraw, close, requeue, book, or mutate STLoads board records.

## Required Metadata

Every export must include applied filters, generated timestamp, export actor, company, partner, visible columns, redaction state, route/audit references, contract version, row count, and correlation id. Empty exports must still include the filter summary and audit evidence.

## Redaction

Exports must prevent raw payloads, partner secrets, credentials, restricted rates, restricted margin, contacts, customer details when unauthorized, internal notes, provider tokens, authorization headers, cookies, and cross-company records from exporting. CSV uses `CUSTOMER_TENDER_EXPORT_COLUMNS`, `CUSTOMER_TENDER_EXPORT_MAX_ROWS`, and `restricted_fields_excluded=true`.

## Route Coverage

- `GET /api/loadboard/loads/tenders/export`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `POST /api/loadboard/loads/tenders/bulk`

## Checks

Export tests cover CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit. Any route/audit mismatch or redaction failure blocks release.

