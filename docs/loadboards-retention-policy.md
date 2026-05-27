# Load Boards retention policy

Load Boards retention policy applies to Saber TMS operational evidence for STLoads posting, handoff, webhook, retry, reconciliation, and operator review workflows.

Policy document: `docs/loadboards-retention-policy.md`

STLoads remains the load board of record. This policy governs local Saber TMS evidence only and does not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads records.

## Retention classes

| Class | Stored in | Standard retention | Notes |
| --- | --- | --- | --- |
| handoff payloads | `load_events`, STLoads handoff read models, sanitized provider metadata | 7 years after load close or final board state | Keep request intent, response state, provider record id, correlation id, route, actor, and timestamps. Raw provider payloads must stay redacted unless a restricted raw-payload permission and audit path exists. |
| webhook events | `load_events`, webhook event read models, provider status metadata | 7 years after load close or final board state | Keep inbound status, provider record id, dedupe key, out-of-order state, stale marker, correlation id, and processing result. |
| sync errors | `load_events`, sync error queues, retry/resolve/dismiss evidence | 7 years after final resolution | Keep error code, operator-safe reason, retryability, source state, resolution action, actor, route, and timestamps. |
| reconciliation records | `load_events`, reconciliation failure rows, reconciliation audit evidence | 7 years after final reconciliation or load close, whichever is later | Keep local state, remote state, normalized state, mismatch code, reconciliation run id, and operator resolution evidence. |
| redacted technical metadata | `load_events`, health snapshots, handoff technical summaries, webhook technical summaries | 2 years after final board state unless referenced by a dispute, claim, audit, or incident | Keep counts, latency, event ids, provider state labels, route names, and redacted request/response metadata. Do not retain credentials, tokens, secrets, or raw provider payloads in ordinary metadata. |
| audit snapshots | `search_audit_log`, route audit rows, export evidence, support review evidence | 7 years after route action, export, or reviewed board event | Keep actor, company, route, operation, record id, correlation id, filters, before/after summaries, decision outcome, and redacted payload details. |

## Holds

A legal hold, litigation hold, regulatory retention hold, customer dispute, carrier dispute, insurance review, open claim, billing dispute, settlement dispute, security investigation, or unresolved STLoads reconciliation overrides normal cleanup.

Held Load Boards data must not be deleted, anonymized, detached, or compacted until the hold is released and audited. Releasing a hold only makes the data eligible for the next reviewed cleanup window; it does not immediately delete data.

## Cleanup ownership

Retention cleanup must run outside request handling through a scheduled cleanup task, Code Engine job, or operations-controlled database job. Cleanup must be company-scoped, batch-limited, audited, and reviewed before production execution.

Cleanup must skip:

- open or active board records
- records under legal hold
- records under regulatory retention hold
- unresolved sync errors
- unresolved reconciliation records
- open customer, carrier, claim, billing, insurance, or settlement disputes
- audit snapshots required for production incident evidence

## Route impact

This adds no backend route. Existing affected routes include:

- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/stloads/errors`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/loads/reconciliation/run`
- `GET /api/loadboard/loads/reconciliation/failures`

## Release blocker

Load Boards is not production ready if handoff payloads, webhook events, sync errors, reconciliation records, redacted technical metadata, or audit snapshots lack documented retention windows, hold behavior, route impact, and cleanup ownership.
