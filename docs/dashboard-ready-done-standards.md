# Dashboard Ready And Done Standards

## Scope

These standards apply to all production `/dashboard` tasks, dashboard.v1 API work, dashboard migrations, route documentation, and dashboard UI changes. A task may start only when it is ready to start, and it may be removed from `dashboard.md` only when it meets the definition of done.

## Ready To Start

A dashboard task is ready to start when all of the following are true:

- The operator outcome is clear and tied to one dashboard section, shared dashboard route, or dashboard governance document.
- The affected frontend route, backend route, middleware behavior, migration, and documentation surfaces are identified before editing production code.
- The expected empty, loading, loaded, error, permission-denied, and stale states are known when the task touches UI or dashboard data flow.
- The company-scope, permission, CSRF, rate-limit, audit, cache, and stale-response implications are known for any mutation or protected route.
- Required database changes are identified with migration notes, rollback notes, and risk notes before route code depends on them.
- A failing automated test can be written first for code-owned behavior, or a document coverage test can be written first for governance-only work.
- Manual QA scope is named when visual layout, keyboard behavior, responsive behavior, or role-specific visibility is involved.
- The task can be completed without demo data, placeholder records, broad refactors, unrelated file churn, or deploy-only validation.

If any item is unknown, the task is not ready to start.

## Definition Of Done

A dashboard task is done only when all applicable gates below pass.

Code:
Production code is implemented in the existing dashboard patterns. Frontend changes use existing Leptos dashboard state, route, permission, and styling conventions. Backend changes use existing Axum handlers, dashboard.v1 contracts, tenant guards, permission helpers, CSRF checks, rate-limit tiers, audit writers, and typed response structs. No unrelated refactor is included.

Tests:
Code-owned behavior has an automated test that failed before implementation and passes after implementation. Tests cover success, denial, malformed input, company-scope protection, stale or unavailable state, and response-contract behavior where applicable. Governance-only work has a document coverage test that proves the required sections and release gates are present.

Route Docs:
`apiroutes.md` records every changed route, method, payload, permission, response behavior, error behavior, and frontend route that consumes it. If no backend route is added, `apiroutes.md` states that the change is frontend-only or governance-only and names the affected dashboard routes.

Migration Notes:
Every dashboard migration has an idempotent forward migration, rollback SQL in `docs/migration-rollbacks/`, risk notes in dashboard migration docs when applicable, and no destructive behavior without explicit release approval. Migrations must not depend on private local state.

Local Verification:
At minimum, run the focused test for the changed behavior, `cargo test --workspace`, `cargo fmt --check`, and `git diff --check`. Frontend visual or interaction work also needs local browser/manual QA evidence before production release, even when automated tests pass.

Manual QA:
Manual QA is required for visible dashboard layout, keyboard navigation, scroll behavior, responsive behavior, role-specific visibility, mutation feedback, and Code Engine smoke flows. Manual QA must use production-like data or an explicit empty-state path, never demo rows.

Release Blocker:
The task is blocked from completion by any failed test, missing route docs, missing migration notes, unverified rollback, stale `dashboard.md` numbering, demo or placeholder data, broken auth, cross-company data exposure, missing permission gate, missing CSRF check on mutation/export, broken local verification, or unresolved Code Engine smoke failure.

## Route Gates

The following route families must be checked for every dashboard task that touches them:

- `GET /api/dashboard`: contract envelope, company scope, section splitting, stale warnings, and permission-filtered data.
- `GET /api/dashboard/summary`: summary counts, freshness timestamps, cache policy, and empty/zero-value behavior.
- `GET /api/dashboard/loads`: load console filters, paging, sorting, owner, readiness chips, and permission-filtered columns.
- `GET /api/dashboard/exceptions`: exception severity, source routing, owner filters, and admin mutation compatibility.
- `GET /api/dashboard/tasks`: signed-in operator defaults, admin owner filters, due ordering, and source links.
- `GET /api/dashboard/health`: admin-only provider state, stale provider handling, and safe failure reasons.
- `GET /api/dashboard/activity`: company-scoped event feed, source routes, recency grouping, and stale preservation.
- `GET /api/dashboard/records/:record_kind/:record_id`: inspector hydration, denied/missing record clearing, and record-kind validation.
- `POST /api/dashboard/actions/create-task`: source validation, task persistence, optimistic reconciliation, audit, CSRF, and rate limit.
- `POST /api/dashboard/actions/assign`: same-company assignee validation, load/task/exception updates, audit, CSRF, and rate limit.
- `POST /api/dashboard/actions/status`: status validation, record scope, permission by record kind, audit, CSRF, and rate limit.
- `POST /api/dashboard/actions/push-loadboard`: STLoads eligibility, event write, response refresh, audit, CSRF, and rate limit.
- `POST /api/dashboard/bulk`: selected-record validation, aggregate counts, partial failure behavior, audit, CSRF, and rate limit.
- `GET /api/dashboard/export`: permission gate, filters, CSV escaping, audit, CSRF, and no sensitive data leakage.
- `POST /api/dashboard/refresh`: section normalization, stale warnings, correlation id, cache invalidation, and admin health gating.
- `GET /api/dashboard/stream`: polling fallback, section filters, warnings, aggregate counts, and auth requirements.

## Removal From Dashboard.md

Before removing a task from `dashboard.md`:

1. Confirm the task outcome is complete against the definition of done.
2. Confirm `apiroutes.md` is updated or explicitly unchanged for a governance-only task.
3. Confirm migrations and rollback notes exist when database behavior changed.
4. Confirm focused and workspace tests pass.
5. Confirm formatting and diff whitespace checks pass.
6. Remove the completed task and renumber remaining tasks.
7. Do not commit, build, push, or deploy unless the user explicitly requests it.
