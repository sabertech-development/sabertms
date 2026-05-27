# Load Boards Data Freshness Contract

Document: `docs/loadboards-data-freshness-contract.md`

Load Boards data freshness contract defines backend-owned freshness states for STLoads and Saber TMS load board evidence. Backend contract `load_board_data_freshness_contract` owns the state labels, operator states, severity, and audit events.

This adds no backend route. Freshness states apply to existing Load Boards read models, health reads, event reads, error reads, and export surfaces.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/loads/export`

## States

| State | Operator state | Severity |
| --- | --- | --- |
| fresh | Current | normal |
| stale | Refresh needed | medium |
| delayed | Delayed | medium |
| out of sync | Review mismatch | high |
| failed | Failed | high |
| unknown | Unknown | medium |
| provider unavailable | STLoads unavailable | critical |

Audit events are `loadboard_freshness_evaluated`, `loadboard_freshness_changed`, and `loadboard_freshness_unavailable`.

Freshness state must be returned by the backend or derived from backend-owned timestamps and provider health. The browser must not invent freshness state from placeholder rows or client-only timers. Exports must preserve the backend freshness label used at read time.

STLoads remains the load board of record. Saber TMS owns local freshness labels, route documentation, and operator-safe state mapping.
