# Dashboard Acceptance Criteria

## Scope

These criteria apply to the production `/operations/dashboard` tab and its dashboard.v1 API routes. A dashboard section is not complete until its empty, loading, loaded, error, permission-denied, and stale states are covered by automated test evidence or documented manual QA evidence.

## Required Evidence

Every dashboard section must keep the following evidence with the task or pull request before release:

- Automated test evidence for contract parsing, state mapping, permission gating, and mutation behavior when the behavior is code-owned.
- Manual QA evidence for visual review, keyboard flow, responsive layout, and role-specific visibility.
- Route evidence naming the exact frontend route, backend route, method, permission, and expected response shape.
- Release blocker status for any missing required state, missing route doc, failed local test, failed migration check, demo data, cross-company data leak, or broken auth redirect.

## State Contract

Empty:
The section renders terse empty copy only when the authenticated route returns an empty collection for that section. Empty states must not use demo rows, placeholder records, or fabricated counts.

Loading:
Initial loading reserves the section's production dimensions and does not shift adjacent dashboard content. Refresh loading must keep existing records visible unless the section has no prior data.

Loaded:
Loaded state renders only backend or authenticated-session data from the dashboard.v1 contract. Rows, counts, chips, actions, timestamps, and links must match the route payload and current permission set.

Error:
Error state uses the dashboard error contract where applicable, keeps operator copy terse, exposes a retry path when the failure is retryable, and avoids leaking backend internals.

Permission-denied:
Permission-denied state hides unavailable sections, columns, and actions before use. Backend routes must still enforce permissions and return stable machine-readable denial codes.

Stale:
Stale state preserves the last known good records for the affected section, surfaces a visible stale or failed-refresh signal, and prevents stale mutation responses from overwriting newer state.

## Section Criteria

### Summary

Routes:
`GET /api/dashboard`, `GET /api/dashboard/summary`, `POST /api/dashboard/refresh`

Acceptance:
Summary is complete when active loads, uncovered loads, late pickups, late deliveries, open exceptions, overdue tasks, and last refresh are populated from company-scoped backend data. Empty and zero-value metrics render as zero, not hidden placeholders. Loading keeps the metric band stable. Error and stale states preserve the previous metric set when present. Permission-denied follows the dashboard view permission gate.

Evidence:
Automated test coverage must verify backend summary query behavior, frontend metric rendering, zero values, stale refresh preservation, and route errors. Manual QA must verify compact desktop and narrow viewport layout.

### Load Console

Routes:
`GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/records/load/:record_id`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/push-loadboard`, `GET /api/dashboard/export`

Acceptance:
Load Console is complete when rows are backend loads only, company scoped, sortable, pageable, filterable, selectable, horizontally scrollable, and permission-filtered by column/action. Empty state renders only `No records`. Loading preserves table width and row height. Loaded rows expose load, status, customer, origin, destination, pickup, delivery, carrier, board, docs, acct, track, msg, owner, and updated cells from contract data. Error state scopes failures to the section. Permission-denied hides restricted columns/actions and backend routes still reject denied requests. Stale state preserves prior rows and marks refresh failure.

Evidence:
Automated test coverage must verify row mapping, column permissions, filters, sort URLs, pagination URLs, inspector selection, readiness chips, assignment, status, STLoads push, export route, stale preservation, and empty row behavior. Manual QA must verify horizontal scroll, keyboard selection, and dark-theme contrast.

### Exceptions

Routes:
`GET /api/dashboard`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/records/exception/:record_id`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/bulk`, `GET /api/dashboard/export`

Acceptance:
Exceptions are complete when the queue renders company-scoped open exception tasks ordered by severity and updated time. Empty state renders only `No exception records`. Loaded rows show severity, type, source link, owner, status, and updated timestamp. Error state is section-owned. Permission-denied blocks admin-only mutation controls. Stale state keeps the prior queue visible.

Evidence:
Automated test coverage must verify backend query filters, severity labels, source routing, assignment/status updates, bulk handling, export, stale preservation, and no demo data. Manual QA must verify row density and inspector handoff.

### My Work

Routes:
`GET /api/dashboard`, `GET /api/dashboard/tasks`, `GET /api/dashboard/records/task/:record_id`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/bulk`

Acceptance:
My Work is complete when it defaults to the signed-in operator, supports admin owner filtering, orders overdue work first, and renders only persisted tasks or pending optimistic task rows created by the current session. Empty state renders only `No task records`. Loaded rows show due state, title, status, owner, source link, and route target. Error state is section-owned. Permission-denied hides admin-only assignment/status controls. Stale state preserves prior rows during refresh failures.

Evidence:
Automated test coverage must verify default owner scoping, admin owner filter, overdue sort, create-task optimistic reconciliation, assignment, status, bulk responses, source links, stale preservation, and empty state. Manual QA must verify task creation from load, exception, activity, and operational-health inspector records.

### Operational Health

Routes:
`GET /api/dashboard`, `GET /api/dashboard/health`, `GET /api/dashboard/records/health/:record_id`, `POST /api/dashboard/refresh`

Acceptance:
Operational Health is complete when it is visible only to `search.admin` users and displays provider, state, latency, last check, and failure reason for database, loadboard, search, document, auth, and queue/STLoads providers as available. Empty state renders only `No health records`. Loading preserves the feed frame. Error state does not expose secrets. Permission-denied hides the section. Stale state marks old or missing provider checks.

Evidence:
Automated test coverage must verify admin gating, provider labels, stale detection, failure reason rendering, refresh warnings, and hidden non-admin state. Manual QA must verify admin and non-admin accounts.

### Activity

Routes:
`GET /api/dashboard`, `GET /api/dashboard/activity`, `GET /api/dashboard/records/activity/:record_id`

Acceptance:
Activity is complete when it renders company-scoped operational events grouped by recency with actor, source link, message, timestamp, and route target. Empty state renders only `No activity records`. Loading keeps the feed stable. Error state is section-owned. Permission-denied follows dashboard view permission. Stale state preserves prior activity.

Evidence:
Automated test coverage must verify event query domains, recency grouping, duplicate handling, actor/source routes, inspector selection, stale preservation, and empty state. Manual QA must verify feed scanability and keyboard row activation.

### Inspector

Routes:
`GET /api/dashboard/records/:record_kind/:record_id`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`

Acceptance:
Inspector is complete when selected load, task, exception, health, and activity records hydrate from dashboard.v1 routes, clear on 401/403/404, retain bounded user-scoped history, and show only permitted actions. Empty state renders `No selection`. Loading must not block the rest of the dashboard. Error state clears denied or missing records. Permission-denied hides forbidden actions. Stale mutation responses must be ignored.

Evidence:
Automated test coverage must verify hydration routes, action permissions, recent history, action payloads, assignment, optimistic create-task behavior, STLoads push feedback, stale mutation tokens, and close/collapse behavior. Manual QA must verify keyboard and pointer flows.

### Preferences

Routes:
`GET /api/dashboard/preferences`, `PUT /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`

Acceptance:
Preferences are complete when density, columns, section order, panel state, inspector width, inspector state, saved layouts, and active layout are user-scoped, company-aware, restorable, and resilient when the API is unavailable. Empty state uses production defaults. Loading uses local storage fallback without visual churn. Error state keeps current settings and surfaces terse feedback. Permission-denied follows dashboard view permission. Stale state must not overwrite local user changes with older API responses.

Evidence:
Automated test coverage must verify preference payloads, restore precedence, debounce saves, saved layout CRUD, immutable default layout, user-scoped storage keys, and API fallback. Manual QA must verify refresh persistence and reset behavior.

## Release Gate

Dashboard release is blocked if any section lacks acceptance criteria evidence for empty, loading, loaded, error, permission-denied, or stale states. Dashboard release is also blocked by failed tests, missing route evidence, unverified migrations, demo or placeholder data, broken authentication, cross-company data exposure, missing rollback notes, or failed Code Engine smoke test.
