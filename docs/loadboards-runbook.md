# Load Boards Runbook

This runbook covers production operations for the Saber TMS Load Boards workspace. STLoads remains the load board of record; Saber TMS owns local operator workflow, handoff intent, reconciliation review, and audit evidence.

## Route Coverage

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

## STLoads outage

Impact: STLoads is unreachable, slow, or returning unavailable responses while Saber TMS operators still need local load visibility.

Recovery actions:

1. Check `GET /api/loadboard/stloads/health` for reachability, credential state, queue depth, failed event count, and last webhook timestamp.
2. Confirm `GET /api/loadboard/loads` still returns company-scoped local load records.
3. Pause bulk queue, push, withdraw, close, requeue, and retry actions if repeated requests could create duplicate external effects.
4. Check Code Engine logs for the same correlation id shown in operator error output.
5. Resume outgoing STLoads actions only after health, credentials, and webhook processing are stable.

## Push failures

Impact: `POST /api/loadboard/stloads/push?load_id={load_id}` or `POST /api/loadboard/stloads/queue?load_id={load_id}` records failed handoff state or returns retryable failures.

Recovery actions:

1. Review `GET /api/loadboard/stloads/errors` for failed handoff rows.
2. Use `GET /api/loadboard/stloads/handoffs` and `GET /api/loadboard/stloads/handoffs/:id` to confirm the local handoff audit trail.
3. Confirm the load has no missing customer, lane, equipment, contact, document, or posting policy blockers.
4. Retry only retryable rows through `POST /api/loadboard/stloads/errors/:id/retry`.
5. Resolve or dismiss reviewed non-retryable rows through `POST /api/loadboard/stloads/errors/:id/resolve` or `POST /api/loadboard/stloads/errors/:id/dismiss`.

## Webhook backlog

Impact: STLoads webhook events are delayed, repeated, stale, or not reconciling into local board state.

Recovery actions:

1. Check `GET /api/loadboard/stloads/events` for received time, status, result, remote record id, and message.
2. Verify inbound `POST /api/loadboard/stloads/webhooks/status` requests are reaching the current Code Engine revision.
3. Confirm duplicate and stale events are being recorded rather than applied out of order.
4. Compare latest webhook timestamp against STLoads portal activity for the same remote record id.
5. Create local follow-up tasks for carrier message, rate response, document update, or status update events that need operator action.

## Credential failure

Impact: STLoads credentials, token exchange, base URL, or secret configuration prevents outbound or inbound load board work.

Recovery actions:

1. Verify `LOADBOARD_BASE_URL` and credential secret references in the runtime environment.
2. Do not paste credential values into tickets, logs, screenshots, runbook evidence, or `search_audit_log` review notes.
3. Rotate credentials if a token, cookie, authorization header, API key, or password was exposed.
4. Recheck `GET /api/loadboard/stloads/health` after updating secrets.
5. Treat credential failure as non-retryable until the secret source is corrected.

## Duplicate remote loads

Impact: STLoads shows more than one active remote record for the same Saber load, lane, customer reference, pickup window, or delivery window.

Recovery actions:

1. Search Saber by load number and references through `GET /api/loadboard/loads`.
2. Check handoff history with `GET /api/loadboard/stloads/handoffs`.
3. Compare STLoads remote ids, provider timestamps, customer reference, lane, equipment, pickup, and delivery details.
4. Keep one source of truth in STLoads and withdraw or close duplicates only through approved STLoads lifecycle routes.
5. Record the decision with a correlation id and ensure the local audit trail explains which record remains active.

## Reconciliation drift

Impact: Saber local state and STLoads board state disagree about posted, queued, booked, withdrawn, closed, failed, or stale status.

Recovery actions:

1. Compare local row state, latest handoff, latest sync error, and latest webhook event.
2. Use `POST /api/loadboard/stloads/errors/:id/resolve` when the local record has been corrected.
3. Use `POST /api/loadboard/stloads/errors/:id/dismiss` when STLoads is accepted as the board state.
4. Use `POST /api/loadboard/stloads/errors/:id/retry` only when the source error is classified retryable.
5. Escalate recurring drift to operations and keep related `search_audit_log` evidence.

## Rollback steps

1. Stop bulk Load Boards actions when duplicate external side effects are possible.
2. Identify the last known good Code Engine revision and image.
3. Confirm the current database schema supports `loads`, `load_events`, `search_audit_log`, STLoads webhook state columns, and `task_loadboard_links`.
4. Roll back application traffic only after confirming schema compatibility.
5. Re-run smoke test commands for health, handoffs, errors, webhook events, and a safe read-only filtered query.
6. Resume STLoads mutation routes only after local reads, audit evidence, and provider health are verified.

## Smoke test commands

Use environment variables or secret manager values for credentials and tokens. Never store credentials in the repo.

```powershell
cargo test -p broker-backend load_boards_runbook_covers_stloads_operations_failures_and_reconciliation
cargo test -p broker-backend load_boards_migration_schema_checks_cover_handoff_sync_webhook_reconciliation_and_audit
$env:SABER_TMS_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:SABER_TMS_COOKIE='session=...'
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/stloads/health"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/stloads/handoffs?limit=25"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/stloads/errors?limit=25"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/stloads/events?limit=25"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/loads?archive_scope=all&limit=10&stloads_state=posted"
```

Expected results: authenticated reads return scoped JSON without stack traces, demo records, raw provider payloads, leaked credential material, or cross-company records. Any failed smoke check is a release blocker until resolved or explicitly cut from scope.
