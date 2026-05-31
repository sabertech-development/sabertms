# Tracking Negative Test Script

Required negative checks:

1. Cross-company tracking list/detail/event access fails.
2. Unauthorized contact, precise map, ETA, location, milestone, exception, retry, export, provider, geofence, privacy, and outbox actions fail.
3. Stale `expected_updated_at` writes fail with conflict.
4. Duplicate GPS, provider webhook, mobile, carrier portal, geofence, check-call, and exception events are rejected or idempotently replayed.
5. Customer updates reject restricted fields.
6. Exports omit contact, precise coordinates, financials, internal exception details, unrestricted notes, and raw provider payloads.
7. Missing CSRF and missing idempotency headers fail on browser-origin mutations where required.
8. Low-trust location events do not complete automatic milestones.

Production release is blocked until each negative check has recorded evidence.
