# Loads Ready And Done Standards

## Scope

Loads ready and done standards apply to all production `/loads` tasks, Loads API work, Loads migrations, route documentation, middleware behavior, and Loads UI changes. A task may start only when it is ready to start, and it may be removed from `loads.md` only when it meets the definition of done.

## Ready To Start

A Loads task is ready to start when all of the following are true:

- The operator outcome is clear and tied to one Loads section, shared Loads route, middleware behavior, migration, or governance document.
- The affected frontend route, backend route, permission, CSRF behavior, rate limit, audit behavior, migration, and documentation surfaces are identified before editing production code.
- The expected empty, loading, loaded, error, permission-denied, stale, partial-failure, and dependency-unavailable states are known when the task touches UI or Loads data flow.
- The company-scope, tenant isolation, permission, CSRF, rate-limit, idempotency, audit, and STLoads side-effect implications are known for any mutation or protected route.
- Required database changes are identified with migration notes, rollback notes, risk notes, and route dependency labels before route code depends on them.
- A failing automated test can be written first for code-owned behavior, or a document coverage test can be written first for governance-only work.
- Manual QA scope is named when visual layout, keyboard behavior, scroll behavior, responsive behavior, tablet behavior, or role-specific visibility is involved.
- The task can be completed without demo data, placeholder records, verbose training copy, broad refactors, unrelated file churn, or deploy-only validation.

If any item is unknown, the task is not ready to start.

## Definition Of Done

A Loads task is done only when all applicable gates below pass.

Code:
Production code is implemented in the existing Loads patterns. Frontend changes use existing Leptos Loads state, route, permission, table, inspector, and styling conventions. Backend changes use existing Axum handlers, Loads contract envelopes, tenant guards, permission helpers, CSRF checks, rate-limit tiers, idempotency helpers, audit writers, and typed response structs. No unrelated refactor is included.

Tests:
Code-owned behavior has tests for changed behavior that failed before implementation and pass after implementation. Tests cover success, denial, malformed input, company-scope protection, stale or unavailable state, response-contract behavior, and STLoads side-effect safety where applicable. Governance-only work has a document coverage test that proves required sections, release gates, and route families are present.

Route Docs:
apiroutes.md updates record every changed route, method, payload, permission, response behavior, error behavior, frontend route, and STLoads handoff path. If no backend route is added, `apiroutes.md` states that the change is frontend-only or governance-only and names the affected Loads routes.

Data:
The task must introduce no placeholder load records, no demo data, no fake metrics, no fabricated route results, and no UI copy that hides missing production behavior. Empty states must reflect true empty, filtered-empty, denied, unavailable, or failed states.

Security And Scope:
Auth, permission, tenant isolation, CSRF, rate limit, idempotency, audit, and sensitive-data redaction gates are verified for every protected read, mutation, export, document, and STLoads route touched by the task.

Local Verification:
At minimum, run the focused test for the changed behavior, `cargo fmt`, and `git diff --check`. Broader code changes require the relevant backend/frontend package tests. Production release requires smoke-check evidence for the affected route family.

Manual QA:
Manual QA is required for visible Loads layout, table density, horizontal and vertical scroll, keyboard navigation, inspector behavior, responsive desktop and tablet behavior, role-specific visibility, mutation feedback, document actions, and STLoads handoff flows. Manual QA must use production-like data or an explicit empty-state path, never demo rows.

Accepted UX Behavior:
Accepted UX behavior means the Loads UI remains readable on desktop and tablet, keeps table rows stable during refresh, preserves selected load context, does not trap scroll, uses terse production copy, exposes permission and failure states honestly, and does not hide backend errors behind generic success states.

Release Blocker:
The task is blocked from completion by any failed test, missing route docs, missing migration notes, unverified rollback, stale `loads.md` numbering, demo or placeholder data, broken auth, cross-company data exposure, missing permission gate, missing CSRF check on mutation/export, missing smoke-check evidence for release, broken desktop or tablet UX, or unresolved STLoads side-effect risk.

## Route Gates

The following route families must be checked for every Loads task that touches them:

- `GET /api/loadboard/loads`: contract envelope, company scope, pagination, sorting, filters, empty states, section errors, permission-filtered fields, and table readiness.
- `GET /api/loadboard/loads/:id`: detail hydration, missing or denied load behavior, selected-load preservation, and inspector readiness.
- `POST /api/loadboard/loads`: create validation, duplicate detection, company scope, audit, CSRF, rate limit, idempotency, and no placeholder defaults.
- `PATCH /api/loadboard/loads/:id/status`: lifecycle validation, configured blockers, conflict handling, audit, CSRF, rate limit, and optimistic UI reconciliation.
- `GET /api/loadboard/loads/:id/events`: timeline ordering, redaction, category filters, audit visibility, and permission-filtered event data.
- `GET /api/loadboard/loads/:id/notes`: note visibility, internal/customer/carrier scope, redaction, and empty states.
- `GET /api/loadboard/loads/:id/documents`: required document readiness, denied document visibility, document blockers, and unavailable document dependency state.
- `GET /api/loadboard/loads/export`: permission gate, CSV escaping, size limits, audit, redaction, and safe filtered export behavior.
- `GET /api/loadboard/search`: STLoads search dependency failure behavior and no impact on Saber-owned Loads routes.
- `POST /api/loadboard/stloads/push?load_id={load_id}`: STLoads eligibility, duplicate-side-effect safety, retryable failures, audit, CSRF, rate limit, and local state preservation.

## Removal From Loads.md

Before removing a task from `loads.md`:

1. Confirm the task outcome is complete against the definition of done.
2. Confirm `apiroutes.md` is updated or explicitly unchanged for a governance-only task.
3. Confirm migrations and rollback notes exist when database behavior changed.
4. Confirm focused tests pass.
5. Confirm formatting and diff whitespace checks pass.
6. Remove the completed task and renumber remaining tasks.
7. Do not commit, build, push, or deploy unless the user explicitly requests it.
