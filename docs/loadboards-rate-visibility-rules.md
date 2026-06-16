# Load Boards Rate Visibility Rules

Document: `docs/loadboards-rate-visibility-rules.md`

Define when rates are shown, hidden, rounded, capped, manager-only, customer-profile controlled, carrier-profile controlled, or omitted from public postings.

This adds no backend route. Rate visibility applies to existing posting preview, provider payload, carrier response, row, inspector, export, analytics, and audit-summary routes.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/loads/analytics`
- `GET /api/loadboard/stloads/carrier-responses`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`

## Surfaces

Apply rate visibility consistently to posting preview, provider payload, carrier responses, rows, inspector, exports, analytics, and audit summaries.

Coverage must include rate display, rate hiding, manager-only rates, rounded rates, export redaction, provider payload redaction, permissions, and tenant isolation.

Audit events are `loadboard_rate_visibility_applied`, `loadboard_rate_visibility_redacted`, and `loadboard_rate_visibility_blocked`.

STLoads remains the load board of record.
