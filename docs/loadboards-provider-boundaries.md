# Load Boards Provider Boundaries

## Cross-board readiness boundaries

STLoads is the current board of record for Saber TMS Load Boards. The Load Boards tab must keep STLoads as the only active provider while using a provider-neutral read model so future board providers can be added without rewiring operator screens, local workflow records, or route documentation.

## Current provider rule

STLoads is the current board of record and the only active provider.

Saber TMS owns local operator workflow, handoff intent, audit evidence, readiness checks, and task follow-up. Provider execution must go through a provider-owned route adapter. Future board providers must use the same boundary contract before they appear in the Load Boards tab.

STLoads remains the load board of record until another provider is explicitly enabled through a documented provider adapter, permission model, audit contract, and smoke test.

## Provider-neutral read model

| Field | Requirement |
| --- | --- |
| `board_provider` | Stable provider key. Current value is `stloads`. |
| `provider_record_id` | Provider-owned record id, never treated as the Saber load id. |
| `provider_status` | Provider lifecycle state normalized to operator-safe labels. |
| `provider_route_target` | Browser route for the provider record or local provider detail. |
| `provider_health` | Provider availability and credential state. |
| `provider_event_route` | Read route for provider events visible to the company. |
| `provider_handoff_route` | Read route for provider handoff intent and result facts. |
| `provider_error_route` | Read route for provider sync errors and retries. |

The UI must render provider-neutral labels for board, status, health, handoff, events, and errors. Provider-specific names can appear only as the active provider label.

## Boundary rules

- No hard-coded UI that assumes STLoads is the only possible board provider outside the active provider label.
- No direct provider database writes from Saber TMS.
- No provider-specific raw payloads on normal operator surfaces.
- The provider-owned route adapter maps provider routes to Saber actions.
- Handoff intent stays local and auditable until the adapter executes.
- Operator-facing copy must be plain English and operator-safe.
- STLoads remains the load board of record until a future provider is explicitly enabled.

## Current STLoads route surface

Current provider routes:

- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/health`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`

These routes remain STLoads-specific adapter surfaces. The Load Boards read model must consume them through provider-neutral fields instead of spreading provider-specific assumptions across UI, models, or future route contracts.
