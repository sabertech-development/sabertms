# EDI Tender Operator Language

EDI tender operator language keeps `/edi` readable for dispatch, pricing, capacity, supervisor, and integration users without forcing ordinary operators to read raw segment names or backend route names.

STLoads remains the loadboard of record. This language contract changes visible copy only and does not publish, withdraw, close, requeue, book, or mutate STLoads board records.

## Plain-English Copy

Use plain-English operator language on cards, tabs, tables, inspector sections, empty states, errors, exports, and action bars. Visible copy should say `Tender needs review`, `Response failed`, `Partner acknowledgment late`, `Pricing review`, `Capacity review`, `Duplicate tender`, `Hold`, `Accept`, `Reject`, `Retry response`, `Create task`, and `Export` rather than enum names, SQL-like labels, `/api` text, or raw route names.

Technical segment details such as ISA, GS, ST, BGN, 204, 990, 997, 999, 824, control numbers, parser states, mapping versions, and raw payload diagnostics remain available only behind permissioned diagnostics, raw payload, parsed payload, and audit views.

## Checks

Operator-language checks cover cards, tabs, tables, inspector, empty states, errors, exports, and action bars. Release is blocked when ordinary visible copy exposes raw segment names, enum labels, route names, SQL-like labels, stack traces, provider payload fragments, credentials, or raw API labels.

## Route Coverage

- `/edi`
- `GET /api/auth/session`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `GET /api/loadboard/loads/tenders/export`
- `POST /api/loadboard/loads/tenders/bulk`

