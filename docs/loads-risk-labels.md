# Loads Risk Labels

## Scope

Loads risk labels identify high-risk production work before release signoff. They keep security, migration, performance, external dependency, production deploy, compliance, and data quality risk visible while Loads tasks are completed.

Every task that touches a high-risk area must keep its label current when implementation scope changes. Risk labels determine release blockers and the extra verification required before a task can close.

## Required Labels

- `risk: security`
  - Applies when a task touches authentication, authorization, CSRF, session behavior, credential handling, export controls, tenant isolation, or cross-company visibility.
- `risk: migration`
  - Applies when a task depends on schema state, index changes, rollback evidence, restore behavior, backfills, retention cleanup, or migration ordering.
- `risk: performance`
  - Applies when a task affects Loads list latency, detail hydration, export volume, table rendering, pagination, polling, query plans, or Code Engine resource pressure.
- `risk: external dependency`
  - Applies when a task depends on STLoads, managed PostgreSQL availability, registry availability, document storage, email/EDI intake, or third-party APIs.
- `risk: production deploy`
  - Applies when a task affects Code Engine revisions, public registry image flow, environment variables, secrets, smoke checks, rollback, or post-deploy monitoring.
- `risk: compliance`
  - Applies when a task touches retention, legal hold, audit trails, customer or carrier documents, financial evidence, export controls, or regulatory records.
- `risk: data quality`
  - Applies when a task changes load creation, duplicate detection, status lifecycle, required references, customer/carrier identity, location normalization, rate data, or STLoads reconciliation.

## Extra Verification

High-risk Loads tasks require extra verification before completion:

1. Route contract coverage for every affected Loads API.
2. Backend or frontend tests for changed behavior.
3. Route ledger entry in `apiroutes.md`.
4. Tenant isolation evidence for `risk: security`, `risk: compliance`, and `risk: data quality`.
5. Query-plan or load-test evidence for `risk: performance`.
6. Rollback or forward-fix evidence for `risk: migration` and `risk: production deploy`.
7. Dependency-failure evidence for `risk: external dependency`.
8. Manual QA or smoke evidence when risk reaches production deploy, compliance, STLoads handoff, or document workflows.

## Release Blockers

A high-risk Loads task becomes a release blocker when any required verification is missing, stale, or inconsistent with the current implementation. Release blockers include missing route documentation, failed tests, broken auth, cross-company data exposure, unverified migrations, unsafe rollback, failed STLoads handoff, missing document evidence, incorrect load status, failed smoke checks, or unresolved compliance risk.

## Route Impact

Risk labels add no backend route. They govern verification for existing and planned Loads route families:

```text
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
```

## Release Rule

A Loads task marked with `risk: security`, `risk: migration`, `risk: performance`, `risk: external dependency`, `risk: production deploy`, `risk: compliance`, or `risk: data quality` cannot be closed until the required extra verification is recorded, release blockers are resolved, and route impact is reflected in `apiroutes.md`.
