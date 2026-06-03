# Operations Production Smoke Tests

This document defines the repeatable production smoke checks for the Operations section. These checks are release gates for Saber TMS before a Code Engine revision is treated as production ready.

## Scope

Smoke coverage must verify these authenticated browser routes:

- `/dashboard`
- `/loads`
- `/tasks`
- `/load-boards`
- `/tracking`
- `/edi`
- `/documents`
- `/document-templates`
- `/customers`
- `/carriers`
- `/shippers`
- `/locations`
- `/assets`

Smoke coverage must verify these API routes and contracts:

- `GET /api/auth/session`
- `GET /api/operations/command-center`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tracking`
- `GET /api/documents`
- `GET /api/document-templates`
- `GET /api/customers`
- `GET /api/carriers`
- `GET /api/shippers`
- `GET /api/locations`
- `GET /api/assets`

## Required Checks

1. Authentication smoke:
   - Signed-out reads return `authentication_required`, sign-in redirect, or the configured unauthenticated response without leaking company data.
   - Signed-in reads return the expected user, company, and permission scope from `GET /api/auth/session`.

2. Company scope smoke:
   - Every route returns only records for the signed-in company.
   - Cross-company IDs are denied, hidden, or returned as not found.
   - Responses are company scoped and never merge normal account data with another company's data.

3. Normal accounts:
   - Normal accounts must not receive the XYZ demo pack.
   - Normal accounts must satisfy no placeholder data and no browser-invented records.
   - Normal accounts must not show demo rows, fake loads, fake tasks, fake tenders, fake documents, fake tracking pings, fake customers, fake carriers, fake shippers, fake locations, fake assets, placeholder data, or browser-invented records.
   - Empty states must be true empty, filtered empty, denied, unavailable, stale, or failed states.

4. Demo pack isolation:
   - Only `info@xyzxpressltd.com` may receive the demo pack.
   - Demo pack isolation must be explicit in login/session scope and visible only to the XYZ XPRESS LTD company.
   - The demo pack must cover dashboard, loads, tasks, load boards, tracking, EDI tenders, documents, document templates, customers, carriers, shippers, locations, and assets for visual and workflow review.
   - Demo pack evidence is not production evidence for normal accounts.

5. Operations tab smoke:
   - `/dashboard` shows live company summary or a clean empty state.
   - `/loads` shows live load rows or a clean empty state.
   - `/tasks` shows live task rows or a clean empty state.
   - `/load-boards` shows live STLoads state or a clean empty state.
   - `/tracking` shows live tracking state or a clean empty state.
   - `/edi` shows live tender state or a clean empty state.
   - `/documents` shows live document state or a clean empty state.
   - `/document-templates` shows real templates or a clean empty state.
   - `/customers`, `/carriers`, `/shippers`, `/locations`, and `/assets` show backend-owned rows or clean empty states.

6. Error and safety smoke:
   - No route displays SQL errors, stack traces, provider secrets, credentials, private notes, precise coordinates, cost data, margin, audit payloads, or raw EDI payload bodies.
   - Failed routes display plain English operator messages with the next safe action.
   - Provider-specific degradation must keep unaffected workflows usable.

7. Release decision:
   - Release is release blocked when any required route is unreachable, auth is broken, company scope fails, demo pack isolation fails, placeholder data appears in a normal account, browser-invented records appear, migrations are unverified, or route documentation is stale.
   - Release evidence must record environment, commit, image, migration set, signed-in account type, route results, failed checks, and owner signoff.

## Repeatable Script

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/operations-production-smoke-check.ps1
```

The script verifies that this document and `apiroutes.md` contain the required smoke-test coverage. Environment-specific HTTP smoke execution can be layered on top of this gate without weakening these release rules.

## Local And CI Browser Smoke Commands

Run search smoke separately when only the Search route contract changed:

```powershell
npm run test:e2e:search
```

Run the Operations protected-route smoke against an already warm local checkout:

```powershell
npm run test:e2e:operations
```

Run cold local Operations smoke before release evidence or after a clean Rust/WASM checkout:

```powershell
npm run test:e2e:operations:cold
```

The cold runner uses `scripts/operations-local-smoke.ps1`, warms the frontend with `trunk build --config Trunk.toml`, sets `PLAYWRIGHT_WEB_SERVER_TIMEOUT_MS`, starts the normal Playwright web server, and fails with a plain-English message if the frontend build or server readiness fails.

Run full local browser coverage when shared shell, auth, route, or visual behavior changed:

```powershell
npm run test:e2e
```

Run post-deploy route-contract smoke separately after Code Engine deployment:

```powershell
npm run test:e2e:post-deploy:operations
```

Local Search and Operations Playwright suites are credential-safe because they use mocked auth APIs and mocked company-scoped API responses. Post-deploy smoke must use only documented environment-provided credentials from approved secret sources, never repo-stored credentials, cookies, bearer tokens, screenshots with private data, provider payloads, margin, cost, or private notes.

## Expected Evidence Artifacts

Release evidence must include the command used, route list, pass or fail result, git commit, migration set, and owner signoff. Browser traces, screenshots, and Playwright reports may be retained only when they do not contain restricted data. The production evidence index is `docs/operations-production-evidence-index.md`.
