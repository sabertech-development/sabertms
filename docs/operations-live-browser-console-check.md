# Operations Live Browser Console Check

This release gate verifies the deployed `/operations` browser route in an authenticated browser session after post-deploy smoke. It is release-signoff evidence only and does not add or change any HTTP route.

## Required Environment

- `PLAYWRIGHT_BASE_URL`: deployed Saber TMS URL, for example `https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud`
- `PLAYWRIGHT_SKIP_WEB_SERVER=1`: required so the check uses the deployed app and does not start a local server
- approved smoke-test account credentials supplied from an operator-approved secret source
- expected company name for the smoke account

Do not store credentials, cookies, tokens, private notes, margin, cost, or restricted customer data in the repository, browser artifacts, screenshots, console logs, traces, or failure summaries.

## Browser Procedure

Open `/operations` in an authenticated browser session and verify:

1. The page renders without a blank shell after sign-in.
2. The console has no uncaught browser errors.
3. The console has no WASM panics.
4. The console has no disposed-signal errors.
5. Network activity has no failed-resource loops.
6. The page does not produce raw 403 spam.
7. The session has no auth redirect loops.
8. Refresh keeps the operator on `/operations` and reloads `GET /api/operations/command-center`.
9. Queue tabs switch without overlapping controls or losing selected state.
10. Filters update the command-center route without browser-invented records.
11. Sort preference updates the visible queue and does not resize the panel unexpectedly.
12. Row selection opens the inspector rendering for the selected backend row.
13. Export controls are visible only when permitted, disabled with plain-English copy when not permitted, and call `POST /api/operations/exports` only when the action is safe.

The required API route families for this browser-console pass are:

- `GET /api/auth/session`
- `GET /api/operations/command-center`
- `POST /api/operations/exports`

## Evidence Rules

Capture sanitized console evidence and sanitized screenshots only. Evidence may include:

- tested URL
- browser name and version
- active Code Engine revision
- git commit
- smoke account role
- company name
- route result table
- console error count
- network failure count
- export-control state
- owner signoff

Evidence must not include credentials, cookies, tokens, private notes, margin, cost, restricted customer data, exact provider payloads, precise coordinates, raw SQL, registry secrets, bearer values, session values, unrestricted audit payloads, or full request/response bodies.

## Repeatable Command

Run the documentation gate:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/operations-live-browser-console-check.ps1
```

Run the deployed browser workflow with the Operations Playwright suite, pointed at Code Engine:

```powershell
$env:PLAYWRIGHT_BASE_URL = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
$env:PLAYWRIGHT_SKIP_WEB_SERVER = "1"
npm run test:e2e:operations
```

When the browser harness supports authenticated smoke credentials, use the same approved secret-source policy as `docs/operations-post-deploy-browser-smoke.md`.

## Release Blockers

The release is release blocked when `/operations` shows any unresolved:

- uncaught browser errors
- WASM panics
- disposed-signal errors
- failed-resource loops
- raw 403 spam
- auth redirect loops
- broken refresh behavior
- broken queue tabs
- broken filters
- broken sort preference
- broken row selection
- broken inspector rendering
- broken export controls
- placeholder rows or browser-invented records
- sanitized screenshot or console evidence containing credentials, cookies, tokens, private notes, margin, cost, or restricted customer data

