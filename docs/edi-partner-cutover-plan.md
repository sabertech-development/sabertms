# EDI Partner Cutover Plan

The partner cutover plan controls how each trading partner moves from sandbox or certification to production. STLoads remains the loadboard of record.

## Cutover Steps

Each trading partner must complete these steps before production traffic is enabled:

1. Confirm sandbox or certification test completion.
2. Complete credential validation for production VAN, SFTP, AS2, API, webhook, or other configured transport channels.
3. Complete profile activation for the approved partner profile, map version, parser version, validator version, and acknowledgment rules.
4. Record test case signoff for required tender, response, acknowledgment, rejection, retry, duplicate, and failure workflows.
5. Define the monitoring window for first production traffic.
6. Approve the rollback plan and rollback owner.
7. Capture owner approval from integration, operations, and business stakeholders.
8. Record partner signoff.

## Production Gate

Prevent production traffic until required cutover checks pass.

Required cutover checks include credential validation, profile activation, test case signoff, monitoring window, rollback plan, owner approval, partner signoff, route documentation, alert ownership, and STLoads boundary confirmation.

If any check is missing, stale, failed, or unapproved, production traffic remains blocked and the partner stays in sandbox or certification mode.

## Evidence

cutover evidence must include partner name, partner id, company, source environment, target environment, credential validation result, profile activation version, map version, parser version, validator version, test cases, expected results, actual results, monitoring window, rollback plan, owner approval, partner signoff, route list, and timestamp.

Evidence must not include credentials, tokens, mailbox passwords, API keys, raw payload secrets, or customer-sensitive tender data.

## Route Ownership

Partner cutover status is surfaced through existing EDI tender routes:

- `GET /api/loadboard/loads/tenders/partners/health`
- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `GET /api/loadboard/loads/tenders/:tender_id/events`

These routes must respect cutover state before production actions are allowed. Cutover approval does not publish, withdraw, close, requeue, book, or mutate STLoads board records from Saber TMS.
