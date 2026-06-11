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

## Browser Coverage

The smoke pass must click or verify:

- `/ltl-orders` authenticated page load, tabs, filters, saved view controls, selection, inspector sections, empty states, degraded states, permission-denied states, and no demo rows.
- `/ltl-orders/new` create flow, validation, shipment fields, freight fields, accessorials, documents, action buttons, permission-denied states, and route-safe error handling.
- LTL action buttons for assign owner, request tracking, update status, archive, export, and print flows.
- Export and print flows for CSV or Excel exports and labels/BOL output without downloading unsafe or empty placeholder files.
- Actionable failures for blank pages, raw API text, WASM panics, route failures, no-op buttons, overlapping text, or hidden permission denials.

## Routes Exercised

- Browser: `/ltl-orders`, `/ltl-orders/new`.
- Read routes: `GET /api/auth/session`, `GET /api/ltl/orders`, `GET /api/ltl/orders/saved-views`, `GET /api/ltl/orders/:order_id/documents`, `GET /api/ltl/orders/:order_id/billing-readiness`, `GET /api/ltl/orders/:order_id/tracking-events`, `GET /api/ltl/orders/:order_id/audit`.
- Mutation routes: `POST /api/ltl/orders`, `POST /api/ltl/orders/bulk`, `POST /api/ltl/orders/bulk/export`, `POST /api/ltl/orders/bulk/print`, `POST /api/ltl/orders/:order_id/documents/generate`, `POST /api/ltl/orders/:order_id/tracking-events`, `POST /api/ltl/orders/:order_id/billing-handoff`.

## Release Blockers

The release is blocked when the smoke pass finds any blank page, auth loop, 401/403/500 loop, raw route or debug text, missing tab, unreachable button, broken export, broken print flow, hidden permission denial, placeholder rows, no-op action, unredacted credential, demo rows in a normal tenant, or layout overlap that prevents dispatcher use. Record the release blocked reason before promotion.

Record the failure as an actionable route or UI defect with the browser route, API route when known, visible symptom, console error, response status, and expected next safe action.
