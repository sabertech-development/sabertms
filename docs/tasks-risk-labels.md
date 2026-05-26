# Tasks Risk Labels

## Scope

Tasks risk labels identify high-risk production work before release signoff. They keep security, migration, performance, external dependency, production deploy, compliance, and data quality risk visible while Tasks work is completed.

Every task that touches a high-risk area must keep its label current when implementation scope changes. Risk labels determine release blockers and the extra verification required before a task can close.

## Required Labels

- `risk: security`
  - Applies when a task touches authentication, authorization, CSRF, idempotency, session behavior, credential handling, export controls, tenant isolation, or cross-company visibility.
- `risk: migration`
  - Applies when a task depends on schema state, index changes, rollback evidence, restore behavior, backfills, retention cleanup, or migration ordering.
- `risk: performance`
  - Applies when a task affects Tasks list latency, detail hydration, comments, activity, export volume, import validation volume, table rendering, pagination, query plans, or Code Engine resource pressure.
- `risk: external dependency`
  - Applies when a task depends on STLoads, managed PostgreSQL availability, registry availability, document storage, email/EDI intake, third-party APIs, or provider-origin workflow data.
- `risk: production deploy`
  - Applies when a task affects Code Engine revisions, public registry image flow, environment variables, secrets, smoke checks, rollback, monitoring, or post-deploy alert response.
- `risk: compliance`
  - Applies when a task touches retention, legal hold, audit trails, customer or carrier documents, financial evidence, export controls, restricted notes, or regulatory records.
- `risk: data quality`
  - Applies when a task changes task creation, duplicate detection, status lifecycle, priority, due dates, owner assignment, related entity links, required references, source attribution, or STLoads reconciliation.

## Extra Verification

High-risk Tasks require extra verification before completion:

1. Route contract coverage for every affected Tasks API and dashboard compatibility route.
2. Backend or frontend tests for changed behavior.
3. Route ledger entry in `apiroutes.md`.
4. Tenant isolation evidence for `risk: security`, `risk: compliance`, and `risk: data quality`.
5. Query-plan, pagination, export cap, import cap, or load-test evidence for `risk: performance`.
6. Rollback or forward-fix evidence for `risk: migration` and `risk: production deploy`.
7. Dependency-failure evidence for `risk: external dependency`.
8. Manual QA or smoke evidence when risk reaches production deploy, compliance, STLoads handoff, export, import, or document workflows.

## Release Blockers

A high-risk Tasks task becomes a release blocker when any required verification is missing, stale, or inconsistent with the current implementation. Release blockers include missing route documentation, failed tests, broken auth, weak CSRF, missing idempotency on mutations, cross-company data exposure, unverified migrations, unsafe rollback, unbounded list/export/import behavior, failed STLoads handoff guardrails, missing audit evidence, missing monitoring owner, failed smoke checks, unresolved compliance risk, or incorrect task lifecycle state.

## Route Impact

Risk labels add no backend route. They govern verification for the Tasks browser workflow and existing route families:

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

A Tasks task marked with `risk: security`, `risk: migration`, `risk: performance`, `risk: external dependency`, `risk: production deploy`, `risk: compliance`, or `risk: data quality` cannot be closed until the required extra verification is recorded, release blockers are resolved, owner evidence is current, and route impact is reflected in `apiroutes.md`.

STLoads remains the loadboard of record. Tasks risk labels may classify Saber TMS task workflow risk from STLoads-origin work, but they must not authorize Tasks workflows to create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
