# EDI Sandbox And Certification Mode

EDI sandbox and certification mode lets Saber TMS run partner certification workflows separate from production traffic. STLoads remains the loadboard of record.

## Mode Separation

Certification mode is a non-production EDI mode for validating trading partner setup, maps, profiles, acknowledgments, and response behavior. Production traffic must never share certification queues, certification payload references, certification tender ids, certification control-number sequences, or certification audit records.

sandbox tenders and sandbox messages must be marked clearly in the tender list, detail view, event history, raw payload view, parsed payload view, partner health, and audit history.

## Production Blocking

Prevent sandbox messages from creating production loads or production customer updates.

Sandbox tenders cannot call production load creation, production customer updates, STLoads publish, STLoads withdraw, STLoads close, carrier booking, accounting, document delivery, or customer notification workflows.

If an operator attempts a production action from certification mode, Saber TMS must return a safe denial, preserve the sandbox context, and audit the blocked route.

## Certification Workflow

Partner certification workflows must track certification test cases, expected results, actual results, evidence links, message type, profile version, map version, control numbers, acknowledgment results, operator, reviewer, and partner signoff.

Certification test cases must cover valid inbound 204 tenders, invalid inbound 204 tenders, outbound 990 accept, outbound 990 reject, 997 acknowledgments, 999 acknowledgments, retry behavior, duplicate handling, missing control numbers, and validation failures.

Expected results must be recorded before test execution. Partner signoff is required before a certification profile or map can be promoted toward production readiness.

## Route Ownership

Certification mode is enforced across existing EDI tender routes:

- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/create-load`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/partners/health`

These routes must preserve mode, scope, audit, and permission boundaries. Certification mode may validate Saber TMS workflow behavior, but it must not create, publish, withdraw, close, requeue, book, or mutate STLoads board records.
