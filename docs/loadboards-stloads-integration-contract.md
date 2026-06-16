# Load Boards STLoads Integration Contract

Document: `docs/loadboards-stloads-integration-contract.md`

This contract defines create, update, withdraw, retry, close, webhook, status mapping, payload redaction, and provider error behavior for Saber TMS Load Boards integration with STLoads. STLoads remains the load board of record. Saber TMS owns local operator intent, route validation, redacted audit evidence, and company-scoped read models.

## Route Surface

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/stloads/webhooks/status`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`

## Create contract

Create means queueing or pushing a Saber load to STLoads through `POST /api/loadboard/stloads/queue?load_id={load_id}` or `POST /api/loadboard/stloads/push?load_id={load_id}`. Both routes require Authentication, permissions, CSRF, idempotency, rate limits, and audit before handoff intent is recorded. Required local payload facts are `contract_version=loads.v1`, `load_id`, `load_number`, `company_name`, lane summary, equipment, pickup and delivery windows, public-safe reference summary, callback route, `loadboard_source_id=stloads`, actor, correlation id, and expected update evidence when available.

Allowed create outcomes are `stloads_push_queued`, `stloads_push_blocked`, `stloads_push_failed`, and `stloads_push_audit_failed`. Create never writes STLoads database tables directly; provider execution must go through the documented STLoads adapter boundary.

## Update contract

Update means reconciling local read state from STLoads webhook events, provider health, sync-error routes, and handoff reads. Saber TMS stores local evidence in `load_events`, STLoads webhook event records, and sanitized `search_audit_log` rows. Updates must preserve company scope from the matched Saber load, reject stale or duplicate provider events, keep prior usable rows visible during partial failure, and avoid browser-invented provider state.

Update outcomes must expose operator-safe states only: Waiting for STLoads, Posted, Booked on STLoads, Push failed, Withdrawn, Closed, Needs review, and Ready to post.

## Withdraw contract

Withdraw uses `POST /api/loadboard/stloads/withdraw?load_id={load_id}`. It requires authenticated load-board mutation permission, company scope, `x-sabertms-csrf: loads.v1`, idempotency key, rate limit, and audit. It records `stloads_withdraw_queued` before external processing. Withdraw is blocked for missing loads, cross-company loads, already withdrawn loads, closed loads where configured, missing permission, stale rows, duplicate active mutation, or provider outage rules that mark withdraw unsafe.

## Retry contract

Retry uses `POST /api/loadboard/stloads/errors/:id/retry` for sync errors and `POST /api/loadboard/stloads/requeue?load_id={load_id}` for eligible load-level repost or recovery. Retry records `stloads_sync_error_retry_requested` or `stloads_requeue_requested`, preserves the original error id or load id, and never duplicates an external side effect when idempotency or duplicate-post protection identifies an active request.

Retryable provider failures include `provider_unavailable`, `provider_timeout`, `provider_rate_limited`, `provider_network_error`, and transient upstream failure. Non-retryable failures include `provider_validation_rejected`, invalid payload, missing load, missing permission, cross-company mismatch, and contract-blocked posting policy.

## Close contract

Close uses `POST /api/loadboard/stloads/close?load_id={load_id}`. It records `stloads_close_queued`, requires the same mutation controls as withdraw, and is allowed only when the local load and STLoads state can safely close without hiding unresolved booking, dispute, retry, webhook, or reconciliation evidence. Close must not remove audit history or provider event history.

## Webhook contract

Webhook intake uses `POST /api/loadboard/stloads/webhooks/status`. The route must verify trusted source controls, reject malformed payloads, dedupe by event id, preserve sequence or occurred-at ordering, normalize status, match company scope through the local load, write `stloads_webhook_status_received`, and expose accepted provider events through `GET /api/loadboard/stloads/events`.

Webhook payloads may include provider record id, event id, remote load id, status, reason, sequence, occurred time, and provider message. Normal operator responses must show redacted summaries only.

## Status mapping

Status mapping normalizes provider states before any operator UI, export, audit summary, or Dashboard/Operations surface reads the value:

| STLoads/provider state | Saber normalized state | Operator label |
| --- | --- | --- |
| queued, waiting, pending | queued | Waiting for STLoads |
| posted, published, synced | posted | Posted |
| booked, covered, carrier_booked | booked | Booked on STLoads |
| failed, error, rejected | failed | Push failed |
| withdrawn, removed | withdrawn | Withdrawn |
| closed, delivered, cancelled | closed | Closed |
| message | carrier_message | Carrier message |
| rate_response | rate_response | Rate response |
| document_update | document_update | Document update |
| status_update | status_update | Status update |

Unknown states must be treated as Needs review or Ready to post based on local readiness, not displayed as raw provider codes.

## Payload redaction

Payload redaction applies to create, update, withdraw, retry, close, webhook, handoff reads, sync errors, exports, audits, diagnostics, and browser surfaces. Normal operators must not see raw provider payloads, credentials, tokens, cookies, authorization headers, private notes, database URLs, SQL errors, stack traces, exact restricted contact data, internal margin, carrier cost, customer contract text, or unrestricted provider response bodies.

Allowed normal evidence includes provider label, provider record id when permitted, normalized status, operator-safe reason, timestamp, retryable flag, route family, actor, company, and correlation id. Restricted diagnostics require admin/support permission and still redact secret-bearing values.

## Provider error behavior

Provider error behavior must return stable local outcomes without leaking provider internals:

| Error code | Retryable | Operator behavior |
| --- | --- | --- |
| `provider_unavailable` | yes | Keep current rows visible and show degraded STLoads state. |
| `provider_timeout` | yes | Allow safe retry or queued retry depending on action. |
| `provider_rate_limited` | yes | Delay retry and suppress duplicate external effects. |
| `provider_network_error` | yes | Preserve local handoff intent and show retry guidance. |
| `provider_validation_rejected` | no | Block retry until load data is corrected. |
| `provider_auth_failed` | no | Disable unsafe actions and route to support/admin review. |
| `provider_payload_rejected` | no | Redact payload, preserve error summary, and require correction. |

Every provider error path writes local audit evidence with route, operation, company, actor, load id or sync error id, retryability, redaction state, and correlation id. No direct STLoads database writes are allowed.

## Test requirements

Focused tests must cover request contracts, response contracts, status mapping, provider error mapping, idempotency, payload redaction, permission denial, company scope, route documentation, and No direct STLoads database writes. Existing local contract coverage includes `docs/loads-stloads-contract-tests.md`; this document is the production integration contract for Load Boards task 180.
