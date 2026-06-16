# Location Owner Labels

Contract document: `docs/locations-owner-labels.md`.

Location Owner Labels define task and route ownership labels, signoff usage, one accountable owner per production route, owner-change documentation, and route coverage. This pass exists to Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, customer operations, carrier operations, compliance, or yard owner, Use owner labels for signoff, Keep one accountable owner per production route, and Document owner changes without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Controls

| Control | Route family | Owner contract | Workflow linkage | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `location_owner_label_task_route_catalog` | `locations.md`, all Location API routes, browser routes, route documentation, and task planning workflows | Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, customer operations, carrier operations, compliance, or yard owner. | Owner labels make task and route accountability visible before production implementation or signoff. | `location_owner_label_required` | `location_owner_label_viewed` |
| `location_owner_label_signoff` | Release review, QA review, owner signoff, task completion, and production readiness workflows | Use owner labels for signoff. | Owner signoff maps every production route and task to a responsible discipline. | `location_owner_label_signoff_required` | `location_owner_label_signoff_viewed` |
| `location_owner_label_accountable_owner` | All production Location API routes, browser routes, route documentation, and release signoff workflows | Keep one accountable owner per production route. | Single-owner accountability prevents route ownership ambiguity during release and incident response. | `location_owner_label_accountable_owner_required` | `location_owner_label_accountable_owner_viewed` |
| `location_owner_label_change_history` | Owner changes, route inventory updates, task updates, release review, and audit workflows | Document owner changes. | Owner change history preserves accountability when route or task ownership moves between disciplines. | `location_owner_label_change_history_required` | `location_owner_label_change_documented` |
| `location_owner_label_route_coverage` | All Location API routes, browser routes, route documentation, local contract checks, and production readiness workflows | Document owner label route coverage for every Location API route and browser route. | Route coverage keeps owner labels tied to the full production route inventory. | `location_owner_label_route_coverage_required` | `location_owner_label_route_coverage_documented` |

## Backend Identifiers

The backend contract uses `LocationOwnerLabelPolicy`, `LocationOwnerLabelAssignment`, `location_owner_label_policies`, `location_owner_label_supported`, `location_owner_label_has_signoff`, `location_owner_label_one_accountable_owner`, `location_owner_label_changes_documented`, `location_owner_label_rows`, and `location_owner_labels_contract_gates_signoff_accountability_and_routes`. Owner labels are `frontend`, `backend`, `middleware`, `database`, `docs`, `QA`, `DevOps`, `operations`, `customer operations`, `carrier operations`, `compliance`, and `yard`.

## Route Coverage

Location owner labels evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location owner labels evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-owner-labels-check.ps1` to verify task labels, route labels, supported owner labels, signoff, one accountable owner per production route, owner-change documentation, stable errors, audit operations, and route inventory.

Locations owner labels contract passed.
