# Tasks dependency map

Tasks dependency map defines cross-area prerequisites for the enterprise Tasks workflow. STLoads remains the loadboard of record; dependency mapping may reference STLoads-origin task work, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Route impact

This document adds no runtime route. No new backend route is introduced for the dependency map; it governs release readiness, implementation tracker labeling, and route ownership review for existing Saber TMS routes.

Covered route families:

- `GET /api/auth/session`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `GET /api/tasks/:id/activity`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/documents`
- `GET /api/tracking`
- `GET /api/accounting`
- `GET /api/dashboard/health`

No new STLoads route and no STLoads mutation is introduced.

## Dependency labels

Keep dependency labels visible in the implementation tracker. Every Tasks work item that depends on another product area must show the stable label, dependency owner, blocker state, route family, and last-reviewed date.

Required labels:

- `depends on: loads` for Loads references, load detail links, closeout blockers, load follow-ups, and load-owned route evidence.
- `depends on: documents` for document follow-ups, attachment evidence, POD/rate confirmation/BOL/invoice document readiness, and document route availability.
- `depends on: tracking` for tracking stale tasks, ETA risk, location missing, carrier updates, and tracking event freshness.
- `depends on: accounting` for invoice, settlement, billing hold, margin review, payment issue, and accounting permission gates.
- `depends on: loadboards` for STLoads-origin issues, loadboard reconciliation, publish/withdraw context, and any loadboard-owned handoff route.
- `depends on: auth` for authentication, permission policy, CSRF, tenant scope, session state, and role gating.
- `depends on: notifications` for in-app notifications, mentions, assignment notifications, escalation delivery, and external notification channels.
- `depends on: database migrations` for task tables, indexes, comments, attachments, templates, recurrence schedules, notifications, dependencies, audit storage, and rollback notes.
- `depends on: external integrations` for provider state, customer/carrier systems, email/SMS/webhook delivery, EDI handoffs, and third-party health evidence.

## V1 blocker rules

Mark a dependency as a v1 release blocker when the Tasks workflow cannot meet production behavior without it.

V1 release blocker dependencies include:

- missing auth, permission, CSRF, or tenant isolation coverage
- missing task list, detail, comment, activity, mutation, export, or health route evidence
- missing migration, rollback, query-plan, or backup-restore evidence
- unavailable Loads, Documents, Tracking, Accounting, Loadboards, notifications, or external integration route contracts required for a v1 workflow
- STLoads handoff ambiguity, unsafe loadboard mutation, or missing loadboard-of-record boundary
- visual contract gaps where `/tasks` would need browser-invented rows, placeholder dependency state, or unverified related entity data
- ownerless route contracts or workflow ownership gaps

Nonblocking dependencies may remain hardening or later work only when the required v1 operator workflow still renders with backend-owned data, route-owned empty/degraded states, and documented risk acceptance.

## Implementation tracker

The implementation tracker must show dependency labels visible beside each Tasks item, not hidden in notes. Each row should include:

- task id or work item id
- dependency label
- dependency owner
- owning workflow
- route family
- blocker state
- v1 release blocker flag
- evidence link
- last-reviewed date
- next review trigger

The tracker must not treat UI work as production ready until backend route contracts, permissions, tenant scope, data ownership, route documentation, tests, and degradation behavior are complete for the dependencies it reads or mutates.

## Change control

Update dependencies when route contracts or workflow ownership changes.

A route contract change includes a new route, removed route, changed method, changed request body, changed response envelope, changed permission, changed CSRF rule, changed tenant-scope rule, changed rate limit, changed audit operation, changed export/redaction behavior, or changed route owner.

A workflow ownership change includes moving ownership between Tasks, Loads, Documents, Tracking, Accounting, Loadboards, auth, notifications, database migrations, or external integrations. The dependency map must be reviewed before the work item can move to production-ready.

## Visual and STLoads boundary

The `/tasks` workspace must keep compact enterprise task rows, stable filters, backend-owned related entity state, and route-owned empty/degraded states. Dependency labels may explain why a task row or inspector section is blocked, but browser code must not invent related Loads, Documents, Tracking, Accounting, Loadboards, notification, migration, or external integration state.

STLoads remains the loadboard of record. Tasks dependency mapping may identify STLoads-related prerequisites, but it does not authorize local Tasks workflow to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit loadboard-owned handoff routes documented under Loads.
