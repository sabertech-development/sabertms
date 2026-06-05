# Operations Post-Deploy Browser Smoke

This gate verifies that a newly deployed Saber TMS Code Engine revision is usable by an authenticated operator before the release is accepted. It is production evidence, not demo evidence.

## Required Environment

- `PUBLIC_BASE_URL`: deployed Saber TMS URL, for example `https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud`
- `SMOKE_EMAIL`: approved smoke-test operator account
- `SMOKE_PASSWORD`: supplied from an operator-approved secret source, never committed
- `SMOKE_COMPANY`: expected company name for the signed-in smoke account
- `SMOKE_EXPECT_DEMO`: set to `true` only for `info@xyzxpressltd.com`; all other accounts must remain free of demo data

Do not store smoke credentials, cookies, bearer tokens, screenshots with private data, provider payloads, precise coordinates, margin, cost data, or private notes in the repository.

## Public Health Check

Before signing in, verify the public app responds:

- `GET /api/health`
- Root `/`
- `/login`

The public health check passes only when the deployed revision responds without a `500`, blank body, raw stack trace, SQL error, credential text, registry token, or provider secret.

## Database Health Verification

After authenticated sign-in, verify database-backed routes:

- `GET /api/auth/session`
- `GET /api/dashboard/health`
- `GET /api/operations/command-center`
- `GET /api/operations/observability`

Database health verification passes only when the session company matches `SMOKE_COMPANY`, database health is available to the permitted smoke role, and Operations command-center data returns either real company rows or a clean empty state. A `403` from `GET /api/dashboard/health` is allowed only when the smoke role is intentionally non-admin and `GET /api/operations/observability` still reports safe database/provider state.

## Authenticated Post-Deploy Browser Routes

Open these routes in a browser session after sign-in:

- `/operations`
- `/loads`
- `/tasks`
- `/tracking`
- `/edi`
- `/documents`
- `/load-boards`
- `/dashboard`
- `/customers`
- `/shippers`
- `/assets`
- `/carriers`
- `/locations`
- `/document-templates`

Each route must render without:

- placeholder rows
- demo leakage outside `info@xyzxpressltd.com`
- unreachable buttons
- WASM panics
- 403 loops
- 500 responses
- login loops
- layout-breaking panels
- raw browser-link command styling
- overlapping tables, inspectors, banners, or action bars
- stack traces, SQL errors, credentials, tokens, raw provider payloads, private notes, precise coordinates, margin, or cost data

## Route-Level Checks

For every route:

1. Confirm the active left navigation item matches the route.
2. Confirm refresh or primary action buttons are visible, enabled only when safe, or disabled with plain-English reason text.
3. Confirm tabs, filters, inspectors, saved views, row selection, and exports do not overlap controls or intercept clicks.
4. Confirm empty states are true empty, filtered empty, denied, unavailable, stale, degraded, or failed states rather than fake rows.
5. Confirm demo pack rows appear only when `SMOKE_EMAIL=info@xyzxpressltd.com` and `SMOKE_EXPECT_DEMO=true`.
6. Confirm normal accounts show no demo loads, fake tasks, fake tenders, fake documents, synthetic tracking pings, fake customers, fake carriers, fake shippers, fake locations, fake assets, or browser-invented records.

## Release Blockers

The release is release blocked when any of these are true:

- `GET /api/health` fails.
- `GET /api/auth/session` fails after sign-in.
- Database health cannot be verified by `GET /api/dashboard/health` or `GET /api/operations/observability`.
- Any required browser route is blank, redirects back to sign-in after successful auth, loops through `403`, returns `500`, or panics in WASM.
- Any route shows placeholder rows, demo leakage, browser-invented records, raw error output, restricted data, or broken layout.
- Any primary route-level button is unreachable, visually styled as a raw HTML link when it performs a command, or fails without plain-English feedback.
- Route documentation in `apiroutes.md` is stale.

## Repeatable Command

Run the documentation and route-contract gate:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/operations-post-deploy-browser-smoke-check.ps1
```

Run the authenticated live Code Engine smoke after deploy:

```powershell
$env:PUBLIC_BASE_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:SMOKE_EMAIL='<approved smoke operator>'
Set-Item Env:SMOKE_PASSWORD '<secret-manager value>'
$env:SMOKE_COMPANY='<expected company name>'
powershell -ExecutionPolicy Bypass -File scripts/operations-authenticated-post-deploy-smoke.ps1
```

Use `-AllowNonAdminHealth403` only when the smoke operator is intentionally not an administrator and `GET /api/operations/observability` still proves a safe database/provider state. Use `SMOKE_EXPECT_DEMO=true` only for `info@xyzxpressltd.com`; normal company accounts must leave it unset or false.

The same gate is available through npm so CI and local release checks can call it consistently:

```powershell
npm run test:e2e:post-deploy:operations
```

Run authenticated browser smoke with a Playwright or browser automation harness using the same route list and environment variables above. Store evidence outside the repository with:

- tested URL
- tested Code Engine revision
- tested image digest
- tested git commit
- tested migration version
- smoke account type
- route result table
- failed checks
- owner signoff
