# EDI Functional Acknowledgment Tracking

functional acknowledgment tracking records how 997 acknowledgments and 999 acknowledgments confirm inbound EDI documents and outbound EDI documents. STLoads remains the loadboard of record.

## Scope

Saber TMS tracks 997 acknowledgments and 999 acknowledgments for inbound EDI documents and outbound EDI documents where the trading partner contract requires them.

Tracked messages include inbound 204 tenders, outbound 990 responses, acknowledgment responses to received tenders, and acknowledgments expected after Saber TMS sends an outbound response.

Acknowledgment evidence is persisted in `customer_tender_acknowledgments` from migration `0390_customer_tender_acknowledgments.sql` and remains scoped by company, tender, and trading partner.

## States

Each acknowledgment record has one stable processing state:

- accepted
- accepted-with-errors
- rejected
- missing
- late acknowledgment states
- duplicate
- mismatched
- received
- warning
- timeout

Accepted acknowledgments confirm the partner accepted the EDI message. Accepted-with-errors acknowledgments require review but do not automatically reject the tender. Rejected acknowledgments block unsafe automation. Missing acknowledgments remain open until the partner window expires or a manual resolution is recorded. Late acknowledgment states remain visible even after a later acknowledgment arrives.

## Saved Views And Partner Health

Acknowledgment issues appear in saved views so operators can filter tenders with missing acknowledgments, late acknowledgment states, rejected acknowledgments, and accepted-with-errors acknowledgments.

Partner health includes acknowledgment volume, missing count, late count, rejected count, accepted-with-errors count, retry count, oldest unresolved acknowledgment, and the last successful acknowledgment processing time.

## Audit And Retries

Audit acknowledgment processing and retries for every state change. Audit fields include company, trading partner, tender id, related load id, direction, message type, ISA, GS, ST, acknowledgment control number, prior state, new state, actor, route, retry count, error reason, and timestamp.

Acknowledgment retries are allowed only when the partner profile, idempotency key, control number reconciliation, and permission checks pass. Retry attempts must not create duplicate tender actions or placeholder EDI records.

## Route Ownership

Functional acknowledgment tracking is enforced through existing tender routes:

- `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `GET /api/loadboard/loads/tenders/partners/health`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`

`GET /api/loadboard/loads/tenders/:tender_id/acknowledgments` requires `loads.tenders.read`, company scope, and trading-partner scope. `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments` requires `loads.tenders.acknowledgments`, `x-sabertms-csrf: loads.v1`, `idempotency-key`, company scope, trading-partner scope, and stable validation for message type, state, direction, control number, related response state, payload reference, and timestamp.

These routes expose acknowledgment state, saved views, partner health, acknowledgment processing, and acknowledgment retries. They do not publish, withdraw, close, requeue, or mutate STLoads board records from Saber TMS.
