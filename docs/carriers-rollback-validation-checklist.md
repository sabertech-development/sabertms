# Carrier Rollback Validation Checklist

## Scope

Carrier rollback validation checklist verifies that a previous application revision can still read carrier workflows after rollback, that carrier migrations have rollback or forward-fix notes, and that post-rollback route evidence is stored before production signoff.

The checklist is represented in the frontend by `CarrierRollbackValidationPolicy` and `CarrierRollbackValidationCheck`, checked by `carrier_rollback_validation_policies`, surfaced by `carrier_rollback_validation_rows`, and verified by `scripts/carriers-rollback-validation-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_rollback_previous_revision_reads` | Verify previous application revision can read carrier routes after rollback. | `carrier_rollback_previous_revision_unverified` | `carrier_rollback_previous_revision_verified` |
| `carrier_rollback_migration_notes` | Verify migrations have rollback or forward-fix notes. | `carrier_rollback_migration_notes_missing` | `carrier_rollback_migration_notes_reviewed` |
| `carrier_rollback_route_smoke_matrix` | Verify carrier list, detail, contacts, compliance, insurance, documents, lanes, onboarding, and performance routes after rollback. | `carrier_rollback_route_validation_missing` | `carrier_rollback_route_smoke_recorded` |
| `carrier_rollback_evidence_store` | Document rollback validation evidence. | `carrier_rollback_evidence_missing` | `carrier_rollback_evidence_stored` |
| `carrier_rollback_route_impact` | Document route impact for every carrier rollback validation check. | `carrier_rollback_route_impact_missing` | `carrier_rollback_route_impact_documented` |

## Required Checks

1. `previous revision read compatibility`
   - Verify previous application revision can read carrier routes after rollback.
   - Evidence includes last known good revision, current revision, route contract version, read-only smoke result, and company scope.
   - Blocks release when previous revision carrier read compatibility is missing or failed.

2. `migration rollback or forward-fix notes`
   - Verify migrations have rollback or forward-fix notes.
   - Evidence includes migration manifest, rollback classification, forward-fix notes, restore point, schema compatibility, and tenant isolation.
   - Blocks release when migration rollback or forward-fix notes are missing.

3. `carrier list and detail rollback smoke`
   - Verify carrier list and detail routes after rollback.
   - Evidence includes list status, detail status, selected carrier id, stable errors, and no demo data.
   - Blocks release when carrier list or detail rollback smoke is missing or failed.

4. `contacts, compliance, insurance, documents, lanes, onboarding, and performance rollback smoke`
   - Verify carrier contacts, compliance, insurance, documents, lanes, onboarding, and performance routes after rollback.
   - Evidence includes route status, section counts, stable errors, redaction state, reviewed_at, and decision.
   - Blocks release when any required section route lacks post-rollback validation.

5. `mutation route rollback safety`
   - Verify mutation routes are compatible, safely denied, or disabled after rollback.
   - Evidence includes CSRF, idempotency, audit compatibility, permission denial, and safe disabled mutation behavior.
   - Blocks release when carrier mutation routes can write unsafely after rollback.

6. `import and export rollback smoke`
   - Verify import validation and export routes after rollback.
   - Evidence includes import validation result, export result, row cap, redaction state, and audit state.
   - Blocks release when import or export rollback smoke is missing or unsafe.

## Evidence Store

Document rollback validation evidence in the release evidence packet. Evidence must include current revision, previous revision, image digest, migration ids, rollback classification, forward-fix notes, restore point when required, route statuses, stable errors, owner, reviewed_at, unresolved gaps, and approve or block decision. Evidence must not include credentials, tokens, raw tax values, banking values, restricted notes, raw provider payloads, or cross-company data.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-rollback-validation-check.ps1` to verify the source contract, documentation contract, rollback checks, previous revision compatibility, migration notes, route smoke matrix, evidence storage, and route inventory remain aligned.
