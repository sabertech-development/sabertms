# EDI Tender Negative Test Script

This script verifies that EDI tender routes fail safely. It uses production-shaped accounts, companies, partners, and persisted tender records only. No demo tenders, placeholder payloads, fake rates, or synthetic partner records are acceptable.

STLoads remains the loadboard of record. These checks protect Saber TMS tender intake, review, response, export, and local load-creation workflows; they do not publish, withdraw, close, requeue, or mutate STLoads board records.

## Required Routes

| Route | Negative check |
| --- | --- |
| `GET /api/loadboard/loads/tenders` | cross-company access fails and unauthorized partner filters return no restricted tender rows. |
| `GET /api/loadboard/loads/tenders/:tender_id` | cross-company access fails with `customer_tender_not_found` and does not leak tender status, customer, lane, price, margin, or payload data. |
| `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` | unauthorized payload access fails unless the user has raw payload permission. |
| `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` | unauthorized payload access fails unless the user has parsed payload permission. |
| `GET /api/loadboard/loads/tenders/export` | unauthorized export access fails and allowed exports omit restricted fields. |
| `GET /api/loadboard/loads/tenders/partners/health` | unauthorized partner admin access fails. |
| `POST /api/loadboard/loads/tenders/:tender_id/accept` | unauthorized accept actions fail before local load creation or response side effects. |
| `POST /api/loadboard/loads/tenders/:tender_id/reject` | unauthorized reject actions fail before tender state or response side effects. |
| `POST /api/loadboard/loads/tenders/:tender_id/retry-response` | unauthorized retry actions fail before outbound response work. |
| `POST /api/loadboard/loads/tenders/auto-reject-rules` | unauthorized rule actions fail before rule creation, update, activation, or audit side effects. |
| `POST /api/loadboard/loads/tenders/:tender_id/replay` | unauthorized admin replay actions fail before parser, response, or load-link side effects. |

## Access Denials

Verify cross-company access fails for list, detail, events, payload, export, accept, reject, retry, rule, partner admin, and replay paths. A user from another company must receive `customer_tender_not_found` or a terse authorization error without tender data.

Verify unauthorized payload, pricing, margin, accept, reject, retry, export, rule, and partner admin actions fail. A read-only user may view permitted list and detail routes only. Raw payload, parsed payload, pricing, margin, export, accept, reject, response retry, rule management, partner health administration, and replay each require their specific permission.

## Conflict And Idempotency Checks

Verify stale writes fail on accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation resolution, and response retry when `expected_updated_at` is missing, malformed, or older than the current tender row. Stale writes must return `customer_tender_concurrency_required` or `customer_tender_updated_by_another_user`.

Verify duplicate inbound and outbound messages are handled idempotently. Duplicate inbound tender messages must not create duplicate tender rows or duplicate local loads. Duplicate outbound response commands with the same idempotency key must replay or return the stable idempotency response; conflicting requests with the same idempotency key must fail with `loads_idempotency_conflict`.

## Redaction Checks

Verify exports and payload views redact restricted fields. Export responses must use the tender export allowlist and omit credentials, tokens, raw payload fragments, restricted notes, contact data, pricing fields without pricing permission, margin fields without margin permission, and any fields listed as restricted by the backend export policy.

Payload views must return only the fields allowed by the operator permission. Unauthorized payload responses must not include payload fragments, control numbers beyond the allowed scope, trading partner secrets, credentials, stack traces, or database error detail.

## Evidence To Record

Record company, partner, role, user, route, request id, correlation id, expected result, actual result, and pass/fail status for every negative check. Keep failed evidence with sanitized request and response excerpts only.
