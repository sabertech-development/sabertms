# LTL Orders Release Acceptance Checklist

The LTL Orders tab is not production ready until every item below has current evidence and signoff. This checklist adds no backend route; it governs the `/ltl-orders` browser surface and the full LTL API route family documented in `apiroutes.md`.

## Required Evidence

- Route docs: `apiroutes.md` lists every LTL browser and API route with method, permission, request fields, response fields, stable errors, and audit requirements.
- Tests: focused LTL frontend, workflow, route contract, permission, and API contract tests pass without ignored release-blocking coverage.
- Permissions: view, create, edit, rate, tender, pickup scheduling, tracking, documents, billing, claims, export, integrations, and admin behavior are verified.
- Migrations: schema order, tenant indexes, rollback notes, backup or restore evidence, and migration compatibility are verified before release.
- Rating: tariff, dimensional, linear-feet, volume, guaranteed service, lane reliability, provider, and customer quote expiration workflows are verified.
- Tendering: carrier selection, customer approval, quote validity, EDI/API dispatch, retry, cancellation, and lifecycle transition guards are verified.
- Documents: BOL, labels, managed documents, regeneration, uploads, links, scans, accessorial proof, and redaction behavior are verified.
- Tracking: tracking events, ETA, terminal history, terminal holds, blind shipment controls, provider updates, and customer-safe visibility are verified.
- Billing: readiness, billing handoff, third-party billing, carrier invoice audit, overcharge disputes, customer rebills, insurance, and delivery receipts are verified.
- Claims: OS&D records, delivery receipt review, reweigh and reclass decisions, claim documents, claim updates, and claim audit events are verified.
- Audit: actor, company, route, operation, correlation id, idempotency key, changed fields, redaction, and export metadata are verified.
- Smoke checks: authenticated page load, auth rejection, company scope, read routes, mutation denial, document generation, tender, billing, claims, and audit export smoke checks pass.
- LTL post-deploy browser smoke: `docs/ltl-post-deploy-browser-smoke.md`, `scripts/ltl-post-deploy-browser-smoke-check.ps1`, and `npm run test:e2e:post-deploy:ltl` verify `/ltl-orders` and `/ltl-orders/new` against IBM Code Engine behavior with `PLAYWRIGHT_SKIP_WEB_SERVER=1`.
- Production signoff: release owner, operations, QA, security, billing, and business signoff confirm every checklist item has current evidence.

## Release Rule

Any missing, stale, or failed item above blocks production release. Do not deploy, promote, or mark LTL Orders production ready until all checklist keys have verified evidence.
