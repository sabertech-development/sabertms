# Location Dependency Labels

Contract document: `docs/locations-dependency-labels.md`.

Location Dependency Labels define dependency categories, prerequisite blocking, implementation sequencing, dependency map currency, and route coverage. This pass exists to Record dependencies between migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, and monitoring, Block tasks whose prerequisites are incomplete, Use labels during implementation sequencing, and Keep dependency map current without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Controls

| Control | Route family | Dependency contract | Workflow linkage | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `location_dependency_label_map` | `locations.md`, migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, monitoring, and route inventory workflows | Record dependencies between migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, and monitoring. | Dependency labels make prerequisite relationships visible before implementation sequencing or release review. | `location_dependency_label_map_required` | `location_dependency_label_map_viewed` |
| `location_dependency_label_prerequisite_block` | Task planning, implementation sequencing, release blockers, QA, and route documentation workflows | Block tasks whose prerequisites are incomplete. | Prerequisite blocking prevents dependent Location work from starting while upstream route, data, permission, or monitoring work is incomplete. | `location_dependency_prerequisite_block_required` | `location_dependency_prerequisite_block_viewed` |
| `location_dependency_label_implementation_sequence` | Implementation batches, release phasing, task planning, dependency map, and route inventory workflows | Use labels during implementation sequencing. | Implementation sequence labels keep migrations, APIs, UI, providers, permissions, documents, and monitoring in a safe order. | `location_dependency_sequence_required` | `location_dependency_sequence_viewed` |
| `location_dependency_label_map_currency` | Dependency map updates, owner review, release review, route documentation, and audit workflows | Keep dependency map current. | Current dependency map versions prevent stale prerequisite decisions during production planning. | `location_dependency_map_current_required` | `location_dependency_map_current_viewed` |
| `location_dependency_label_route_coverage` | All Location API routes, browser routes, route documentation, local contract checks, and production readiness workflows | Document dependency label route coverage for every Location API route and browser route. | Route coverage ties dependency labels to every Location surface that can be blocked or sequenced. | `location_dependency_route_coverage_required` | `location_dependency_route_coverage_documented` |

## Backend Identifiers

The backend contract uses `LocationDependencyLabelPolicy`, `LocationDependencyLabelAssignment`, `location_dependency_label_policies`, `location_dependency_label_supported`, `location_dependency_labels_all_supported`, `location_dependency_label_blocks_incomplete`, `location_dependency_label_sequence_valid`, `location_dependency_label_map_current`, `location_dependency_label_rows`, and `location_dependency_labels_contract_blocks_sequences_and_routes`.

Supported dependency labels are `migrations`, `API routes`, `frontend views`, `geocode provider`, `geofence events`, `documents`, `permissions`, and `monitoring`.

## Route Coverage

Location dependency labels evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location dependency labels evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-dependency-labels-check.ps1` to verify dependency categories, prerequisite blocking, implementation sequencing, dependency map currency, stable errors, audit operations, and route inventory.

Locations dependency labels contract passed.
