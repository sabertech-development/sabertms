# Load Boards Owner Labels

Document: `docs/loadboards-owner-labels.md`

Load Boards owner labels define accountable review areas for remaining production work. This adds no backend route.

## Owner Labels

- `owner: frontend` covers `/load-boards` UI, table, tabs, filters, inspector, stale states, and operator interactions.
- `owner: backend` covers route contracts, handler behavior, validation, audit, and STLoads handoff contracts.
- `owner: middleware` covers auth, permissions, CSRF, idempotency, rate limits, and correlation ids.
- `owner: database` covers migrations, indexes, query plans, tenant scope, retention, and rollback evidence.
- `owner: devops` covers Code Engine, registry, secrets, logs, metrics, alerts, deployment, and rollback checks.
- `owner: qa` covers regression, manual workflow validation, browser checks, smoke evidence, and credential hygiene.
- `owner: docs` covers task files, route documentation, runbooks, signoff evidence, and release notes.
- `owner: security` covers permission policy, restricted data, credential handling, redaction, and audit evidence.
- `owner: operations` covers dispatcher workflow, outage handling, queue behavior, and production readiness.
- `owner: business` covers customer impact, dispatcher acceptance, release go/no-go, and cut-scope approval.

Every remaining `loadboards.md` task must include a visible `[owners: ...]` label before it can be marked complete.

This is governance only. It changes no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior.

STLoads remains the load board of record.
