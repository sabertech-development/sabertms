# Dashboard Release Phasing

## Scope

This document defines the release phases for the production `/dashboard` tab. It keeps v1 production limited to required operator workflow coverage and marks non-v1 work clearly so dashboard delivery does not turn into an unbounded backlog.

## Phase Rules

Every dashboard task must be labeled as one of:

- V1 production
- V1 hardening
- Later enhancements

Any task without a phase label is a release blocker until it is classified. Any task that adds a route family, migration, external dependency, or Code Engine operational requirement must include rollback notes before release.

## V1 Production

Goal:
Ship the minimum complete operator dashboard that is correct, company scoped, permission safe, and useful for daily dispatch and operations work.

Required operator workflow:

- Sign in and land on `/dashboard` with authenticated company context.
- See company-scoped Summary metrics from `GET /api/dashboard` and `GET /api/dashboard/summary`.
- Work the Load Console from `GET /api/dashboard` and `GET /api/dashboard/loads`.
- Filter, sort, page, and inspect load rows without demo data or placeholder data.
- See document, accounting, tracking, message, loadboard, owner, and updated indicators only when permitted.
- Open selected records through `GET /api/dashboard/records/:record_kind/:record_id`.
- Create tasks from selected load, exception, activity, and operational-health records through `POST /api/dashboard/actions/create-task`.
- Assign selected load, task, and exception records through `POST /api/dashboard/actions/assign`.
- Push eligible loads to STLoads through `POST /api/dashboard/actions/push-loadboard`.
- Use My Work from `GET /api/dashboard/tasks`.
- Use Exceptions from `GET /api/dashboard/exceptions`.
- Use Activity from `GET /api/dashboard/activity`.
- Use admin-only Operational Health from `GET /api/dashboard/health`.
- Save and restore dashboard preferences through `GET /api/dashboard/preferences` and `PUT /api/dashboard/preferences`.
- Refresh dashboard sections through `POST /api/dashboard/refresh`.

V1 production route family:

- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/health`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/actions/push-loadboard`
- `POST /api/dashboard/refresh`

V1 production includes only required saved layout behavior that already supports operator workflow. Optional layout library features are non-v1 unless they block daily use.

V1 production is blocked by:

- Failed workspace tests.
- Missing `apiroutes.md` route evidence.
- Missing migration rollback notes.
- Unverified auth, permission, CSRF, rate-limit, audit, or company-scope behavior.
- Demo data, placeholder data, or fabricated records.
- Broken dashboard scroll axes on desktop or mobile.
- Failed local smoke test.
- Failed Code Engine smoke test after deployment.

## V1 Hardening

Goal:
Improve production confidence after the v1 operator workflow is correct.

V1 hardening includes:

- Load testing for initial load, refresh, filters, pagination, selected-record hydration, and export.
- Browser support matrix verification.
- Accessibility target verification.
- Monitoring and alert thresholds for route errors, latency, stale data, loadboard failures, and database failures.
- Incident response runbook.
- Post-deploy smoke checklist.
- Data quality checks.
- Contract tests for dashboard.v1 route drift.
- Pagination consistency checks across dashboard sections.
- Additional retention and export controls where they touch dashboard data.

V1 hardening may change route behavior only when the change preserves v1 production workflows and is documented in `apiroutes.md`.

## Later Enhancements

Goal:
Add higher-order workflow improvements after v1 production and v1 hardening are stable.

Later enhancements include:

- Advanced user-customized dashboards beyond the required production layout.
- Predictive operations scoring.
- Additional bulk workflow modes beyond required assignment, status, and task creation flows.
- Expanded analytics panels.
- Richer collaboration surfaces.
- New external integrations not required for Saber TMS and STLoads daily operation.
- Nonessential visual flourishes.

Later enhancements are non-v1 by default and must not block v1 production unless the user explicitly promotes them.

## Migration Phasing

V1 production migrations must be idempotent, reversible, and documented in `docs/dashboard-migrations.md` with rollback SQL in `docs/migration-rollbacks/`.

V1 hardening migrations may add indexes, telemetry tables, or verification metadata when they are safe and reversible.

Later enhancement migrations must not ship in the v1 production deployment window unless they are required to protect existing production data.

## Code Engine Phasing

V1 production Code Engine deployment must use the known registry flow and pass a smoke test for `/`, `/login`, `/dashboard`, `GET /api/auth/session`, and the core `GET /api/dashboard` route.

V1 hardening may add monitoring, alerting, and operational checks after the v1 route family is stable.

Later enhancements must not change Code Engine deployment mechanics without a separate rollback plan.

## Non-V1 Marker

Any task outside V1 production must include `non-v1` in its task notes or implementation documentation. If a task is partly v1 and partly non-v1, split the task before implementation.

## Release Gate

Before v1 production release, verify:

- All v1 production route families pass local tests.
- `apiroutes.md` matches current route behavior.
- `dashboard.md` has no unfinished v1 production blocker above hardening work.
- Migrations and rollback notes are present.
- Local verification passes.
- Code Engine smoke test plan is ready.

V1 hardening and later enhancements must not hide unresolved v1 production blockers.
