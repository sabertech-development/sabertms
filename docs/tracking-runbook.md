# Tracking Runbook

STLoads remains the loadboard of record. Saber TMS owns operator workflow, tracking evidence, customer updates, and company-scoped audit trails.

Operator SOPs for stale tracking, no GPS, late delivery risk, missed appointments, detention risk, customer escalation, route deviation, and notification failure are maintained in `docs/tracking-operator-sops.md`. SOP review signoff is required before Tracking production readiness signoff.

## Route Coverage

- `GET /api/loadboard/loads/tracking`
- `GET /api/loadboard/loads/:id/tracking`
- `GET /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/tracking/check-calls`
- `POST /api/loadboard/loads/:id/tracking/eta`
- `POST /api/loadboard/loads/:id/tracking/location`
- `POST /api/loadboard/loads/:id/tracking/milestones`
- `POST /api/loadboard/loads/:id/tracking/exceptions`
- `PATCH /api/loadboard/loads/:id/tracking/exceptions/:exception_id`
- `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve`
- `POST /api/loadboard/loads/:id/tracking/gps/refresh`
- `POST /api/loadboard/loads/:id/tracking/gps/retry`
- `POST /api/loadboard/loads/:id/tracking/customer-updates`
- `POST /api/loadboard/loads/:id/tracking/carrier-update-requests`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry`
- `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress`
- `GET /api/loadboard/loads/tracking/export`
- `GET /api/loadboard/loads/tracking/dashboard`

## Auth Failure

Impact: operators receive unexpected 401 or 403 responses on tracking reads, exports, or mutations.

Recovery actions:

1. Check session cookie settings, `COOKIE_SECURE`, domain, and SameSite behavior.
2. Verify the operator has the required `loads.tracking.*` permission or approved admin compatibility.
3. Confirm mutation routes send `x-sabertms-csrf: loads.v1` and idempotency keys where required.
4. Inspect recent changes to auth middleware, permission mapping, route mounting, or company scope.
5. Treat suspected credential exposure, cross-company leakage, or permission drift as a release blocker.

## GPS Provider Failure

Impact: GPS refresh, retry, or provider-backed location updates fail or stop returning usable positions.

Recovery actions:

1. Check `tracking_gps_retry_failures_total` and route logs for provider, carrier, load id, company, and correlation id.
2. Verify provider credentials, rate limits, endpoint health, and recent provider maintenance.
3. Determine whether the issue is carrier-specific, provider-specific, or system-wide.
4. Use check calls and carrier update requests while automated GPS is degraded.
5. Retry only after provider health, credential state, and audit evidence are confirmed.

## Stale Queue Backlog

Impact: active loads accumulate stale, missing, or gap tracking status faster than operators clear them.

Recovery actions:

1. Check `tracking_stale_total`, `tracking_check_call_due_total`, and dashboard stale counts.
2. Prioritize loads near pickup, delivery, customer appointment windows, or late-risk status.
3. Assign check calls or carrier update requests before retrying external integrations.
4. Confirm broad filters, query latency, and database indexes are not hiding current updates.
5. Escalate staffing or workflow constraints when the stale queue remains above threshold.

## Customer Update Failure

Impact: customer-facing tracking updates fail, are delayed, or cannot be audited.

Recovery actions:

1. Check `tracking_customer_escalations_total` and failed customer update route logs.
2. Verify recipient, channel, template, message content, permissions, and customer endpoint health.
3. Separate content validation failures from transport or customer endpoint failures.
4. Log manual customer contact when automated delivery is degraded.
5. Do not resend broad customer updates until message content and target list are verified.

## STLoads Visibility Failure

Impact: Saber tracking state and STLoads visibility drift, or STLoads handoff/webhook state cannot be reconciled.

Recovery actions:

1. Compare Saber tracking state, STLoads status, handoff events, and webhook delivery.
2. Check `POST /api/loadboard/stloads/push?load_id={load_id}` results and STLoads portal reachability.
3. Confirm `LOADBOARD_BASE_URL` and shared STLoads credential configuration.
4. Reconcile affected loads before sending customer-facing status.
5. Keep local tracking reads usable while STLoads visibility is degraded.

## Export Failure

Impact: `GET /api/loadboard/loads/tracking/export` fails, times out, exceeds caps, or misses audit evidence.

Recovery actions:

1. Check `tracking_export_failures_total`, export route logs, and audit rows.
2. Verify the user has `loads.tracking.export` or approved admin compatibility.
3. Ask operators to narrow broad filters or selected ids when exports repeatedly hit caps.
4. Confirm restricted contact, location, customer message, and financial fields remain excluded.
5. Treat missing audit evidence as a release blocker.

## Database Issue

Impact: tracking list, detail, dashboard, event, export, or mutation routes fail because PostgreSQL is unavailable, slow, locked, or missing a migration.

Recovery actions:

1. Check database connectivity, locks, active connections, slow queries, and migration state.
2. Review `tracking_query_latency_ms`, `tracking_mutation_failures_total`, and route error logs.
3. Confirm company predicates are present on tracking queries before rerunning or changing indexes.
4. Preserve unaffected local reads and avoid retry storms while the database is degraded.
5. Escalate missing company scope, failed audit writes, or destructive migration risk as release blockers.

## Rollback Steps

1. Stop high-risk tracking mutations if failures affect customer updates, GPS retry, integration retry, or audit evidence.
2. Identify the last known good Git commit, Docker image, and Code Engine revision.
3. Confirm whether the issue is code, config, database, provider, STLoads, or data-specific.
4. Do not roll back across incompatible migrations without database review.
5. Roll back to the last known good revision only after confirming local tracking reads remain safe.
6. Re-run smoke tests against the rolled-back revision.

## Smoke Test Commands

Use environment variables or secret manager values for credentials and tokens. Do not place credentials in the repo.

```powershell
cargo test -p broker-backend tracking_
$env:SABER_TMS_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:SABER_TMS_COOKIE='session=...'
$env:SABER_TMS_LOAD_ID='load-id'
$env:SABER_TMS_CSRF='loads.v1'
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/loads/tracking"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/loads/tracking/dashboard"
curl -H "Cookie: $env:SABER_TMS_COOKIE" "$env:SABER_TMS_URL/api/loadboard/loads/tracking/export"
curl -X POST -H "Cookie: $env:SABER_TMS_COOKIE" -H "x-sabertms-csrf: $env:SABER_TMS_CSRF" "$env:SABER_TMS_URL/api/loadboard/loads/$env:SABER_TMS_LOAD_ID/tracking/gps/retry"
```

Expected results: authenticated smoke tests return JSON or CSV without stack traces, demo records, cross-company data, leaked secrets, or missing route audit evidence. Unauthenticated smoke tests return `401` or the configured sign-in redirect without tracking payloads.
