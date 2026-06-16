# Tracking provider integration contract

The Tracking provider integration contract defines how external and manual visibility signals enter Tracking while staying operator-safe and tenant-scoped.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Define contracts for manual check calls, carrier updates, telematics, webhooks, geofence events, ETA providers, and fallback behavior.

Map provider statuses into operator-safe tracking states without exposing raw provider labels or payloads in normal UI.

## Route coverage

Provider integration coverage uses existing routes:

- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/geofence-events`
- `GET /api/loadboard/loads/tracking/provider-health`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`

Manual check calls and carrier updates are human-entered provider evidence. Telematics, webhooks, geofence events, and ETA providers are external provider evidence. Fallback behavior routes degraded provider states to manual check-call and carrier update workflows.

## Redaction and mapping

Provider request contracts validate route, company, load id, source, provider reference, occurred timestamp, idempotency key, and expected update timestamp before writing. Response contracts return operator-safe state, route references, redaction markers, and audit ids without raw provider payloads.

Status mapping converts raw provider labels into safe states such as On track, Needs update, Late risk, Provider delayed, Provider unavailable, Geofence review, Delivered unverified, and Exception review. Raw provider labels, payloads, credentials, tokens, contact internals, and precise coordinates are redacted unless a specific admin/support permission allows diagnostics.

## Test coverage

Tests cover provider request contracts, response contracts, status mapping, fallback behavior, idempotency, redaction, and route documentation.

## Audit

Provider mapping evidence uses:

- `tracking_provider_status_mapped`
- `tracking_provider_payload_redacted`
- `tracking_provider_fallback_selected`

Audit summaries include actor or provider identity, company, load id, source, provider route family, mapped state, redaction state, idempotency key presence, timestamp, and correlation id when available.
