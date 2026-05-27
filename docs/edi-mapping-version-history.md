# EDI Mapping Version History

EDI mapping version history records which integration contract processed each EDI tender and response. STLoads remains the loadboard of record.

## Required Version Metadata

Every processed inbound 204 tenders message and outbound 990 responses message must record:

- map version
- parser version
- validator version
- partner profile version
- message type
- trading partner
- tender id
- related load id when available
- raw payload reference
- parsed payload reference
- processing route
- processing result

The version record must show which map version, parser version, validator version, and partner profile version processed each tender and response.

## Tender History

Saber TMS must preserve mapping version metadata in tender history. Tender history entries must include the active map version at processing time, the parser version, validator version, partner profile version, control numbers, actor or system processor, route, timestamp, and result.

Version metadata is immutable once written. If a tender is reprocessed, the new version record is appended instead of replacing the original processing evidence.

## Comparison And Replay

Operators and support staff must be able to support comparison of parsed output across mapping versions during testing or replay. Comparison output must identify changed fields, missing fields, added fields, rejected fields, validation warnings, and validation failures.

Testing or replay must not mutate the production tender unless an explicit authorized workflow records a new event. Replay usage is audit-only unless a later implementation adds a separate approved correction route.

## Audit

Audit mapping activation, rollback, and replay usage. Audit records must include company, trading partner, map version, parser version, validator version, partner profile version, prior active version, new active version, rollback source, replay source message, actor, reason, route, and timestamp.

Mapping activation requires validation evidence. Rollback requires prior-version availability and compatibility evidence. Replay usage requires the original payload reference and the requested comparison target.

## Route Ownership

Mapping version history is surfaced through existing EDI tender routes:

- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`

These routes expose version evidence and audit history. They do not publish, withdraw, close, requeue, book, or mutate STLoads board records.
