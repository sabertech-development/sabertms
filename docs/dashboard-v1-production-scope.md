# Dashboard V1 Production Scope

## Scope

Dashboard v1 production scope separates work that must block the first production release from later hardening. Non-v1 work is not a release blocker unless it exposes a safety issue such as broken auth, cross-company data exposure, failed migrations, or failed rollback.

## Scope Labels

- `scope: v1 required`
  - Required before the dashboard can be treated as production capable.
  - Applies to auth, tenant isolation, route contracts, migrations, rollback, core operator workflows, and route documentation.
- `scope: v1 release blocker`
  - Must stop release until resolved.
  - Applies to failed tests, missing route docs, unverified migrations, demo data, broken auth, cross-company leaks, failed Code Engine smoke tests, unresolved credential exposure, and missing signoff.
- `scope: later hardening`
  - Can follow the first production release when it is not a safety issue.
  - Applies to additional reporting, non-critical UX tuning, workflow analytics, and deeper automation after v1.

## V1 Required Routes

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

A v1 required task is production complete only when tests pass, `apiroutes.md` records every affected route, production blockers are cleared, QA credential policy is followed, and signoff evidence is captured. Later hardening must not block v1 unless the work uncovers a safety issue.
