# Tasks Redaction Policy

## Scope

Tasks sensitive data redaction applies to task records, task comments in `task_comments`, future activity events, exports, audit rows, structured logs, and browser-rendered task inspector sections.

The policy protects credentials, restricted notes, contact data, financial data, and sensitive related entity fields before data is written to audit filters, surfaced in unauthorized responses, displayed to operators without permission, or exported.

STLoads remains the loadboard of record. Redaction protects Saber TMS task workflow data and does not publish, withdraw, close, requeue, or otherwise mutate STLoads board records.

## Sensitive Classes

Credentials:

- Examples: passwords, bearer tokens, API keys, session ids, cookies, authorization headers, shared secrets, OAuth values, and webhook secrets.
- Redaction: always `[redacted]` in task audit filters, structured logs, comments, activity details, related links, assignment reasons, escalation reasons, and route error details.
- Affected routes: `POST /api/tasks`, `PATCH /api/tasks/:id`, `POST /api/tasks/:id/comments`, `GET /api/tasks/:id/comments`, and `GET /api/tasks/:id/activity`.

Restricted notes:

- Examples: internal notes, restricted notes, legal notes, claim strategy, billing dispute notes, settlement notes, and security review notes.
- Redaction: `[redacted]` unless the route and UI section have an explicit admin or future restricted-note permission.
- Affected routes: `GET /api/tasks`, `GET /api/tasks/:id`, `GET /api/tasks/:id/comments`, `POST /api/tasks/:id/comments`, `GET /api/tasks/:id/activity`, and dashboard compatibility task routes.

Contact data:

- Examples: email addresses, phone numbers, driver contact values, customer contact values, carrier contact values, after-hours contact values, and related person identifiers.
- Redaction: `[redacted]` in task audit filters and logs unless a route explicitly needs contact data for an authorized operator workflow. Unauthorized responses must not expose contact data through task summaries, comments, related records, activity rows, or error details.
- Affected routes: `GET /api/tasks`, `GET /api/tasks/:id`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/comments`, and `GET /api/tasks/:id/activity`.

Financial data:

- Examples: customer rate, carrier cost, revenue, margin, invoice totals, billing amounts, accessorial amounts, payment notes, bank references, and settlement values.
- Redaction: `[redacted]` in task audit filters, logs, unauthorized task responses, comments, activity rows, related snapshots, and exports unless the route is explicitly accounting-permissioned and allowlisted.
- Affected routes: `GET /api/tasks`, `GET /api/tasks/:id`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/activity`, and `GET /api/dashboard/export?section=tasks`.

Sensitive related entity fields:

- Examples: invoice totals, claim details, document restricted notes, message body fragments, load internal notes, customer contact fields, carrier compliance notes, STLoads sync provider payloads, and accounting references.
- Redaction: `[redacted]` before related values enter task audit filters, structured logs, unauthorized responses, activity details, or browser inspector related-record sections.
- Affected routes: `GET /api/tasks`, `GET /api/tasks/:id`, `PATCH /api/tasks/:id`, `GET /api/tasks/:id/activity`, and planned related entity task routes.

## Audit Filters And Logs

Task audit filters are sanitized before persistence to `search_audit_log`. Current task audit-producing routes are:

- `POST /api/tasks`
- `PATCH /api/tasks/:id`
- `POST /api/tasks/:id/comments`
- `GET /api/dashboard/export?section=tasks`
- `POST /api/dashboard/actions/assign`
- `POST /api/dashboard/actions/status`
- `POST /api/dashboard/bulk`

Audit filters must never persist credentials, restricted notes, contact data, financial data, sensitive related entity fields, raw provider payloads, session cookies, bearer tokens, or full request dumps. Redaction must preserve safe route metadata such as task id, route, operation, status, task type, priority, due timestamp, and non-sensitive reference ids where the route contract permits them.

## Unauthorized Responses

Unauthorized responses must remain terse and machine-readable. They must not include SQL, stack traces, raw provider payloads, credentials, contact details, financial values, restricted notes, or sensitive related entity values.

Task read routes must hide permission-restricted task types and related fields before returning data. The `/tasks` UI must keep sensitive comments, activity details, related links, assignment reasons, and escalation reasons redacted for operators without the required permission.

## Exports

`GET /api/dashboard/export?section=tasks` is allowlist-based. Export output excludes company internals, created-by user ids, assigned user ids, comment bodies, internal notes, credentials, contact values, sensitive financial values, and sensitive related entity fields unless a future task export route defines an explicit accounting/admin allowlist.

## Release Gate

Tasks release is blocked when redaction coverage for credentials, restricted notes, contact data, financial data, sensitive related entity fields, audit filters, unauthorized responses, and exports is undocumented or untested.

Redaction policy changes must be reviewed before deploy when they touch task records, task comments, activity events, exports, audit rows, dashboard compatibility routes, related entity snapshots, or STLoads reconciliation evidence.
