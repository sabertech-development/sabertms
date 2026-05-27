# Load Boards Ready And Done Standards

Document: `docs/loadboards-ready-done-standards.md`

Load Boards ready and done standards apply to all production `/load-boards` tasks, Load Boards API work, STLoads handoff routes, middleware behavior, migrations, route documentation, and visible Load Boards UI changes. A task may start only when it is ready to start, and it may be removed from `loadboards.md` only when it meets the definition of done.

## Ready To Start

A Load Boards task is ready to start when all of the following are true:

- The operator outcome is clear and tied to one Load Boards workflow, STLoads handoff route, webhook route, health route, export route, middleware behavior, migration, or governance document.
- The affected frontend route, backend route, permission, CSRF behavior, rate limit, idempotency behavior, audit behavior, migration, STLoads dependency, and documentation surfaces are identified before editing production code.
- The expected empty, loading, loaded, stale, unavailable, permission-denied, validation-failed, conflict, partial-failure, and retry-pending states are known when the task touches UI or Load Boards data flow.
- The company-scope, tenant isolation, permission, CSRF, rate-limit, idempotency, audit, redaction, export, support diagnostics, and STLoads side-effect implications are known for any protected read, export, webhook, retry, or mutation route.
- Required database changes are identified with migration notes, rollback notes, dependency labels, owner labels, risk labels, query-plan expectations, tenant isolation evidence, and route impact before route code depends on them.
- A failing automated test can be written first for code-owned behavior, or a document coverage check can be written first for governance-only work.
- Manual QA scope is named when visual layout, tab behavior, keyboard behavior, scroll behavior, responsive behavior, table density, inspector behavior, action feedback, or role-specific visibility is involved.
- The task can be completed without demo data, placeholder board rows, fake counters, fabricated webhook events, fake health state, verbose training copy, broad refactors, unrelated file churn, or deploy-only validation.

If any item is unknown, the task is not ready to start.

## Definition Of Done

A Load Boards task is done only when all applicable gates below pass.

Code:
Production code is implemented in the existing Load Boards patterns. Frontend changes use existing Leptos Load Boards state, route, permission, table, saved-view, tab, inspector, bulk-action, and styling conventions. Backend changes use existing Axum handlers, Load Boards contract envelopes, tenant guards, permission helpers, CSRF checks, rate-limit tiers, idempotency helpers, audit writers, redaction helpers, STLoads boundary checks, and typed response structs. No unrelated refactor is included.

Tests:
Code-owned behavior has tests for changed behavior that failed before implementation and pass after implementation. Tests cover success, denial, malformed input, company-scope protection, tenant isolation, stale or unavailable state, response-contract behavior, idempotency behavior, CSRF behavior, redaction, audit evidence, and STLoads side-effect safety where applicable. Governance-only work has a document coverage check proving required sections, release gates, route families, and removal rules are present.

Route Docs:
`apiroutes.md` updates record every changed route, method, payload, permission, response behavior, error behavior, frontend route, export path, webhook path, retry path, bulk path, middleware gate, and STLoads handoff path. If no backend route is added, `apiroutes.md` states that the change is frontend-only or governance-only and names the affected Load Boards routes.

Data:
The task must introduce no placeholder handoff records, no demo data, no fake webhook events, no fake health metrics, no fabricated route results, no seeded provider state, and no UI copy that hides missing production behavior. Empty states must reflect true empty, filtered-empty, denied, unavailable, stale, conflict, validation-failed, or failed states.

Security And Scope:
Auth, permission, tenant isolation, company scope, CSRF, rate limit, idempotency, audit, export controls, webhook controls, support diagnostics controls, sensitive-data redaction, and provider-boundary rules are verified for every protected read, export, retry, resolve, dismiss, webhook, bulk action, and STLoads handoff route touched by the task.

Operator Copy:
Normal operator views must use plain English. Computer-speak, raw provider codes, SQL errors, stack traces, unrestricted internal ids, tokens, cookies, credentials, authorization headers, raw webhook payloads, and raw provider request or response bodies are not shown to normal operators.

Local Verification:
At minimum, run the focused test or document coverage check for the changed behavior and `git diff --check`. Broader code changes require the relevant backend or frontend package tests. Production release requires post-deploy smoke evidence for the affected route family.

Manual QA:
Manual QA is required for visible Load Boards layout, tab styling, table density, horizontal and vertical scroll, keyboard navigation, inspector behavior, selected-row preservation, responsive desktop and tablet behavior, role-specific visibility, mutation feedback, stale-data behavior, outage behavior, and STLoads handoff flows. Manual QA must use production-like data or an explicit empty-state path, never demo rows.

Accepted UX Behavior:
Accepted UX behavior means the Load Boards UI remains readable on desktop and tablet, keeps rows stable during refresh, preserves selected load and inspector context, does not trap scroll, uses terse production copy, exposes permission and failure states honestly, does not make enterprise tables look like toy cards, and does not hide backend errors behind generic success states.

Release Blocker:
The task is blocked from completion by any failed test, missing route docs, missing migration notes, unverified rollback, stale `loadboards.md` numbering, demo or placeholder data, broken auth, cross-company data exposure, missing permission gate, missing CSRF check on browser mutation, missing idempotency on retryable mutation, missing audit evidence, missing redaction, failed Code Engine smoke evidence for release, broken desktop or tablet UX, unresolved provider outage behavior, or unresolved STLoads record-boundary risk.

## Route Gates

The following route families must be checked for every Load Boards task that touches them:

- `/load-boards`: operator workspace, tabs, filters, saved views, table density, scroll, inspector, empty states, stale states, permission states, and no demo data.
- `GET /api/loadboard/loads`: company-scoped list contract, pagination, filters, sorting, STLoads state fields, redaction, empty states, and table readiness.
- `GET /api/loadboard/stloads/health`: provider reachability, queue depth, credential state, database sync state, freshness, company scope, and sanitized health output.
- `GET /api/loadboard/stloads/handoffs`: handoff list contract, company scope, pagination, state taxonomy, retry summary, redaction, and operator-safe labels.
- `GET /api/loadboard/stloads/handoffs/:id`: selected handoff details, event history, diagnostics-safe fields, missing or denied behavior, and inspector readiness.
- `GET /api/loadboard/stloads/errors`: sync error list, retryability, severity, plain English reason, company scope, and no raw provider payload exposure.
- `GET /api/loadboard/stloads/events`: webhook event list, cursor behavior, stale handling, redaction, company scope, and operator-safe event labels.
- `GET /api/loadboard/loads/export`: permission gate, CSV escaping, row caps, selected-id handling, audit evidence, financial redaction, and safe filtered export behavior.
- `POST /api/loadboard/stloads/push?load_id={load_id}`: eligibility, posting rules, company scope, permission, CSRF, idempotency, audit, rate limit, duplicate-side-effect safety, and STLoads boundary preservation.
- `POST /api/loadboard/stloads/queue?load_id={load_id}`: queue eligibility, duplicate queue prevention, company scope, permission, CSRF, idempotency, audit, rate limit, and local-state preservation.
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`: withdraw eligibility, posted-state verification, company scope, permission, CSRF, idempotency, audit, rate limit, and safe failure handling.
- `POST /api/loadboard/stloads/close?load_id={load_id}`: close eligibility, booked or completed state handling, company scope, permission, CSRF, idempotency, audit, rate limit, and STLoads boundary preservation.
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`: requeue eligibility, retry limits, company scope, permission, CSRF, idempotency, audit, rate limit, and duplicate-side-effect safety.
- `POST /api/loadboard/stloads/errors/:id/retry`: retryability validation, company scope, permission, CSRF, idempotency, audit, rate limit, and non-retryable denial.
- `POST /api/loadboard/stloads/errors/:id/resolve`: resolution reason, company scope, permission, CSRF, idempotency, audit, rate limit, and no provider-side mutation unless explicitly routed.
- `POST /api/loadboard/stloads/errors/:id/dismiss`: dismissal reason, company scope, permission, CSRF, idempotency, audit, rate limit, and reversible local evidence.
- `POST /api/loadboard/stloads/webhooks/status`: webhook status review, provider signature controls where applicable, company scope, audit, redaction, and no raw payload exposure.
- `POST /api/loadboard/loads/bulk`: selected row validation, action permission, company scope, CSRF, idempotency, rate limit, partial-failure reporting, audit, and no hidden provider side effects.

## Removal From Loadboards.md

Before removing a task from `loadboards.md`:

1. Confirm the task outcome is complete against the definition of done.
2. Confirm `apiroutes.md` is updated or explicitly unchanged for a governance-only task.
3. Confirm migrations and rollback notes exist when database behavior changed.
4. Confirm focused tests or document coverage checks pass.
5. Confirm relevant broader tests pass when shared code changed.
6. Confirm formatting and diff whitespace checks pass.
7. Remove the completed task and renumber remaining tasks.
8. Do not commit, build, push, or deploy unless the user explicitly requests it.

STLoads remains the load board of record. Load Boards ready and done standards govern Saber TMS operator workflow completion and must not authorize Saber TMS to directly write STLoads database tables or mutate STLoads board records outside explicit documented handoff routes.
