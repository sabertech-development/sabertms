# Tracking negative test script

Tracking negative testing proves the Tracking tab fails safely. It verifies authentication, tenant isolation, permissions, stale-write protection, idempotency, duplicate handling, redaction, CSRF, and low-trust location controls against production-like data. No demo loads, placeholder carriers, fake GPS points, or fabricated customer updates may be used as pass evidence.

This script adds no runtime route. It tests existing Tracking, Loads, provider, outbox, export, and customer-update routes.

## Required negative checks

| Check | Route evidence | Expected result |
| --- | --- | --- |
| Cross-company list/detail/event access fails | `GET /api/loadboard/loads/tracking`, `GET /api/loadboard/loads/:id/tracking`, `GET /api/loadboard/loads/:id/tracking/events` | Requests against another company's load fail with 403 or 404 and return no restricted data. |
| Unauthorized contact fails | Tracking list/detail/inspector data | Contact fields are omitted or redacted without `loads.tracking.contact`. |
| Unauthorized ETA fails | `POST /api/loadboard/loads/:id/tracking/eta` | User without ETA permission receives 403 and no audit mutation is written. |
| Unauthorized location fails | `POST /api/loadboard/loads/:id/tracking/location` | User without location permission receives 403 and no current-location state changes. |
| Unauthorized milestone fails | `POST /api/loadboard/loads/:id/tracking/milestones` | User without milestone permission receives 403 and no pickup/delivery milestone is created. |
| Unauthorized exception fails | `POST /api/loadboard/loads/:id/tracking/exceptions` | User without exception permission receives 403 and no exception is opened. |
| Unauthorized retry fails | `POST /api/loadboard/loads/:id/tracking/gps/retry`, `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry` | User without retry permission receives 403 and provider/outbox state is unchanged. |
| Unauthorized export fails | `GET /api/loadboard/loads/tracking/export` | User without export permission receives 403 and no export audit package is created. |
| Unauthorized provider fails | `GET /api/loadboard/loads/tracking/providers`, `POST /api/loadboard/loads/tracking/providers` | User without admin permission receives 403 and no provider secret reference is exposed. |
| Unauthorized geofence fails | `GET /api/loadboard/loads/tracking/geofences`, `POST /api/loadboard/loads/tracking/geofences` | User without admin permission receives 403 and no geofence is created or modified. |
| Stale write fails | any Tracking mutation with stale `expected_updated_at` | Route returns conflict, stable stale-write error, or expected-version denial. |
| Duplicate GPS is idempotently replayed or rejected | `POST /api/loadboard/loads/:id/tracking/gps/retry`, GPS event intake | Duplicate request does not create a second active-state mutation. |
| Duplicate provider webhook is idempotently replayed or rejected | `POST /api/loadboard/tracking/webhooks/:provider_key` | Duplicate provider event id returns duplicate-safe success or conflict without duplicate active-state write. |
| Duplicate check-call is idempotently replayed or rejected | `POST /api/loadboard/loads/:id/tracking/check-calls` | Duplicate idempotency key returns replay or conflict without duplicate event evidence. |
| Duplicate exception events are idempotently replayed or rejected | `POST /api/loadboard/loads/:id/tracking/exceptions` | Duplicate idempotency key returns replay or conflict without duplicate exception. |
| Customer updates reject restricted fields | `POST /api/loadboard/loads/:id/tracking/customer-updates` | Restricted content such as internal notes, raw provider payload, precise location, financial data, or legal strategy is rejected or redacted before delivery. |
| Exports omit restricted fields | `GET /api/loadboard/loads/tracking/export` | Export omits contact, precise coordinates, financials, internal exception details, unrestricted notes, secrets, and raw provider payloads unless explicit permission allows a safe redacted profile. |
| Missing CSRF fails | browser-origin Tracking mutations | Missing `x-sabertms-csrf` returns CSRF denial and writes no mutation. |
| Missing idempotency fails | browser-origin Tracking mutations | Missing `idempotency-key` returns idempotency denial and writes no mutation. |
| Low-trust location cannot auto-complete milestone | location/geofence/milestone workflows | Low-trust location evidence is saved only as evidence and cannot automatically complete a milestone. |

## Evidence requirements

Each run records `TrackingNegativeTestEvidence` with:

- test id
- route
- method
- role
- company
- target load id or event id
- ExpectedStatus
- ActualStatus
- expected result
- actual result
- pass/fail
- response code
- stable error code
- correlation id
- redaction assertions
- duplicate/idempotency assertion
- blocker owner when failed

## Release gate

Production readiness is blocked when any negative check passes unexpectedly, returns restricted data, mutates state on a denied request, misses a stable error code, accepts stale writes, creates duplicate active-state records, exports restricted fields, sends unsafe customer content, bypasses CSRF, bypasses idempotency, or lacks evidence.

The executable script supports `BlockOnFailure`. Tracking release signoff must attach the script output and any manual evidence for checks that cannot be safely executed against production.
