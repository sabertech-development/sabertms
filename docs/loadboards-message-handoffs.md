# Load Boards Message Handoffs

## Load Boards STLoads carrier message handoff

Documentation path: `docs/loadboards-message-handoffs.md`.

`GET /api/loadboard/stloads/handoffs/:id` includes `message_handoffs` for STLoads carrier message events that need local Saber operator attention.

Each message handoff provides:

- `message_id` for the local STLoads event id.
- `message_label` with operator-safe plain English message text.
- `load_id` and `load_route` as the load link.
- `carrier_name` and `carrier_route` as the carrier link when the carrier is known.
- `task_id` and `task_route` as the task link when a related open Saber task exists.
- `unread` as the unread state for operator triage.
- `assigned_operator` as the operator assignment from the linked task owner or load owner.
- `received_at` for ordering.
- `route_target` back to the Load Boards inspector.

## Message handoff filters

Backend contract: `StloadsCarrierMessageHandoffFilters` with `stloads_filter_carrier_message_handoffs(`.

The handoff set supports backend-owned filter semantics for operator triage:

- `unread` returns handoffs with unread carrier-message state.
- `needs_response` returns messages that need an operator response.
- `carrier_response` returns carrier-originated message responses.
- `internal_follow_up` returns internal follow-up rows tied to carrier message handling.
- `load_id` returns messages for one Saber load.
- `failed_processing` returns carrier messages with failed message processing or no linked task route.

The handoff is local Saber TMS workflow state. It reads Saber-owned loads, local STLoads events, and local task links only. It must not expose raw provider payloads, credentials, provider response bodies, tokens, SQL errors, or stack traces.

STLoads remains the load board of record. Saber TMS uses these handoffs to route carrier messages to operators without directly writing STLoads database tables.
