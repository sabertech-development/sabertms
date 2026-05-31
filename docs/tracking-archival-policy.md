# Tracking archival policy

delivered and closed tracking records leave active views when they enter a terminal operational state. Delivered, closed, cancelled, canceled, and archived tracking records are treated as archived for Tracking tab active queues.

Tracking list and export routes support `archive_scope={active|archived|all}`:

- `GET /api/loadboard/loads/tracking?archive_scope=active`
- `GET /api/loadboard/loads/tracking?archive_scope=archived`
- `GET /api/loadboard/loads/tracking?archive_scope=all`
- `GET /api/loadboard/loads/tracking/export?archive_scope=all`

The default tracking archive scope is active. This means saved views, operator queues, stale-update views, GPS views, check-call queues, customer escalation views, STLoads visibility views, and default tracking exports exclude archived tracking records from active views by default.

keep archived tracking records searchable for authorized users. A search query of at least two characters or a terminal status filter such as delivered, closed, cancelled, canceled, or archived expands the backend scope to all so operators with tracking access can find historical records without returning them to active workflows.

The Delivered Today view explicitly requests `archive_scope=all` because delivered records are archived for default active queues but still need same-day operational review.

preserve audit history after archival. Archival must not delete loads, load events, tracking events, GPS pings, check calls, customer updates, exception history, exports, audit rows, attachment links, or STLoads handoff evidence.

STLoads remains the loadboard of record. Saber TMS archival governs the Tracking tab view scope only and does not publish, withdraw, close, or mutate STLoads board records.
