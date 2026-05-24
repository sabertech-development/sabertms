# Dashboard Pagination Consistency

## Scope

Dashboard pagination must remain predictable when rows share timestamps, statuses, owners, or due dates. The dashboard currently uses bounded numeric offset cursors. Every paginated query therefore requires deterministic ordering with a stable tie-breaker.

Covered routes:

- `GET /api/dashboard`
- `GET /api/dashboard/loads`
- `GET /api/dashboard/exceptions`
- `GET /api/dashboard/tasks`
- `GET /api/dashboard/activity`
- `POST /api/dashboard/refresh`

## Backend Contract

Paginated dashboard queries order by the operator-facing sort key first, then by a stable tie-breaker. Load Console uses `loads.id`, Exceptions and My Work use `tasks.id`, and Activity uses `activity.id`.

The backend returns `next_cursor` only when it fetched one more row than the requested page size. `cursor` remains numeric and bounded; invalid cursors fail before database work.

`GET /api/dashboard` accepts `selected_id` for Load Console hydration. A matching selected load is promoted ahead of the current page window so the inspector can preserve selected records across refresh when the record is still accessible to the company.

## Frontend Contract

The frontend sends valid `selected_id` values to `GET /api/dashboard` and drops malformed selected ids before the request. Sort changes and search submit reset cursor. Pagination links preserve query, section, limit, filters, and saved panel state while changing only cursor.

Filter, search, and sort transitions must reset cursor because they change the ordered result set. Page navigation may keep selection when the selected record is present in the refreshed page or in the selected-id hydration response.

## Release Gate

Before release, verify:

- deterministic ordering exists for every paginated dashboard query
- stable tie-breaker columns are present after the primary sort terms
- `selected_id` is accepted only when it is a valid UUID
- pagination controls are hidden when no records are rendered
- `POST /api/dashboard/refresh` does not create a separate pagination contract
