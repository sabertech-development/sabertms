# Load Boards Capacity Strategy Timing Rules

Document: `docs/loadboards-capacity-strategy-timing.md`

Load Boards capacity strategy timing rules move eligible loads from internal coverage to STLoads posting only after configured thresholds are met. Backend contract `load_board_capacity_strategy_timing_rules(` owns the timing states, thresholds, and audit events.

This adds no backend route. Timing rules apply to existing Load Boards read models and public posting actions.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Timing Rules

| Rule | From | To | Threshold |
| --- | --- | --- | --- |
| preferred carrier timeout | preferred carrier coverage | internal carrier pool | 60 minutes |
| internal carrier pool timeout | internal carrier pool | spot-post eligible | 120 minutes |
| spot-post timeout | spot-post eligible | STLoads posting eligible | 180 minutes |
| approval window | approval required | STLoads posting eligible | 240 minutes |
| no-public-board block | no-public-board loads | blocked from STLoads posting | never |

Audit events are `loadboard_capacity_timing_waiting`, `loadboard_capacity_timing_advanced`, and `loadboard_capacity_timing_blocked`.

Loads must not move to STLoads posting until their current capacity strategy, approval state, and configured thresholds permit it. Blocked timing decisions return plain English operator-safe reasons and create No STLoads side effect.

STLoads remains the load board of record. Capacity strategy timing governs Saber TMS coverage sequencing and must not directly write STLoads database tables.
