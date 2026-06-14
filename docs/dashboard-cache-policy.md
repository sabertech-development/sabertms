# Dashboard Cache Policy

The dashboard cache policy is intentionally narrow. Only sections with stable company or user-permission scope are cacheable.

## Cacheable Routes

`GET /api/dashboard/summary`

Company-scoped. TTL: 15 seconds. Keyed by dashboard section and normalized company name.

`GET /api/dashboard/health`

User-permission scoped. TTL: 30 seconds. Keyed by dashboard section, normalized company name, user email, and normalized permission set so admin-only health data is not shared with operators.

`GET /api/dashboard/activity`

Company-scoped. TTL: 10 seconds. Keyed by dashboard section and normalized company name.

## Not Cached

`GET /api/dashboard`, `GET /api/dashboard/loads`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/tasks`, `GET /api/dashboard/alert-rules`, `GET /api/dashboard/preferences`, `GET /api/dashboard/layouts`, `GET /api/dashboard/records/:record_kind/:record_id`, `GET /api/dashboard/export`, and `GET /api/dashboard/stream` are not cached.

These routes include pagination, filters, user-owned state, selected-record hydration, export behavior, or permission-filtered rows.

## Invalidation

`POST /api/dashboard/actions/create-task` invalidates summary and activity.

`POST /api/dashboard/actions/assign` invalidates summary and activity.

`POST /api/dashboard/actions/status` invalidates summary and activity.

`POST /api/dashboard/actions/shift-handoff` invalidates summary and activity.

`POST /api/dashboard/alert-rules` invalidates summary and activity.

`POST /api/dashboard/alert-rules/evaluate` invalidates summary and activity.

`POST /api/dashboard/bulk` invalidates summary and activity.

`POST /api/dashboard/refresh` invalidates summary, health, and activity.

`PUT /api/dashboard/preferences`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, and `DELETE /api/dashboard/layouts/:layout_id` do not invalidate cacheable dashboard sections because preferences and layouts are not cached.
