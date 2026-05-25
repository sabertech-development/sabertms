# Loads Post-Deploy Smoke Test

## Scope

Run this smoke test after every Code Engine deployment that touches the Loads workspace, auth middleware, loadboard integration, database migrations, STLoads handoff, or shared navigation.

Required checks:

- Verify `/`, `/login`, and `/loads` return application pages without blank screens.
- Verify `GET /api/auth/session` returns the signed-in operator, company, and permissions for an authenticated session.
- Verify unauthenticated responses for protected Loads APIs return `401` or the configured sign-in redirect, never load data.
- Verify the Loads list through `GET /api/loadboard/loads?limit=25`.
- Verify load detail through `GET /api/loadboard/loads/:id` for a known company-owned load.
- Verify filters through `GET /api/loadboard/loads?limit=25&status=covered`, plus one customer, carrier, or reference filter when available.
- Verify the create route `POST /api/loadboard/loads` rejects unauthenticated requests and requires `x-sabertms-csrf: loads.v1` plus load create permission.
- Verify the status update route `PATCH /api/loadboard/loads/:id/status` rejects unauthenticated requests and requires `x-sabertms-csrf: loads.v1`, a valid transition, and current company scope.
- Verify inspector hydration by opening `/loads?selected_id={load_id}&inspector=open` and confirming the browser has detail, events, document, tracking, accounting, and STLoads state without placeholder rows.
- Verify the export route `GET /api/loadboard/loads/export` returns CSV only for permitted authenticated operators and records export audit evidence.
- Verify the STLoads push route `POST /api/loadboard/stloads/push?load_id={load_id}` returns accepted, queued, rejected, or retryable failure state and records local audit evidence.
- Verify no demo records, placeholder records, sample company names, leaked secrets, or cross-company loads appear.
- Record the result in release notes before opening the revision for operators.

## Authenticated Responses

- `GET /api/auth/session`: `200` JSON with operator id, email, company, and permission list.
- `GET /api/loadboard/loads?limit=25`: `200` JSON with company-scoped records, bounded page size, and no cross-company rows.
- `GET /api/loadboard/loads/:id`: `200` JSON for an authorized company load, or `404 load_not_found` for a missing or cross-company id.
- `GET /api/loadboard/loads?limit=25&status=covered`: `200` JSON using the same company scope and filter contract as the table.
- `POST /api/loadboard/loads`: `201` JSON only for a safe smoke payload in a non-production test company, otherwise use a validation-only environment; invalid payloads return machine-readable `400` errors.
- `PATCH /api/loadboard/loads/:id/status`: `200` JSON for a safe valid transition in a non-production test company; stale or invalid transitions return `409` or `400` machine-readable errors.
- `GET /api/loadboard/loads/export`: `200` CSV for permitted operators, `403 load_export_forbidden` for users without export permission.
- `POST /api/loadboard/stloads/push?load_id={load_id}`: `200` or `202` JSON with local audit state for allowed handoff, or a machine-readable rejected/retryable failure without duplicate external side effects.

## Unauthenticated Responses

- `GET /api/auth/session`: `401` or signed-out session JSON.
- `GET /api/loadboard/loads`: `401 authentication_required`.
- `GET /api/loadboard/loads/:id`: `401 authentication_required`.
- `POST /api/loadboard/loads`: `401 authentication_required`.
- `PATCH /api/loadboard/loads/:id/status`: `401 authentication_required`.
- `GET /api/loadboard/loads/export`: `401 authentication_required`.
- `POST /api/loadboard/stloads/push?load_id={load_id}`: `401 authentication_required`.

Unauthenticated responses must not include load numbers, rates, carriers, customers, document metadata, STLoads payloads, stack traces, secrets, cookies, or database errors.

## Smoke Runner

Use environment variables or secret manager values for session data. Do not place credentials, cookies, bearer tokens, or screenshots containing credentials in the repo.

```powershell
$env:SABER_TMS_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:SABER_TMS_COOKIE='session=...'
$env:SABER_TMS_SMOKE_LOAD_ID='load-id'
$env:SABER_TMS_CSRF='loads.v1'
.\scripts\loads-post-deploy-smoke.ps1
```

The runner covers public page checks, authenticated and unauthenticated Loads list, load detail, filters, create route, status update route, inspector hydration route, export route, and STLoads push route.

## Rollback Trigger Conditions

Rollback or keep the new Code Engine revision closed when any rollback trigger occurs:

- `/`, `/login`, or `/loads` returns a blank page, `5xx`, broken bundle, or unusable navigation.
- `GET /api/auth/session` fails for a valid operator or returns the wrong company.
- Any protected Loads route returns load data to an unauthenticated request.
- `GET /api/loadboard/loads` or `GET /api/loadboard/loads/:id` returns `5xx`, malformed JSON, placeholder records, or cross-company data.
- Filtered Loads responses ignore company scope, return unbounded rows, or break table hydration.
- Create or status update routes allow writes without CSRF, permission, company scope, or valid state checks.
- Inspector hydration cannot load selected load detail, events, document readiness, tracking, accounting, or STLoads state.
- Export returns rows without permission, omits audit evidence, leaks internal fields, or returns malformed CSV.
- STLoads push causes duplicate external side effects, loses local audit evidence, or returns repeated unrecoverable `5xx`.
- Required Code Engine revision, image tag, git commit, tester, and result evidence are missing from release notes.

## Release Notes Entry

```text
Loads smoke test: pass|fail
Environment: code-engine
Revision:
Image tag:
Git commit:
Tester:
Checked routes: /, /login, /loads, GET /api/auth/session, GET /api/loadboard/loads, GET /api/loadboard/loads/:id, POST /api/loadboard/loads, PATCH /api/loadboard/loads/:id/status, GET /api/loadboard/loads/export, POST /api/loadboard/stloads/push?load_id={load_id}
Authenticated responses verified: yes|no
Unauthenticated responses verified: yes|no
No demo records: yes|no
Rollback trigger found: yes|no
Notes:
```
