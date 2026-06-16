# Tracking geofence rules

Tracking geofence rules define how facility arrival, departure, dwell, and review candidates become operator-safe Tracking evidence.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Support facility arrival candidates, departure candidates, dwell detection, confidence score, suppression rules, false-positive handling, and manual confirmation.

Link geofence behavior to facility rules, stop status, detention evidence, tracking timeline, and customer visibility rules.

## Route coverage

Geofence behavior uses existing Tracking routes:

- `GET /api/loadboard/loads/tracking/geofences`
- `POST /api/loadboard/loads/tracking/geofences`
- `PATCH /api/loadboard/loads/tracking/geofences/:geofence_id`
- `POST /api/loadboard/loads/:id/tracking/geofence-events`
- `GET /api/loadboard/loads/:id/tracking/arrival-candidates`
- `POST /api/loadboard/loads/:id/tracking/arrival-candidates/:candidate_id/confirm`
- `POST /api/loadboard/loads/:id/tracking/arrival-candidates/:candidate_id/reject`

Facility rules decide arrival radius, departure radius, dwell threshold, appointment tolerance, and detention evidence handoff. Stop status and tracking timeline updates must preserve source evidence and avoid overwriting manually confirmed stop states without review.

## Test coverage

Tests cover arrival detection, departure detection, false-positive suppression, manual confirmation, confidence thresholds, permissions, and audit events.

False-positive suppression handles impossible timestamps, low confidence, stale provider points, wrong facility match, duplicated provider event id, and manually rejected candidates. Manual confirmation requires permission, reason, evidence, and audit history.

## Audit

Geofence audit events include:

- `tracking_geofence_candidate_created`
- `tracking_geofence_false_positive_suppressed`
- `tracking_geofence_candidate_confirmed`
- `tracking_geofence_candidate_rejected`

Audit summaries include actor or provider, company, load id, stop id, facility id, candidate id, confidence score, suppression reason, customer visibility state, timestamp, and correlation id when available.
