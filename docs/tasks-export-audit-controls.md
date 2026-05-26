# Tasks export audit controls

Record who exported task data, when, with which filters, and how many rows. `GET /api/dashboard/export?section=tasks` writes sanitized `search_audit_log` metadata with actor, company, route, operation `export`, correlation id, success state, elapsed duration, query/filter values, `row_count`, `max_rows`, `frequency_bucket`, `route_context`, and the allowlisted task CSV columns.

Enforce export permissions. The route requires export permission through `search.export`, `tasks.export`, or admin-compatible permission before returning task CSV data.

Redact restricted fields. Task export audit filters redact secret-bearing query text, and CSV output excludes restricted fields such as company internals, created-by user ids, assigned user ids, comment bodies, internal notes, credentials, tokens, sessions, cookies, authorization values, API keys, contact values, financial values, and sensitive related entity fields. The audit metadata records `restricted_fields_excluded=true`.

Rate-limit large exports. Task exports use the dashboard export rate-limit bucket, cap rows at `DASHBOARD_EXPORT_MAX_ROWS`, and record the export `frequency_bucket` and returned `row_count` so repeated capped exports can be investigated.

STLoads remains the loadboard of record. Task export audit controls read Saber TMS task workflow rows only and do not publish, withdraw, close, requeue, or mutate STLoads board records.
