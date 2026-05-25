# Loads Idempotency

Loads write routes use the `idempotency-key` request header to prevent duplicate side effects when an operator retries a request.

## Current Enforcement

These routes reserve an idempotency key before side effects and store the successful JSON response for exact replay:

- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/:id/accessorials`
- `PATCH /api/loadboard/loads/:id/accessorials/:accessorial_id`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/stloads/push?load_id={load_id}`

Exact retries return the stored response with `x-sabertms-idempotency-replay: true`.

## Required Header

```text
idempotency-key: {load-or-operation-stable-key}
```

Keys must be 8 to 128 characters and may contain ASCII letters, numbers, hyphen, underscore, period, and colon.

## Error Codes

- `loads_idempotency_required`: missing or malformed key.
- `loads_idempotency_conflict`: same user, route, and key with a different payload.
- `loads_idempotency_in_progress`: same user, route, and key is reserved but has no completed response yet.
- `loads_idempotency_failed`: reservation lookup or insert failed.
- `loads_idempotency_store_failed`: mutation succeeded but replay response persistence failed.

## Scope

The idempotency key is scoped by user, route, and request hash. The persisted record also stores company name for operations review and cleanup. Keys expire after 24 hours.

## Storage

Loads idempotency reuses `dashboard_idempotency_keys` from `backend/migrations/0023_dashboard_idempotency_keys.sql` because the table is already user-, company-, route-, key-, request-hash-, response-, and expiry-aware. No new route is added.

## Production Rule

All load-owned mutation routes must require `idempotency-key` before production use. This includes create load, update status, assign carrier, document uploads and updates, accessorials, notes, claims, bulk actions, STLoads actions, tracking events, appointments, exceptions, contact updates, rate confirmations, attachments, and compliance overrides.

Routes that are still scaffolded or not yet fully production-mutating must use the same header and replay behavior when activated.
