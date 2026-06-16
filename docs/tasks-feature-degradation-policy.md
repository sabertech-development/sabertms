# Tasks Feature Degradation Policy

Tasks feature degradation policy keeps unaffected task workflows usable when an optional dependency or section route is unavailable.

Degraded sections must keep unaffected task workflows usable.

All scoped degradation states preserve table rows, preserve selected task, preserve filters, preserve pagination, and preserve inspector context when usable task rows already exist.

`GET /api/tasks/degradation-policy` returns the backend-owned policy contract with `contract_version`, `policy_version`, dependency rows, degraded states, plain-English operator messages, retry labels, disabled actions, fallback loading behavior, permission-safe errors, and observability signals.

## Notifications Unavailable

Notifications unavailable means task work can continue while notification delivery or preferences are unavailable.

Affected routes:

- `GET /api/tasks/notifications`
- `GET /api/tasks/notification-preferences`
- `PUT /api/tasks/notification-preferences`
- `POST /api/tasks/notifications/run-due`

Behavior:

- Surface machine state `task_notifications_unavailable`.
- Disable notification preferences and send-notification actions only.
- Keep task list, detail, comments, attachments, calendar, saved views, and updates usable.
- Retry scope is `Retry notifications`.

## Related Load Data Unavailable

Related load data unavailable means the task row is still usable, but the linked load, document, invoice, or STLoads-related snapshot cannot be hydrated or opened for the current operator.

Affected routes:

- `GET /api/dashboard/tasks`
- `GET /api/tasks`
- `GET /api/tasks/:id`
- `/loads/:load_id`
- `/documents/:document_id`
- `/invoices/:invoice_id`
- `/load-boards/stloads/:record_id`

Behavior:

- Surface machine state `related_load_unavailable` or a section-scoped related entity unavailable state.
- Mark only the Related inspector section unavailable.
- Keep task list reads, task detail reads, task updates, assignment/status compatibility actions, comments, activity, and export workflows usable when their own routes remain healthy.
- Preserve table rows, preserve selected task, preserve filters, preserve pagination, and preserve inspector context.
- Retry scope is `Retry related load`.

## Comments Unavailable

Comments unavailable means task records remain usable but the comment section cannot list or create comments.

Affected routes:

- `GET /api/tasks/:id/comments`
- `POST /api/tasks/:id/comments`
- `GET /api/tasks/:id`
- `GET /api/dashboard/tasks`

Behavior:

- Surface machine state `task_comments_unavailable` or the existing comments route error when the comments store, migration, or route dependency fails.
- Mark only the Comments inspector section unavailable.
- Preserve any local draft comment until the operator discards it or the comment route succeeds.
- Keep task list, task detail, task update, assignment/status compatibility actions, activity, and export workflows usable when their own routes remain healthy.
- Preserve table rows, preserve selected task, preserve filters, preserve pagination, and preserve inspector context.
- Retry scope is `Retry comments`.

## Exports Unavailable

Exports unavailable means CSV generation or export audit persistence is unavailable while the task workspace remains usable.

Affected routes:

- `GET /api/dashboard/export?section=tasks`
- `GET /api/dashboard/tasks`
- `GET /api/tasks`

Behavior:

- Surface machine state `task_export_unavailable` or the existing export route error when CSV generation, audit write, or export dependency fails.
- Disable only export controls with terse unavailable copy.
- Keep task list, task detail, task update, assignment/status compatibility actions, comments, activity, filtering, saved views, refresh, and inspector workflows usable when their own routes remain healthy.
- Preserve table rows, preserve selected task, preserve filters, preserve pagination, and preserve inspector context.
- Retry scope is `Retry export`.

## Search Unavailable

Search unavailable means full-text/global search is degraded while already loaded queues and direct task routes remain usable.

Affected routes:

- `GET /api/search`
- `GET /api/tasks?q={query}`
- `GET /api/dashboard/tasks`

Behavior:

- Surface machine state `task_search_unavailable`.
- Disable global search and saved-search apply actions.
- Use fallback loading from the default task queue, selected task, and existing local filters when available.
- Preserve table rows, preserve selected task, preserve filters, preserve pagination, and preserve inspector context.
- Retry scope is `Retry search`.

## Attachments Unavailable

Attachments unavailable means task details remain usable while file upload, download, or removal is disabled.

Affected routes:

- `GET /api/tasks/:id/attachments`
- `POST /api/tasks/:id/attachments`
- `GET /api/tasks/:id/attachments/:attachment_id/download`
- `DELETE /api/tasks/:id/attachments/:attachment_id`

Behavior:

- Surface machine state `task_attachments_unavailable`.
- Disable upload, download, and remove attachment controls.
- Keep comments, activity, updates, assignment, and status changes usable.
- Retry scope is `Retry attachments`.

## Saved Views Unavailable

Saved views unavailable means saved view load or persistence is degraded while current task filters remain usable.

Affected routes:

- `GET /api/tasks/saved-views`
- `PUT /api/tasks/saved-views`
- `DELETE /api/tasks/saved-views/:view_id`

Behavior:

- Surface machine state `task_saved_views_unavailable`.
- Disable save view, apply saved view, and delete saved view actions.
- Use fallback loading from default queue plus currently active unsaved filters.
- Retry scope is `Retry saved views`.

## Calendar Unavailable

Calendar unavailable means calendar visualization is degraded while queue and detail views remain usable.

Affected routes:

- `GET /api/tasks/calendar`

Behavior:

- Surface machine state `task_calendar_unavailable`.
- Disable open calendar and calendar reschedule actions.
- Use fallback loading through list due-date filters and preserve selected task context.
- Retry scope is `Retry calendar`.

## Webhook Publishing Degraded

Webhook publishing degraded means outbound event publishing is delayed or degraded while committed task mutations remain local, audited, and visible.

Affected dependencies:

- `task_event_outbox`
- outbound event publishing worker
- integration delivery layer

Behavior:

- Surface machine state `task_webhook_publishing_degraded`.
- Disable replay event and force publish event actions unless an authorized recovery route exists.
- Keep task mutations available and record outbox/audit evidence without exposing provider payloads.
- Retry scope is `Retry event publishing`.

## Linked Source Fetches Unavailable

Linked source fetches unavailable means task rows remain usable while related load, tracking, document, invoice, EDI/Tender, Load Boards, LTL, or accounting source hydration is unavailable.

Affected routes:

- `GET /api/tasks/:id`
- `GET /api/tasks/loads/:load_id/tasks`
- `GET /api/tasks/documents/:document_id/tasks`
- linked source browser routes

Behavior:

- Surface machine state `related_load_unavailable` or a more specific source section state.
- Disable open linked source and sync linked source actions until the dependency recovers.
- Mark only related-source sections unavailable and preserve task detail.
- Retry scope is `Retry related source`.

## Production Rules

- Degradation must be section-scoped whenever usable task rows already exist.
- Initial hard failure may show `Tasks unavailable` only when no usable rows exist.
- Error messages must not expose SQL, stack traces, credentials, tokens, cookies, connection strings, database hostnames, raw provider payloads, or STLoads internals.
- Retry controls must target the failed dependency, not the whole workspace, when table rows remain usable.
- Disabled actions must be scoped to the degraded dependency and must not hide unrelated safe actions.
- Fallback loading must use existing rows, default queues, direct task reads, or route-owned filters; it must not synthesize fake task rows.
- Observability must record `tasks_degraded_dependency_total`, `tasks_disabled_action_total`, `tasks_degraded_retry_total`, and `tasks_permission_safe_error_total`.
- Permission-safe errors must use terse machine states and must not disclose hidden route existence beyond the operator's normal permissions.
- Release is blocked if notifications, export, search, attachments, saved views, calendar, webhook publishing, linked source fetches, related load, comments, or export failure blanks unrelated Tasks workflows.
- Release is blocked if unavailable sections synthesize fake task rows, fake comments, fake related loads, or fake STLoads records.

STLoads remains the loadboard of record. Tasks degradation behavior may show STLoads-origin task references and unavailable related-link states, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
