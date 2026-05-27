# EDI Tender Expiration Auto-Action Rules

tender expiration auto-action rules define what Saber TMS may do when an EDI tender deadline passes. STLoads remains the loadboard of record.

## Rule Outcomes

Each partner/customer rule must choose one expiration outcome:

- auto-reject
- move to exception
- require manual close
- remain visible

The active partner/customer rule is selected by company, trading partner, customer, tender source, tender type, service level, and deadline policy. If more than one rule matches, the most specific active rule wins and the chosen rule id is written to the tender event history.

## Safety Gates

Prevent unsafe auto-action when validation, pricing, capacity, or integration state is unresolved.

Validation is unresolved when required tender data, control numbers, acknowledgment state, partner profile validation, or duplicate checks are incomplete.

Pricing is unresolved when the rate, accessorials, margin review, approval threshold, or customer contract check is incomplete.

Capacity is unresolved when carrier assignment, equipment availability, lane restrictions, or capacity review is incomplete.

Integration state is unresolved when outbound 990 response readiness, acknowledgment routing, retry state, dead-letter state, or STLoads handoff state is incomplete.

When any safety gate is unresolved, Saber TMS must skip the expiration auto-action, preserve the tender, create a review event, and expose the reason in operator views.

## Audit

Every expiration auto-action and every skipped auto-action must be audited. Audit fields include company, trading partner, customer, tender id, rule id, deadline, business calendar id, selected action, prior status, new status, skipped reason, safety gate states, actor, route, and timestamp.

Skipped auto-action events must be searchable from tender events and visible to partner health when repeated skips indicate integration or data quality pressure.

## Deadline And Calendar Tests

Deadline behavior must use the configured business calendar. Tests for deadline and business-calendar behavior must cover timezone boundaries, weekends, holidays, partner cutoff times, customer cutoff times, expired tenders, due-soon tenders, and tenders that remain visible after expiration.

Auto-action tests must cover auto-reject, move to exception, require manual close, remain visible, unresolved validation, unresolved pricing, unresolved capacity, unresolved integration state, audit event creation, and skipped auto-action recording.

## Route Ownership

Expiration rules affect existing EDI tender routes:

- `GET /api/loadboard/loads/tenders`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/hold`
- `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/partners/health`

These routes expose or record expiration behavior only after authentication, company scope, partner scope, permission, idempotency, and audit checks. Saber TMS expiration rules do not publish, withdraw, close, requeue, book, or mutate STLoads board records.
