# Tasks final production acceptance gate

This gate is the final release decision for the `/tasks` workspace after production readiness review and signoff evidence are recorded. It adds no backend route and no API route; it blocks release until every checklist item has current owner, route-family, and verification evidence.

## Required routes

```text
/tasks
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

## Blocking checklist

Release is blocked unless the acceptance record includes:

- route documentation for every Tasks browser, task-owned, dashboard compatibility, import, export, comments, activity, notification, attachment, retention, and governance route family.
- permission tests for permitted users, denied users, admin fallback, company scope, read, create, update, assign, comment, export, bulk, notification, attachment, archive, and dashboard compatibility routes.
- smoke coverage for authenticated `/tasks`, unauthenticated rejection, session, dashboard task list, task-owned list, create, detail, update, comments, activity, export, and bulk workflows.
- export verification for filters, file content, permission denial, audit rows, empty exports, row caps, error copy, and no cross-company or demo-row leakage.
- audit verification for create, update, assign, status, comment, activity, import, export, bulk, archive, restore, retention, notification, and failure audit events.
- notification verification for preference, delivery, suppressed recipient, retry, failure, and audit evidence.
- no demo rows outside approved demo accounts in normal tenant reads, exports, details, queues, comments, activity, empty states, errors, degraded states, or smoke evidence.
- no raw API labels, route names, JSON labels, placeholder implementation text, or developer-only copy visible to operators.
- no broken navigation for source links, related records, inspector links, command links, empty states, or permission-hidden actions.
- no inaccessible controls for keyboard, focus, aria labels, disabled states, loading states, contrast, and tablet touch targets.
- no failed permitted-user routes across the required Tasks route matrix.

## Acceptance evidence

The final acceptance packet must include desktop and tablet layouts with evidence for the table, command bar, filters, inspector, queue views, detail views, source navigation, bulk actions, exports, and audit events. It must also include empty states, loading states, error states, queue views, detail views, source navigation, bulk actions, exports, and audit events for the happy path, denied path, failure path, and degraded path where applicable.

## Release rule

Release is blocked if any checklist item is missing, stale, assigned to no owner, lacking route-family evidence, or contradicted by a failed permitted-user route. Release is also blocked by any raw API label, broken navigation path, inaccessible control, unverified export, missing audit event, missing notification evidence, demo row outside approved demo accounts, or incomplete desktop and tablet layouts evidence.

STLoads remains the loadboard of record. This gate can approve Saber TMS task workflow readiness only; it must not authorize Tasks workflows to create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
