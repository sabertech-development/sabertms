# EDI Tender Operator Acceptance Script

EDI tender operator acceptance script defines the production acceptance walk-through for EDI / Tenders. Use approved company-scoped and partner-scoped test tenders only. No demo tenders, placeholder payloads, fake partner records, or browser-invented rows may be used as evidence.

STLoads remains the loadboard of record. Acceptance validates local Saber TMS EDI tender workflow only and must not publish, withdraw, close, requeue, book, chat, or otherwise mutate STLoads board records.

This script adds no runtime route. It verifies existing EDI tender UI, tender API, export, mutation, event, and audit routes.

## Roles

| Role | Required Coverage |
| --- | --- |
| Operator | new tender review, validation exception review, accept, reject, response retry, task creation, inspector review |
| Supervisor | duplicate resolution, owner assignment, hold review, stale/conflict review, audit verification |
| Pricing | pricing review, financial visibility, pricing blocker release evidence |
| Capacity | capacity review, capacity blocker release evidence |
| Admin | export verification, partner/rule visibility, route/audit verification, business acceptance record |

## Acceptance Steps

1. Authenticate and open EDI / Tenders.
   - route evidence: `GET /api/auth/session`, `/edi`
   - expected result: authenticated user lands on the dense EDI / Tenders workspace, company context is correct, no demo rows appear, and permission-gated controls reflect the role.

2. Load new tender review queue.
   - route evidence: `GET /api/loadboard/loads/tenders`
   - expected result: rows are company scoped and partner scoped, saved views and filters work, selected tender opens the inspector, and no unauthorized partner records appear.

3. Review tender detail, acknowledgments, and event history.
   - route evidence: `GET /api/loadboard/loads/tenders/:tender_id`, `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`, `GET /api/loadboard/loads/tenders/:tender_id/events`
   - expected result: detail, acknowledgments, and events match the selected tender; acknowledgment rows are company scoped and partner scoped; event rows include route, actor, source, timestamp, and redacted detail where required.

4. Record or verify partner acknowledgment.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/acknowledgments`
   - expected result: permitted integration/admin user records 997, 999, or 824 acknowledgment state with `x-sabertms-csrf: loads.v1` and `idempotency-key`; the acknowledgment appears on the read route, updates tender acknowledgment state, and writes audit evidence.

5. Resolve validation exception.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`
   - expected result: permitted user submits corrected values with `x-sabertms-csrf: loads.v1`, `idempotency-key`, and `expected_updated_at`; validation state updates or returns a clear validation failure.

6. Request pricing review.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`
   - expected result: pricing user can review pricing blockers, route records audit evidence, and accept remains blocked until pricing review passes.

7. Request capacity review.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`
   - expected result: capacity user can review capacity blockers, route records audit evidence, and accept remains blocked until capacity review passes.

8. Resolve duplicate tender.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`
   - expected result: supervisor can mark duplicate or clear duplicate state using backend-sourced candidate evidence, and audit history records the decision.

9. Accept tender.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/accept`
   - expected result: permitted user can accept an eligible tender with CSRF, idempotency, and expected timestamp; local load creation evidence is returned or linked according to the route response.

10. Reject tender.
   - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/reject`
   - expected result: permitted user can reject an eligible tender with a safe reason code; rejected state and audit evidence are visible.

11. Retry failed response.
    - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
    - expected result: permitted user can retry response delivery for failed response state; rate-limit or dependency failures remain clear and do not clear the table.

12. Create or verify local load creation.
    - route evidence: `POST /api/loadboard/loads/tenders/:tender_id/create-load`
    - expected result: permitted user can create or verify a local load link only when mapping, duplicate guard, and acceptance guard pass.

13. Export acceptance evidence.
    - route evidence: `GET /api/loadboard/loads/tenders/export`
    - expected result: permitted admin or export user receives filtered CSV with redacted fields, row cap behavior, and export audit evidence.

14. Complete audit verification.
    - route evidence: `GET /api/loadboard/loads/tenders/:tender_id/events`
    - expected result: acknowledgment recording, accept, reject, pricing review, capacity review, duplicate resolution, validation resolution, response retry, load creation, export, and owner/hold actions have auditable route evidence where performed.

## Business Acceptance Before Production Release

This section is the business acceptance before production release gate.

Business acceptance before production release requires operator, supervisor, pricing, capacity, admin, engineering, and business owner signoff. Each signoff records expected result, actual result, route evidence, company, partner scope, role, tester, date, pass/fail status, and unresolved risk.

Any failed step blocks release unless the release owner, engineering owner, and business owner approve a documented exception. Exceptions must name the route, user impact, company scope impact, partner scope impact, STLoads impact, mitigation, owner, and expiry date.
