# Load Boards Route Failure Matrix

Document: `docs/loadboards-route-failure-matrix.md`

Cover list, detail, create, retry, withdraw, close, refresh, bulk, webhook, carrier response, approval, export, settings, diagnostics, and analytics routes.

This adds no backend route. The matrix documents failure behavior for the existing `/load-boards` browser surface and Load Boards API route family.

## Route Surface

- `/load-boards`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs/:id`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/stloads/carrier-responses`
- `POST /api/loadboard/stloads/carrier-responses/:id/accept`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`
- `GET /api/loadboard/loads/analytics`

## Failure States

The matrix covers empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, rate-limited, server failure, unavailable, and provider failure states.

Coverage must include route-level failure rendering, retry behavior, disabled unsafe actions, permission denial, and no blank screen. Unsafe mutation controls must stay disabled while read-only route data, stale cached rows, and operator-safe error messages remain visible.

STLoads remains the load board of record.
