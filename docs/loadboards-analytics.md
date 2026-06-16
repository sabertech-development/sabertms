# Load Boards Analytics

Document: `docs/loadboards-analytics.md`

Track post-to-book time, failure rate, retry success, withdraw rate, stale postings, carrier engagement, lane performance, customer profile performance, and provider reliability.

This adds no backend route. Load Boards analytics use existing load performance analytics, STLoads handoff, carrier response, event, error, health, and export routes.

## Route Surface

- `GET /api/loadboard/loads/analytics`
- `GET /api/loadboard/loads/analytics/export`
- `GET /api/loadboard/stloads/carrier-responses`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`

## Filters

Support filters by customer, carrier, lane, equipment, owner, provider state, date range, failure reason, and posting profile where permitted.

## Verification

Coverage must include analytics calculation, filters, aggregation redaction, tenant isolation, empty analytics, and export behavior. Aggregations must suppress restricted customer, carrier, lane, rate, and posting-profile dimensions unless the authenticated user has permission for that dimension.

Audit events are `loadboard_analytics_read`, `loadboard_analytics_exported`, and `loadboard_analytics_redacted`.

STLoads remains the load board of record.
