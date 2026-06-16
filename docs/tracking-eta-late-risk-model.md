# Tracking ETA and late-risk model

The Tracking ETA and late-risk model standardizes risk calculations across operator surfaces and downstream workflows.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Calculate pickup risk, delivery risk, appointment risk, dwell risk, stale update risk, missed check-in risk, and customer escalation risk.

Make risk calculations timezone safe and consistent across Tracking, Loads, Dashboard, Command Center, Search, Tasks, notifications, and exports.

## Route coverage

The risk model uses existing route families:

- `GET /api/loadboard/loads/tracking`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `GET /api/dashboard`
- `GET /api/search`
- `GET /api/tasks`
- `GET /api/loadboard/loads/tracking/export`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`

Tracking owns the risk calculation source. Loads, Dashboard, Command Center, Search, Tasks, notifications, and exports consume the same safe risk labels, threshold bands, and redaction decisions.

## Calculation rules

ETA calculation considers current status, appointment windows, facility timezone, customer rules, carrier rules, route progress, stale updates, missed check-ins, dwell evidence, geofence state, provider health, manual check calls, and recent customer escalation history.

Late-risk thresholds must support pickup risk, delivery risk, appointment risk, dwell risk, stale update risk, missed check-in risk, and customer escalation risk. Timezone boundaries are normalized before comparing local appointment windows with UTC route evidence.

## Test coverage

Tests cover ETA calculation, late-risk thresholds, appointment windows, stale updates, timezone boundaries, customer rules, and permission redaction.

Permission redaction hides confidence internals, precise coordinates, private contacts, provider payloads, cost data, and restricted customer notes from users or exports without the required permissions.

## Audit

ETA and risk evidence uses:

- `tracking_eta_risk_calculated`
- `tracking_eta_risk_redacted`
- `tracking_eta_risk_threshold_applied`

Audit summaries include actor or system source, company, load id, risk types evaluated, threshold band, timezone, redaction state, customer rule applied, timestamp, and correlation id when available.
