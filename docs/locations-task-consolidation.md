# Locations Task Consolidation

This document records the completed Location task consolidation review. It preserves the final task acceptance criteria before removing the completed task from `locations.md` and renumbering the remaining task list. Source documentation is `docs/locations-task-consolidation.md`, and the local gate is `scripts/locations-task-consolidation-check.ps1`.

## Controls

- `location_task_consolidation_overlap_review`: Review all Location tasks for duplicate or overlapping scope.
- `location_task_consolidation_merge_plan`: Merge repeated requirements without losing acceptance criteria.
- `location_task_consolidation_acceptance_preservation`: Preserve acceptance criteria while consolidating repeated task scope.
- `location_task_consolidation_requirement_preservation`: Preserve route, permission, audit, testing, geocode, geofence, data quality, and production-readiness requirements.
- `location_task_consolidation_renumbering`: Renumber the task list after consolidation.
- `location_task_consolidation_route_impact`: List every Location API route affected by task consolidation.

Stable errors are `location_task_consolidation_overlap_review_missing`, `location_task_consolidation_merge_plan_missing`, `location_task_consolidation_acceptance_lost`, `location_task_consolidation_requirement_lost`, `location_task_consolidation_renumbering_missing`, and `location_task_consolidation_route_impact_missing`.

Audit operations are `location_task_consolidation_overlap_reviewed`, `location_task_consolidation_merge_plan_recorded`, `location_task_consolidation_acceptance_preserved`, `location_task_consolidation_requirements_preserved`, `location_task_consolidation_tasks_renumbered`, and `location_task_consolidation_route_impact_documented`.

The implementation mirror is `LocationTaskConsolidationPolicy`, `LocationTaskConsolidationRecord`, `location_task_consolidation_policies`, `location_task_consolidation_records`, `location_task_consolidation_rows`, `location_task_consolidation_record_has_required_controls`, and `location_task_consolidation_record_preserves_acceptance_criteria`. Record fields are `consolidation_key`, `reviewed_scope`, `overlap_decision`, `preserved_acceptance_criteria`, `preserved_requirements`, `renumbering_result`, `audit_evidence`, and `route_impact`.

## Consolidation Matrix

| Consolidation key | Reviewed scope | Preserved requirements | Route impact |
| --- | --- | --- | --- |
| `route_permission_audit_testing` | Review all Location tasks for duplicate or overlapping scope covering route, permission, audit, testing | route, permission, audit, testing | `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks` |
| `geocode_geofence_data_quality` | Review all Location tasks for duplicate or overlapping scope covering geocode, geofence, data quality | geocode, geofence, data quality | `POST /api/locations/import/validate`, `GET /api/locations/:id/data-quality`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review` |
| `production_readiness` | Review all Location tasks for duplicate or overlapping scope covering production-readiness requirements | production-readiness requirements | `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/data-quality` |

Acceptance criteria preserved by this consolidation are:

- Review all Location tasks for duplicate or overlapping scope.
- Merge repeated requirements without losing acceptance criteria.
- Preserve route, permission, audit, testing, geocode, geofence, data quality, and production-readiness requirements.
- Renumber the task list after consolidation.

## API Route Inventory

This consolidation preserves all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `scripts/locations-task-consolidation-check.ps1`. Successful output is `Locations task consolidation contract passed.`

This task consolidation pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.
