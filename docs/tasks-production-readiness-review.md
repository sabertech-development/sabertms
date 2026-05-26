# Tasks production readiness review

This review is the release gate for the `/tasks` workspace and task-owned API surface. It adds no backend route. The Tasks tab is not production ready until every item below has current evidence in release documentation.

## Required outcome

- Verify no demo data or placeholder records appear in the task table, inspector, comments, activity, links, assignment history, SLA sections, exports, imports, smoke checks, or degraded states.
- Verify all routes are documented in `apiroutes.md`, including task-owned APIs, dashboard compatibility actions, exports, import validation, comments, activity, templates, recurrence, notifications, attachments, related workflow routes, smoke routes, and rollback/governance entries.
- Verify tests, smoke checks, tenant isolation, permissions, observability, and rollback are complete.
- Require signoff before the Tasks tab is considered production ready.

## Route evidence

The readiness review must include route evidence for:

```text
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

## Evidence checklist

- Tests: backend, frontend, middleware, route contracts, task comments, task activity, import validation, exports, queue workflows, and smoke coverage pass from fresh verification output.
- Smoke checks: authenticated `/tasks`, task list, task-owned list, create, assign, comment, complete, reopen, export, and unauthenticated rejection are recorded without credentials or customer-sensitive data.
- Tenant isolation: company-scoped reads and mutations reject cross-company task ids without leaking titles, comments, attachments, notifications, audit payloads, source references, or STLoads-origin metadata.
- Permissions: read, create, update, assign, comment, export, bulk, templates, recurrence, notification, attachment, escalation, archive, admin, and dashboard compatibility paths are enforced.
- Observability: structured logs, metrics, alert owners, thresholds, response steps, runbook links, and post-deploy monitoring are recorded for task availability, auth, list, mutation, comments, activity, import, export, queue, and dependency failures.
- Rollback: migration rollback or forward-fix evidence, database restore point, last known good Code Engine revision, rollback owner, command path, and post-rollback smoke expectations are recorded.
- Route documentation: `apiroutes.md` includes every touched route family and governance entry.
- Visual contract: the dense enterprise TMS table, command bar, filters, inspector, empty/error/loading/stale/permission states, keyboard behavior, and responsive layout remain usable without marketing copy, toy data, or placeholder business rows.

## Signoff

The readiness review requires engineering signoff, ops signoff, dispatcher signoff, and business signoff. Each signoff must include owner, date, evidence links, affected route families, remaining risk, and explicit readiness decision.

If any signoff is missing, stale, or lacks route evidence, the release is release blocked. If any production blocker remains open, the release is release blocked. If any route documentation, smoke evidence, tenant isolation evidence, permission evidence, observability evidence, rollback evidence, or no-placeholder evidence is missing, the release is release blocked.

STLoads remains the loadboard of record. This readiness review may approve local Saber TMS task workflow readiness only; it must not authorize Tasks workflows to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
