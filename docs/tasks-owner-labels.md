# Tasks Owner Labels

## Scope

Tasks owner labels make each Tasks production task accountable before production signoff. Ownership does not change route behavior; it defines who verifies frontend, backend, middleware, database, docs, QA, DevOps, and business work for the Tasks workflow.

Every Tasks release task must carry one accountable owner. Supporting teams can be listed as reviewers, but the accountable owner is responsible for evidence, route documentation, blocker status, release tracker visibility, and signoff readiness.

## Owner Matrix

| Area | Label | Responsibility |
| --- | --- | --- |
| Frontend | `frontend owner` | `/tasks` table, inspector, responsive behavior, empty states, loading and error states, preference restore, conflict UI, degradation UI, and import validation controls. |
| Backend | `backend owner` | Task-owned APIs, dashboard compatibility routes, validation, error envelopes, audit events, idempotency, CSRF, rate limiting, and contract tests. |
| Middleware | `middleware owner` | Auth, permissions, CSRF enforcement, rate limits, request correlation, idempotency middleware, and safe dependency failure behavior. |
| Database | `database owner` | Migrations, indexes, tenant scope, query plans, rollback notes, retention cleanup, and backup restore checks. |
| Docs | `docs owner` | `tasks.md`, `apiroutes.md`, runbook, monitoring notes, release phasing, import validation, and operator documentation. |
| QA | `qa owner` | Manual workflow coverage, desktop and tablet checks, route smoke tests, regression evidence, and credential hygiene. |
| DevOps | `devops owner` | Code Engine deploy and rollback, environment variables, secrets, logs, metrics, alert evidence, and post-deploy smoke checks. |
| Business | `business owner` | Dispatcher workflow correctness, v1 cut-scope approval, acceptance evidence, operational readiness, and final business signoff. |

## Task Labels

- `owner: frontend` applies to Tasks UI layout, table, inspector, filters, state persistence, conflict handling, import controls, and operator interaction tasks.
- `owner: backend` applies to route contracts, handlers, validation, API envelopes, task mutations, comments, activity, audit, and export/import behavior.
- `owner: middleware` applies to auth, permission, CSRF, idempotency, rate-limit, correlation-id, and dependency failure tasks.
- `owner: database` applies to migrations, indexes, query plans, tenant isolation, retention, backup, and rollback tasks.
- `owner: docs` applies to task files, route docs, runbooks, release notes, monitoring docs, and acceptance evidence.
- `owner: qa` applies to regression, manual QA, browser checks, credential policy, smoke evidence, and release validation tasks.
- `owner: devops` applies to Code Engine, registry, secrets, logs, metrics, alerting, rollback, and deployment checks.
- `owner: business` applies to dispatcher acceptance, workflow signoff, cut-scope approval, release readiness, and final go/no-go tasks.

## Route Impact

Owner labels add no backend route. They govern verification ownership for the Tasks browser workflow and existing route families:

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

A Tasks task is not production complete unless one accountable owner is documented, owner evidence is available, affected routes are recorded in `apiroutes.md`, and production signoff can identify the owner responsible for the final decision. Ownership must remain visible in the task text or release tracker.

STLoads remains the loadboard of record. Tasks owner labels may assign accountability for Saber TMS task workflow verification, but they must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
