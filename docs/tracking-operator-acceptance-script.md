# Tracking operator acceptance script

Tracking operator acceptance is the production walk-through for the Tracking tab. It verifies real operator workflows against backend-sourced data only. It must not use demo loads, placeholder carriers, fake GPS points, synthetic customer updates, or fabricated audit rows.

This script adds no runtime route. It verifies existing Tracking routes, Loads compatibility routes, Tasks handoff routes, export routes, session routes, and audit evidence.

## Required roles

| Role | Acceptance focus |
| --- | --- |
| Dispatcher | active tracking review, stale tracking resolution, check call creation, ETA update, location update, milestone update, customer-safe update, related task creation |
| Tracking specialist | exception escalation, exception resolution, GPS/provider retry, high-volume event history, source and confidence review |
| Supervisor | escalation review, stale/conflict review, customer impact review, export review, override and suppression review |
| Admin | provider health, provider settings visibility, manual overrides, outbox, privacy policy, route evidence, audit verification |

Each role must test with its own authenticated, company-scoped session. A role may pass only when the backend route permissions, UI controls, expected results, and audit evidence agree.

## Acceptance evidence fields

Every step records:

- role
- tester
- company
- date
- workflow id
- route evidence
- expected result
- actual result
- pass/fail
- screenshot or log evidence where useful
- linked load id or selected row id
- related audit event id when applicable
- unresolved blocker
- business impact if failed

The executable script writes `TrackingAcceptanceEvidence` so release review can attach the result to production readiness documentation.

## Dispatcher workflow

1. active tracking review
   - route evidence: `GET /api/auth/session`, `GET /api/loadboard/loads/tracking?limit=100`
   - expected result: dispatcher sees only company-scoped backend rows, no demo data, no placeholder rows, and no cross-company loads.
2. stale tracking resolution
   - route evidence: `GET /api/loadboard/loads/tracking?tracking_state=stale&limit=100`
   - expected result: stale rows are visible with plain blocker text and an enabled action only when permission allows.
3. Create check call
   - route evidence: `POST /api/loadboard/loads/:id/tracking/check-calls`
   - expected result: check call writes one auditable event, refreshes the row/inspector, and rejects duplicate idempotency keys safely.
4. Update ETA
   - route evidence: `POST /api/loadboard/loads/:id/tracking/eta`
   - expected result: ETA persists with source, reason, expected timestamp protection, and audit event.
5. Update location
   - route evidence: `POST /api/loadboard/loads/:id/tracking/location`
   - expected result: location persists with source, reason, trust score evidence, and restricted coordinate handling.
6. Mark milestone
   - route evidence: `POST /api/loadboard/loads/:id/tracking/milestones`
   - expected result: pickup or delivery milestone writes in order, respects expected load version, and does not bypass low-trust blockers.
7. Send customer-safe update
   - route evidence: `POST /api/loadboard/loads/:id/tracking/customer-updates`
   - expected result: customer update uses an approved template or safe free text, redacts restricted fields, and writes delivery/audit evidence.
8. Create related task
   - route evidence: task creation route from tracking action link
   - expected result: tracking context creates a related task without creating demo work or mutating STLoads board records.

## Tracking specialist workflow

1. Exception escalation
   - route evidence: `POST /api/loadboard/loads/:id/tracking/exceptions`
   - expected result: exception opens with severity, reason, owner, customer impact, and audit evidence.
2. Exception resolution
   - route evidence: `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
   - expected result: resolution requires actor, reason, timestamp, and leaves original exception history intact.
3. GPS/provider retry
   - route evidence: `POST /api/loadboard/loads/:id/tracking/gps/retry`, `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry`
   - expected result: retry is permission-gated, idempotent, audited, and updates outbox/provider state without leaking provider secrets.
4. High-volume event history
   - route evidence: `GET /api/loadboard/loads/:id/tracking/events`
   - expected result: event history is bounded, readable, source-labelled, and preserves conflicting source evidence.

## Supervisor workflow

1. Escalation review
   - route evidence: tracking exception detail and audit route evidence
   - expected result: supervisor can review severity, owner, customer impact, and route-owned audit evidence.
2. Stale/conflict review
   - route evidence: stale tracking view and selected inspector evidence
   - expected result: stale or conflicting state shows source, confidence, next operator action, and no hidden bypass.
3. Customer impact review
   - route evidence: customer update history and export evidence
   - expected result: customer-visible content excludes internal notes, restricted contact data, precise location without permission, rates, legal strategy, and stack traces.
4. Export review
   - route evidence: `GET /api/loadboard/loads/tracking/export`
   - expected result: export starts within performance target, respects caps, writes audit evidence, and excludes restricted fields.
5. Override and suppression review
   - route evidence: `GET /api/loadboard/loads/tracking/manual-overrides`, tracking integration failure suppression route
   - expected result: supervisor actions require reason, permission, audit event, and customer-impact review.

## Admin workflow

1. Provider health review
   - route evidence: `GET /api/loadboard/loads/tracking/provider-health`
   - expected result: provider health loads without secrets, raw tokens, or unrestricted payloads.
2. Provider settings visibility
   - route evidence: `GET /api/loadboard/loads/tracking/providers`
   - expected result: provider configuration is company-scoped, permission-gated, and secret references are masked.
3. Manual override review
   - route evidence: `GET /api/loadboard/loads/tracking/manual-overrides`
   - expected result: override records include actor, reason, scope, approval state, and affected load/event.
4. Outbox review
   - route evidence: `GET /api/loadboard/tracking/outbox/events`
   - expected result: pending, delivered, retry, and dead-letter rows are company-scoped and do not expose secrets.
5. Privacy policy review
   - route evidence: `GET /api/loadboard/loads/tracking/privacy-policy`
   - expected result: privacy settings reflect retention, consent, contact, and precise-location policy.
6. Verify audit evidence
   - route evidence: route-specific audit rows and export package evidence
   - expected result: each mutation has actor, company, route, operation, correlation id, result, and timestamp.

## Business acceptance before production release

Business acceptance before production release is required after dispatcher, tracking specialist, supervisor, and admin evidence is captured.

Required signoffs:

- dispatcher-signoff
- tracking-specialist-signoff
- supervisor-signoff
- admin-signoff
- engineering-signoff
- business-signoff

BusinessSignoffRequired is true for the Tracking tab. The release is blocked when any required role workflow has failed steps, missing route evidence, unresolved blockers, stale expected results, missing audit verification, missing signoff, or demo/placeholder data in acceptance evidence.

Any accepted exception must name the route, role, failed step, company-scope risk, customer impact, STLoads impact, mitigation, owner, expiration date, and approval owner.
