# Tracking provider outage and degraded mode

Tracking provider outage and degraded mode keeps the Tracking surface usable when providers or supporting infrastructure are unavailable.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Show clear degraded-state messaging when tracking providers, telematics, geofence processing, ETA providers, webhooks, or database reads are down or delayed.

Preserve read-only visibility, manual check-call fallback, safe retries, and disabled unsafe actions.

## Route coverage

Outage and degraded mode use existing routes:

- `GET /api/loadboard/loads/tracking/provider-health`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`

Provider health covers tracking providers, telematics, geofence processing, ETA providers, webhooks, and database reads. Unsafe actions are disabled when source freshness, provider status, or permissions make the result unreliable.

## Test coverage

Tests cover outage detection, degraded UI, manual fallback, disabled actions, retry behavior, recovery behavior, observability, and no blank screen.

Manual fallback stays available for permitted operators. Safe retries are rate-limited and idempotent. Recovery clears degraded copy only after provider health and route reads are current again.

## Audit

Outage audit events include:

- `tracking_provider_outage_detected`
- `tracking_degraded_mode_rendered`
- `tracking_provider_recovery_detected`

Audit summaries include source, company, provider key, affected route family, disabled action list, fallback route, recovery state, timestamp, and correlation id when available.
