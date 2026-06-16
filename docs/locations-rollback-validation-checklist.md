# Location Rollback Validation Checklist

## Scope

Location rollback validation checklist verifies that a previous application revision can still read Location workflows after rollback, that Location migrations have rollback or forward-fix notes, and that post-rollback route evidence is stored before production signoff.

The checklist is represented in the backend by `LocationRollbackValidationPolicy` and `LocationRollbackValidationCheck`, checked by `location_rollback_validation_policies`, returned by `location_rollback_validation_checks`, validated by `location_rollback_validation_check_blocks_release`, surfaced by `location_rollback_validation_rows`, and verified by `scripts/locations-rollback-validation-check.ps1`.

This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_rollback_previous_revision_reads` | Verify previous application revision can read location routes after rollback. | `location_rollback_previous_revision_unverified` | `location_rollback_previous_revision_verified` |
| `location_rollback_migration_notes` | Verify migrations have rollback or forward-fix notes. | `location_rollback_migration_notes_missing` | `location_rollback_migration_notes_reviewed` |
| `location_rollback_route_smoke_matrix` | Verify location list, detail, contacts, hours, appointment, access, geofence, and load history routes after rollback. | `location_rollback_route_validation_missing` | `location_rollback_route_smoke_recorded` |
| `location_rollback_evidence_store` | Document rollback validation evidence. | `location_rollback_evidence_missing` | `location_rollback_evidence_stored` |
| `location_rollback_route_impact` | Document route impact for every Location rollback validation check. | `location_rollback_route_impact_missing` | `location_rollback_route_impact_documented` |

## Required Checks

1. `previous revision read compatibility`
   - Verify previous application revision can read location routes after rollback.
   - Evidence includes last known good revision, current revision, route contract version, read-only smoke result, and company scope.
   - Blocks release when previous revision Location read compatibility is missing or failed.

2. `migration rollback or forward-fix notes`
   - Verify migrations have rollback or forward-fix notes.
   - Evidence includes migration manifest, rollback classification, forward-fix notes, restore point, schema compatibility, and tenant isolation.
   - Blocks release when migration rollback or forward-fix notes are missing.

3. `location list and detail rollback smoke`
   - Verify location list and detail routes after rollback.
   - Evidence includes list status, detail status, selected location id, stable errors, and no demo data.
   - Blocks release when Location list or detail rollback smoke is missing or failed.

4. `contacts, hours, appointment, access, geofence, and load history rollback smoke`
   - Verify location contacts, hours, appointment, access, geofence, and load history routes after rollback.
   - Evidence includes route status, section counts, stable errors, redaction state, reviewed_at, and decision.
   - Blocks release when any required section route lacks post-rollback validation.

5. `mutation route rollback safety`
   - Verify mutation routes are compatible, safely denied, or disabled after rollback.
   - Evidence includes CSRF, idempotency, audit compatibility, permission denial, and safe disabled mutation behavior.
   - Blocks release when Location mutation routes can write unsafely after rollback.

6. `import and export rollback smoke`
   - Verify import validation and export routes after rollback.
   - Evidence includes import validation result, export result, row cap, redaction state, and audit state.
   - Blocks release when import or export rollback smoke is missing or unsafe.

## Evidence Store

Document rollback validation evidence in the release evidence packet. Evidence must include current revision, previous revision, image digest, migration ids, rollback classification, forward-fix notes, restore point when required, route statuses, stable errors, owner, reviewed_at, unresolved gaps, and approve or block decision. Evidence must not include credentials, tokens, precise coordinates without permission, restricted instructions, raw provider payloads, raw SQL, or cross-company data.

## Route Inventory

Browser route coverage includes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory for rollback validation coverage: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-rollback-validation-check.ps1` to verify the source contract, rollback validation documentation, route inventory, migration notes, workflow checks, evidence packets, and release blockers remain aligned. A successful local gate prints `Locations rollback validation contract passed.`
