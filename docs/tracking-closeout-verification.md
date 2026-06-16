# Tracking Closeout Verification

Tracking closeout verification protects downstream billing, customer visibility, documents, and load state by requiring verified evidence before closeout readiness.

Require verified delivery evidence, POD, approved exception, or manager override before tracking can mark a load closeout-ready. Link closeout readiness to documents, load status, billing readiness, customer visibility, exceptions, and audit timeline.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/closeout`
- `POST /api/documents/billing/handoff`
- `GET /api/documents`

Test coverage includes closeout-ready calculation, missing POD blocker, approved exception override, manager override, duplicate closeout prevention, permissions, and audit events. Missing POD blocker must stop closeout-ready state unless an approved exception or manager override is present and audited. Duplicate closeout prevention must treat replayed or already-closed requests as safe no-ops with idempotent evidence.

Readiness rules:
- Delivery evidence must be linked to the load and company.
- POD, approved exception, or manager override is required before closeout-ready.
- Billing readiness, customer visibility, and exception state must agree before downstream handoff.
- Audit timeline must show the evidence source, override reason, and actor.

Audit events include `tracking_closeout_verified`, `tracking_closeout_blocked`, and `tracking_closeout_duplicate_blocked`. Audit evidence must include actor, company id, load id, evidence references, POD state, exception state, override state, billing readiness, customer visibility state, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
