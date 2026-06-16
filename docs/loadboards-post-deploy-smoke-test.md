# Load Boards Post-Deploy Smoke Test

This adds no backend route.

The post-deploy smoke test provides deployed-app smoke coverage for loading Load Boards, filtering views, selecting rows, inspector hydration, posting readiness, create, retry, withdraw, webhook display, exports, bulk review, degraded state, and no blank screen.

Smoke records must store smoke evidence, route coverage, environment, image tag, tested user, and unresolved blocker notes.

Coverage must include smoke script pass, failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.

Script path: `scripts/loadboards-post-deploy-smoke.ps1`.

This smoke test verifies the deployed Load Boards workspace after a Code Engine release. It is read-only and must not create, publish, withdraw, close, requeue, retry, resolve, dismiss, or mutate STLoads records.

## Required Checks

1. Load Boards page load
   - Route: `/load-boards`
   - Expected: HTTP 200 or authenticated application shell response.

2. health route
   - Route: `GET /api/loadboard/stloads/health`
   - Expected: HTTP 200 JSON for permitted operators, or an explicit 401/403 for unauthorized smoke credentials.

3. handoffs route
   - Route: `GET /api/loadboard/stloads/handoffs?limit=25`
   - Expected: HTTP 200 JSON with company-scoped handoff rows and no raw provider payloads.

4. sync errors route
   - Route: `GET /api/loadboard/stloads/errors?limit=25`
   - Expected: HTTP 200 JSON with company-scoped sync error rows and operator-safe messages.

5. webhook events route
   - Route: `GET /api/loadboard/stloads/events?limit=25`
   - Expected: HTTP 200 JSON with company-scoped webhook events and no credentials.

6. safe read-only filtered query
   - Route: `GET /api/loadboard/loads?archive_scope=all&limit=10&stloads_state=posted`
   - Expected: HTTP 200 JSON with scoped load rows or an empty scoped result.

## Safety Rules

- No mutation route is allowed in this smoke test.
- No credentials, cookies, tokens, authorization headers, API keys, customer-sensitive payloads, rates, margins, raw webhook payloads, SQL errors, or stack traces may be copied into evidence.
- STLoads remains the load board of record.
- Failed page load, failed health route, failed handoffs route, failed sync errors route, failed webhook events route, failed safe read-only filtered query, broad cross-company data, exposed raw provider payload, or leaked secret material is a release blocker.

## Command

```powershell
$env:SABER_TMS_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:SABER_TMS_COOKIE='session=...'
.\scripts\loadboards-post-deploy-smoke.ps1
```

Use environment variables or secret manager references for credentials. Do not store smoke credentials in the repo.
