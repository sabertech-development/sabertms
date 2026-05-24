# Dashboard Owner Labels

## Scope

Dashboard owner labels make each release-control task accountable before production signoff. Ownership does not change route behavior; it defines who verifies frontend, backend, middleware, database, docs, QA, DevOps, and release work.

## Owner Matrix

| Area | Label | Responsibility |
| --- | --- | --- |
| Frontend | `frontend owner` | Dashboard screens, responsive behavior, state restore, empty states, and operator workflows. |
| Backend | `backend owner` | Dashboard APIs, route contracts, query behavior, export behavior, and safe error contracts. |
| Middleware | `middleware owner` | Auth, CSRF, rate limits, idempotency, request logging, and correlation identifiers. |
| Database | `database owner` | Migrations, indexes, tenant scoping, backup restore checks, and retention cleanup. |
| Docs | `docs owner` | `dashboard.md`, `apiroutes.md`, runbooks, release notes, and acceptance evidence. |
| QA | `qa owner` | Manual test coverage, browser checks, route smoke tests, and regression evidence. |
| DevOps | `devops owner` | Code Engine revisions, registry image checks, secrets, monitoring, rollback, and deploy smoke tests. |
| Release | `release owner` | Final go/no-go, blocker review, signoff collection, and production readiness decision. |

## Task Labels

- `owner: release` applies to scope, risk, blockers, and signoff gates.
- `owner: qa` applies to credential policy, smoke test evidence, and manual workflow validation.
- `owner: devops` applies to Code Engine, secrets, monitoring, and rollback checks.
- `owner: engineering` applies to cross-cutting frontend, backend, middleware, and database verification.

## Route Impact

Owner labels add no backend route. They govern verification ownership for the existing dashboard routes:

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
```

## Release Rule

A dashboard task is not production complete unless its owner label is present, the owner evidence is documented, and affected routes are recorded in `apiroutes.md`.
