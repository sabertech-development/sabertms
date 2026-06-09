# Shippers Purge Workflow

Shippers purge workflow defines the governed destructive cleanup path for Shipper records after retention has expired. It requires admin permission and retention eligibility, previews affected records before purge, blocks purge when legal hold or active operational references exist, and audits purge decisions. This document is checked by `scripts/shippers-purge-workflow-check.ps1` and mirrored by frontend `ShipperPurgeWorkflowStep` entries returned from `shipper_purge_workflow_steps`.

Require admin permission and retention eligibility. Preview affected records before purge. Block purge when legal hold or active operational references exist. Audit purge decisions.

Document path: `docs/shippers-purge-workflow.md`.

Workflow field keys: `step_key`, `required_permission`, `required_evidence`, `blocked_when`, `stable_error`, and `audit_operation`.

## Workflow Gates

| Step key | Required permission | Required evidence | Blocked when | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| admin_permission_gate | `shippers.admin` | authenticated company-scoped admin session, purge reason, CSRF token, idempotency key, and correlation id | actor lacks `shippers.admin` or company scope | `shipper_purge_permission_denied` | `shipper_purge_denied` |
| retention_eligibility_check | `shippers.admin` | expired `shipper_data_retention_policies` classification, archived or inactive lifecycle, no retained pickup evidence, and no retained audit dependency | retention period is not satisfied or required retention classification is missing | `shipper_purge_retention_not_eligible` | `shipper_purge_eligibility_checked` |
| affected_records_preview | `shippers.admin` | preview counts for profile, contacts, pickup locations, geofences, check-ins, pickup rules, appointment rules, access rules, restricted instructions, commodity rules, packaging rules, document requirements, documents, load defaults, required references, performance, notes, tasks, reviews, archive records, merge records, and audit | preview is stale, missing, unacknowledged, or no longer matches the shipper purge candidate | `shipper_purge_preview_required` | `shipper_purge_previewed` |
| legal_hold_block | `shippers.admin` | legal hold, regulatory hold, audit hold, customer dispute hold, billing hold, safety hold, detention hold, and document hold check | any legal hold or regulatory retention hold is active | `shipper_purge_legal_hold_active` | `shipper_purge_blocked` |
| active_operational_reference_block | `shippers.admin` | open loads, active tenders, pickup appointments, check-ins, detention disputes, missed pickup reviews, tasks, documents, linked customers, active customer overrides, carrier restrictions, and audit dependencies check | active operational references exist | `shipper_purge_active_reference_exists` | `shipper_purge_blocked` |
| purge_confirmation | `shippers.admin` | `confirm=true`, approved preview id, final reason, retention decision, legal hold clear result, active reference clear result, and redaction plan | confirmation, reason, preview acknowledgement, retention eligibility, or final blocker evidence is missing | `shipper_purge_confirmation_required` | `shipper_purge_confirmed` |
| audit_decision | `shippers.admin` | actor, company, shipper id, affected record counts, before purge state, after purge state, reason, route, operation, idempotency key, and correlation id | purge decision audit cannot be written | `shipper_purge_audit_failed` | `shipper_purge_decision` |

## Production Rules

- Require admin permission and retention eligibility before any purge attempt.
- Retention eligibility must use `shipper_data_retention_policies` and must fail closed when classification is missing.
- Preview affected records before purge and require the operator to acknowledge the current preview.
- Block purge when legal hold or active operational references exist.
- Active operational references include open loads, active tenders, pickup appointments, active check-ins, detention disputes, missed pickup reviews, tasks, document dependencies, linked customers, active customer overrides, carrier restrictions, and unresolved audit dependencies.
- Audit purge decisions for denial, eligibility checks, previews, blockers, confirmations, successful purge decisions, and failed audit writes.
- Purge is destructive and must be executed only by a separately reviewed workflow or scheduled cleanup job after this contract is implemented by backend routes.

## Route Coverage

Shippers purge workflow evidence covers all Shipper API routes: `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Local Gate

Run `scripts/shippers-purge-workflow-check.ps1` before Shipper production signoff. The gate validates this document, `apiroutes.md`, frontend `ShipperPurgeWorkflowStep`, `shipper_purge_workflow_steps`, admin permission, retention eligibility, preview, legal-hold and active-reference blockers, stable errors, audit operations, `shipper_data_retention_policies`, and all Shipper API route coverage.

Shippers purge workflow contract passed.
