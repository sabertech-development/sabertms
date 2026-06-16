# Location Risk Labels

Contract document: `docs/locations-risk-labels.md`.

Location Risk Labels define task risk labels, high-risk verification, release blocker usage, risk acceptance documentation, and route coverage. This pass exists to Label tasks with security, migration, performance, external dependency, production deploy, compliance, geocode, geofence, yard, and data quality risk, Require extra verification for high-risk labels, Use labels in release blockers, and Document risk acceptance without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Controls

| Control | Route family | Risk contract | Workflow linkage | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| `location_risk_label_task_catalog` | `locations.md`, all Location API routes, browser routes, release blockers, and risk review workflows | Label tasks with security, migration, performance, external dependency, production deploy, compliance, geocode, geofence, yard, and data quality risk. | Risk labels make implementation sequencing, release review, and verification depth visible before production work proceeds. | `location_risk_label_required` | `location_risk_label_viewed` |
| `location_risk_label_high_risk_verification` | High-risk task review, QA, security, migration, compliance, geofence, geocode, yard, and route inventory workflows | Require extra verification for high-risk labels. | Extra verification connects high-risk labels to required test, audit, rollback, monitoring, or owner evidence. | `location_risk_label_high_risk_verification_required` | `location_risk_label_high_risk_verified` |
| `location_risk_label_release_blockers` | Release phasing, production readiness, route documentation, blocker review, and task planning workflows | Use labels in release blockers. | Release blockers use risk labels to prevent high-risk or unaccepted work from shipping silently. | `location_risk_label_release_blocker_required` | `location_risk_label_release_blocker_viewed` |
| `location_risk_label_acceptance` | Risk acceptance, compliance review, production readiness, release signoff, and audit workflows | Document risk acceptance. | Risk acceptance records who accepted residual location risk and why it is allowed into a release. | `location_risk_label_acceptance_required` | `location_risk_label_acceptance_documented` |
| `location_risk_label_route_coverage` | All Location API routes, browser routes, route documentation, local contract checks, and production readiness workflows | Document risk label route coverage for every Location API route and browser route. | Route coverage ties risk labels to every production Location surface that can carry release risk. | `location_risk_label_route_coverage_required` | `location_risk_label_route_coverage_documented` |

## Backend Identifiers

The backend contract uses `LocationRiskLabelPolicy`, `LocationRiskLabelAssignment`, `location_risk_label_policies`, `location_risk_label_supported`, `location_risk_label_all_supported`, `location_risk_label_high_risk`, `location_risk_label_high_verification_complete`, `location_risk_label_release_blocker_required`, `location_risk_label_acceptance_documented`, `location_risk_label_rows`, and `location_risk_labels_contract_gates_high_risk_acceptance_and_routes`.

Supported risk labels are `security`, `migration`, `performance`, `external dependency`, `production deploy`, `compliance`, `geocode`, `geofence`, `yard`, and `data quality`.

## Route Coverage

Location risk labels evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location risk labels evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-risk-labels-check.ps1` to verify supported risk labels, high-risk verification, release blockers, risk acceptance, stable errors, audit operations, and route inventory.

Locations risk labels contract passed.
