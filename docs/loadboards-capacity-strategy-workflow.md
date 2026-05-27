# Load Boards Capacity Strategy Workflow

Document: `docs/loadboards-capacity-strategy-workflow.md`

Load Boards capacity strategy workflow defines how coverage moves before a load is exposed to STLoads. Backend contract `load_board_capacity_strategy_workflow(` owns the supported strategy labels, next actions, approval requirements, and audit events.

This adds no backend route. The workflow applies to existing Load Boards read models and public posting actions.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Strategies

| Strategy | Next action | Approval |
| --- | --- | --- |
| preferred carrier first | offer preferred carriers | no |
| internal carrier pool first | offer internal carrier pool | no |
| spot-post after timeout | post after configured timeout | no |
| public board after approval | request approval before public posting | yes |
| no-public-board loads | block public board posting | no |

Audit events are `loadboard_capacity_strategy_selected`, `loadboard_capacity_strategy_advanced`, and `loadboard_capacity_strategy_blocked`.

Capacity strategy must be evaluated before queue, push, or bulk publish creates public board handoff intent. Blocked or approval-required strategies return plain English operator-safe reasons and create No STLoads side effect.

STLoads remains the load board of record. Capacity strategy workflow governs Saber TMS coverage sequencing and must not directly write STLoads database tables.
