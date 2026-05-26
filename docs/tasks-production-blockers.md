# Tasks Production Blockers

## Scope

Tasks production blockers define release stop conditions for the Tasks tab, task-owned API routes, dashboard compatibility routes, Tasks middleware, Tasks migrations, import/export workflows, queue workflows, related entity links, and Code Engine deployment. A blocker must remain visible in release documentation until explicit resolution before deploy is recorded.

## Blocker List

The Tasks release is blocked by:

- Stop-condition keywords: failed tests, missing routes, broken auth, cross-company leak, unverified migrations, missing rollback path, failed queue workflows, failed Code Engine smoke checks.
- Failed tests for frontend, backend, middleware, migrations, route contracts, task comments, task activity, import validation, exports, queue workflows, or tenant isolation.
- Missing routes in `apiroutes.md` for any Tasks browser route, task-owned API route, dashboard compatibility route, export route, import validation route, related entity route, middleware behavior, or STLoads handoff path that changed.
- Broken auth, missing session enforcement, missing permission gates, missing CSRF checks on mutations, exports, or import validation, unsafe idempotency behavior, weak rate-limit coverage, missing concurrency guards, or unsafe audit behavior.
- Cross-company leak risk or any confirmed cross-company leak in list, detail, comment, activity, export, import validation, dashboard compatibility, related entity, or STLoads-origin follow-up flows.
- Unverified migrations, missing migration rollback notes, failed restore checks, tenant-unsafe schema changes, missing query-plan evidence, missing retention evidence, or destructive migration behavior without release approval.
- Missing rollback path for Code Engine revision, registry image, database restore, route regression, frontend regression, import/export regression, queue workflow regression, task comment regression, or task activity regression.
- Failed queue workflows for dispatch, tracking, documents, billing, compliance, customer service, STLoads exceptions, unassigned work, reassignment, status movement, bulk update, or escalation review.
- Failed Code Engine smoke checks for root, login, auth session, Tasks list, task-owned list/detail, task create denial, task update denial, task comments, task activity, task export, import validation, dashboard compatibility actions, and safe dependency failure.
- Demo data, placeholder task records, fake comments, fabricated activity rows, static rows, fake metrics, sample company names, verbose training copy, or UI states that hide production failures.
- Missing blocker owner, risk label, route owner, release owner, engineering signoff, QA evidence, DevOps evidence, business acceptance, dispatcher acceptance, or release documentation.
- Any Tasks workflow that creates, publishes, withdraws, closes, requeues, or otherwise mutates STLoads board records outside explicit STLoads handoff routes documented under Loads.

## Required Resolution

Every production blocker requires explicit resolution before deploy:

1. Record blocker owner, risk label, cause, affected route, affected company scope, affected queue or workflow, and release impact.
2. Add or update tests that prove the blocker is fixed or correctly gated.
3. Update `apiroutes.md` when route behavior, route expectations, middleware behavior, smoke expectations, dashboard compatibility behavior, import/export behavior, queue behavior, or STLoads handoff behavior changed.
4. Verify auth, permission, tenant isolation, CSRF, rate limit, idempotency, concurrency, audit, rollback, redaction, export controls, import validation controls, and dependency-failure behavior where applicable.
5. Capture focused test output, local verification output, smoke-check evidence, manual QA evidence, owner evidence, and risk-label evidence in release documentation.
6. Confirm no remaining blocker exposes broken auth, cross-company leak, unverified migrations, missing rollback path, failed queue workflows, failed Code Engine smoke checks, unresolved compliance risk, or unsafe STLoads side effects.

## Route Impact

Production blockers add no backend route. They govern release readiness for:

```text
/tasks
GET /api/auth/session
GET /api/dashboard/tasks
GET /api/tasks
POST /api/tasks
GET /api/tasks/:id
PATCH /api/tasks/:id
GET /api/tasks/:id/comments
POST /api/tasks/:id/comments
GET /api/tasks/:id/activity
GET /api/dashboard/export?section=tasks
POST /api/tasks/import/validate
POST /api/dashboard/actions/create-task
POST /api/dashboard/actions/assign
POST /api/dashboard/actions/status
POST /api/dashboard/bulk
```

## Release Rule

Do not deploy while any blocker is open. A blocker can close only after tests pass, route docs are current, migrations are verified, rollback path is known, queue workflows pass, smoke checks pass, owner and risk label are recorded, and explicit resolution is visible in release documentation.

STLoads remains the loadboard of record. Tasks production blockers govern Saber TMS task workflow readiness and must stop release if Tasks workflows can create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
