# Tracking Analytics

Tracking analytics adds aggregate-only operational insight to the existing Tracking surface. It must not add a standalone backend route or widen tenant scope.

Track late reasons, dwell, stale update frequency, carrier responsiveness, provider uptime, check-call quality, customer escalation volume, detention frequency, and closeout quality across company-scoped tracking data. Support filters by customer, carrier, lane, facility, provider, owner, team, equipment, exception reason, and date range where permitted. Filters must be applied only after the current session, company scope, and Tracking permissions are established.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Test coverage includes analytics calculation, filters, aggregation redaction, tenant isolation, empty analytics, and export behavior. Empty analytics must render a useful empty state and export an empty, schema-stable file instead of a blank screen or cross-company fallback.

Aggregation redaction:
- Do not expose raw GPS coordinates, driver phone numbers, driver emails, cost or margin fields, raw provider payloads, internal note bodies, sensitive audit values, or cross-company rows.
- Suppress low-volume buckets when the bucket could identify a driver, carrier contact, customer user, or restricted event.
- Export behavior must use the same safe aggregate columns as the UI and must preserve active filters in evidence.

Audit events include `tracking_analytics_calculated`, `tracking_analytics_exported`, and `tracking_analytics_redacted`. Audit evidence must include actor, company id, route, filter summary, output format, row count, redaction summary, correlation id, and timestamp without storing restricted raw values.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
