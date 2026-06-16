# Load Boards Posting Expiration Rules

Document: `docs/loadboards-posting-expiration-rules.md`

Support auto-expiration by customer, lane, pickup time, delivery time, equipment type, provider age, posting profile, and manager override.

This adds no backend route. Posting expiration rules apply to existing Load Boards read models, STLoads handoff lifecycle views, exports, notifications, and audit evidence.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/loads/notifications`

## Display

Show expiration timing and reason in the row, inspector, detail view, exports, and audit timeline. Expiration timing must use the load, customer, lane, pickup time, delivery time, equipment type, provider age, posting profile, and manager override rules in the company timezone context.

## Verification

Coverage must include expiration calculation, timezone handling, customer profile rules, manual override, expired-state transition, notifications, and audit events.

Audit events are `loadboard_posting_expiration_calculated`, `loadboard_posting_expiration_overridden`, and `loadboard_posting_expired`.

STLoads remains the load board of record.
