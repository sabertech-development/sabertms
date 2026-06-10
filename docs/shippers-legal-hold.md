# Shippers Legal Hold

Shippers Legal Hold records support legal hold state, reason, owner, effective date, and release approval. The contract exists to Block purge and destructive edits while legal hold is active, Surface legal hold in the inspector, and Audit legal hold changes without adding a backend route, migration, build step, IBM deployment, commit, or git push.

Support legal hold state, reason, owner, effective date, and release approval. Block purge and destructive edits while legal hold is active. Surface legal hold in the inspector. Audit legal hold changes.

Document path: `docs/shippers-legal-hold.md`.

Frontend contract identifiers are `ShipperLegalHoldWorkflowStep`, `ShipperLegalHoldSummary`, `shipper_legal_hold_workflow_steps`, and `shipper_legal_hold_rows`.

Workflow fields are `step_key`, `required_permission`, `required_evidence`, `blocked_actions`, `stable_error`, and `audit_operation`.

## Workflow

| Step | Permission | Evidence | Blocked actions | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `legal_hold_read_state` | `shippers.read` | Current `legal_hold_state`, `hold_reason`, `hold_owner`, `effective_at`, `release_approval`, `release_reason`, `released_at`, `blocked_actions`, and audit state. | Read-only; no destructive Shipper mutation is performed. | `shipper_legal_hold_query_failed` | `shipper_legal_hold_read` |
| `legal_hold_place` | `shippers.admin` | `legal_hold_state=active`, reason, owner, effective date, CSRF token, idempotency key, and correlation id. | Place hold is rejected when reason, owner, effective date, or company-scoped permission is missing. | `shipper_legal_hold_reason_required` | `shipper_legal_hold_placed` |
| `legal_hold_active_blockers` | Route owner | Active hold state and blocked actions before purge, merge, archive, block restore, destructive profile edits, pickup location deletion, pickup rule deletion, access rule deletion, commodity rule deletion, document requirement deletion, document deletion, contact deletion, or load default deletion. | Purge, merge, archive, block restore, destructive profile edits, pickup location deletion, pickup rule deletion, access rule deletion, commodity rule deletion, document requirement deletion, document deletion, contact deletion, and load default deletion. | `shipper_legal_hold_active` | `shipper_legal_hold_blocked_action` |
| `legal_hold_release_approval` | `shippers.admin` | Release approval, release reason, released by, released at, CSRF token, idempotency key, and correlation id. | Release is rejected until legal approval and release reason are present. | `shipper_legal_hold_release_approval_required` | `shipper_legal_hold_released` |
| `legal_hold_audit` | `shippers.admin` | Before and after state, actor, route, operation, idempotency key, correlation id, and stable blocked error. | Legal hold mutation is rejected if the audit event cannot be written. | `shipper_legal_hold_audit_failed` | `shipper_legal_hold_update` |

Missing owner evidence must be rejected with `shipper_legal_hold_owner_required`; missing release approval must be rejected with `shipper_legal_hold_release_approval_required`.

## Inspector

The frontend deserializes `ShipperLegalHoldSummary` and renders the Legal Hold inspector section through `shipper_legal_hold_rows`. The section shows hold state, reason, owner, effective date, release approval, release reason, blocked actions, and audit state. Empty Shipper payloads render "No legal hold" instead of placeholder legal data.

## Route Coverage

Shippers legal hold evidence covers all Shipper API routes: `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Local Gate

Run `scripts/shippers-legal-hold-check.ps1` to verify the Shipper Legal Hold contract, docs, inspector rows, stable errors, audit operations, and route inventory.

Shippers legal hold contract passed.
