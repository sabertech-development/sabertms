# LTL Post-Deploy Browser Smoke

This smoke pass verifies the production LTL browser surface after a build or IBM Code Engine deployment without starting a local web server. It covers `/ltl-orders` and `/ltl-orders/new`, and it treats any broken control as a release-blocking route or UI defect.

## Required Environment

Set these values before running the smoke command:

```powershell
$env:PLAYWRIGHT_BASE_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:PLAYWRIGHT_SKIP_WEB_SERVER='1'
npm run test:e2e:post-deploy:ltl
```

`PLAYWRIGHT_SKIP_WEB_SERVER=1` is required so Playwright never starts a local app. This is a no local web server smoke pass, and credentials are redacted from logs, screenshots, and failure output; do not place secrets in this file or the smoke script.

For release-blocking real deployed smoke, run with an authenticated storage state/session against IBM Code Engine:

```powershell
$env:PLAYWRIGHT_BASE_URL='https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud'
$env:PLAYWRIGHT_SKIP_WEB_SERVER='1'
$env:LTL_DEPLOYED_SMOKE_MODE='real'
$env:LTL_SMOKE_ORDER_ID='<known-company-scoped-ltl-order-id>'
npm run test:e2e:post-deploy:ltl
```

`LTL_DEPLOYED_SMOKE_MODE=real` disables the mocked `**/api/**` interceptor and exercises the deployed backend with `credentials: include`. `LTL_SMOKE_ORDER_ID` enables detail-route probes for tracking, documents, billing readiness, claims, exceptions, quote comparison, pickup manifests, pickup signoffs, dock events, and audit. Destructive or duplicate-risk mutation probes are disabled by default; set `LTL_DEPLOYED_SMOKE_MUTATIONS=1` only in an approved smoke tenant with disposable data.

## Browser Coverage

The smoke pass must click or verify:

- `/ltl-orders` authenticated page load, tabs, filters, saved view controls, selection, inspector sections, empty states, degraded states, permission-denied states, and no demo rows.
- `/ltl-orders/new` create flow, validation, shipment fields, freight fields, accessorials, documents, action buttons, permission-denied states, and route-safe error handling.
- LTL action buttons for assign owner, request tracking, update status, archive, export, and print flows.
- Route-backed operator workflows for rating, tendering, pickup request, pickup manifests, pickup signoff, tracking, documents, billing handoff, claims, exceptions, export, bulk, provider health, carrier invoice audit, disputes, closeout, and acceptance gate behavior.
- Export and print flows for CSV or Excel exports and labels/BOL output without downloading unsafe or empty placeholder files.
- Actionable failures for blank pages, raw API text, WASM panics, route failures, no-op buttons, overlapping text, or hidden permission denials.
- Real deployed logs, traces, and screenshots must redact credentials, cookies, tokens, private notes, restricted rates, provider payloads, customer billing data, and audit internals.

## Routes Exercised

- Browser: `/ltl-orders`, `/ltl-orders/new`.
- Read routes: `GET /api/auth/session`, `GET /api/ltl/orders`, `GET /api/ltl/orders/saved-views`, `GET /api/ltl/orders/export?format=json`, `GET /api/ltl/orders/production-acceptance`, `GET /api/ltl/orders/:order_id`, `GET /api/ltl/orders/:order_id/documents`, `GET /api/ltl/orders/:order_id/billing-readiness`, `GET /api/ltl/orders/:order_id/tracking-events`, `GET /api/ltl/orders/:order_id/claims`, `GET /api/ltl/orders/:order_id/exceptions`, `GET /api/ltl/orders/:order_id/quotes/compare`, `GET /api/ltl/orders/:order_id/pickup/manifests`, `GET /api/ltl/orders/:order_id/pickup/signoffs`, `GET /api/ltl/orders/:order_id/pickup/dock-events`, and `GET /api/ltl/orders/:order_id/audit`.
- Mutation routes: `POST /api/ltl/orders`, `POST /api/ltl/orders/rates`, `POST /api/ltl/orders/bulk`, `POST /api/ltl/orders/bulk/export`, `POST /api/ltl/orders/bulk/print`, `POST /api/ltl/orders/:order_id/tenders`, `POST /api/ltl/orders/:order_id/pickup/request`, `POST /api/ltl/orders/:order_id/documents/generate`, `POST /api/ltl/orders/:order_id/tracking-events`, `POST /api/ltl/orders/:order_id/billing-handoff`, `POST /api/ltl/orders/:order_id/claims`, and `POST /api/ltl/orders/:order_id/exceptions`.
- Route-availability evidence: provider health, carrier invoice audit, overcharge disputes, closeout, and acceptance gate route failures are release blockers when they return bad response status, server failure, unmounted route evidence, or stale route docs.

## Release Blockers

The release is blocked when the smoke pass finds any blank page, missing credentials, auth loop, auth rejection in real deployed mode, 401/403/500 loop, bad response status, raw route or debug text, missing tab, unreachable button, broken export, broken print flow, unmounted backend route, stale route docs, hidden permission denial, placeholder rows, no-op action, unredacted credentials, demo rows in a normal tenant, UI blank screen, or layout overlap that prevents dispatcher use. Record the release blocked reason before promotion.

Record the failure as an actionable route or UI defect with the browser route, API route when known, visible symptom, console error, response status, and expected next safe action.
