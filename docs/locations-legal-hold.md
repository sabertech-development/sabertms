# Locations Legal Hold

Location legal hold is documented in `docs/locations-legal-hold.md`, checked by `scripts/locations-legal-hold-check.ps1`, and mirrored in backend `LocationLegalHoldWorkflowStep` entries returned from `location_legal_hold_workflow_steps`. Location legal hold records support legal hold state, reason, owner, effective date, and release approval. The contract exists to block purge and destructive edits while legal hold is active, surface legal hold in the inspector, and audit legal hold changes without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

Support legal hold state, reason, owner, effective date, and release approval. Block purge and destructive edits while legal hold is active. Surface legal hold in the inspector. Audit legal hold changes.

Document path: `docs/locations-legal-hold.md`.

Backend contract identifiers are `LocationLegalHoldWorkflowStep`, `LocationLegalHoldSummary`, `location_legal_hold_workflow_steps`, and `location_legal_hold_rows`.

Workflow fields are `step_key`, `required_permission`, `required_evidence`, `blocked_actions`, `stable_error`, and `audit_operation`.

## Workflow

| Step | Permission | Evidence | Blocked actions | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `legal_hold_read_state` | `locations.read` | Current `legal_hold_state`, `hold_reason`, `hold_owner`, `effective_at`, `release_approval`, `release_reason`, `released_at`, `blocked_actions`, and audit state. | Read-only; no destructive Location mutation is performed. | `location_legal_hold_query_failed` | `location_legal_hold_read` |
| `legal_hold_place` | `locations.admin` | `legal_hold_state=active`, reason, owner, effective date, CSRF token, idempotency key, and correlation id. | Place hold is rejected when reason, owner, effective date, or company-scoped permission is missing. | `location_legal_hold_reason_required` | `location_legal_hold_placed` |
| `legal_hold_active_blockers` | Route owner | Active hold state and blocked actions before purge, merge, archive, block restore, destructive profile edits, address correction, geofence deletion, customer link deletion, carrier link deletion, document deletion, contact deletion, hours deletion, calendar deletion, appointment rule deletion, access rule deletion, restricted instruction deletion, or task cleanup. | Purge, merge, archive, block restore, destructive profile edits, address correction, geofence deletion, customer link deletion, carrier link deletion, document deletion, contact deletion, hours deletion, calendar deletion, appointment rule deletion, access rule deletion, restricted instruction deletion, and task cleanup. | `location_legal_hold_active` | `location_legal_hold_blocked_action` |
| `legal_hold_release_approval` | `locations.admin` | Release approval, release reason, released by, released at, CSRF token, idempotency key, and correlation id. | Release is rejected until legal approval and release reason are present. | `location_legal_hold_release_approval_required` | `location_legal_hold_released` |
| `legal_hold_audit` | `locations.admin` | Before and after state, actor, route, operation, idempotency key, correlation id, and stable blocked error. | Legal hold mutation is rejected if the audit event cannot be written. | `location_legal_hold_audit_failed` | `location_legal_hold_update` |

Missing owner evidence must be rejected with `location_legal_hold_owner_required`; missing release approval must be rejected with `location_legal_hold_release_approval_required`.

## Inspector

The backend exposes the legal hold inspector contract through `LocationLegalHoldSummary` and `location_legal_hold_rows`. The section shows hold state, reason, owner, effective date, release approval, release reason, released date, blocked actions, and audit state. Empty Location payloads render `No legal hold` instead of placeholder legal data.

## Route Coverage

Location legal hold evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location legal hold evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-legal-hold-check.ps1` to verify the Location Legal Hold contract, docs, inspector rows, stable errors, audit operations, and route inventory.

Locations legal hold contract passed.
