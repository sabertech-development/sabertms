# EDI Tender Feature Degradation Policy

EDI tender feature degradation policy keeps unaffected tender workflows usable when one optional dependency or section is unavailable.

Keep unaffected tender workflows usable.

## Scope

Covered routes:

- GET /api/loadboard/loads/tenders
- GET /api/loadboard/loads/tenders/:tender_id
- GET /api/loadboard/loads/tenders/partners/health
- GET /api/loadboard/loads/tenders/partners/:partner_id/health
- GET /api/loadboard/loads/tenders/export
- POST /api/loadboard/loads/tenders/:tender_id/pricing-review
- POST /api/loadboard/loads/tenders/:tender_id/capacity-review
- POST /api/loadboard/loads/tenders/:tender_id/retry-response
- POST /api/dashboard/actions/create-task

## Partner Health Unavailable

Machine state: `partner_health_unavailable`

Operator state: `Partner health unavailable`

Only the Customer / Partner health drilldown is unavailable. Tender list, detail, pricing review, capacity review, task creation, and export remain usable when their own routes are healthy.

Retry label: `Retry partner health`

## Pricing Data Unavailable

Machine state: `pricing_data_unavailable`

Operator state: `Pricing unavailable`

Only pricing and pricing-dependent decisions are unavailable. Tender list, detail, partner health, capacity review, response retry, and task creation remain usable when their own routes are healthy.

Accept and auto-accept stay blocked until backend pricing evidence is current.

Retry label: `Retry pricing`

## Capacity Data Unavailable

Machine state: `capacity_data_unavailable`

Operator state: `Capacity unavailable`

Only capacity and capacity-dependent decisions are unavailable. Tender list, detail, partner health, pricing review, response retry, and task creation remain usable when their own routes are healthy.

Accept and auto-accept stay blocked until backend capacity evidence is current.

Retry label: `Retry capacity`

## Response Delivery Unavailable

Machine state: `response_delivery_unavailable`

Operator state: `Response delivery unavailable`

Only response retry and auto-response workflows are unavailable. Tender list, detail, partner health, pricing review, capacity review, and task creation remain usable when their own routes are healthy.

Retry label: `Retry response delivery`

## UI Behavior

Degraded sections render terse operator language and never synthesize fake rows, fake prices, fake capacity, fake partner health, fake response state, or placeholder records.

Existing usable rows, selected tender, filters, pagination, visible columns, and inspector context stay visible after a scoped dependency failure.

Initial hard failure may show `EDI tenders unavailable` only when no usable tender rows exist.

## Release Gate

Release is blocked if any degraded state hides the entire EDI workspace when unaffected workflows are usable, fabricates missing data, leaks credentials or raw provider payloads, omits retry copy, or permits pricing/capacity/response-dependent decisions without backend evidence.

STLoads remains the loadboard of record.
