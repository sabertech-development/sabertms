# Loads Runbook

This runbook covers production incidents for the Saber TMS Loads workspace.

## Route Coverage

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`
- `GET /api/loadboard/search`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`

## STLoads outage

Impact: STLoads search, push, or webhook reconciliation fails while Saber-owned load records should remain usable.

Recovery actions:

1. Check Code Engine logs for `saber_tms.loads.metrics` entries with `loads_stloads_failures_total`.
2. Verify `LOADBOARD_BASE_URL` and STLoads credentials in the runtime secret source.
3. Confirm `GET /api/loadboard/loads` still returns local load records.
4. Keep local create, update, tracking, document, and export workflows available.
5. Retry failed STLoads handoff only after the portal or credential issue is resolved.

## Database issue

Impact: Loads list, detail, document, event, export, or mutation routes fail because PostgreSQL is unavailable, slow, locked, or missing a migration.

Recovery actions:

1. Check database connectivity, active connections, locks, and slow queries.
2. Verify the current schema and migration state before rerunning migrations.
3. Review `loads_query_latency_ms` and route error logs.
4. If only related sections fail, preserve usable list rows and investigate partial section errors.
5. Escalate cross-company scope or missing predicate concerns as a release blocker.

## Auth failure

Impact: Authenticated operators receive unexpected 401 or 403 responses on Loads routes.

Recovery actions:

1. Check session cookie settings, `COOKIE_SECURE`, domain, and SameSite behavior.
2. Verify the operator has the required `loads.*` or legacy `search.*` permission.
3. Confirm CSRF header `x-sabertms-csrf: loads.v1` is sent on mutation and export routes.
4. Inspect recent deployment changes touching auth middleware, permission policy, or route mounting.
5. Escalate suspected credential exposure or permission drift to security.

## Export failure

Impact: `GET /api/loadboard/loads/export` fails, times out, returns capped exports repeatedly, or writes incomplete audit evidence.

Recovery actions:

1. Check export audit rows for route, filters, row count, max rows, and success state.
2. Verify `loads.export` or `search.export` permission for the operator.
3. Ask operators to narrow broad filters when export volume reaches the configured cap.
4. Confirm CSV escaping and response headers remain valid.
5. Treat missing audit evidence as a release blocker.

## Sync backlog

Impact: STLoads handoff or webhook events queue faster than they reconcile, or tracking/document blockers are not clearing after source updates.

Recovery actions:

1. Check `loads_stloads_failures_total`, `loads_tracking_stale_total`, and `loads_alerts_total`.
2. Review load events for repeated push, webhook, tracking, or document updates.
3. Prioritize loads with late pickup, late delivery, failed STLoads state, or stale tracking.
4. Confirm webhook dedupe and out-of-order reconciliation are not suppressing valid updates.
5. Create operator follow-up tasks for unresolved carrier or customer updates.

## Rollback steps

1. Stop new risky load mutations if active errors affect create, status, document, or bulk routes.
2. Identify the last known good Code Engine revision and image.
3. Verify no destructive migration is pending rollback before changing application revision.
4. Roll back to the last known good revision.
5. Re-run smoke test commands against the rolled-back revision.
6. Keep STLoads handoff paused until local load reads, auth, export, and audit routes pass.

## Smoke test commands

Use environment variables or secret manager values for credentials and tokens. Do not place credentials in the repo.

```powershell
cargo test -p broker-backend loads_
$env:SABER_TMS_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:SABER_TMS_COOKIE='session=...'
$env:SABER_TMS_SMOKE_LOAD_ID='load-id'
$env:SABER_TMS_CSRF='loads.v1'
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/loads"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/loads/export"
curl -X POST -H "Cookie: $env:SABER_TMS_COOKIE" -H "x-sabertms-csrf: $env:SABER_TMS_CSRF" "$env:SABER_TMS_URL/api/loadboard/stloads/push?load_id=$env:SABER_TMS_SMOKE_LOAD_ID"
.\scripts\loads-post-deploy-smoke.ps1
```

Expected results: authenticated smoke tests return JSON or CSV without stack traces, demo records, broad cross-company data, leaked secrets, or missing route audit evidence. Unauthenticated smoke tests return `401` or the configured sign-in redirect without load payloads. Full expected response and rollback trigger details are in `docs/loads-post-deploy-smoke-test.md`.
