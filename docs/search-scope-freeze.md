# Search Scope Freeze

Date: 2026-06-13
Owner: Search release owner
Status: frozen

## Freeze Decision

Search feature scope is frozen after completion of the Search production readiness task bundle through task 62, the Search production acceptance gate, the deployed post-release smoke assets, and the migration renumbering fix required for production rollout.

No additional Search feature work should be added to the frozen release unless it is classified as one of:

- production blocker
- security or tenant-isolation fix
- authentication, permission, CSRF, or idempotency fix
- data-loss, audit, export, or compliance fix
- migration checksum, rollback, or live stability fix

Dashboard, tri-surface Operations governance, Loads, Tasks, Load Boards, Tracking, Documents, EDI/Tenders, LTL, Assets, Customers, Carriers, Shippers, Locations, and later module tasks in `enterpriseproduction.md` remain outside this Search freeze.

## Freeze Evidence

Fresh verification completed before freeze:

- `cargo fmt --check`
- `npm run test:search:release-gate`
- `cargo test -p broker-backend api::search::tests -- --nocapture`
- `cargo test -p broker-frontend pages::search::tests -- --nocapture`
- `powershell -ExecutionPolicy Bypass -File scripts/search-post-deploy-browser-smoke-check.ps1`

Release evidence:

- `docs/search-production-acceptance-gate.md`
- `scripts/search-production-acceptance-gate.ps1`
- `docs/search-post-deploy-browser-smoke.md`
- `scripts/search-post-deploy-browser-smoke-check.ps1`
- `e2e/search_post_deploy_smoke.spec.ts`
- `apiroutes.md`
- deployed Code Engine app `sabertms`
- deployed revision `sabertms-00201`
- deployed image `us.icr.io/atmp-dispatch/sabertms:release-20260612-6f3f0de`

## Frozen Browser Route

Frozen Search browser route:

- `/search`

## Frozen API Route Families

Frozen Search route families include:

- `GET /api/search`
- `GET /api/search/health`
- `GET /api/search/export`
- `POST /api/search/export/review`
- `POST /api/search/open`
- `GET /api/search/quality`
- `POST /api/search/quality/feedback`
- `POST /api/search/quality/recovery`
- `GET /api/search/recent`
- `GET /api/search/recent/:id`
- `POST /api/search/recent`
- `DELETE /api/search/recent/:id`
- `GET /api/search/views`
- `POST /api/search/views`
- `PUT /api/search/views/:id`
- `POST /api/search/views/:id/apply`
- `POST /api/search/views/:id/reset`
- `DELETE /api/search/views/:id`
- `GET /api/search/alerts`
- `POST /api/search/alerts`
- `PUT /api/search/alerts/:id`
- `DELETE /api/search/alerts/:id`
- `POST /api/search/alerts/:id/test`
- `GET /api/loadboard/search`

## Frozen Capability Surface

Frozen Search capabilities include:

- scope controls across loads, network, documents, accounting, events, tracking, tenders, assets, shippers, LTL orders, and all-search behavior
- saved views, shared views, governance metadata, reset behavior, recent searches, and alerts
- provider health, degraded provider warnings, duplicate-result handling, hidden-result warnings, and no-results recovery
- archived and closed result controls, freshness indicators, confidence labels, and export review/download behavior
- permission gating, tenant isolation, redaction, audit evidence, keyboard access, and no blank-screen behavior

## Freeze Blockers

Scope freeze is broken if any of the following occurs:

- Search production acceptance gate fails.
- Search deployed smoke fails for `/search` or any frozen Search route family.
- Search route documentation in `apiroutes.md` becomes stale.
- A visible Search action has no route-backed behavior or safe disabled state.
- A Search mutation bypasses auth, company scope, permission, CSRF where required, idempotency where required, rate limiting, or audit.
- Search exports, export review, saved views, recent searches, alerts, quality feedback, recovery, open-result audit, or provider health leak restricted data.
- Demo or placeholder data appears for non-demo tenants.
- Raw API codes, stack traces, credentials, tokens, database URLs, private notes, margin, cost, provider payloads, or precise coordinates appear in operator-facing Search UI.
- A new Search API route or browser route is added without updating `apiroutes.md` and the Search freeze evidence.

## API Impact

This scope freeze adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, or deploy action.
