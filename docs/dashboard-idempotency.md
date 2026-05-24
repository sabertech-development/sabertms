# Dashboard Idempotency

## Scope

Dashboard write and export routes require an `idempotency-key` header so client retries do not create duplicate work. The key is scoped by user, route, and request hash.

Covered routes:

- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export`

## Behavior

The backend reserves the key before side effects, stores the successful response, and replays that response on an exact retry. This is intended to prevent duplicate actions on retry after a network timeout or browser refresh.

Requests with the same key and different payload fail with `dashboard_idempotency_conflict`.

Requests repeated while the first attempt is still pending fail with `dashboard_idempotency_in_progress`.

Missing or malformed keys fail with `dashboard_idempotency_required`.

Successful replay responses include `x-sabertms-idempotency-replay: true`.

## Retention

Keys expire after 24 hours. The `dashboard_idempotency_keys_expiry_idx` index supports cleanup by `expires_at`.

## Migration

The persistence table is created by `backend/migrations/0023_dashboard_idempotency_keys.sql`.

Rollback is documented in `docs/migration-rollbacks/0023_dashboard_idempotency_keys.sql`.
