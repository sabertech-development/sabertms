# Location Production Signoff Checklist

Contract document: `docs/locations-production-signoff-checklist.md`.

Location Production Signoff Checklist defines required owner signoffs, readiness evidence, stored signoff evidence, release blocking, and route coverage. This pass exists to Require engineering, operations, customer operations, carrier operations, compliance, yard, QA, and DevOps signoff where applicable, Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, and rollback readiness, Store signoff evidence, and Block release when signoff is incomplete without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Controls

| Control | Route family | Signoff contract | Workflow linkage | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `location_production_signoff_required_owners` | Production readiness, owner review, QA, DevOps, operations, compliance, yard, customer operations, carrier operations, and release workflows | Require engineering, operations, customer operations, carrier operations, compliance, yard, QA, and DevOps signoff where applicable. | Required owners keep Location production readiness accountable across engineering and operating teams. | `location_production_signoff_owner_required` | `location_production_signoff_owners_viewed` |
| `location_production_signoff_readiness_evidence` | Tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, rollback readiness, and release workflows | Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, geocode behavior, and rollback readiness. | Readiness evidence ties production signoff to the concrete checks needed for safe Location release. | `location_production_signoff_readiness_evidence_required` | `location_production_signoff_readiness_viewed` |
| `location_production_signoff_evidence_storage` | Signoff evidence, release audit, production readiness, route documentation, and task completion workflows | Store signoff evidence. | Stored evidence makes signoff decisions auditable after release and during incident review. | `location_production_signoff_evidence_required` | `location_production_signoff_evidence_stored` |
| `location_production_signoff_release_block` | Release blockers, production readiness, deployment review, QA review, and route inventory workflows | Block release when signoff is incomplete. | Release blocking prevents incomplete signoff from reaching production. | `location_production_signoff_release_block_required` | `location_production_signoff_release_block_viewed` |
| `location_production_signoff_route_coverage` | All Location API routes, browser routes, route documentation, local contract checks, and production readiness workflows | Document production signoff route coverage for every Location API route and browser route. | Route coverage ties signoff to every production Location surface. | `location_production_signoff_route_coverage_required` | `location_production_signoff_route_coverage_documented` |

## Backend Identifiers

The backend contract uses `LocationProductionSignoffPolicy`, `LocationProductionSignoffChecklist`, `location_production_signoff_policies`, `location_production_signoff_required_owner`, `location_production_signoff_required_evidence`, `location_production_signoff_owners_complete`, `location_production_signoff_readiness_complete`, `location_production_signoff_evidence_stored`, `location_production_signoff_release_blocked`, `location_production_signoff_rows`, and `location_production_signoff_checklist_contract_blocks_incomplete_and_routes`.

Required owner signoffs are `engineering`, `operations`, `customer operations`, `carrier operations`, `compliance`, `yard`, `QA`, and `DevOps`.

Required readiness evidence includes `tests`, `route docs`, `migrations`, `smoke checks`, `monitoring`, `audit`, `permissions`, `geocode behavior`, and `rollback readiness`.

## Route Coverage

Location production signoff checklist evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location production signoff checklist evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-production-signoff-checklist-check.ps1` to verify required owners, readiness evidence, stored signoff evidence, release blocking, stable errors, audit operations, and route inventory.

Locations production signoff checklist contract passed.
