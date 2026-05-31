# Tracking Multi-User Conflict Behavior

STLoads remains the loadboard of record. Tracking conflict handling protects Saber TMS operator workflow and audit state without mutating STLoads board records.

Tracking multi-tab and multi-user behavior is owned by the existing `expected_updated_at` concurrency contract and adds no standalone endpoint.

## Same User In Two Tabs

A tracking row or detail response gives each browser tab the load `updated_at` value. State-changing tracking routes send that value as `expected_updated_at`.

The first tab to mutate the load may succeed and advances the parent load timestamp. The second tab still has the old timestamp and must receive HTTP 409 `load_updated_by_another_user` if it submits stale work.

The stale tab must preserve selected load, filters, pagination, visible rows, draft text, and inspector context, then show `Updated by another user. Refresh.` before retry.

## Two Users Editing The Same Tracking Record

Two operators editing the same tracking record use the same timestamp guard. The current timestamp belongs to the load row, not to the browser session.

A stale request from any user returns HTTP 409 `load_updated_by_another_user`. The response includes `current_updated_at`, `refresh_route`, and `retryable`.

The response must not expose another user's private data. The UI message remains terse and route-owned: `Updated by another user. Refresh.`.

## Refresh Behavior

The conflict response points to `GET /api/loadboard/loads/:id/tracking`. The browser must refresh the selected load or the current tracking list before retrying the mutation.

Refresh must preserve selected load, filters, pagination, visible rows, draft text, and inspector context. It may replace stale row values only after backend-authoritative data is returned.

Covered mutation routes:

- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `PATCH /api/loadboard/loads/:id/tracking/exceptions/:exception_id`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress`

## Release Blockers

- tracking mutation routes omit `expected_updated_at`
- stale mutations do not return HTTP 409
- conflict responses omit `load_updated_by_another_user`
- conflict responses omit `current_updated_at` or `refresh_route`
- conflict UI omits `Updated by another user. Refresh.`
- refresh cannot reload backend-authoritative tracking state
