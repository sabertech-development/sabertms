# EDI Control Number Reconciliation

EDI control number reconciliation protects tender workflow integrity by tracking control numbers across inbound and outbound EDI messages. STLoads remains the loadboard of record.

## Tracked Numbers

Saber TMS tracks ISA, GS, ST, BGN, and partner-specific control numbers where applicable. Control numbers are captured from inbound 204 tenders, outbound 990 responses, 997 acknowledgments, and 999 acknowledgments.

Each captured control number is stored with company scope, trading partner, message type, direction, interchange date, tender id, related load id when available, raw payload reference, parsed payload reference, and route context.

## Reconciliation Rules

Duplicate control numbers are blocked or moved to exception review according to the active partner profile. The duplicate check compares trading partner, message type, direction, ISA, GS, ST, BGN, and partner-specific control numbers. This is the canonical duplicate control numbers rule.

Missing control numbers block automated tender acceptance and outbound response retries. The missing state must be visible in events, acknowledgments, and partner health. This is the canonical missing control numbers rule.

Out-of-sequence control numbers are flagged when ISA, GS, or ST values move backward, skip an expected value, or arrive outside the partner-specific sequence rule. This is the canonical out-of-sequence control numbers rule.

Mismatched control numbers are flagged when acknowledgments and responses cannot be linked back to the correct inbound or outbound message. This is the canonical mismatched control numbers rule.

## Linkage

Acknowledgments and responses must link back to the correct inbound or outbound message. A 997 or 999 acknowledgment links to the original interchange and functional group. An outbound 990 response links to the inbound 204 tender and preserves the tender identity, route, and payload references.

When linkage fails, Saber TMS must record the failure reason, block unsafe automation, and expose the item for operator review without creating demo or placeholder records.

## Tests

Duplicate and missing control number handling must be covered before release. The release contract requires duplicate and missing control number handling tests. Required test cases include duplicate ISA, duplicate GS, duplicate ST, duplicate BGN, missing ISA, missing GS, missing ST, missing BGN, out-of-sequence control numbers, mismatched acknowledgment references, and unmatched outbound response references.

## Route Ownership

Control number reconciliation is enforced across existing tender and acknowledgment routes:

- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`

These routes document the reconciliation contract only. They do not publish, withdraw, close, requeue, or mutate STLoads board records from Saber TMS.
