# Tasks disaster recovery validation

Tasks disaster recovery validation verifies Saber TMS task workflow behavior after database restore, Code Engine rollback, or recovery drill. STLoads remains the loadboard of record; task recovery validation may reference STLoads-origin task context but must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Recovery record

Record these values before validation starts:

- Database backup identifier.
- Restore point timestamp.
- Validation environment.
- Source database and target database.
- Last known good Code Engine revision.
- last known good image digest.
- Recovery owner.
- Production signoff owner.
- Recovery drill or incident identifier.
- recovery gaps.

## Recovery targets

Define the recovery time target and recovery point target before production readiness review.

Minimum targets for v1 planning:

- recovery time target: restore the task workflow to a validated operator-ready state inside the approved incident window.
- recovery point target: identify the maximum acceptable task data loss window and record all missing writes inside the restore gap.
- restore validation before production readiness signoff: production signoff is blocked until the validation owner records route evidence, data-class evidence, and unresolved recovery gaps.

The accepted targets must be owned by engineering, operations, and the business signoff owner before production release.

## Database restore validation

After restoring the database backup in a validation environment, verify these task-owned data classes:

- tasks.
- comments.
- attachments.
- notifications.
- audit logs.
- templates.
- recurrence schedules.
- queue settings.

Required route checks:

- Verify session scope through `GET /api/auth/session`.
- Verify task list through `GET /api/tasks`.
- Verify task detail through `GET /api/tasks/:id`.
- Verify comments through `GET /api/tasks/:id/comments`.
- Verify activity and audit evidence through `GET /api/tasks/:id/activity`.
- Verify safe task creation through `POST /api/tasks` only when the validation environment allows writes.
- Verify safe task update through `PATCH /api/tasks/:id` only when the validation environment allows writes.
- Verify comment creation through `POST /api/tasks/:id/comments` only when the validation environment allows writes.
- Verify escalation guardrails through `POST /api/tasks/:id/escalations` only when the validation environment allows writes.
- Verify export permission and audit behavior through `GET /api/dashboard/export?section=tasks`.
- Verify admin health visibility through `GET /api/dashboard/health`.

Validation must use real company-scoped records from the restored database. No demo records, placeholder records, browser-invented rows, or cross-company fixtures may be used.

## Tenant isolation and visual contract

Tenant isolation must be rechecked after every restore. Restored task rows, comments, attachments, notifications, audit logs, templates, recurrence schedules, and queue settings must remain scoped to the authenticated company.

The `/tasks` workspace must keep the enterprise visual contract during recovery validation: compact task table, backend-owned rows, route-owned empty states, durable source links, stable filters, and no placeholder recovery rows. Recovery drills must not use client-side fabricated task data to satisfy acceptance evidence.

## Code Engine rollback validation

After Code Engine rollback:

- Confirm traffic is on the recorded Last known good Code Engine revision.
- Confirm the active container matches the recorded last known good image digest.
- Verify `/`, `/login`, and `/tasks` render without stack traces.
- Verify `GET /api/auth/session` returns the expected authenticated or unauthenticated contract.
- Verify `GET /api/tasks`, `GET /api/tasks/:id`, and `GET /api/tasks/:id/activity` return safe company-scoped responses.
- Verify `GET /api/dashboard/export?section=tasks` remains permission-gated, capped, redacted, and audited.
- Verify rollback does not expose demo records, placeholders, credentials, tokens, stack traces, or cross-company task data.

## Disaster recovery procedure and evidence

The disaster recovery procedure and evidence packet must include:

- backup identifier and restore point.
- RTO/RPO target approval.
- task list, detail, comment, attachment, notification, audit, template, recurrence, and queue-setting evidence.
- route response evidence for every covered read and allowed mutation route.
- export permission and redaction evidence.
- tenant isolation evidence.
- Code Engine rollback evidence.
- STLoads boundary evidence.
- recovery gaps with owner, severity, affected company, affected route, affected data class, business impact, and accepted-risk or remediation note.

Production signoff is blocked until restore validation before production readiness signoff is complete and every recovery gap has an owner and disposition.

## Route impact

This document adds no backend route. No new backend route is introduced for task disaster recovery validation; it uses existing task, dashboard, auth, health, and export routes.

Covered routes:

- `GET /api/auth/session`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/comments`
- `GET /api/tasks/:id/activity`
- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/:id/comments`
- `POST /api/tasks/:id/escalations`
- `GET /api/dashboard/export?section=tasks`
- `GET /api/dashboard/health`

No new STLoads route and no STLoads mutation is introduced.
