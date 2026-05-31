# Tracking API Contract Versioning

STLoads remains the loadboard of record. Tracking API contract versioning governs Saber TMS tracking workflow responses only.

Contract version: tracking.v1

Versioned response contracts cover:

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/tracking/dashboard`

Every new tracking-specific JSON response must include `contract_version` with value `tracking.v1`.

Tracking event payloads persisted inside `load_events.event_data` use `tracking.events.v1` for event-level facts. That event contract preserves event type, source, tracking state, occurred time, next expected time, related stop, related task, related document, latitude, longitude, and notes fields.

Tracking CSV export uses the same contract version through `x-sabertms-contract-version` and keeps the tracking export column set additive-only within `tracking.v1`.

Backward-compatible additions:

- new nullable fields may be added
- new enum values require tolerant clients before producer rollout
- new response sections must be optional in tracking.v1
- older supported clients may omit contract_version

Older supported clients may omit contract_version and must be treated as `tracking.v1` while v1 is the only supported Tracking API contract.

Breaking-change rules:

- do not remove or rename existing fields within tracking.v1
- do not change field meaning or unit within tracking.v1
- breaking changes require tracking.v2 and route documentation before rollout

This changes no authentication boundary, company scope, permissions, CSRF, idempotency, persistence, middleware, database schema, tracking workflow behavior, or STLoads behavior.
