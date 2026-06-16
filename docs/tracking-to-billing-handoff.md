# Tracking-to-billing handoff

Tracking-to-billing handoff packages accessorial evidence from tracking events into accounting-ready workflows.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Send detention, layover, truck ordered not used, missed appointment, lumper delay, facility delay, and other accessorial evidence toward accounting workflows.

Include timeline, timestamps, reason codes, documents, geofence evidence, check calls, customer visibility, and audit references.

## Route coverage

Billing handoff uses existing routes:

- `POST /api/documents/billing/handoff`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/audit-export`
- `GET /api/loadboard/loads/tracking/export`

The evidence package includes timeline, timestamps, reason codes, documents, geofence evidence, check calls, customer visibility, and audit references. Restricted fields are redacted before accounting review unless the actor has the required permission.

## Test coverage

Tests cover evidence package creation, billing handoff, duplicate prevention, permission denial, redaction, and audit events.

Duplicate prevention uses load id, accessorial type, event ids, billing handoff id, and idempotency key. Permission denial hides restricted customer data, precise coordinates, contact data, provider payloads, and internal notes.

## Audit

Billing handoff audit events include:

- `tracking_billing_handoff_created`
- `tracking_billing_handoff_redacted`
- `tracking_billing_handoff_duplicate_blocked`

Audit summaries include actor, company, load id, evidence package id, accessorial types, document ids, redacted fields, billing route, timestamp, and correlation id when available.
