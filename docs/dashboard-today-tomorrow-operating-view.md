# Dashboard Today And Tomorrow Operating View

Dashboard forecast responses now include named operating windows in addition to rolling hour windows:
- `today`: current UTC calendar day.
- `tomorrow`: next UTC calendar day.
- `overnight`: 18:00 today through 06:00 tomorrow in UTC.

The windows are returned by `GET /api/dashboard`, `GET /api/dashboard/forecast`, `POST /api/dashboard/refresh`, and `GET /api/dashboard/stream` in `forecast[]` with `operating_window`, `window_start_at`, `window_end_at`, and `overnight_handoffs`. Counts are company-scoped and use existing load schedule, task deadline, and shift-handoff data for pickups, deliveries, pending tenders, document deadlines, billing readiness, tracking check-ins, customer escalations, and overnight handoff risk.

Exports through `GET /api/dashboard/export?section=forecast` include the named window, UTC bounds, rolling hour size, all operating counts, risk, stale-source, restricted state, and route target. The browser preserves `operating_window=` in export URLs so saved layouts and filters can link directly to today, tomorrow, or overnight planning views.

Permission redaction follows the existing forecast rules: load permissions gate pickup, delivery, tender, and tracking counts; document permissions gate document deadlines; accounting permissions gate billing readiness; admin permissions gate customer escalation and overnight handoff context.
