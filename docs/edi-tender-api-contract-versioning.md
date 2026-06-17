# EDI Tender API Contract Versioning

Contract version: edi.tenders.v1

## Scope

EDI tender API contract versioning applies to Saber TMS tender list, detail, event, payload, decision, bulk, retry, load creation, partner health, and export response contracts.

Covered routes:

- GET /api/loadboard/loads/tenders
- GET /api/loadboard/loads/tenders/:tender_id
- GET /api/loadboard/loads/tenders/:tender_id/events
- GET /api/loadboard/loads/tenders/:tender_id/raw-payload
- GET /api/loadboard/loads/tenders/:tender_id/parsed-payload
- POST /api/loadboard/loads/tenders/:tender_id/accept
- POST /api/loadboard/loads/tenders/:tender_id/reject
- POST /api/loadboard/loads/tenders/bulk
- POST /api/loadboard/loads/tenders/:tender_id/retry-response
- POST /api/loadboard/loads/tenders/:tender_id/create-load
- GET /api/loadboard/loads/tenders/partners/health
- GET /api/loadboard/loads/tenders/export

## Response Rules

Every JSON response in this route family must include `contract_version` with value `edi.tenders.v1`.

Tender CSV export uses the same contract version through `x-sabertms-contract-version`.

Required response fields stay stable for the life of `edi.tenders.v1`.

## Backward Compatibility

new nullable fields may be added.

New enum values require tolerant clients before producer rollout.

New response sections must be optional in edi.tenders.v1.

## Breaking Change Rules

do not remove or rename existing fields within edi.tenders.v1.

Do not change field meaning or unit within edi.tenders.v1.

Breaking changes require edi.tenders.v2 and route documentation before rollout.

## Route Ownership

These contracts version Saber TMS EDI tender workflow responses only. STLoads remains the loadboard of record.
