# Dashboard Production Blockers

## Scope

Dashboard production blockers define release stop conditions for the dashboard tab. A blocker must remain visible in release documentation until explicit resolution is recorded.

## Blocker List

The dashboard release is blocked by:

- Failed tests for frontend, backend, middleware, migrations, or route contracts.
- Missing route docs in `apiroutes.md` for any dashboard route that changed.
- Unverified migrations, missing rollback evidence, failed restore checks, or tenant-unsafe schema changes.
- Demo data, placeholder data, or static records presented as production data.
- Broken auth, missing session enforcement, missing CSRF on mutations, or invalid permission gates.
- Cross-company leak risk or any confirmed cross-company leak.
- Failed Code Engine smoke test for root, login, dashboard, auth session, dashboard data, refresh, preferences, health, export, or loadboard handoff routes.
- Missing credential handling evidence for manual QA or smoke tests.
- Missing release owner, engineering, QA, DevOps, or business signoff.

## Required Resolution

Every production blocker requires explicit resolution before deploy:

1. Record blocker owner, cause, affected route, and risk label.
2. Add or update tests that prove the blocker is fixed.
3. Update `apiroutes.md` when route behavior or route expectations changed.
4. Capture verification output in release documentation.
5. Confirm no remaining blocker exposes broken auth, cross-company leak, failed migrations, or failed Code Engine smoke test.

## Route Impact

Production blockers add no backend route. They govern release readiness for:

```text
GET /api/auth/session
GET /api/dashboard
POST /api/dashboard/refresh
GET /api/dashboard/preferences
PUT /api/dashboard/preferences
GET /api/dashboard/activity
GET /api/dashboard/health
GET /api/dashboard/export
GET /api/dashboard/stream
GET /api/dashboard/records/:record_kind/:record_id
POST /api/loadboard/stloads/push
```

## Release Rule

Do not deploy while any blocker is open. A blocker can close only after tests pass, route docs are current, migrations are verified, smoke checks pass, and explicit resolution is recorded in release documentation.
