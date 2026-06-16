# Load Boards Carrier Response Dedupe

Document: `docs/loadboards-carrier-response-dedupe.md`

Prevent duplicate carrier responses from repeated webhook events, provider retries, browser retries, and manual refresh.

This adds no backend route. Carrier response dedupe applies to existing carrier-response reads, STLoads webhook ingestion, retry, and audit evidence routes.

## Route Surface

- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/events`
- `POST /api/loadboard/stloads/webhooks/status`
- `POST /api/loadboard/stloads/errors/:id/retry`

## Dedupe Rules

Preserve duplicate evidence without creating duplicate assignments, duplicate tasks, duplicate notifications, or duplicate audit outcomes. Dedupe keys include company, provider event identity, provider response identity, load id, carrier id when known, normalized response type, response timestamp bucket, idempotency keys, and stale response marker.

Coverage must include duplicate webhook response, duplicate manual response, retry dedupe, stale response dedupe, idempotency keys, and audit evidence.

Audit events are `loadboard_carrier_response_deduped`, `loadboard_carrier_response_duplicate_preserved`, and `loadboard_carrier_response_applied`.

STLoads remains the load board of record.
