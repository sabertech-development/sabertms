# Tasks v1 cut line

Tasks v1 cut line separates required production scope from later enterprise hardening for the first production release of the Tasks tab. STLoads remains the loadboard of record; the cut line may classify STLoads-origin task follow-up work, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This document adds no runtime route. No new backend route is introduced for the v1 cut line; it classifies work against existing task, dashboard compatibility, import validation, export, and health routes.

Covered routes:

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
- `GET /api/dashboard/health`

No new STLoads route and no STLoads mutation is introduced.

## Cut-line labels

Every Tasks tab item must carry one visible label:

- `scope: v1` for work required to operate the production Tasks workflow.
- `scope: v1 blocker` for work that blocks release until completed or explicitly reclassified.
- `scope: hardening` for later enterprise hardening that improves resilience, coverage, governance, or operations without weakening v1.
- `scope: later` for non-v1 enhancements that do not block the first production release.

The label must remain visible during implementation and release planning in the implementation tracker, release checklist, and production readiness review. It must not be buried in prose-only notes.

## Required production scope

Required production scope includes:

- authenticated company-scoped task list, detail, comments, activity, create, update, export, import validation, and health evidence
- permission policy, CSRF, rate limiting, idempotency, tenant isolation, audit, redaction, and stale-write behavior
- compact Tasks table, route-owned empty states, route-owned error states, and backend-owned rows in the visual contract
- route documentation in `apiroutes.md`
- migration safety, rollback evidence, backup/restore evidence, monitoring, runbook, smoke checks, and production signoff
- STLoads boundary verification wherever tasks reference STLoads-origin work

No backend-owned route may be marked later when the v1 operator workflow reads it, mutates it, audits it, exports it, or depends on it for safe degraded behavior.

## Blocker approval

Require explicit approval before moving a blocker out of v1.

A `scope: v1 blocker` item may move to `scope: hardening` or `scope: later` only when all approvals are recorded:

- business owner approval
- engineering owner approval
- release owner approval

The approval record must name the blocker, current route contract, affected workflow ownership, accepted risk, compensating control, date, and reviewer. Any blocker tied to auth, tenant scope, migration safety, export redaction, audit evidence, rollback, production signoff, visual contract correctness, or STLoads safety must remain a v1 blocker unless the approval states why v1 remains production-safe.

No STLoads boundary item may be moved out of v1 when the item protects the loadboard-of-record separation or prevents Tasks from mutating STLoads board records.

## Hardening and later scope

Later enterprise hardening may include deeper automation, richer analytics, advanced bulk workflow controls, dedicated task-owned routes that replace dashboard compatibility routes, durable history expansions, expanded supervisor review automation, and noncritical personalization.

Hardening and later work must not hide unresolved v1 blockers. Excluded work must leave the v1 workflow usable, auditable, route-documented, test-covered, and honest about unavailable capabilities.

## Change control

Re-review the cut line whenever a route contract or workflow ownership changes.

A route contract change includes any changed method, path, permission, CSRF rule, request body, response envelope, pagination behavior, redaction rule, audit operation, rate-limit tier, idempotency behavior, tenant-scope behavior, or route owner.

A workflow ownership change includes any move between Tasks, Loads, Documents, Tracking, Accounting, Loadboards, auth, notifications, database migrations, external integrations, or release operations.

## Visual and STLoads boundary

The `/tasks` visual contract stays enterprise-grade: compact rows, stable controls, backend-owned data, route-owned empty/error states, and no browser-invented tasks, dependency rows, blockers, or STLoads states.

STLoads remains the loadboard of record. The cut line must keep STLoads separation visible and must not authorize Tasks workflow to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes documented under Loads.
