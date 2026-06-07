# Shippers Post-Deploy Smoke

This checklist verifies the Shippers surface after deployment without creating routes, deploying to IBM, mutating STLoads, creating loads, or publishing external data. Run it with environment-provided credentials only and record sanitized evidence.

## Required Checks

1. Authenticated session
   - Verify `GET /api/auth/session` returns an authenticated operator session with company scope and Shipper permissions.
   - Evidence may include status, company-safe label, permission summary, and correlation id only.

2. Shipper list
   - Verify `/shippers` renders from `GET /api/shippers` with company-scoped rows or a valid empty state.
   - The list must contain no demo records, no placeholder records, no stack traces, and no cross-company data.
   - Evidence may include status, row count, next cursor state, active filters, and correlation id.

3. Shipper detail
   - Verify `/shippers/:shipper_id` and `/shippers?selected_id={shipper_id}` hydrate `GET /api/shippers/:id` for an in-company Shipper.
   - Verify a guessed or cross-company id returns the stable not found or permission-denied state.
   - Evidence may include status, selected Shipper id, visible section names, stable error label, and correlation id.

4. Contacts and pickup locations
   - Verify `GET /api/shippers/:id/contacts` and `GET /api/shippers/:id/locations` return company-scoped arrays for the selected Shipper.
   - The Shippers detail view must show contacts and pickup locations without fake fallback rows.
   - Evidence may include contacts count, pickup locations count, route, status, and correlation id.

5. Pickup rules and access rules
   - Verify `GET /api/shippers/:id/pickup-rules` and `GET /api/shippers/:id/access-rules` hydrate the operator-visible rule sections.
   - Rule smoke evidence must show stable empty, configured, or denied states without exposing restricted instruction bodies.

6. Commodity rules and document requirements
   - Verify `GET /api/shippers/:id/commodity-rules` and `GET /api/shippers/:id/document-requirements` hydrate company-scoped rule data.
   - Evidence may include rule counts, document requirement counts, status, and correlation id.

7. Load defaults, pickup history, and performance sections
   - Verify `GET /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/load-history`, and `GET /api/shippers/:id/performance` return bounded, company-scoped responses or stable empty states.
   - Performance sections must not leak restricted financial values to unpermissioned operators.

8. Permission-gated restricted instructions and credential references
   - Verify `GET /api/shippers/:id/restricted-instructions` returns allowed restricted instructions only to permissioned operators.
   - Verify an unpermissioned operator receives redacted restricted instructions and credential references and cannot inspect restricted values through the page, API response, export evidence, or browser console.
   - Evidence may include role, permission set, redacted-field list, route, status, and correlation id.

## Release Gate

release is blocked when authenticated session, shipper list, shipper detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, pickup history, performance sections, permission-gated restricted instructions, or credential references fail. Release is also blocked by demo data, placeholder data, broken company scope, missing redaction, leaked restricted instructions, leaked credential references, stack traces, raw SQL errors, or missing route documentation.

## Evidence Hygiene

Use `SHIPPERS_PUBLIC_BASE_URL`, `SHIPPERS_SMOKE_EMAIL`, `SHIPPERS_SMOKE_SHIPPER_ID`, and `SHIPPERS_SMOKE_REDACTED_ROLE` from the deployment environment or secure runner configuration. Do not store cookies, bearer values, session payloads, raw contact values, restricted instruction values, credential reference values, credentials, authorization headers, or database URLs in evidence.

## Local Contract

Run `scripts/shippers-post-deploy-smoke.ps1` before release signoff to verify this checklist, `apiroutes.md`, and the local smoke contract stay aligned.
