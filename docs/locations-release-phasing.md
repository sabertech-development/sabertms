# Location Release Phasing

Contract document: `docs/locations-release-phasing.md`.

Location Release Phasing defines v1 required scope, v1 blockers, later hardening, deferred scope, production-required features, task-number links, pre-batch release review, and route coverage. This pass exists to Define v1 required scope, v1 blockers, later hardening, and deferred scope, Identify which location features must ship before production, Link release phases to task numbers, and Review release phase before implementation batches without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Controls

| Control | Route family | Phasing contract | Workflow linkage | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `location_release_phase_v1_scope` | Location release planning, route inventory, QA, operations signoff, and production readiness workflows | Define v1 required scope, v1 blockers, later hardening, and deferred scope. | V1 scope separates required production behavior from blockers, hardening, and deferred work before release execution. | `location_release_phase_v1_scope_required` | `location_release_phase_v1_scope_viewed` |
| `location_release_phase_production_required_features` | Production readiness, QA signoff, route documentation, import/export, inspector, and task workflows | Identify which location features must ship before production. | Production-required features make release scope auditable across API, browser, docs, operations, and QA. | `location_release_phase_production_features_required` | `location_release_phase_production_features_viewed` |
| `location_release_phase_task_links` | `locations.md`, task planning, release review, QA checklists, and route inventory workflows | Link release phases to task numbers. | Task-number links keep release phases traceable to implementation batches and completion evidence. | `location_release_phase_task_link_required` | `location_release_phase_task_links_viewed` |
| `location_release_phase_batch_review` | Implementation batches, production readiness, QA review, release review, and audit workflows | Review release phase before implementation batches. | Pre-batch review prevents implementation work from starting against stale or unapproved release scope. | `location_release_phase_batch_review_required` | `location_release_phase_batch_reviewed` |
| `location_release_phase_route_coverage` | All Location API routes, browser routes, route documentation, release review, and local contract checks | Document release phase route coverage for every Location API route and browser route. | Route coverage ties release phasing to the Location API inventory, browser entry points, and inspector behavior. | `location_release_phase_route_coverage_required` | `location_release_phase_route_coverage_documented` |

## Backend Identifiers

The backend contract uses `LocationReleasePhasingPolicy`, `LocationReleasePhase`, `location_release_phasing_policies`, `location_release_phase_has_v1_scope`, `location_release_phase_ready_for_production`, `location_release_phase_task_numbers_linked`, `location_release_phase_reviewed_before_batches`, `location_release_phase_rows`, and `location_release_phasing_contract_gates_scope_tasks_batches_and_routes`. Phase fields are `phase_key`, `v1_required_scope`, `v1_blockers`, `later_hardening`, `deferred_scope`, `production_required_features`, `linked_task_numbers`, `reviewed_before_implementation_batches`, and `audit_state`.

## Route Coverage

Location release phasing evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location release phasing evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-release-phasing-check.ps1` to verify v1 required scope, v1 blockers, later hardening, deferred scope, production-required features, task-number links, pre-batch review, stable errors, audit operations, and route inventory.

Locations release phasing contract passed.
