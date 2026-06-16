# Tracking exception workflow

The Tracking exception workflow turns visibility failures, late risk, and provider conflicts into owned, auditable operational work.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Support no response, late pickup, late delivery, wrong location, provider outage, geofence mismatch, detention risk, missed appointment, and customer escalation exceptions.

Track exception reason, severity, owner, due time, linked load, linked stop, evidence, customer visibility, resolution, and audit history.

## Route coverage

Exception workflow uses existing routes:

- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `PATCH /api/loadboard/loads/:id/tracking/exceptions/:exception_id`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/tasks`

Exceptions preserve linked evidence from check calls, ETA changes, geofence candidates, provider health, customer updates, appointment changes, and detention signals.

## Test coverage

Tests cover exception creation, resolution, escalation, linked evidence, visibility redaction, permissions, and audit events.

Visibility redaction keeps internal notes, precise coordinates, provider payloads, contact details, confidence internals, cost data, and audit internals out of customer-visible exception summaries.

## Audit

Exception audit events include:

- `tracking_exception_created`
- `tracking_exception_updated`
- `tracking_exception_resolved`
- `tracking_exception_escalated`

Audit summaries include actor, company, load id, exception id, reason, severity, owner, due time, linked stop, evidence ids, customer visibility state, resolution, timestamp, and correlation id when available.
