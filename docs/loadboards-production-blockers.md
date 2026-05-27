# Load Boards Production Blockers

The Load Boards tab is not releasable while any blocker in this document is open. STLoads remains the load board of record, and Saber TMS must use the documented handoff routes instead of bypassing STLoads or writing directly to external board state.

## Release Rule

Do not deploy a Load Boards release when a release blocker is open. Each blocker requires an owner, evidence, and a dated resolution note before release signoff.

## Blockers

| Blocker | Stop condition | Required closure |
| --- | --- | --- |
| failed route docs | `apiroutes.md` does not document every route changed, added, or depended on by the Load Boards work. | Update route documentation, include the affected route names, and attach review evidence. |
| missing company scope | A read, export, mutation, retry, webhook, or health route can return or act on data without authenticated company scope. | Prove company scope is required and applied before data access or mutation. |
| missing idempotency | Retryable unsafe actions do not require `idempotency-key` or do not safely replay duplicate requests. | Enforce idempotency on STLoads push, queue, withdraw, close, requeue, retry, resolve, dismiss, and bulk routes. |
| missing audit log | Operator reads, exports, mutations, retries, resolutions, dismissals, or bulk actions do not write sanitized `search_audit_log` evidence. | Record route, operation, company, actor, correlation id, result, and redacted filters or payload summary. |
| exposed raw payloads | Operators can see raw provider payloads, credentials, tokens, cookies, API keys, SQL errors, stack traces, or unrestricted STLoads internals. | Return operator-safe labels only and keep technical metadata restricted to authorized admin/support roles. |
| demo data | The page, counters, tables, inspector, exports, or smoke evidence contains demo rows, placeholder records, fake counts, or invented operational state. | Use backend-owned data only; empty states must say there is no current board activity. |
| broken permissions | A user can see or call a Load Boards read, export, financial, admin, or mutation action without the required permission. | Verify route and UI gates for `loads.stloads`, `loads.export`, `loads.financials`, `loads.admin`, and legacy accepted permissions. |
| failed tests | Focused backend, frontend, contract, route-doc, or regression tests fail. | Fix the failure and record the exact passing test command. |
| failed Code Engine smoke test | The deployed service fails page load, health, handoffs, sync errors, webhook events, safe filtered read, credential redaction, or company isolation checks. | Run `scripts/loadboards-post-deploy-smoke.ps1`, attach output, and resolve failures before release. |

## Covered Routes

- `/load-boards`
- `GET /api/loadboard/loads`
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

## Closure Evidence

Release evidence must include:

- Updated route documentation for every affected route.
- Company scope proof for reads, exports, mutations, retries, webhooks, and bulk actions.
- Idempotency evidence for every unsafe retryable route using `idempotency-key`.
- CSRF evidence for browser-origin mutation routes using `x-sabertms-csrf: loads.v1`.
- Audit evidence showing sanitized `search_audit_log` rows for reads, exports, and mutations.
- Operator-safe screenshots or route responses that do not expose raw provider payloads.
- Permission evidence for read, export, financial, admin, and mutation actions.
- Focused test output and Code Engine smoke output.
- Rollback command or revision target if the release must be backed out; rollback evidence must name the Code Engine revision or image tag.

## Operator-Safe Standard

Operator-facing Load Boards copy must be plain English. Raw codes can be stored for audit or technical metadata, but the normal tab must show operator-safe labels such as `Waiting for STLoads`, `Posted`, `Booked on STLoads`, `Push failed`, `Withdrawn`, and `Closed`.

## Release Decision

If a blocker cannot be closed before release, the release is stopped. Do not downgrade a blocker to a warning without engineering and operations signoff, and do not use a mutation route to hide a smoke-test failure.
