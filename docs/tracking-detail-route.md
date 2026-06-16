# Tracking detail route

The Tracking detail route is the reload-safe selected-record workflow for timeline, evidence, and related operational context. It uses existing Tracking read routes and browser query state.

This adds no backend route. It adds no browser route, mutation behavior, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Add a reload-safe detail route with timeline, stops, ETA, source load, carrier, provider, documents, tasks, exceptions, accessorial evidence, and audit.

Handle missing tracking records, restricted loads, archived loads, deleted source records, provider gaps, and permission denial with plain-English states.

Browser route: /tracking?load_id={load_id}

## Route coverage

Detail hydration uses existing routes:

- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/:id/tracking/arrival-candidates`
- `GET /api/loadboard/loads/:id/tracking/map`
- `GET /api/loadboard/loads/:id/tracking/audit-export`

Source navigation links to the existing load, documents, tasks, exceptions, billing/accessorial, and audit surfaces without exposing raw API URLs in normal operator copy.

## Test coverage

Tests cover direct URL load, reload, timeline hydration, source navigation, missing record, restricted record, provider gaps, permissions, and route documentation.

Missing records render "Tracking record unavailable" style copy. Restricted records render permission-safe copy. Archived loads and deleted source records keep stable context if the actor can view retained tracking evidence. Provider gaps render last known provider state, fallback action, and safe retry guidance.

## Audit

Detail reads and denials use:

- `tracking_detail_viewed`
- `tracking_detail_access_denied`
- `tracking_detail_redacted`

Audit summaries include actor, company, load id, route family, source sections viewed, redaction state, permission decision, timestamp, and correlation id when available.
