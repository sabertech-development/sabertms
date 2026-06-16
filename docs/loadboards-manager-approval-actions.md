# Load Boards Manager Approval Actions

Document: `docs/loadboards-manager-approval-actions.md`

Load Boards manager approval actions define approve, reject, request changes, and expire approval decisions for loads whose posting rules require manager review before STLoads handoff intent is created. Backend contract `load_board_manager_approval_actions(` owns the decision labels, next states, and audit events.

Require manager approval for high-value, restricted, sensitive, compliance-blocked, customer-risk, margin-risk, or exception loads. The approval record tracks requested by, approved by, rejected by, reason, expiration, source load, and posting outcome.

Routes covered:
- `GET /api/loadboard/loads`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/bulk`

Approval actions:
- approval request: creates a manager-review requirement and records requested by, source load, reason, expiration, and expected posting outcome.
- approve: moves review to Approved and allows STLoads handoff only after all other posting gates pass.
- reject: moves review to Rejected, requires a reason, and blocks STLoads handoff.
- request changes: moves review to Changes requested, requires a reason, and blocks STLoads handoff until corrected.
- expire approval: moves review to Expired and blocks STLoads handoff until approval is renewed.

The approval audit trail records reviewer, action, prior state, next state, reason when required, related load, route, timestamp, and correlation id. Audit trail events are `loadboard_manager_approval_requested`, `loadboard_manager_approval_approved`, `loadboard_manager_approval_rejected`, `loadboard_manager_approval_changes_requested`, and `loadboard_manager_approval_expired`.

Coverage must include approval request, approve, reject, expiration, posting after approval, permission denial, and audit events.

This adds no backend route. STLoads remains the load board of record.
