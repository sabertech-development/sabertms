# Carrier Purge Workflow

Carrier purge workflow defines the governed destructive cleanup path for carrier records after retention has expired. It requires admin permission and retention eligibility, previews affected records before purge, blocks purge when legal hold or active operational references exist, and audits purge decisions. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Workflow Gates

| Step key | Required permission | Required evidence | Blocked when | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| admin_permission_gate | `carriers.admin` | authenticated company-scoped admin session, purge reason, CSRF token, idempotency key, and correlation id | actor lacks `carriers.admin` or company scope | `carrier_purge_permission_denied` | `carrier_purge_denied` |
| retention_eligibility_check | `carriers.admin` | expired `carrier_data_retention_policies` classification, closed lifecycle, no retained documents, and no retained audit dependency | retention period is not satisfied or required retention classification is missing | `carrier_purge_retention_not_eligible` | `carrier_purge_eligibility_checked` |
| affected_records_preview | `carriers.admin` | preview counts for profile, contacts, documents, compliance, insurance, authority, lanes, rates, onboarding, approval, block, restore, tasks, claims, communications, and audit | preview is stale, missing, unacknowledged, or no longer matches the carrier purge candidate | `carrier_purge_preview_required` | `carrier_purge_previewed` |
| legal_hold_block | `carriers.admin` | legal hold, regulatory hold, audit hold, claim hold, billing hold, insurance hold, and dispute hold check | any legal hold or regulatory retention hold is active | `carrier_purge_legal_hold_active` | `carrier_purge_blocked` |
| active_operational_reference_block | `carriers.admin` | open loads, active tenders, invoices, settlements, tasks, claims, documents, customer restrictions, assignments, and STLoads reconciliation check | active operational references exist | `carrier_purge_active_reference_exists` | `carrier_purge_blocked` |
| purge_confirmation | `carriers.admin` | `confirm=true`, approved preview id, final reason, retention decision, legal hold clear result, and active reference clear result | confirmation, reason, preview acknowledgement, or final eligibility evidence is missing | `carrier_purge_confirmation_required` | `carrier_purge_confirmed` |
| audit_decision | `carriers.admin` | actor, company, carrier id, affected record counts, before purge state, after purge state, reason, route, operation, idempotency key, and correlation id | purge decision audit cannot be written | `carrier_purge_audit_failed` | `carrier_purge_decision` |

## Production Rules

- Require admin permission and retention eligibility before any purge attempt.
- Preview affected records before purge and require the operator to acknowledge the current preview.
- Block purge when legal hold or active operational references exist.
- Active operational references include open loads, active tenders, invoices, settlements, tasks, claims, document dependencies, customer restrictions, assignment history, and unresolved STLoads reconciliation.
- Audit purge decisions for denial, eligibility checks, previews, blockers, confirmations, successful purge decisions, and failed audit writes.
- Purge is destructive and must be executed only by a separately reviewed workflow or scheduled cleanup job after this contract is implemented by backend routes.

## Route Coverage

Carrier purge workflow evidence covers browser routes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

Carrier purge workflow evidence covers API routes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Local Gate

Run `scripts/carriers-purge-workflow-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, frontend `CarrierPurgeWorkflowStep`, `carrier_purge_workflow_steps`, admin permission, retention eligibility, preview, legal-hold and active-reference blockers, stable errors, audit operations, and route coverage.
