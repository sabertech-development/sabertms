# Load Boards Manual Correction Workflow

Document: `docs/loadboards-manual-correction-workflow.md`

Allow managers to correct local/provider mismatches with reason, evidence, linked source record, and immutable audit history.

This adds no backend route. Manual correction uses existing handoff detail, event, task, diagnostics, and audit routes.

## Route Surface

- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `POST /api/dashboard/actions/create-task`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`

## Correction Rules

Limit corrections to approved fields and prevent changes that would hide real provider failures or alter financial evidence unsafely. Approved fields include local display labels, reconciliation disposition, linked source record, correction reason, and manager review state; restricted provider payloads, financial evidence, and immutable audit entries must not be rewritten.

Coverage must include allowed correction, denied correction, required reason, evidence linking, permission denial, audit immutability, and observability.

Audit events are `loadboard_manual_correction_requested`, `loadboard_manual_correction_denied`, and `loadboard_manual_correction_applied`.

STLoads remains the load board of record.
