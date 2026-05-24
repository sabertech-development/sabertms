# Dashboard Contract Tests

## Scope

Dashboard contract tests protect the `dashboard.v1` envelope shared by Axum backend routes and the Leptos dashboard. They test frontend expectations against backend dashboard response contracts and fail when route docs or typed contracts drift.

Covered routes:

- `GET /api/dashboard`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/health`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/refresh`

## Backend Coverage

Backend tests in `backend/src/api/dashboard_types.rs` verify the versioned `dashboard.v1` response envelope, top-level fields, nested load readiness arrays, warning fields, bulk response fields, and route documentation alignment in `apiroutes.md`.

The typed backend contract remains the source of truth for serialized field names. The route ledger must name each active dashboard data route and the fields consumed by the frontend.

## Frontend Coverage

Frontend tests in `frontend/src/pages/dashboard.rs` deserialize backend-shaped `dashboard.v1` payloads through `DashboardDataResponse` and related contract structs. These tests verify frontend expectations for summary, loads, exceptions, tasks, health, activity, preferences, warnings, bulk state, and pagination cursor fields.

The frontend compatibility test covers backwards-compatible optional fields by accepting older payloads that omit newer optional fields such as customer ids, carrier ids, loadboard sync fields, readiness arrays, message indicators, warnings, and next cursor.

## Drift Rules

Typed contracts drift when a backend response field is renamed, removed, or made required without matching frontend and route documentation changes.

Route docs drift when `apiroutes.md` omits an active dashboard route, describes a removed field as active, or fails to record a new response field used by the frontend.

Any drift in backend types, frontend expectations, or `apiroutes.md` is a release blocker until the code and route documentation agree.
