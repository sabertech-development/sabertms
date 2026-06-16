# Tracking Route Failure Matrix

The Tracking route failure matrix defines stable operator behavior for every Tracking route state. It protects production users from blank screens, unsafe retries, and ambiguous permission failures.

Cover list, detail, manual update, check call, ETA, geofence, exceptions, bulk, notifications, visibility, provider health, analytics, export, and source-sync routes. Test empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, server failure, unavailable, provider failure, and stale-source states.

Route coverage:
- Browser route: `/tracking`
- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/tracking/bulk-exception-review`
- `GET /api/loadboard/loads/tracking/provider-health`
- `GET /api/loadboard/loads/tracking/dashboard`
- `GET /api/loadboard/loads/tracking/export`

Test coverage includes route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen. Unsafe actions must be disabled during loading, conflict, stale-source, provider failure, unavailable, and permission-denied states. Retry controls must appear only for safe, idempotent, or explicitly retryable routes.

Stable user-facing states:
- Unauthorized reads show sign-in recovery and never reveal tenant data.
- Forbidden reads show permission denial with no restricted row details.
- Validation failures show field-level repair guidance.
- Conflict and stale-source states require refresh or review before mutation.
- Provider failure and degraded states preserve read-only visibility when cached company-scoped data is available.

Audit events include `tracking_route_failure_rendered`, `tracking_route_failure_retry_offered`, and `tracking_route_failure_action_disabled`. Audit evidence must include route key, failure class, action key, retry eligibility, actor, company id, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
