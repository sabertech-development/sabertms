# Tracking Source Confidence Model

The Tracking source confidence model tells operators which update source is safest to trust without exposing raw provider payloads, proprietary scoring weights, or restricted details.

Rank manual check calls, telematics, geofence events, provider webhooks, carrier updates, customer updates, and system-derived ETA by trust level, freshness, and source quality. Show confidence in operator-safe language without exposing raw provider payloads or restricted scoring details.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/tracking/export`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`

Test coverage includes confidence ranking, stale source downgrade, conflicting source handling, permission redaction, export redaction, and audit events. Stale sources must downgrade confidence before they can drive status, ETA, customer visibility, or closeout decisions. Conflicting source handling must preserve all source facts while marking the operator-safe source of truth as pending review.

Operator language:
- High confidence means current and verified.
- Needs review means conflicting, low-quality, or stale source data.
- Customer-visible confidence must never reveal scoring details, precise coordinates, or provider payload text.

Audit events include `tracking_source_confidence_ranked`, `tracking_source_confidence_redacted`, and `tracking_source_confidence_downgraded`. Audit evidence must include actor, company id, load id, route, source type, freshness band, redaction summary, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
