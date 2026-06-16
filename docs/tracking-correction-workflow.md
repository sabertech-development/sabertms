# Tracking Correction Workflow

Tracking correction workflow allows controlled manager-approved corrections while preserving the original facts and immutable audit trail.

Allow manager-approved corrections for status, stop event, ETA, geofence interpretation, provider mismatch, source confidence, and customer-visible tracking state. Require reason, evidence, linked source record, before/after values, and immutable audit history.

Route coverage:
- Browser route: `/tracking`
- `POST /api/loadboard/loads/:id/tracking/corrections`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `GET /api/loadboard/loads/:id/tracking/audit-export`
- `POST /api/dashboard/actions/create-task`

Test coverage includes allowed correction, denied correction, required reason, evidence linking, permission denial, audit immutability, and downstream sync behavior. Corrections must not overwrite source events; they append corrected business interpretation with before and after values. Downstream sync behavior must update only safe derived views and must never silently rewrite original provider, geofence, check-call, or customer-update facts.

Validation rules:
- Manager or tracking-admin approval is required.
- Reason, evidence, linked source record, and before/after values are required.
- Corrections to customer-visible state must re-run customer visibility redaction.
- Corrections that affect load status, billing, documents, or tasks must carry correlation id and audit evidence.

Audit events include `tracking_correction_requested`, `tracking_correction_applied`, and `tracking_correction_denied`. Audit evidence must include actor, approver, company id, load id, correction type, linked source record, before value, after value, reason, evidence references, correlation id, and timestamp.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
