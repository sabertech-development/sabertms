# Load Boards Acceptance Criteria

Load Boards acceptance criteria define the minimum production behavior for the Saber TMS Load Boards tab. The tab must manage end-to-end STLoads handoffs from review through push, queue, withdraw, close, requeue, retry, resolve, dismiss, and webhook status review without exposing computer-speak to operators or bypassing STLoads as the load board of record.

## Record Boundary

- STLoads remains the load board of record for marketplace posting, carrier visibility, booking state, public board status, and remote board identity.
- Saber TMS owns local operator workflow, handoff intent, audit evidence, retry decisions, reconciliation review, and permission-controlled actions.
- No direct STLoads database writes are permitted from the Load Boards tab.
- No Load Boards workflow may create, publish, withdraw, close, requeue, retry, resolve, dismiss, or alter STLoads state outside the documented Saber-to-STLoads handoff routes.

## Required Routes

- `/load-boards`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/events`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/stloads/webhooks/status`

## Operator Experience

- No computer-speak is shown in the normal operator view.
- Status, error, and action copy must be plain English and operator-safe.
- Raw provider codes, raw webhook payloads, SQL errors, stack traces, tokens, cookies, credentials, API keys, and internal table names are not shown to normal operators.
- No demo data may render in the page, counters, tables, inspector, exports, or smoke evidence.
- The page must not render fake counts, placeholder handoffs, invented records, or sample rows.
- The empty, loading, error, permission denied, stale, and partial-failure states keep the Load Boards surface usable without hiding current context.

## Handoff Workflow

- Operators can see which loads are ready to post, waiting for STLoads, posted, booked on STLoads, failed, withdrawn, or closed.
- Push, queue, withdraw, close, and requeue actions use company scope, permissions, `x-sabertms-csrf: loads.v1`, `idempotency-key`, rate limits, and sanitized audit evidence.
- Retry, resolve, and dismiss actions require a selected STLoads issue and must write `search_audit_log` evidence.
- Webhook status review must explain current STLoads sync health in plain English and must not expose raw provider payloads.
- Reconciliation must show Saber state, STLoads state, last known handoff evidence, and the next safe action.

## Security And Evidence

- Every read, export, mutation, retry, resolution, dismissal, and webhook review path must enforce authenticated company scope.
- Every restricted action must enforce the correct Load Boards permission before showing or executing the action.
- Every unsafe retryable action must require `idempotency-key`.
- Every browser-origin mutation must require `x-sabertms-csrf: loads.v1`.
- Every operator-significant action must write sanitized `search_audit_log` evidence.
- Financial, technical, and admin-only details stay hidden unless the user has the matching permission.

## Release Acceptance

The Load Boards tab is accepted only when:

- Route documentation is current in `apiroutes.md`.
- Focused tests pass for route contracts, company scope, idempotency, CSRF, audit logging, permissions, operator-safe copy, and STLoads boundary rules.
- Code Engine smoke checks pass after deployment.
- No release blocker remains open in `docs/loadboards-production-blockers.md`.
- A rollback target is known before release.
