# Tracking v1 production surface

Tracking v1 is the production operator surface for in-transit visibility work. It uses existing Tracking API routes under `/api/loadboard` and the existing browser route.

This adds no backend route. It adds no browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.

## Contract

Build route-backed views for active loads, stale updates, late risk, missed check-ins, provider issues, geofence events, exceptions, delivered, and delivered-unverified work.

Ensure every view is company-scoped, permission-aware, empty-state safe, and free of placeholder or demo rows outside approved demo accounts.

Browser route: /tracking

## Route coverage

The production surface reads existing company-scoped routes:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/tracking/provider-health`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`

Active loads, stale updates, late risk, missed check-ins, provider issues, geofence events, exceptions, delivered, and delivered-unverified work must all be derived from authenticated route-backed data, not browser-created rows.

## Test coverage

Tests cover view counts, filters, empty states, permissions, tenant isolation, and route documentation.

View counts must match route-owned filters, including active, stale, late pickup, late delivery, missed check-in, provider issue, geofence event, exception, delivered, and delivered-unverified queues. Empty states must use plain operator copy and preserve filters, permissions, sort, and selected-row behavior.

## Audit

Read and denied evidence uses:

- `tracking_v1_surface_viewed`
- `tracking_v1_surface_permission_denied`
- `tracking_v1_surface_redacted`

Audit summaries include actor, company, route family, active view, filters, row count, redaction state, permission decision, timestamp, and correlation id when available.
