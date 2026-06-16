# Tasks Production Signoff Checklist

## Scope

Tasks production signoff checklist records the required approvals before deployment. Release documentation must show the signoff status, owner, date, evidence, affected route families, and remaining risk for each required approval.

This checklist applies to the `/tasks` browser route, task-owned APIs, dashboard compatibility actions, task comments, task activity, import validation, exports, queue workflows, related entity links, middleware behavior, migrations, monitoring, and Code Engine release evidence.

Tasks production signoff validation is checked by `scripts/tasks-production-signoff-check.ps1` and can be run with `npm run test:tasks:signoff`. The local gate validates this checklist, `apiroutes.md`, package wiring, route coverage, evidence categories, release-blocker language, and STLoads safety wording. Expected output is `Tasks production signoff validation passed.`

## Final signoff checklist

Every release record must include these checklist rows before Tasks can be marked production ready:

| Checklist item | Required evidence | Blocks when |
| --- | --- | --- |
| route documentation | `apiroutes.md` entries for every changed task, dashboard compatibility, export, import, performance, degradation, runbook, negative-test, and signoff route. | missing route docs, stale route docs, or route docs inconsistent with implemented routes. |
| permissions | Authenticated session, company scope, permission, CSRF, idempotency, rate-limit, redaction, and audit evidence for protected reads and mutations. | missing permission evidence, bypass risk, or cross-company leakage. |
| migrations | Applied migration list, rollback or forward-fix notes, tenant-isolation verification, and owner acceptance. | unapplied migration, unsafe rollback, checksum drift, or missing owner. |
| smoke tests | Current local or deployed smoke evidence for `/tasks`, task APIs, dashboard compatibility actions, comments, activity, import validation, exports, and degraded states. | failed, stale, missing, or unauthenticated smoke evidence. |
| exports | Export permission, row cap, redaction, audit, failure, and no accidental 500 evidence. | restricted field leak, missing audit evidence, uncapped export, or failed export test. |
| visual checks | Dense table, filters, command bar, inspector, calendar, bulk review, and empty/error states verified on supported viewports. | overlapping controls, blank screen, placeholder rows, or raw API labels. |
| accessibility | Keyboard navigation, focus order, labels, contrast, error states, and screen-reader-safe status copy. | inaccessible workflow, unreachable action, or unlabeled control. |
| performance | `GET /api/tasks/performance-targets`, query-plan evidence, pagination stability, payload caps, route latency, and export cap evidence. | missed target without accepted remediation, unbounded query, or stale evidence. |
| observability | Monitoring alerts, owners, thresholds, response steps, structured logs, correlation IDs, and release-blocker labels. | missing owner, missing alert, missing threshold, or unreviewed route failure. |
| no demo data | Evidence that normal tenants do not show demo rows, placeholder task records, fake comments, fabricated activity, or browser-invented rows. | demo or placeholder data appears in production tenant paths. |
| no raw API labels | Browser copy uses operator-safe text and never exposes raw machine codes unless intentionally shown in engineering evidence. | raw API code, SQL, stack trace, token, provider payload, or restricted internals leak to operators. |
| rollback | Last known good Code Engine revision, image digest, rollback owner, rollback command path, database compatibility, and smoke-after-rollback evidence. | missing rollback path, untested rollback, incompatible schema, or missing owner. |
| owner approval | Engineering, ops, dispatcher, and business approvals with owner, date, evidence packet, route families, residual risk, and final decision. | missing owner approval, stale owner approval, unaccepted residual risk, or unresolved release blocker. |

Block production signoff when evidence is missing, stale, or inconsistent with implemented routes.

## Signoff outcomes

The release record must use one of these outcomes for every checklist item:

- signoff pass: all required evidence is current, owner-approved, route-linked, and consistent with implemented behavior.
- signoff failure: required evidence failed, route behavior is unsafe, or a required owner rejected the release.
- stale evidence: evidence is older than the release window, predates a route change, predates a migration change, or no longer matches `apiroutes.md`.
- missing owner: the checklist item lacks an accountable engineering, ops, dispatcher, business, QA, DevOps, database, security, or documentation owner.
- missing route docs: the implemented or changed route is not recorded in `apiroutes.md`, or the route documentation omits permissions, CSRF/idempotency, stable errors, audit, redaction, or route impact.
- release blocker reporting: every failure, stale item, missing owner, missing route doc, accepted risk, deferred item, and STLoads safety concern is listed in the release-blocker section with owner, next action, and decision.

## Engineering Signoff

Engineering signoff confirms:

- Tests pass for frontend, backend, middleware, route contracts, task comments, task activity, import validation, exports, queue workflows, and Tasks document coverage.
- Migrations are applied, tenant-safe, reversible where required, and verified against rollback or forward-fix notes.
- Route contracts are documented in `apiroutes.md`.
- Tenant isolation, company scope, permissions, CSRF, idempotency, concurrency, rate limits, audit, and redaction are verified for protected reads, mutations, exports, imports, comments, activity, and dashboard compatibility actions.
- Rollback evidence covers database restore, Code Engine rollback, last known good image or revision, task route regression, task UI regression, import/export regression, and queue workflow regression.
- No demo data, placeholder task records, fake comments, fabricated activity rows, broken auth, cross-company leak, or unsafe STLoads side effect remains.

## Ops Signoff

Ops signoff confirms:

- Code Engine revision, registry image, environment variables, secret manager references, and runtime configuration are correct.
- Secrets are not present in the repo, logs, screenshots, fixtures, imports, exports, task comments, or release notes.
- Monitoring and alerts cover Tasks availability, auth/session errors, task list failures, task mutation failures, comments, activity, imports, exports, queue workflow failures, Code Engine failures, and related dependency failures.
- Smoke tests pass before deployment for the Tasks route surface.
- Rollback owner, rollback command path, last known good revision, and escalation path are known.

## Dispatcher Signoff

Dispatcher signoff confirms:

- Workflow correctness for task list, filtered views, owner and queue visibility, due/overdue states, comments, activity, assignment actions, status actions, export, import validation, and related entity links.
- Task queues for dispatch, tracking, documents, billing, compliance, customer service, and STLoads exceptions are usable without demo data, placeholder state, unsafe hidden actions, or cross-company leakage.
- Failed queue workflows are either resolved or explicitly recorded as production blockers before deployment.

## Business Signoff

Business signoff confirms:

- Production workflow correctness is accepted for dispatcher operations, customer impact, compliance impact, STLoads-origin follow-up visibility, and release cut scope.
- Release documentation records remaining risk, accepted deferrals, blocker resolution, owner evidence, risk labels, and signoff status.
- Any remaining later hardening item is accepted as not blocking v1 and does not hide an auth, tenant isolation, migration, rollback, Code Engine, credential, or STLoads safety issue.

## Required Evidence

- Tests pass for backend, frontend, middleware, route contracts, task comments, task activity, import validation, exports, queue workflows, and smoke tests.
- Migrations have rollback or forward-fix evidence and tenant isolation verification.
- Route contracts are recorded in `apiroutes.md`.
- Rollback evidence names the last known good Code Engine revision and recovery command path.
- Secrets are stored outside the repo and verified through environment variables or secret manager references.
- secrets evidence records only source names and never secret values.
- Monitoring checks name alert owners, thresholds, escalation paths, and response steps.
- Smoke tests cover the Tasks route surface before deployment.
- Workflow correctness covers list, detail, create, update, comments, activity, export, import validation, dashboard compatibility actions, queue workflows, related entity links, degraded dependency handling, and audit evidence.
- Release documentation links the final signoff record and any accepted residual risk.
- `GET /api/tasks/performance-targets` evidence proves performance, pagination, query-plan, payload-cap, and timeout targets are current.
- `GET /api/tasks/degradation-policy` evidence proves degraded dependencies keep unaffected task workflows usable.
- `npm run test:tasks:negative`, `npm run test:tasks:runbook`, and `npm run test:tasks:signoff` are current and attached to the release record.

## Smoke Test Routes

```text
/tasks
GET /api/auth/session
GET /api/dashboard/tasks
GET /api/tasks
GET /api/tasks/performance-targets
GET /api/tasks/degradation-policy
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

Do not deploy until engineering signoff, ops signoff, dispatcher signoff, and business signoff are recorded in release documentation. If any required signoff is missing, stale, or lacks route evidence, the Tasks release remains blocked before deployment.

STLoads remains the loadboard of record. Tasks production signoff may approve Saber TMS task workflow readiness, but it must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
