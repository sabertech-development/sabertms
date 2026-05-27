# Load Boards Dangerous Override Controls

Document: `docs/loadboards-dangerous-override-controls.md`

Load Boards dangerous override controls define the high-risk cases that must remain blocked unless explicit dual approval evidence exists. Backend contract `load_board_dangerous_override_controls(` owns the control labels, default action, dual-approval requirement, stable failure codes, and audit events.

This adds no backend route. Dangerous override controls apply to existing carrier response, STLoads handoff, requeue, and bulk publishing routes.

## Route Surface

- `GET /api/loadboard/stloads/carrier-responses/:id`
- `POST /api/loadboard/stloads/carrier-responses/:id/accept`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Controls

| Control | Default action | Dual approval | Failure code |
| --- | --- | --- | --- |
| blocked carrier acceptance | block | yes | `loadboard_dangerous_override_blocked_carrier_acceptance` |
| low-margin posting | block | yes | `loadboard_dangerous_override_low_margin_posting` |
| restricted customer posting | block | yes | `loadboard_dangerous_override_restricted_customer_posting` |
| public posting of private tender loads | block | yes | `loadboard_dangerous_override_private_tender_public_post` |
| stale load reposting | block | yes | `loadboard_dangerous_override_stale_load_repost` |

Audit events are `loadboard_dangerous_override_blocked`, `loadboard_dangerous_override_dual_approval_requested`, `loadboard_dangerous_override_approved`, and `loadboard_dangerous_override_denied`.

Dangerous overrides must require a reason, permission evidence, dual approval, expiry, visible override state, affected route, before state, after state, and related load or handoff id. Missing or expired approval creates No STLoads side effect.

STLoads remains the load board of record. Saber TMS owns local dangerous override controls, route documentation, and sanitized audit evidence.
