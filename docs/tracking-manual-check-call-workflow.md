# Tracking manual check-call workflow

The manual check-call workflow is the fallback and operator-owned Tracking evidence path when provider signals are missing, stale, disputed, or unavailable.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Capture call outcome, next check-in time, carrier contact, driver response, location confidence, ETA, notes, evidence, owner, and audit history.

Support no answer, left message, driver unavailable, carrier update, customer update required, and escalation outcomes.

## Route coverage

Manual check calls use existing routes:

- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `POST /api/tasks`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Check-call creation requires authenticated company scope, tracking write permission, `x-sabertms-csrf: loads.v1`, `idempotency-key`, safe expected update handling, and audit evidence.

## Outcomes

Supported outcomes are no answer, left message, driver unavailable, carrier update, customer update required, and escalation. Next check-in calculation uses customer rules, carrier rules, appointment timing, current ETA risk, stale update state, and configured cadence. Notifications are routed only after redaction and preference checks.

## Test coverage

Tests cover check-call creation, required fields, next check-in calculation, permission denial, redaction, notifications, and audit events.

Permission denial must not reveal cross-company loads, private contacts, precise location, or provider payloads. Customer-visible notes are redacted before customer update preview or notification delivery.

## Audit

Manual check-call evidence uses:

- `tracking_check_call_created`
- `tracking_check_call_notification_routed`
- `tracking_check_call_permission_denied`

Audit summaries include actor, company, load id, outcome, next check-in time, owner, redaction state, notification route, timestamp, and correlation id when available.
