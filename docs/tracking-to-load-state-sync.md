# Tracking-to-load state sync

Tracking-to-load state sync defines how confirmed Tracking evidence updates the linked load without overwriting safer human-confirmed state.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Sync arrival, departure, in transit, delivered, delivered-unverified, exception, and closeout readiness into the linked load safely and idempotently.

Prevent unsafe overwrite of manually confirmed load states and preserve source evidence for each synced state.

## Route coverage

State sync uses existing Tracking routes:

- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/handoff`
- `POST /api/loadboard/loads/:id/tracking/closeout`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Arrival, departure, in transit, delivered, delivered-unverified, exception, and closeout readiness are synced only when the incoming source is allowed by source priority, current load state, expected update timestamp, and permissions.

## Test coverage

Tests cover state sync, duplicate sync, stale sync, manual override protection, closeout readiness, permissions, and audit events.

Duplicate sync is idempotent when the same event or idempotency key is replayed. Stale sync is blocked when expected update state no longer matches. Manual override protection blocks lower-priority automatic sync from overwriting manually confirmed state.

## Audit

State sync audit events include:

- `tracking_load_state_sync_applied`
- `tracking_load_state_sync_blocked`
- `tracking_load_state_sync_duplicate_ignored`

Audit summaries include actor or system source, company, load id, tracking event id, source state, target load state, closeout readiness, decision, permission state, timestamp, and correlation id when available.
