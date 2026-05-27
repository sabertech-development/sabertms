# Load Boards Operational Override Workflow

Document: `docs/loadboards-operational-override-workflow.md`

Load Boards operational override workflow defines the required governance for any operator override that changes normal posting, carrier acceptance, compliance, or bulk handoff behavior. Backend contract `load_board_operational_override_workflow(` owns the gates, enforcement points, stable failure codes, and audit events.

This adds no backend route. The workflow applies to existing Load Boards read models, protected STLoads handoff actions, compliance override actions, and bulk load board operations.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/:id/carrier-compliance/override`
- `POST /api/loadboard/loads/bulk`

## Gates

| Gate | Enforcement point | Failure code |
| --- | --- | --- |
| required reason | before override record | `loadboard_override_reason_required` |
| permission checks | before override action | `loadboard_override_permission_required` |
| optional dual approval | before high-risk override activation | `loadboard_override_dual_approval_required` |
| override expiry | before protected action reuse | `loadboard_override_expired` |
| visible override state | before operator response | `loadboard_override_state_hidden` |

Audit events are `loadboard_override_requested`, `loadboard_override_approved`, `loadboard_override_rejected`, and `loadboard_override_expired`.

Overrides must include a plain English reason, authorized actor, permission evidence, related load or handoff id, affected route, before state, after state, expiry timestamp, and visible state for the operator. High-risk overrides may require dual approval before activation. Expired overrides must not be reused for later STLoads handoff actions.

STLoads remains the load board of record. Saber TMS owns local override governance, route documentation, and sanitized audit evidence.
