# EDI Tender Archival Policy

EDI tender archival policy defines when terminal tenders leave active operational views without deleting the tender or its audit history.

## Terminal States

Accepted, rejected, canceled, cancelled, duplicate, closed, and archived tenders are archived for active operational views.

Received, pending, pending review, review, and hold tenders remain active.

## Route Scope

Tender list and export routes support `archive_scope={active|archived|all}`:

- `GET /api/loadboard/loads/tenders?archive_scope=active`
- `GET /api/loadboard/loads/tenders?archive_scope=archived`
- `GET /api/loadboard/loads/tenders?archive_scope=all`
- `GET /api/loadboard/loads/tenders/export?archive_scope=all`

The default is active. This means EDI tender list, saved views, active queues, SLA views, exception queues, and default exports exclude archived tenders unless the route explicitly requests archived or all.

## Search

Keep archived tenders searchable for authorized users. A status filter for an archived terminal state or a search query may expand the backend archive scope to all so authorized users can find historical tender records without returning those tenders to active queues.

## Active View Exclusion

Exclude archived tenders from active views by default. Active views must not show accepted, rejected, canceled, duplicate, closed, or archived tenders unless the operator selects an archive scope or searches for a specific historical tender.

## Audit Preservation

Preserve audit history after archival. Archival changes visibility only. It must not delete tender rows, raw payload references, parsed payload evidence, load creation evidence, response history, `load_events`, `search_audit_log`, or `GET /api/loadboard/loads/tenders/:tender_id/events` history.

## Release Gate

Release is blocked if archived tenders appear in default active views, archived tenders cannot be searched by authorized users, archive scope is undocumented, invalid archive scope values are accepted silently, or archival removes audit/history evidence.

STLoads remains the loadboard of record.
