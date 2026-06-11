# Shippers Task Consolidation

This document records the completed Shipper task consolidation review. It preserves the final task acceptance criteria before removing the completed task from `shippers.md` and renumbering the remaining task list. Source documentation is `docs/shippers-task-consolidation.md`, and the local gate is `scripts/shippers-task-consolidation-check.ps1`.

## Controls

- `shipper_task_consolidation_overlap_review`: Review all Shipper tasks for duplicate or overlapping scope.
- `shipper_task_consolidation_merge_plan`: Merge repeated requirements without losing acceptance criteria.
- `shipper_task_consolidation_acceptance_preservation`: Preserve acceptance criteria while consolidating repeated task scope.
- `shipper_task_consolidation_requirement_preservation`: Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements.
- `shipper_task_consolidation_renumbering`: Renumber the task list after consolidation.
- `shipper_task_consolidation_route_impact`: List every Shipper API route affected by task consolidation.

Stable errors are `shipper_task_consolidation_overlap_review_missing`, `shipper_task_consolidation_merge_plan_missing`, `shipper_task_consolidation_acceptance_lost`, `shipper_task_consolidation_requirement_lost`, `shipper_task_consolidation_renumbering_missing`, and `shipper_task_consolidation_route_impact_missing`.

Audit operations are `shipper_task_consolidation_overlap_reviewed`, `shipper_task_consolidation_merge_plan_recorded`, `shipper_task_consolidation_acceptance_preserved`, `shipper_task_consolidation_requirements_preserved`, `shipper_task_consolidation_tasks_renumbered`, and `shipper_task_consolidation_route_impact_documented`.

The implementation mirror is `ShipperTaskConsolidationPolicy`, `ShipperTaskConsolidationRecord`, `shipper_task_consolidation_policies`, `shipper_task_consolidation_records`, `shipper_task_consolidation_rows`, `shipper_task_consolidation_record_has_required_controls`, and `shipper_task_consolidation_record_preserves_acceptance_criteria`. Record fields are `consolidation_key`, `reviewed_scope`, `overlap_decision`, `preserved_acceptance_criteria`, `preserved_requirements`, `renumbering_result`, `audit_evidence`, and `route_impact`.

## Consolidation Matrix

| Consolidation key | Reviewed scope | Preserved requirements | Route impact |
| --- | --- | --- | --- |
| `route_permission_audit_testing` | Review all Shipper tasks for duplicate or overlapping scope covering route, permission, audit, testing | route, permission, audit, testing | `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks` |
| `pickup_access_edi_data_quality` | Review all Shipper tasks for duplicate or overlapping scope covering pickup rule, access rule, EDI/API mapping, data quality | pickup rule, access rule, EDI/API mapping, data quality | `POST /api/shippers/import/validate`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review` |
| `production_readiness` | Review all Shipper tasks for duplicate or overlapping scope covering production-readiness requirements | production-readiness requirements | `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/data-quality` |

Acceptance criteria preserved by this consolidation are:

- Review all Shipper tasks for duplicate or overlapping scope.
- Merge repeated requirements without losing acceptance criteria.
- Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements.
- Renumber the task list after consolidation.

## API Route Inventory

This consolidation preserves all Shipper API routes: `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `scripts/shippers-task-consolidation-check.ps1`. Successful output is `Shippers task consolidation contract passed.`

This task consolidation pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.
