# Search Production Acceptance Gate

This is the final Search production acceptance gate. It blocks release when required route documentation, scope controls, filters, inspector behavior, saved views, recent searches, alerts, exports, provider health, permissions, redaction, keyboard access, or post-deploy smoke evidence is missing, stale, or failed.

## Gate Scope

The gate covers:

- route documentation for `/search` and the complete Search API route family
- scope controls for loads, network, documents, accounting, events, tracking, tenders, assets, shippers, LTL orders, and all-search behavior
- filters, active/archived record controls, selected result behavior, grouped results, and inspector details
- saved views, recent searches, alerts, alert tests, health panel, open-result audit, export review, and export download flows
- provider health, degraded provider behavior, permission-restricted warnings, and partial-result handling
- permissions, tenant isolation, redaction, no hidden-result leakage, no cross-company leakage, and no raw provider payload exposure
- keyboard access for search, result movement, inspector, export review, clear filters, panels, and help
- live post-deploy smoke through `docs/search-post-deploy-browser-smoke.md`, `scripts/search-post-deploy-browser-smoke-check.ps1`, and `e2e/search_post_deploy_smoke.spec.ts`
- no blank screens, panics, unreachable buttons, raw API copy, broken exports, stale route docs, demo data, cross-company leakage, missing provider coverage, or unresolved release blockers

## Required Route Inventory

- `GET /api/search?q={query}&scope={scope}`
- `GET /api/search/health`
- `GET /api/search/export?q={query}&scope={scope}`
- `POST /api/search/export/review`
- `POST /api/search/open`
- `GET /api/search/quality?hours={hours}`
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

## Required Evidence Paths

The release packet must include current evidence for:

- `apiroutes.md`
- `docs/search-production-acceptance-gate.md`
- `scripts/search-production-acceptance-gate.ps1`
- `docs/search-post-deploy-browser-smoke.md`
- `scripts/search-post-deploy-browser-smoke-check.ps1`
- `e2e/search_post_deploy_smoke.spec.ts`
- `package.json`
- `backend/src/api/search.rs`
- `frontend/src/pages/search.rs`

## Evidence Freshness

`search_acceptance_evidence_freshness_days` is 14 days. Any Search release evidence older than this threshold is stale unless the responsible owner records a dated exception with reason, user impact, mitigation, and follow-up target. Stale evidence creates a release blocker.

## Signoff

`search_acceptance_signoff_owner` must be present in the release packet and must name the accountable owner for Search production acceptance. The signoff must cover engineering, operations, security, database/migration, and business readiness. Missing signoff owner or incomplete signoff creates a release blocker.

## Release Blockers

`search_acceptance_release_blockers` are created when any of these are true:

- route documentation is missing or stale
- scope controls, filters, inspector, saved views, recent searches, alerts, exports, provider health, permissions, redaction, keyboard access, or post-deploy smoke evidence is missing
- Search shows blank screens, panics, unreachable buttons, raw API copy, broken exports, stale route docs, demo data, cross-company leakage, hidden-result leakage, missing provider coverage, raw provider payloads, private notes, margin, cost, coordinates, stack traces, credentials, or tokens
- deployed smoke, route documentation drift, permission, accessibility, redaction, provider-health, export, or keyboard checks fail
- unresolved risk notes lack owner, mitigation, follow-up target, and approval

The release is blocked until every blocker has an owner, reason, user impact, risk level, mitigation, follow-up target, and approval, or until the underlying evidence passes.

## Repeatable Gate

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/search-production-acceptance-gate.ps1
```

Or:

```powershell
npm run test:search:release-gate
```

The gate is documentation and verification only. It adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.
