# Dashboard Task Dependency Labels

## Scope

Dashboard task dependency labels keep release controls ordered so API prerequisites, migration prerequisites, UI tasks, and operational signoff do not move ahead of required foundations.

## Dependency Map

1. `depends on: dashboard task dependency map`
   - Applies to owner labeling because ownership should follow the approved dependency map.
   - Confirms dashboard release controls are sequenced before production signoff.

2. `depends on: dependency labels`
   - Applies to risk labeling because risk is evaluated against ordered work.
   - Confirms API prerequisites, migration prerequisites, and UI tasks are visible before risk review.

3. `depends on: owner labels`
   - Applies to v1 scope because v1 work needs accountable owners before release selection.
   - Confirms backend, frontend, middleware, database, docs, QA, and DevOps responsibility is visible.

4. `depends on: risk labels`
   - Applies to production blockers because blocker policy must account for migration, security, performance, deploy, and external dependency risk.

5. `depends on: v1 scope`
   - Applies to manual QA credentials because QA policy must be tied to the release scope being tested.

6. `depends on: production blockers`
   - Applies to production signoff because signoff cannot happen while blocker checks are unresolved.

## Route Impact

Dependency labels add no backend route. They govern the existing dashboard release surface:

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

## Validation

Before production signoff, verify that dashboard work follows the dependency map and that route work is not marked complete before its API prerequisites or migration prerequisites are done. UI tasks must not be treated as production ready until the routes they read or mutate are documented in `apiroutes.md` and covered by tests.
