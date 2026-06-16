# Load Boards Lane Confidentiality Rules

Document: `docs/loadboards-lane-confidentiality.md`

Load Boards lane confidentiality rules mask exact pickup and delivery addresses until carrier approval or another configured workflow state allows release. Backend contract `load_board_lane_confidentiality_rules(` owns the masked fields, reveal states, masked-until states, and audit events.

This adds no backend route. The rules apply to existing Load Boards read models and posting handoff routes.

Hide sensitive customers, facilities, rates, notes, exact locations, contact details, commodities, and restricted lane details when a customer, facility, lane, carrier, permission, or workflow rule requires confidentiality. Apply confidentiality consistently to postings, previews, exports, carrier responses, webhooks, inspector, and audit summaries.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`
- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/stloads/carrier-responses`
- `POST /api/loadboard/stloads/webhooks/status`

## Masked Fields

- exact pickup address
- exact delivery address
- customer name
- facility name
- visible rate
- private notes
- contact details
- commodity details
- restricted lane details

## Reveal States

- carrier approved
- carrier booked
- dispatched
- manager approved address release

## Masked Until States

- not posted
- queued
- posted
- carrier interested
- needs review

Audit events are `loadboard_lane_confidentiality_applied`, `loadboard_lane_confidentiality_released`, and `loadboard_lane_confidentiality_blocked`.

Before public posting, the backend must apply lane confidentiality to outbound payloads and operator read models. Blocked address release returns plain English operator-safe reasons and creates No STLoads side effect.

Test coverage must include lane redaction, exact-location hiding, rate hiding, restricted customer handling, export redaction, and permission boundaries. Export, carrier response, webhook, inspector, and audit-summary views must receive already-redacted fields unless the authenticated user has explicit permission to view restricted details.

STLoads remains the load board of record. Lane confidentiality controls local Saber TMS address disclosure and must not directly write STLoads database tables.
