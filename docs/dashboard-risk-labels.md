# Dashboard Risk Labels

## Scope

Dashboard risk labels identify high-risk tasks before production signoff. They keep migration, security, performance, production deploy, and external dependency risk visible while release controls are completed.

## Required Labels

- `risk: migration`
  - Applies when a task depends on schema state, restore behavior, tenant scoping, retention cleanup, or rollback evidence.
- `risk: security`
  - Applies when a task touches authentication, authorization, CSRF, credential handling, export controls, or cross-company isolation.
- `risk: performance`
  - Applies when a task affects dashboard query volume, refresh cadence, export size, polling, or Code Engine resource pressure.
- `risk: production deploy`
  - Applies when a task affects Code Engine revisions, image provenance, release blockers, smoke checks, or rollback.
- `risk: external dependency`
  - Applies when a task depends on STLoads, loadboard handoff routes, third-party APIs, registry availability, or managed PostgreSQL.

## Extra Verification

High-risk tasks require extra verification before completion:

1. Route contract coverage for every affected dashboard API.
2. Workspace tests and format checks.
3. Route ledger entry in `apiroutes.md`.
4. Manual QA or smoke evidence when the risk includes production deploy or external dependency.
5. Security review evidence when the risk includes auth, credentials, exports, or cross-company data.

## Route Impact

Risk labels add no backend route. They govern verification for these dashboard routes:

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
POST /api/loadboard/stloads/push
```

## Release Rule

A dashboard task marked with `risk: security`, `risk: production deploy`, `risk: migration`, `risk: performance`, or `risk: external dependency` cannot be closed until the required extra verification is recorded and the route impact is reflected in `apiroutes.md`.
