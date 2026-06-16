# Tracking Carrier Score Impact

Tracking carrier score impact defines which tracking quality signals can feed carrier performance without leaking restricted data.

Feed tracking responsiveness, missed updates, stale frequency, late reasons, check-call quality, geofence reliability, and closeout quality into carrier performance where permitted. Aggregate scoring without exposing restricted driver, contact, customer, or precise location data.

Route coverage:
- Browser route: `/tracking`
- `GET /api/carriers`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Test coverage includes score event creation, aggregation, redaction, tenant isolation, carrier visibility limits, and audit events. Carrier visibility limits must prevent carriers from seeing customer names, private contact data, precise coordinates, customer priority, cost data, or driver-private notes through score explanations.

Scoring rules:
- Score events are aggregate facts, not raw tracking payloads.
- Tenant isolation must scope all carrier performance facts to the current company.
- Redaction must suppress restricted driver, contact, customer, precise location, provider payload, and low-volume identifying details.
- Exported carrier score impacts must use the same aggregate-safe fields as the UI.

Audit events include `tracking_carrier_score_event_created`, `tracking_carrier_score_redacted`, and `tracking_carrier_score_exported`. Audit evidence must include actor, company id, carrier id, load id where applicable, signal type, aggregation period, redaction summary, route, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
