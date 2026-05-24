# Dashboard Production Signoff Checklist

## Scope

Dashboard production signoff checklist records the required approvals before deployment. Release documentation must show the signoff status, evidence, owner, date, and remaining risk for each required approval.

## Engineering Signoff

Engineering signoff confirms:

- Tests pass for frontend, backend, middleware, route contracts, and dashboard document coverage.
- Migrations are applied, tenant-safe, reversible where required, and verified against rollback notes.
- Route contracts are documented in `apiroutes.md`.
- Rollback evidence covers database restore, Code Engine rollback, and last known good image or revision.
- No demo data, placeholder data, broken auth, or cross-company leak remains.

## Ops Signoff

Ops signoff confirms:

- Code Engine revision, registry image, environment variables, and secret manager references are correct.
- Secrets are not present in the repo, logs, screenshots, or release notes.
- Monitoring and alerts cover dashboard availability, auth/session errors, dashboard data failures, refresh failures, exports, health checks, and loadboard handoff failures.
- Smoke tests pass before deployment for the dashboard route surface.
- Rollback owner and rollback command path are known.

## Business Signoff

Business signoff confirms:

- Dispatcher signoff validates core operator workflow correctness.
- Dashboard counts, exceptions, task visibility, exports, and loadboard handoff expectations match production operations.
- Any remaining later hardening item is accepted as not blocking v1.

## Smoke Test Routes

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
GET /api/dashboard/records/:record_kind/:record_id
POST /api/loadboard/stloads/push
```

## Release Rule

Do not deploy until engineering signoff, ops signoff, business signoff, and dispatcher signoff are recorded in release documentation. If any required signoff is missing, the dashboard remains blocked before deployment.
