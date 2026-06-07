# Carriers Post-Deploy Smoke

This checklist verifies the Carriers surface after deployment without creating routes, deploying to IBM, mutating STLoads, or publishing external data. Run it with environment-provided credentials only and record sanitized evidence.

## Required Checks

1. Authenticated session
   - Verify `GET /api/auth/session` returns an authenticated operator session with company scope and carrier permissions.
   - Evidence may include status, company-safe label, permission summary, and correlation id only.

2. Carrier list
   - Verify `/carriers` renders from `GET /api/carriers` with company-scoped rows or a valid empty state.
   - The list must contain no demo records, no placeholder records, no stack traces, and no cross-company data.
   - Evidence may include status, row count, active filters, next cursor state, and correlation id.

3. Carrier detail
   - Verify `/carriers/:carrier_id` and `/carriers?selected_id={carrier_id}` hydrate `GET /api/carriers/:id` for an in-company carrier.
   - Verify a guessed or cross-company id returns the stable not found or permission-denied state.
   - Evidence may include status, selected carrier id, visible section names, stable error label, and correlation id.

4. Carrier operational sections
   - Verify contacts, compliance, insurance, documents, lanes, onboarding, and performance sections hydrate from `GET /api/carriers/:id/contacts`, `GET /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `GET /api/carriers/:id/documents`, `GET /api/carriers/:id/lanes`, `GET /api/carriers/:id/onboarding`, and `GET /api/carriers/:id/performance`.
   - The Carriers detail view must show real company-scoped arrays or safe empty states without fake fallback rows.
   - Evidence may include section status, item counts, blocker counts, selected carrier id, route list, and correlation id.

5. Permission-gated rate, tax, banking, and risk-note fields
   - Verify a permissioned finance or admin operator can see allowed rate, tax, banking, and risk-note fields through `GET /api/carriers/:id`, `GET /api/carriers/:id/rates`, and approved `GET /api/carriers/export` evidence.
   - Verify an unpermissioned operator receives redacted rate, tax, banking, and risk-note fields and cannot inspect restricted values through the page, API response, export evidence, or browser console.
   - Evidence may include role, permission set, redacted-field list, route, status, export redaction state, and correlation id.

## Release Gate

Release is blocked when authenticated session, carrier list, carrier detail, contacts, compliance, insurance, documents, lanes, onboarding, performance, or permission-gated rate, tax, banking, and risk-note checks fail. Release is also blocked by demo data, placeholder data, broken company scope, missing redaction, leaked restricted carrier values, stack traces, missing route documentation, or missing sanitized evidence.

## Evidence Hygiene

Use `CARRIERS_PUBLIC_BASE_URL`, `CARRIERS_SMOKE_EMAIL`, `CARRIERS_SMOKE_CARRIER_ID`, and `CARRIERS_SMOKE_REDACTED_ROLE` from the deployment environment or secure runner configuration. Do not store cookies, bearer values, session payloads, raw contact values, rate values, tax identifiers, banking values, risk notes, credentials, authorization headers, or database URLs in evidence.

## Local Contract

Run `scripts/carriers-post-deploy-smoke.ps1` before release signoff to verify this checklist, `apiroutes.md`, and the local smoke contract stay aligned.
