# Dashboard Post-Deploy Browser Smoke

This evidence defines the deployed Dashboard browser smoke for `/operations/dashboard`. It is a post-release acceptance gate for the deployed browser bundle and must run without starting a local web server.

## Required Environment

Run against the deployed app with:

```powershell
$env:PLAYWRIGHT_BASE_URL = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
$env:PLAYWRIGHT_SKIP_WEB_SERVER = "1"
npm run test:e2e:post-deploy:dashboard:browser
```

Run the static evidence gate with:

```powershell
npm run test:e2e:post-deploy:dashboard
```

`PLAYWRIGHT_BASE_URL` must be a deployed HTTPS URL, and `PLAYWRIGHT_SKIP_WEB_SERVER=1` is required so Playwright never launches a local development server.

## Covered Browser Workflow

- login session verification through `GET /api/auth/session`
- Dashboard load on `/operations/dashboard`
- refresh through `POST /api/dashboard/refresh`
- filters and route-backed Dashboard query state
- selected-record inspector hydration through `GET /api/dashboard/records/:record_kind/:record_id`
- role modes for dispatcher, tracking, billing, documents, manager, and executive workflows
- command strip coverage for overdue, blocked, unassigned, billing, document, pickup, and delivery risk commands
- actions through `POST /api/dashboard/actions/create-task`
- bulk preview through `POST /api/dashboard/bulk/review`
- confirmed bulk execution through `POST /api/dashboard/bulk`
- exports through `POST /api/dashboard/export/review` and `GET /api/dashboard/export`
- layouts through `GET /api/dashboard/layouts` and `POST /api/dashboard/layouts`
- preferences through `GET /api/dashboard/preferences` and `PUT /api/dashboard/preferences`
- alerts through `GET /api/dashboard/alert-rules`, `POST /api/dashboard/alert-rules`, and `POST /api/dashboard/alert-rules/evaluate`
- no blank screen after the Dashboard shell loads

## Covered API Route Family

- `GET /api/auth/session`
- `GET /api/dashboard`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/preferences`
- `PUT /api/dashboard/preferences`
- `GET /api/dashboard/layouts`
- `POST /api/dashboard/layouts`
- `GET /api/dashboard/records/:record_kind/:record_id`
- `POST /api/dashboard/actions/create-task`
- `POST /api/dashboard/bulk/review`
- `POST /api/dashboard/bulk`
- `GET /api/dashboard/export`
- `POST /api/dashboard/export/review`
- `GET /api/dashboard/alert-rules`
- `POST /api/dashboard/alert-rules`
- `POST /api/dashboard/alert-rules/evaluate`

## Release Blockers

The release blocked state remains active when the Dashboard smoke detects:

- blank screen
- panics
- disposed signals
- unreachable buttons
- raw API copy
- demo rows in normal smoke accounts
- broken exports
- missing route docs
- layout overlap in command, filter, inspector, or bulk preview surfaces
- permission leaks, `401`, `403`, or `500` response loops after a valid session
- browser-invented rows, placeholder production data, stack traces, SQL errors, credentials, provider payloads, private notes, precise coordinates, margin, cost, cookies, bearer tokens, registry secrets, or full request/response bodies in evidence

The Playwright proof is `e2e/dashboard_post_deploy_smoke.spec.ts`. It uses the deployed browser bundle from `PLAYWRIGHT_BASE_URL` and mocks Dashboard route responses so the check is deterministic while still proving the deployed Dashboard shell can render and execute the enterprise operator workflow.

## Evidence Storage

Store smoke evidence outside the repository with:

- tested URL
- tested Code Engine revision
- tested image digest
- tested git commit
- tested migration version
- smoke account type
- Dashboard route result table
- browser console result
- export result
- bulk preview result
- failed checks
- release blocker output
- owner signoff

Do not store credentials, cookies, bearer tokens, screenshots with private tenant data, provider payloads, exact coordinates, margin, cost data, private notes, database URLs, registry secrets, or unrestricted audit payloads in the repository.
