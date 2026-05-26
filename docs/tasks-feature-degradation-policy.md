# Tasks Feature Degradation Policy

Tasks feature degradation policy keeps unaffected task workflows usable when an optional dependency or section route is unavailable.

Degraded sections must keep unaffected task workflows usable.

All scoped degradation states preserve table rows, preserve selected task, preserve filters, preserve pagination, and preserve inspector context when usable task rows already exist.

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

## Production Rules

- Degradation must be section-scoped whenever usable task rows already exist.
- Initial hard failure may show `Tasks unavailable` only when no usable rows exist.
- Error messages must not expose SQL, stack traces, credentials, tokens, cookies, connection strings, database hostnames, raw provider payloads, or STLoads internals.
- Retry controls must target the failed dependency, not the whole workspace, when table rows remain usable.
- Release is blocked if related load, comments, or export failure blanks unrelated Tasks workflows.
- Release is blocked if unavailable sections synthesize fake task rows, fake comments, fake related loads, or fake STLoads records.

STLoads remains the loadboard of record. Tasks degradation behavior may show STLoads-origin task references and unavailable related-link states, but it must not create, publish, withdraw, close, requeue, or otherwise mutate STLoads board records.
