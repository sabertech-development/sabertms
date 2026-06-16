# Tasks source deletion and archive behavior

Tasks preserve workflow history when linked source records are archived, canceled, deleted, merged, unavailable, or restricted. The task row remains company scoped and readable through task-owned routes, but unsafe workflow actions are blocked until an operator reviews the source state.

## Route impact

This behavior uses existing task-owned APIs:

- `GET /api/tasks/:id/detail`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `GET /api/tasks/:id/activity`
- `GET /api/tasks/:id/links`
- `POST /api/tasks/:id/links`
- `POST /api/tasks/:id/duplicate-review`
- `POST /api/tasks/:id/merge`
- `POST /api/tasks/:id/archive`
- `GET /api/tasks/data-quality`

No new API route is introduced. STLoads remains the loadboard of record; Tasks do not publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Supported source families

The source lifecycle policy covers linked loads, documents, EDI tenders, tracking records, load board posts, LTL orders, customers, carriers, shippers, locations, assets, invoices, and claims.

## Source states

| Source state | Task behavior |
| --- | --- |
| active | Source route remains enabled and normal completion may proceed when other task rules allow it. |
| archived | Task history remains readable, source route can remain visible when permitted, and completion is blocked until reviewed. |
| canceled | Task history remains readable, source route can remain visible when permitted, and completion requires operator review. |
| deleted or unavailable | Task history remains readable, source route is hidden or unavailable, and stale actions are blocked. |
| merged | Task history remains readable, retained-record review is required, and unsafe completion is blocked. |
| restricted | Source route and sensitive context are redacted; unsafe completion is blocked without leaking source identity. |

## Guardrails

`GET /api/tasks/:id/detail` returns restricted or unavailable source-link states without inventing placeholder rows. It includes `task_detail_restricted` or `task_source_record_deleted` state messages and disables completion with `source_record_unavailable`.

`PATCH /api/tasks/:id` rechecks the linked source before writing task changes. Deleted sources return `task_source_record_deleted`, archived sources return `task_source_record_archived`, and lookup failures return `task_source_record_lookup_failed`.

`GET /api/tasks/data-quality` can surface invalid source links, orphaned tasks, duplicate candidates, and missing evidence for safe review. Remediation still flows through permission-gated task routes.

## Audit

Source lifecycle evaluation uses sanitized audit references only. Audit event names include `task_source_record_available`, `task_source_record_restricted`, `task_source_record_deleted`, `task_source_record_archived`, `task_source_record_canceled`, `task_source_record_merged`, and `task_source_lifecycle_state_recorded`. Audit payloads must not expose restricted customer, carrier, financial, personal, source, provider, or cross-company details.
