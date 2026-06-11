# Shipper Final Definition Of Production Ready

## Scope

`docs/shippers-final-production-ready.md` defines the complete production-ready checklist for the Shippers tab. Define the complete production-ready checklist for the Shippers tab. Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data. Block production release until every required item is complete. Store final signoff evidence.

The final production ready contract is represented in the frontend by `ShipperFinalProductionReadyPolicy` and `ShipperFinalProductionReadyChecklistItem`, checked by `shipper_final_production_ready_policies`, returned by `shipper_final_production_ready_items`, validated by `shipper_final_production_ready_item_has_required_controls` and `shipper_final_production_ready_item_blocks_release`, surfaced by `shipper_final_production_ready_rows`, and verified by `scripts/shippers-final-production-ready-check.ps1`.

Each `ShipperFinalProductionReadyChecklistItem` records `ready_key`, `checklist_area`, `required_evidence`, `release_blocker`, `signoff_evidence`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_final_production_ready_checklist` | Define the complete production-ready checklist for the Shippers tab. | `shipper_final_production_ready_checklist_missing` | `shipper_final_production_ready_checklist_reviewed` |
| `shipper_final_production_ready_required_scope` | Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data. | `shipper_final_production_ready_required_scope_missing` | `shipper_final_production_ready_required_scope_reviewed` |
| `shipper_final_production_ready_release_blocker` | Block production release until every required item is complete. | `shipper_final_production_ready_release_blocker_missing` | `shipper_final_production_ready_release_blockers_recorded` |
| `shipper_final_production_ready_signoff_evidence` | Store final signoff evidence. | `shipper_final_production_ready_signoff_evidence_missing` | `shipper_final_production_ready_signoff_evidence_recorded` |
| `shipper_final_production_ready_no_demo_data` | Confirm no demo data is visible in production. | `shipper_final_production_ready_demo_data_present` | `shipper_final_production_ready_no_demo_data_reviewed` |
| `shipper_final_production_ready_route_impact` | Document route impact for every final production-ready checklist item. | `shipper_final_production_ready_route_impact_missing` | `shipper_final_production_ready_route_impact_documented` |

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
| `pickup rule behavior` | pickup rule behavior, appointment rules, access rules, commodity rules, document requirements, and load defaults are complete | Block production release until complete |
| `EDI/API mapping` | EDI/API mapping, import validation, unknown mapping review, duplicate review, and data quality routing are complete | Block production release until complete |
| `privacy review` | privacy review, restricted instructions, credential references, export redaction, audit safety, and field-level redaction are complete | Block production release until complete |
| `QA` | QA, manual QA, role acceptance, fixture strategy, browser checks, and support notes are complete | Block production release until complete |
| `signoff` | signoff, owner approvals, production approval, exception decisions, and final signoff evidence are complete | Block production release until complete |
| `no demo data` | no demo data, no placeholder data, no test-only shippers, no fixture leakage, and clean import/export evidence are complete | Block production release until complete |

Every checklist row must remain in the complete production-ready checklist until the required evidence is attached. Store final signoff evidence with approver, signed_at, evidence link, and approval outcome.

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-final-production-ready-check.ps1` to verify source contract, final production-ready documentation, route inventory, checklist evidence, release blockers, final signoff evidence, and no demo data evidence remain aligned. A successful local gate prints `Shippers final production ready contract passed.`
