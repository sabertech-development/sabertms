# Tasks saved views by role

Tasks saved views by role:

Document: docs/tasks-saved-views-by-role.md

Tasks saved views by role are task-owned saved-view records for the `/tasks` workspace. They add the task API routes below and keep STLoads as the loadboard of record.

```text
GET /api/tasks/saved-views
PUT /api/tasks/saved-views
DELETE /api/tasks/saved-views/:view_id
```

## Default views

The required defaults are dispatcher, supervisor, billing, tracking, manager, and personal. Defaults are returned with company scope context but are immutable system views. Custom views may be user scope for a single authenticated operator or company scope for administrators.

## Persistence

Each saved view persists filters, columns, sort order, queue, density, and visible modules. The response also carries default view selection through `default_view_id` so the frontend can restore the active saved view without reading another user's or company's preferences. The reset behavior deletes only the permitted user-scoped or company-scoped custom view and returns operators to the matching default view.

## Security

Reads require an authenticated Saber session, company scope, and Tasks read permission. User scope records are visible only to the owning user in that company. Company scope records are visible only inside the same company. Creating, updating, or deleting user scope records requires Tasks update or admin permission; company scope records require `tasks.admin` or `search.admin`. Requests with invalid roles, invalid scope, invalid density, missing filters, missing columns, missing visible modules, missing idempotency key, or missing CSRF are rejected with stable task saved-view errors.

## Audit

Saved-view create, update, reset, and delete operations record route-owned audit evidence with actor, route, operation, view id, role, scope, queue, columns, visible modules, default view selection, idempotency key, correlation id, and before/after state. Saved views must not store demo rows, fabricated task ids, cross-company task references, restricted comments, unrestricted audit payloads, credentials, tokens, provider payloads, private notes, margin, cost, or raw STLoads mutation instructions.

STLoads remains the loadboard of record. Tasks saved views can filter and present Saber TMS task workflow state only; they must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records outside explicit STLoads handoff routes documented under Loads.
