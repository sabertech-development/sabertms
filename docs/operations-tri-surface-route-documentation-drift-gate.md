# Operations Tri-Surface Route Documentation Drift Gate

This gate freezes the route documentation drift policy for Command Center (`/operations`), Search (`/search`), and Dashboard (`/dashboard`). It compares implemented backend routes, frontend route calls, export and download routes, mutation routes, and smoke-covered mocked routes against `apiroutes.md`.

No backend route was added. No build, push, deploy, or IBM action is part of this gate. This is local contract evidence for `operations_tri_surface_route_documentation_drift_gate`.

## Release Blockers

- undocumented implemented route
- stale documented route
- frontend call missing smoke coverage
- method mismatch
- permission mismatch
- idempotency mismatch
- CSRF mismatch
- redaction mismatch
- audit mismatch

## Required Route Classes

- tab-load-refresh
- export
- saved-views
- alerts
- preferences
- layouts
- bulk-action
- inspector-hydration

## Drift Rows

| Surface | Browser route | Route class | Route family | Required contracts |
| --- | --- | --- | --- | --- |
| command-center | /operations | tab-load-refresh | GET /api/operations/command-center | permission, redaction, stable errors |
| command-center | /operations | export | POST /api/operations/exports | permission, idempotency, redaction, audit |
| command-center | /operations | inspector-hydration | GET /api/operations/command-center/:item_id/permitted-actions | permission, redaction, stable errors |
| search | /search | tab-load-refresh | GET /api/search | permission, redaction, stable errors |
| search | /search | inspector-hydration | POST /api/search/open | permission, redaction, audit |
| search | /search | export | GET /api/search/export | permission, redaction, audit |
| search | /search | saved-views | GET /api/search/views | permission, stable errors |
| search | /search | alerts | GET /api/search/alerts | permission, stable errors |
| dashboard | /dashboard | tab-load-refresh | GET /api/dashboard | permission, redaction, stable errors |
| dashboard | /dashboard | refresh | POST /api/dashboard/refresh | permission, csrf, CSRF mismatch, idempotency, audit |
| dashboard | /dashboard | layouts | GET /api/dashboard/layouts | permission, stable errors |
| dashboard | /dashboard | alerts | GET /api/dashboard/alert-rules | permission, redaction, stable errors |
| dashboard | /dashboard | inspector-hydration | GET /api/dashboard/records/:record_kind/:record_id | permission, redaction, stable errors |
| dashboard | /dashboard | bulk-action | POST /api/dashboard/bulk/review | permission, csrf, idempotency, audit |

## Smoke Coverage Inputs

The deployed smoke suites must continue to cover these mocked route families:

- `e2e/operations_post_deploy_smoke.spec.ts`: `GET /api/operations/command-center`, `POST /api/operations/exports`, and selected-row Command Center hydration including `GET /api/operations/command-center/:item_id/permitted-actions`.
- `e2e/search_post_deploy_smoke.spec.ts`: `GET /api/search`, `POST /api/search/open`, `GET /api/search/export`, `GET /api/search/views`, and `GET /api/search/alerts`.
- `e2e/dashboard_post_deploy_smoke.spec.ts`: `GET /api/dashboard`, `POST /api/dashboard/refresh`, `GET /api/dashboard/layouts`, `GET /api/dashboard/alert-rules`, `GET /api/dashboard/records/:record_kind/:record_id`, and `POST /api/dashboard/bulk/review`.

## Gate Behavior

The local frontend contract test `operations_tri_surface_route_documentation_drift_gate_covers_sources_smoke_and_docs` validates this file, source markers in `frontend/src/pages/operations.rs`, `frontend/src/pages/search.rs`, `frontend/src/pages/dashboard.rs`, backend route markers in `backend/src/api/operations.rs`, `backend/src/api/search.rs`, and `backend/src/api/dashboard.rs`, smoke coverage in the deployed smoke specs, and `apiroutes.md` without serving the app locally.

Any future route addition or change in the three surfaces must update the implemented backend route, frontend call site, smoke route list, route documentation entry, and this drift-gate evidence in the same task. Missing or mismatched evidence blocks release until the route family, method, path, permission, idempotency, csrf/CSRF, redaction, stable errors, and audit requirements agree.
