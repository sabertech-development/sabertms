# Load Boards Legal Hold Behavior

Document: `docs/loadboards-legal-hold-behavior.md`

Load Boards legal hold behavior defines how Saber TMS protects disputed loads, disputed postings, carrier disputes, customer disputes, and regulator-reviewed load board records. Backend contract `load_board_legal_hold_behavior(` owns the hold triggers, blocked actions, required evidence, and audit events.

This adds no backend route. Load Boards uses the existing load legal-hold route family and blocks existing outbound board actions while a hold is active.

## Route Surface

- `GET /api/loadboard/loads/:id/legal-hold`
- `PUT /api/loadboard/loads/:id/legal-hold`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

## Hold Triggers

- disputed loads
- disputed postings
- carrier disputes
- customer disputes
- regulator-reviewed load board records

## Blocked Actions

When a Load Boards legal hold is active, the backend blocks publish, queue, requeue, withdraw, close, bulk publish, retention cleanup, and hard delete unless a documented release or approved compliance workflow allows the action.

## Required Evidence

Every hold needs hold reason, hold owner, hold source, affected load id, affected STLoads record, review reference, and release reason before release.

Audit events are `loadboard_legal_hold_applied`, `loadboard_legal_hold_blocked_action`, and `loadboard_legal_hold_released`.

Blocked actions return plain English operator-safe reasons and create No STLoads side effect. The browser may show hold status, but it must not invent hold state or release evidence.

STLoads remains the load board of record. Saber TMS legal hold behavior protects local evidence, handoff intent, and operator actions without directly writing STLoads database tables.
