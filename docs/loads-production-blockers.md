# Loads Production Blockers

## Scope

Loads production blockers define release stop conditions for the Loads tab, Loads API routes, Loads middleware, Loads migrations, STLoads handoff, document workflows, and Code Engine deployment. A blocker must remain visible in release documentation until explicit resolution before deploy is recorded.

## Blocker List

The Loads release is blocked by:

- Failed tests for frontend, backend, middleware, migrations, route contracts, STLoads handoff, documents, exports, or tenant isolation.
- Missing routes in `apiroutes.md` for any Loads route, browser route, STLoads route, document route, export route, or middleware behavior that changed.
- Broken auth, missing session enforcement, missing permission gates, missing CSRF checks on mutations or exports, unsafe idempotency behavior, or weak rate-limit coverage.
- Cross-company leak risk or any confirmed cross-company leak in list, detail, event, note, document, export, search, dashboard-linked, or STLoads handoff flows.
- Failed STLoads sync, unsafe duplicate external side effects, missing retry state, failed webhook reconciliation, or unresolved STLoads queue failures.
- Unverified migrations, missing migration rollback notes, failed restore checks, tenant-unsafe schema changes, missing query-plan evidence, or destructive migration behavior without release approval.
- Missing rollback path for Code Engine revision, registry image, database restore, STLoads recovery, route regression, frontend regression, or document workflow regression.
- Failed Code Engine smoke checks for root, login, auth session, Loads list, Loads detail, create route denial, status route denial, export route, STLoads search, or STLoads push route.
- Demo data, placeholder records, static rows, fake metrics, sample company names, verbose training copy, or UI states that hide production failures.
- Missing blocker owner, risk label, route owner, release owner, engineering signoff, QA evidence, DevOps evidence, business acceptance, or release documentation.

## Required Resolution

Every production blocker requires explicit resolution before deploy:

1. Record blocker owner, risk label, cause, affected route, affected company scope, and release impact.
2. Add or update tests that prove the blocker is fixed or correctly gated.
3. Update `apiroutes.md` when route behavior, route expectations, middleware behavior, smoke expectations, or STLoads handoff behavior changed.
4. Verify auth, permission, tenant isolation, CSRF, rate limit, idempotency, audit, rollback, and dependency-failure behavior where applicable.
5. Capture focused test output, local verification output, smoke-check evidence, and any manual QA evidence in release documentation.
6. Confirm no remaining blocker exposes broken auth, cross-company leak, failed STLoads sync, unverified migrations, missing rollback path, failed Code Engine smoke checks, or unresolved compliance risk.

## Route Impact

Production blockers add no backend route. They govern release readiness for:

```text
GET /api/auth/session
GET /api/loadboard/loads
GET /api/loadboard/loads/:id
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/notes
GET /api/loadboard/loads/:id/documents
GET /api/loadboard/loads/export
GET /api/loadboard/search
POST /api/loadboard/stloads/push?load_id={load_id}
POST /api/loadboard/stloads/webhooks/status
```

## Release Rule

Do not deploy while any blocker is open. A blocker can close only after tests pass, route docs are current, migrations are verified, rollback path is known, smoke checks pass, owner and risk label are recorded, and explicit resolution is visible in release documentation.
