# Tasks Ready And Done Standards

## Scope

Tasks ready and done standards apply to all production `/tasks` tasks, Tasks API work, dashboard compatibility routes, Tasks migrations, route documentation, middleware behavior, import/export behavior, and Tasks UI changes. A task may start only when it is ready to start, and it may be removed from `tasks.md` only when it meets the definition of done.

## Ready To Start

A Tasks task is ready to start when all of the following are true:

- The operator outcome is clear and tied to one Tasks section, shared dashboard compatibility route, task-owned route, middleware behavior, migration, or governance document.
- The affected frontend route, backend route, permission, CSRF behavior, rate limit, idempotency behavior, audit behavior, migration, related entity route, and documentation surfaces are identified before editing production code.
- The expected empty, loading, loaded, error, permission-denied, stale, conflict, partial-failure, and dependency-unavailable states are known when the task touches UI or Tasks data flow.
- The company-scope, tenant isolation, permission, CSRF, rate-limit, idempotency, concurrency, audit, redaction, export, import, and STLoads side-effect implications are known for any mutation, protected read, export, or validation route.
- Required database changes are identified with migration notes, rollback notes, risk labels, dependency labels, query-plan expectations, and tenant isolation evidence before route code depends on them.
- A failing automated test can be written first for code-owned behavior, or a document coverage test can be written first for governance-only work.
- Manual QA scope is named when visual layout, keyboard behavior, scroll behavior, responsive behavior, tablet behavior, inspector behavior, import/export behavior, or role-specific visibility is involved.
- The task can be completed without demo data, placeholder records, fake metrics, fabricated route results, verbose training copy, broad refactors, unrelated file churn, or deploy-only validation.

If any item is unknown, the task is not ready to start.

## Definition Of Done

A Tasks task is done only when all applicable gates below pass.

Code:
Production code is implemented in the existing Tasks patterns. Frontend changes use existing Leptos Tasks state, route, permission, table, inspector, filter, import/export, and styling conventions. Backend changes use existing Axum handlers, Tasks contract envelopes, tenant guards, permission helpers, CSRF checks, rate-limit tiers, idempotency helpers, concurrency guards, audit writers, redaction helpers, and typed response structs. No unrelated refactor is included.

Tests:
Code-owned behavior has tests for changed behavior that failed before implementation and pass after implementation. Tests cover success, denial, malformed input, company-scope protection, tenant isolation, stale or unavailable state, response-contract behavior, conflict behavior, redaction, and STLoads side-effect safety where applicable. Governance-only work has a document coverage test that proves required sections, release gates, and route families are present.

Route Docs:
apiroutes.md updates record every changed route, method, payload, permission, response behavior, error behavior, frontend route, export path, import validation path, dashboard compatibility route, related entity route, and STLoads handoff path. If no backend route is added, `apiroutes.md` states that the change is frontend-only or governance-only and names the affected Tasks routes.

Data:
The task must introduce no placeholder task records, no demo data, no fake comments, no fabricated activity rows, no fake metrics, no seeded inspector links, no placeholder related records, and no UI copy that hides missing production behavior. Empty states must reflect true empty, filtered-empty, denied, unavailable, stale, conflict, or failed states.

Security And Scope:
Auth, permission, tenant isolation, CSRF, rate limit, idempotency, concurrency, audit, export controls, import validation controls, sensitive-data redaction, and related entity permission gates are verified for every protected read, mutation, export, comment, activity, import validation, and dashboard compatibility route touched by the task.

The auth, permission, tenant isolation gate must be explicitly verified before a protected Tasks route, export, import validation workflow, or dashboard compatibility mutation is marked done.

Local Verification:
At minimum, run the focused test for the changed behavior, the relevant broader package tests when shared code changes, and `git diff --check`. Broader code changes require the relevant backend/frontend package tests. Production release requires smoke-check evidence for the affected route family.

Manual QA:
Manual QA is required for visible Tasks layout, table density, horizontal and vertical scroll, keyboard navigation, inspector behavior, responsive desktop and tablet behavior, role-specific visibility, mutation feedback, import/export behavior, comment behavior, related links, and degradation states. Manual QA must use production-like data or an explicit empty-state path, never demo rows.

Accepted UX Behavior:
Accepted UX behavior means the Tasks UI remains readable on desktop and tablet, keeps table rows stable during refresh, preserves selected task and inspector context, does not trap scroll, uses terse production copy, exposes permission and failure states honestly, does not convert enterprise tables into toy cards, and does not hide backend errors behind generic success states.

The accepted UX behavior gate must be verified on desktop and tablet when a task changes visible Tasks layout, inspector behavior, import/export controls, table density, or operator feedback.

Release Blocker:
The task is blocked from completion by any failed test, missing route docs, missing migration notes, unverified rollback, stale `tasks.md` numbering, demo or placeholder data, broken auth, cross-company data exposure, missing permission gate, missing CSRF check on mutation/export/import validation, missing idempotency on retryable mutations, missing smoke-check evidence for release, broken desktop or tablet UX, unresolved related entity dependency failure, or unresolved STLoads side-effect risk.

## Route Gates

The following route families must be checked for every Tasks task that touches them:

- `GET /api/dashboard/tasks`: compatibility list contract, company scope, pagination, filters, saved views, source fields, empty states, permission-filtered fields, and dense table readiness.
- `GET /api/tasks`: task-owned list contract, contract metadata, company scope, pagination, filters, sorting, stale behavior, and response stability.
- `POST /api/tasks`: create validation, company scope, audit, CSRF, rate limit, idempotency, tenant isolation, no placeholder defaults, and STLoads non-mutation.
- `GET /api/tasks/:id`: detail hydration, missing or denied task behavior, company scope, contract version, selected-task preservation, and inspector readiness.
- `PATCH /api/tasks/:id`: update validation, lifecycle safety, conflict handling, audit, CSRF, rate limit, idempotency, concurrency guards, and optimistic UI reconciliation.
- `GET /api/tasks/:id/comments`: durable comments, ordering, redaction, empty states, company scope, and permission-filtered comment visibility.
- `POST /api/tasks/:id/comments`: comment validation, redaction, audit, CSRF, rate limit, idempotency, tenant isolation, and no fake comment rows.
- `GET /api/tasks/:id/activity`: recorded-fact timeline behavior, empty activity state, redaction, company scope, and no invented STLoads activity.
- `GET /api/dashboard/export?section=tasks`: permission gate, filter fidelity, CSV escaping, row caps, audit, redaction, and safe filtered export behavior.
- `POST /api/tasks/import/validate`: validation-only behavior, row-level errors, no partial task creation, audit, CSRF, rate limit, permission gates, and bounded input size.
- `POST /api/dashboard/actions/create-task`: dashboard compatibility create behavior, source validation, audit, CSRF, rate limit, idempotency, and optimistic reconciliation.
- `POST /api/dashboard/actions/assign`: same-company assignee validation, task assignment compatibility, audit, CSRF, rate limit, idempotency, and permission gates.
- `POST /api/dashboard/actions/status`: status validation, task scope, permission by record kind, audit, CSRF, rate limit, idempotency, and lifecycle safety.
- `POST /api/dashboard/bulk`: selected task validation, aggregate counts, partial failure behavior, audit, CSRF, rate limit, idempotency, and permission-filtered bulk actions.

## Removal From Tasks.md

Before removing a task from `tasks.md`:

1. Confirm the task outcome is complete against the definition of done.
2. Confirm `apiroutes.md` is updated or explicitly unchanged for a governance-only task.
3. Confirm migrations and rollback notes exist when database behavior changed.
4. Confirm focused tests pass.
5. Confirm relevant broader tests pass when shared code changed.
6. Confirm formatting and diff whitespace checks pass.
7. Remove the completed task and renumber remaining tasks.
8. Do not commit, build, push, or deploy unless the user explicitly requests it.

STLoads remains the loadboard of record. Tasks ready and done standards govern Saber TMS task workflow completion and must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
