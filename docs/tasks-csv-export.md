# Tasks CSV export

Task CSV export uses the existing dashboard export route:

```text
GET /api/dashboard/export?section=tasks
```

The export reads the current task result set using the same filters and sort keys as `GET /api/dashboard/tasks`: `q`, `owner`, `status`, `priority`, `queue`, `due`, `type`, `source`, `related_type`, `related`, `sla`, `escalation`, `view`, and `sort`. Exports are capped at `DASHBOARD_EXPORT_MAX_ROWS` and start from cursor `0` so operators receive a stable first page of the filtered, sorted result set.

CSV columns are allowlisted and stable: `id`, `title`, `status`, `priority`, `owner`, `queue`, `due`, `source_kind`, `source_id`, `source`, `updated`, `sla`, and `route`.

Restricted fields are excluded from the CSV, including company internals, creator and assignee ids, internal notes, comment bodies, credentials, tokens, sessions, cookies, authorization values, and API keys. Audit metadata records the exact allowlisted column list and `restricted_fields_excluded=true`.

The backend emits task export CSV as chunks: one header chunk and one row chunk per exported task. This keeps the response path compatible with streamed downloads and avoids tying the browser UI to a synchronous task table render. The compatibility idempotency store still records the assembled CSV text for safe replay.

Task CSV export requires `tasks.export`, `search.export`, or an admin-compatible export permission. Every attempt writes `search_audit_log` metadata with actor, company, route, operation, filters, row count, max rows, frequency bucket, route context, and correlation id.

STLoads remains the loadboard of record. Task CSV export only reads Saber TMS task workflow rows and must not create, publish, withdraw, close, requeue, or mutate STLoads board records.
