# Dashboard Route Failure Map

The Dashboard route failure map is a permission-aware health matrix shown on `/dashboard`. It summarizes existing Dashboard route families without exposing database internals, stack traces, credentials, hostnames, raw API copy, or provider payloads.

## Covered Families

- summary
- loads
- tasks
- exceptions
- health
- activity
- preferences
- layouts
- refresh
- record inspector
- actions
- bulk
- stream
- export

## States

- `Healthy`: the route family is responding normally.
- `Degraded`: the Dashboard is using degraded or cached data and retry is safe when the operator is idle.
- `Failed`: the route family failed and the operator can retry the affected family or continue with cached Dashboard data.
- `Permission hidden`: restricted diagnostics are hidden because the operator lacks the needed permission.

## Safe Recovery

Failed or degraded route families link only to safe Dashboard browser retry targets such as `/dashboard?section=load-console`. Release-evidence links are visible only to permitted admin operators and point to this document. The map never renders raw backend paths as operator copy.

## Route Impact

This task adds no backend API route. It uses existing Dashboard browser and API surfaces:

- `/dashboard`
- `GET /api/auth/session`
- `GET /api/dashboard`
- `GET /api/dashboard/summary`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/health`
- `GET /api/dashboard/activity`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/records/:record_kind/:record_id`
- Dashboard action routes
- `POST /api/dashboard/bulk/review`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/stream`
- `GET /api/dashboard/export`
- `POST /api/dashboard/export/review`

Release is blocked when the map exposes raw technical details, shows permission-restricted diagnostics to non-admin users, hides retry guidance for failed route families, or omits a Dashboard route family listed above.
