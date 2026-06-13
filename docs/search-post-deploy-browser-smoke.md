# Search Post-Deploy Browser Smoke

This evidence defines the deployed Search browser smoke for `/search`.

Run the browser smoke against a deployed app without starting a local server. The required environment flag is `PLAYWRIGHT_SKIP_WEB_SERVER=1`:

```powershell
$env:PLAYWRIGHT_BASE_URL = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
$env:PLAYWRIGHT_SKIP_WEB_SERVER = "1"
npm run test:e2e:post-deploy:search:browser
```

Run the static evidence gate:

```powershell
npm run test:e2e:post-deploy:search
```

Covered browser workflow:

- Search query and initial `/search?q=SBR&scope=loads` load.
- Scope tabs for Loads and Customers.
- Filters for status and date.
- Saved views, including shared visibility metadata.
- Recent searches.
- Alerts and alert test flow.
- Export through `GET /api/search/export`.
- Selected result, inspector, and match evidence.
- Open-result navigation to the source browser route.

Covered API route family:

- `GET /api/auth/session`
- `GET /api/search`
- `GET /api/search/export`
- `POST /api/search/open`
- `GET /api/search/views`
- `POST /api/search/views`
- `POST /api/search/views/:id/apply`
- `GET /api/search/recent`
- `POST /api/search/recent`
- `GET /api/search/alerts`
- `POST /api/search/alerts`
- `POST /api/search/alerts/:id/test`

Release is blocked when the smoke detects a blank screen, panics, raw API copy, permission-denied leaks, demo rows, broken buttons, broken export, unreachable source links, auth loops, 403/500 API responses, or inaccessible visible controls. In short: release blocked until the Search smoke passes.

The Playwright proof is `e2e/search_post_deploy_smoke.spec.ts`. It uses the deployed browser bundle from `PLAYWRIGHT_BASE_URL` and mocks route responses so the check is deterministic while still proving the deployed Search shell can render and execute the operator workflow.
