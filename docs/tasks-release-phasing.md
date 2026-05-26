# Tasks Release Phasing

This document defines Tasks release phasing for the first production release cut scope. It marks what must ship in v1, what blocks release, and what can remain later hardening without weakening core dispatcher workflows.

## scope: v1 required

- Authenticated, company-scoped Tasks table through `GET /api/dashboard/tasks` with dense table, filters, saved views, refresh, pagination, inspector selection, empty/error/loading states, and no demo or placeholder rows.
- Task-owned reads through `GET /api/tasks`, `GET /api/tasks/:id`, `GET /api/tasks/:id/comments`, and `GET /api/tasks/:id/activity` with tenant scope, permissions, pagination, stable errors, and `tasks.v1` contract metadata.
- Task creation and mutation through `POST /api/tasks`, `PATCH /api/tasks/:id`, and `POST /api/tasks/:id/comments` with permissions, CSRF, idempotency where retryable, updated-at concurrency, audit evidence, command/event separation, redaction, and rate limits.
- Dashboard compatibility actions through `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, and `POST /api/dashboard/bulk` until task-owned action routes replace them.
- Task CSV export through `GET /api/dashboard/export?section=tasks` with permission gating, row caps, allowlisted fields, and audit evidence.
- Task import validation through `POST /api/tasks/import/validate` as validation-only bulk intake with row-level errors, `created_count: 0`, no partial unsafe tasks, and audit evidence.
- Observability, monitoring alerts, runbook, feature degradation behavior, multi-tab/multi-user stale update behavior, route documentation, migration safety, and smoke-test evidence for the route family.

## scope: v1 blocker

- Failed tests, including failed tests for task list, detail, create, update, comments, activity, import validation, export, auth, permissions, tenant isolation, audit, CSRF, idempotency, concurrency, rate limiting, or route documentation coverage.
- Missing route documentation; missing route documentation in `apiroutes.md` for any route used by the Tasks tab or task-owned API blocks release.
- Broken auth is a release blocker; broken auth, missing permissions, weak CSRF enforcement, cross-company data exposure, or unsafe operator input must stop release.
- Unverified migrations, missing rollback path, failed query-plan evidence, missing index coverage, or unbounded list/export/import validation behavior.
- Broken `GET /api/dashboard/tasks`, `GET /api/tasks`, `POST /api/tasks`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/comments`, `POST /api/tasks/:id/comments`, `GET /api/dashboard/export?section=tasks`, or `POST /api/tasks/import/validate`.
- Demo data, placeholder records, fabricated comments, fake related loads, verbose training copy, or UI states that hide production failures.
- Missing feature degradation behavior for related load data, comments, or exports.
- Failed local smoke check, failed Code Engine smoke check, missing monitoring owner, missing incident rollback path, or missing production signoff.
- Any task workflow that mutates STLoads board state outside explicit STLoads handoff routes documented under Loads.

## scope: later hardening

- Dedicated task-owned assignment, status, priority, due-date, bulk priority, escalation, SLA, document, link, history, and comment-delete routes that replace dashboard compatibility routes after v1.
- Durable task activity storage beyond the current empty route-owned activity contract.
- Advanced task automation, prioritization models, workload balancing, predictive SLA scoring, and richer queue analytics.
- Noncritical table personalization, additional keyboard accelerators, custom import templates, and deeper workflow BI after core workflows are stable.
- Additional external integrations that are not required for the first production Tasks workflow.

## first production release cut scope

The first production release includes the authenticated `/tasks` table, company-scoped task list/detail/comment/activity reads, task create/update/comment mutations, dashboard compatibility assignment/status/bulk actions, task CSV export, validation-only task import, observability, monitoring, runbook, route documentation, rollback documentation, migration safety checks, and smoke-test evidence.

The first production release excludes later hardening items unless they are already complete and verified without increasing release risk. Any excluded hardening item must leave the v1 workflow usable, auditable, and honest about unavailable capabilities.

## Route Impact

Tasks release phasing adds no backend route. It defines release scope and production gates for existing and planned Tasks route families:

- `GET /api/dashboard/tasks`
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `GET /api/dashboard/export?section=tasks`
- `POST /api/tasks/import/validate`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

STLoads remains the loadboard of record. Tasks release phasing can require STLoads-origin task references, STLoads issue filters, and links to STLoads-related records, but Tasks v1 must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
