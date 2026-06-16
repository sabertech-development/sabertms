# Load Boards V1 Production Scope

Document: `docs/loadboards-v1-production-scope.md`

Load Boards v1 production scope defines what must be complete for the first production release and what can remain as later hardening. This adds no backend route.

## Load Boards v1 production surface

The `/load-boards` browser route exposes route-backed views for Posted, Queued, Booked, Failed, Withdrawn, Closed, Needs Action, and Webhook Issues. These views are backed by `GET /api/loadboard/loads`, `GET /api/loadboard/stloads/events`, `GET /api/loadboard/stloads/health`, `GET /api/auth/session`, and selected-row hydration through `GET /api/loadboard/loads/:id/events?category=stloads`.

Each view must be company-scoped, permission-aware, empty-state safe, and free of no demo rows, no placeholder records, fake counters, browser-invented provider state, or raw provider payloads outside approved demo accounts. View counts, filters, empty states, permissions, tenant isolation, and route documentation are covered by focused frontend and backend contract tests.

## V1 Release Requirements

- `/load-boards` renders the operator Load Boards workspace with no demo rows, fake counters, placeholder records, or computer-speak.
- Posted, Queued, Booked, Failed, Withdrawn, Closed, Needs Action, and Webhook Issues render as route-backed views, not local placeholder tabs.
- Operators can review company-scoped STLoads handoffs, webhook events, failed sync items, selected-load details, and board health.
- STLoads remains the load board of record for public marketplace state, remote board identity, carrier visibility, booking state, and provider-side status.
- Saber TMS owns local review state, handoff intent, retry decisions, resolution, dismissal, audit evidence, and plain English operator workflow.
- Read routes enforce authentication, company scope, permission checks, rate limits, redaction, and sanitized audit evidence where required.
- Unsafe actions enforce authentication, company scope, action permission, `x-sabertms-csrf: loads.v1`, `idempotency-key`, rate limits, validation, and sanitized audit evidence.
- Export, financial, admin, support diagnostics, and provider technical details stay permission restricted.
- Empty, loading, stale, unavailable, partial-failure, denied, and conflict states keep existing usable context visible.
- Post-deploy smoke checks cover page load, health, handoffs, sync errors, webhook events, safe filtered reads, redaction, company isolation, and no raw provider payload exposure.
- Production blockers in `docs/loadboards-production-blockers.md` are closed before release.

## V1 Route Surface

- `/load-boards`
- `GET /api/auth/session`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id/events?category=stloads`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/stloads/webhooks/status`
- `POST /api/loadboard/loads/bulk`

## Later Hardening

- Advanced board performance analytics and predictive carrier engagement scoring.
- Expanded provider diagnostics beyond the approved support export bundle.
- Additional automation for backfill reconciliation beyond the documented admin workflow.
- Extended retention automation after legal hold, dispute, audit, and operations controls are verified.
- New external board providers beyond STLoads.
- Bulk optimization and carrier-marketplace recommendations that are not required for safe STLoads handoff operation.

## Cut-Scope Rules

- A v1 requirement cannot be moved to later hardening when it affects authentication, company scope, permissions, redaction, audit evidence, idempotency, CSRF, production smoke checks, or the STLoads record boundary.
- Moving non-safety work out of v1 requires business owner, operations owner, and engineering owner approval.
- Deferred work must keep a documented owner, risk label, and route impact note.
- Deferred work must not leave partial UI controls, fake data, hidden mutation routes, or undocumented provider behavior in production.

## Release Decision

Load Boards v1 is production eligible only when this scope document, `apiroutes.md`, `docs/loadboards-production-blockers.md`, `docs/loadboards-acceptance-criteria.md`, focused tests, and post-deploy smoke evidence all agree on the same route surface and release boundary.

This is governance only. It changes no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior.

STLoads remains the load board of record.
