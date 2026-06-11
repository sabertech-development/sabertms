# Shippers Owner Labels

## Scope

Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner. Use owner labels for signoff. Keep one accountable owner per production route. Document owner changes.

Shipper owner labels are represented in the frontend by `ShipperOwnerLabelPolicy` and `ShipperOwnerLabel`, checked by `shipper_owner_label_policies`, listed by `shipper_owner_labels`, surfaced by `shipper_owner_label_rows`, validated by `shipper_owner_label_has_single_accountable_owner`, and verified by `shipper_owner_labels_contract_maps_tasks_routes_signoff_and_changes` plus `scripts/shippers-owner-labels-check.ps1`. This document is `docs/shippers-owner-labels.md`.

This owner labels pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_owner_label_supported_groups` | Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, dispatch, customer operations, carrier operations, compliance, or warehouse operations owner. | `shipper_owner_label_missing` | `shipper_owner_label_supported_groups_reviewed` |
| `shipper_owner_label_task_accountability` | Each Shipper task has one accountable owner and optional supporting owners. | `shipper_owner_label_missing` | `shipper_owner_label_task_assigned` |
| `shipper_owner_label_route_accountability` | Keep one accountable owner per production route. | `shipper_owner_label_multiple_accountable_owners` | `shipper_owner_label_route_assigned` |
| `shipper_owner_label_signoff` | Use owner labels for signoff. | `shipper_owner_label_signoff_missing` | `shipper_owner_label_signoff_recorded` |
| `shipper_owner_label_change_history` | Document owner changes with before and after owner, reason, actor, date, and route impact. | `shipper_owner_label_change_history_missing` | `shipper_owner_label_change_documented` |
| `shipper_owner_label_route_impact` | Document route impact for each owner label. | `shipper_owner_label_route_impact_missing` | `shipper_owner_label_route_impact_documented` |

Required fields are `owner_key`, `accountable_owner`, `supporting_owners`, `task_scope`, `route_scope`, `signoff_required`, `change_history`, and `route_impact`.

## Owner Groups

Supported accountable owners are `frontend owner`, `backend owner`, `middleware owner`, `database owner`, `docs owner`, `QA owner`, `DevOps owner`, `dispatch owner`, `customer operations owner`, `carrier operations owner`, `compliance owner`, and `warehouse operations owner`.

Each task and route must have exactly one accountable owner. Supporting owner groups can review, but they cannot replace the accountable owner for production signoff.

## Route Accountability

Frontend owner covers `/shippers`. Backend owner covers core Shipper reads, writes, imports, and stable errors. Middleware owner covers auth, company scope, permissions, CSRF, and idempotency. Database owner covers migrations, indexes, backfills, tenant isolation, and rollback. Docs owner covers `shippers.md`, `apiroutes.md`, feature docs, and route inventory. QA owner covers manual QA, negative tests, smoke checks, and contract checks. DevOps owner covers monitoring, rollback validation, and deployment readiness. Dispatch owner covers pickup rules, appointments, check-ins, open loads, and tasks. Customer operations owner covers linked customers, customer overrides, contacts, and communications. Carrier operations owner covers carrier restrictions, facility access, and open load carrier handoff. Compliance owner covers restricted instructions, documents, privacy, retention, and export redaction. Warehouse operations owner covers pickup locations, geofences, facility safety, facility security, commodities, and packaging.

## Signoff

Use owner labels for signoff. Production signoff is blocked when an owner label is missing, has multiple accountable owners, has no route impact, lacks owner-change history after reassignment, or names an unsupported owner group.

## Change History

Document owner changes whenever a task, route, or production signoff responsibility moves between owner groups. Change history must include before owner, after owner, reason, actor, date, affected tasks, affected routes, and whether signoff evidence must be refreshed.

## Route Inventory

Browser route coverage includes `/shippers`.

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-owner-labels-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.

Local gate output is `Shippers owner labels contract passed.`
