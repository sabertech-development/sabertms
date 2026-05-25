# Loads Owner Labels

## Scope

Loads owner labels make each Loads production task accountable before production signoff. Ownership does not change route behavior; it defines who verifies frontend, backend, middleware, database, docs, QA, DevOps, and business work for the Loads tab.

Every Loads release task must carry one accountable owner. Supporting teams can be listed as reviewers, but the accountable owner is responsible for evidence, route documentation, blocker status, and signoff readiness.

## Owner Matrix

| Area | Label | Responsibility |
| --- | --- | --- |
| Frontend | `frontend owner` | Loads table, inspector, responsive layout, empty states, selected-row behavior, keyboard-safe controls, and operator workflow polish. |
| Backend | `backend owner` | Loads APIs, route contracts, validation, error envelopes, event writing, export behavior, and STLoads handoff contracts. |
| Middleware | `middleware owner` | Auth, permissions, CSRF, rate limits, idempotency, request logging, correlation ids, and safe dependency failure behavior. |
| Database | `database owner` | Migrations, indexes, tenant scope, query plans, rollback notes, retention controls, and backup restore checks. |
| Docs | `docs owner` | `loads.md`, `apiroutes.md`, runbooks, release notes, acceptance evidence, and route impact updates. |
| QA | `qa owner` | Manual workflow coverage, browser checks, smoke tests, regression evidence, and credential hygiene. |
| DevOps | `devops owner` | Code Engine revisions, registry image checks, secrets, monitoring, rollback, deployment evidence, and post-deploy smoke checks. |
| Business | `business owner` | Dispatcher workflow correctness, operational acceptance, cut-scope approval, and final business signoff. |

## Task Labels

- `owner: frontend` applies to Loads UI layout, table, inspector, filters, state persistence, and operator interaction tasks.
- `owner: backend` applies to route contracts, route handlers, validation, API envelopes, and load mutation tasks.
- `owner: middleware` applies to auth, permission, CSRF, idempotency, rate-limit, and correlation-id tasks.
- `owner: database` applies to migrations, indexes, query plans, tenant isolation, retention, backup, and rollback tasks.
- `owner: docs` applies to task files, route docs, runbooks, release notes, and acceptance evidence.
- `owner: qa` applies to regression, manual QA, browser checks, credential policy, and smoke evidence.
- `owner: devops` applies to Code Engine, registry, secrets, monitoring, rollback, and deployment checks.
- `owner: business` applies to dispatcher acceptance, workflow signoff, cut-scope approval, and release readiness.

## Route Impact

Owner labels add no backend route. They govern verification ownership for existing and planned Loads route families:

```text
GET /api/loadboard/loads
GET /api/loadboard/loads/:id
POST /api/loadboard/loads
PATCH /api/loadboard/loads/:id/status
GET /api/loadboard/loads/:id/events
GET /api/loadboard/loads/:id/notes
GET /api/loadboard/loads/:id/documents
GET /api/loadboard/loads/export
POST /api/loadboard/stloads/push?load_id={load_id}
```

## Release Rule

A Loads task is not production complete unless one accountable owner is documented, owner evidence is available, affected routes are recorded in `apiroutes.md`, and production signoff can identify the owner responsible for the final decision.
