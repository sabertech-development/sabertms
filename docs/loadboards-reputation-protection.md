# Load Boards Reputation Protection Checks

Document: `docs/loadboards-reputation-protection.md`

Load Boards reputation protection checks block unsafe public board posting before STLoads handoff intent is created. Backend contract `load_board_reputation_protection_checks(` owns the block list, protected areas, stable failure codes, and audit events.

This adds no backend route. Reputation protection applies to existing Load Boards read models and public posting actions.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Blocking Checks

| Check | Protected area | Failure code |
| --- | --- | --- |
| stale loads | load freshness | `loadboard_reputation_stale_load` |
| duplicate loads | duplicate prevention | `loadboard_reputation_duplicate_load` |
| bad rates | rate quality | `loadboard_reputation_bad_rate` |
| impossible appointment windows | appointment integrity | `loadboard_reputation_impossible_appointment_window` |
| incomplete equipment | equipment requirements | `loadboard_reputation_incomplete_equipment` |
| incomplete contact details | carrier contactability | `loadboard_reputation_incomplete_contact_details` |
| invalid lane data | lane quality | `loadboard_reputation_invalid_lane_data` |

Audit events are `loadboard_reputation_check_passed`, `loadboard_reputation_check_blocked`, and `loadboard_reputation_check_review_required`.

Blocked reputation checks return plain English operator-safe reasons and create No STLoads side effect. The browser may render the check state, but it must not invent reputation decisions, override failure codes, or allow posting after a blocked backend decision.

STLoads remains the load board of record. Saber TMS owns the local reputation gate and audit evidence before public posting actions.
