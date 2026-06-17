# EDI 824 Application Advice Handling

824 application advice handling records partner 824 application advice messages when a trading partner sends business-level feedback about an EDI document. STLoads remains the loadboard of record.

## Scope

Saber TMS processes partner 824 application advice messages when supported by the active partner profile. 824 records may relate to inbound 204 tenders, outbound 990 responses, 997 acknowledgments, 999 acknowledgments, or another outbound message covered by the partner contract.

824 results must never be treated as a transport receipt by themselves. They are business feedback from the partner and must be linked to the EDI message they reference.

824 advice is recorded through `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments` with message type `824` and persisted in `customer_tender_acknowledgments`; warnings and rejections update tender acknowledgment evidence and can route the tender back to pending review.

## Syntax Versus Business Feedback

Saber TMS must distinguish syntax acknowledgments from business-level warnings and rejections.

Syntax acknowledgments are handled by 997 acknowledgments and 999 acknowledgments. Business-level warnings and rejections from an 824 application advice message describe partner interpretation, policy, data, or acceptance problems after syntax validation.

An 824 warning may require operator review without rejecting the tender. An 824 rejection must block unsafe automation until the related tender, response, or outbound message is corrected, resent, or manually resolved.

## Linkage

824 results must link to the related tender, response, or outbound message using control numbers, trading partner, message type, payload reference, tender id, related load id when available, and route context.

Unmatched 824 results are held for review and surfaced as integration exceptions. They must not create placeholder tenders, placeholder loads, or fabricated partner records.

## Operator Visibility

824 warnings and rejections must surface in saved views, partner health, and audit history.

Saved views must allow operators to find tenders with open 824 warnings and rejections. Partner health must show 824 volume, open warning count, open rejection count, oldest unresolved 824, and last successful resolution time.

Audit history records every received 824, match attempt, match result, warning, rejection, resolution, retry, and manual override.

## Route Ownership

824 application advice handling is surfaced through existing EDI tender routes:

- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `GET /api/loadboard/loads/tenders/partners/health`

These routes expose 824 results, warnings and rejections, saved views, partner health, and audit history. They do not publish, withdraw, close, requeue, book, or mutate STLoads board records.
