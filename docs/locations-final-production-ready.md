# Location Final Definition Of Production Ready

## Scope

`docs/locations-final-production-ready.md` defines the complete production-ready checklist for the Locations tab. Define the complete production-ready checklist for the Locations tab. Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, geocode behavior, privacy review, QA, signoff, and no demo data. Block production release until every required item is complete. Store final signoff evidence.

The final production ready contract is represented in the backend by `LocationFinalProductionReadyPolicy` and `LocationFinalProductionReadyChecklistItem`, checked by `location_final_production_ready_policies`, returned by `location_final_production_ready_items`, validated by `location_final_production_ready_item_has_required_controls` and `location_final_production_ready_item_blocks_release`, surfaced by `location_final_production_ready_rows`, and verified by `scripts/locations-final-production-ready-check.ps1`.

Each `LocationFinalProductionReadyChecklistItem` records `ready_key`, `checklist_area`, `required_evidence`, `release_blocker`, `signoff_evidence`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_final_production_ready_checklist` | Define the complete production-ready checklist for the Locations tab. | `location_final_production_ready_checklist_missing` | `location_final_production_ready_checklist_reviewed` |
| `location_final_production_ready_required_scope` | Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, geocode behavior, privacy review, QA, signoff, and no demo data. | `location_final_production_ready_required_scope_missing` | `location_final_production_ready_required_scope_reviewed` |
| `location_final_production_ready_release_blocker` | Block production release until every required item is complete. | `location_final_production_ready_release_blocker_missing` | `location_final_production_ready_release_blockers_recorded` |
| `location_final_production_ready_signoff_evidence` | Store final signoff evidence. | `location_final_production_ready_signoff_evidence_missing` | `location_final_production_ready_signoff_evidence_recorded` |
| `location_final_production_ready_no_demo_data` | Confirm no demo data is visible in production. | `location_final_production_ready_demo_data_present` | `location_final_production_ready_no_demo_data_reviewed` |
| `location_final_production_ready_route_impact` | Document route impact for every final production-ready checklist item. | `location_final_production_ready_route_impact_missing` | `location_final_production_ready_route_impact_documented` |

## Checklist

| Checklist area | Required evidence | Release rule |
| --- | --- | --- |
| `implemented routes` | implemented routes, browser routes, API routes, and route docs are complete | Block production release until complete |
| `tests` | tests, route scripts, regression tests, QA evidence, and smoke coverage are complete | Block production release until complete |
| `migrations` | migrations, migration risk classification, rollback or forward-fix notes, and manifest evidence are complete | Block production release until complete |
| `route docs` | route docs, request fields, response fields, permissions, stable errors, dependencies, and audit contracts are complete | Block production release until complete |
| `permissions` | permissions, role matrix, denied actions, restricted fields, and redaction are complete | Block production release until complete |
| `audit` | audit for reads, exports, imports, mutations, approvals, owner routing, privacy review, and signoff is complete | Block production release until complete |
| `monitoring` | monitoring, observability panels, alerts, slow route signals, error signals, and runbook links are complete | Block production release until complete |
| `rollback` | rollback validation, previous revision reads, workflow validation, and rollback evidence are complete | Block production release until complete |
| `geocode behavior` | geocode behavior, address correction, timezone behavior, low-confidence review, provider failure, and geofence consistency are complete | Block production release until complete |
| `privacy review` | privacy review, restricted instructions, credential references, export redaction, audit safety, and field-level redaction are complete | Block production release until complete |
| `QA` | QA, manual QA, role acceptance, fixture strategy, browser checks, and support notes are complete | Block production release until complete |
| `signoff` | signoff, owner approvals, production approval, exception decisions, and final signoff evidence are complete | Block production release until complete |
| `no demo data` | no demo data, no placeholder data, no test-only locations, no fixture leakage, and clean import/export evidence are complete | Block production release until complete |

Every checklist row must remain in the complete production-ready checklist until the required evidence is attached. Store final signoff evidence with approver, signed_at, evidence link, and approval outcome.

## Route Inventory

Browser routes remain `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-final-production-ready-check.ps1` to verify source contract, final production-ready documentation, route inventory, checklist evidence, release blockers, final signoff evidence, and no demo data evidence remain aligned. A successful local gate prints `Locations final production ready contract passed.`
