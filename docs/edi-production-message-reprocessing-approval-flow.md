# EDI Production Message Reprocessing Approval Flow

production message reprocessing approval flow controls replaying or backfilling production EDI messages. STLoads remains the loadboard of record.

## Approval Requirement

Production replay or backfill requires supervisor or admin approval before execution. Operators without approval cannot run production reprocessing, even if they can view tenders, payloads, or partner health.

The approval request must show affected partner, message count, date range, message types, and risk before approval. The risk preview must include duplicate risk, stale profile risk, mapping version risk, downstream workflow risk, acknowledgment risk, transport retry risk, and STLoads boundary risk.

## Execution Rules

Approved reprocessing may replay parser validation, mapping comparison, acknowledgment matching, partner health calculation, event reconstruction, or controlled outbound response retry when the route owner allows it.

Reprocessing must preserve original payload references and append new events instead of overwriting production evidence. Backfilling production EDI messages must be scoped by company, partner, date range, message types, and explicit approval id.

## Audit

Audit approval, execution, skipped messages, conflicts, and failures.

Audit records must include company, affected partner, approval id, approver, requester, message count, date range, message types, risk summary, route, started time, finished time, skipped messages, conflicts, failures, and final result.

Skipped messages, conflicts, and failures must remain visible for follow-up review.

## Denials

Prevent unauthorized production reprocessing. Denials must be returned for missing approval, expired approval, wrong company, wrong partner, unsupported message type, unsafe date range, missing permission, missing idempotency key, unresolved partner cutover, blocked legal hold, and STLoads boundary risk.

## Route Ownership

Production reprocessing approval is documented for existing EDI tender routes:

- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `GET /api/loadboard/loads/tenders/partners/health`

These routes expose approval evidence, event history, retry state, and partner health. They do not publish, withdraw, close, requeue, book, or mutate STLoads board records.
