# Customers Post-Deploy Smoke

This checklist verifies the Customers surface after deployment without creating routes, deploying to IBM, mutating STLoads, or publishing external data. Run it with environment-provided credentials only and record sanitized evidence.

## Required Checks

1. Authenticated session
   - Verify `GET /api/auth/session` returns an authenticated operator session with company scope and customer permissions.
   - Evidence may include status, company-safe label, permission summary, and correlation id only.

2. Customer list
   - Verify `/customers` renders from `GET /api/customers` with company-scoped rows or a valid empty state.
   - The list must contain no demo records, no placeholder records, no stack traces, and no cross-company data.
   - Evidence may include status, row count, next cursor state, active filters, and correlation id.

3. Customer detail
   - Verify `/customers/:customer_id` and `/customers?selected_id={customer_id}` hydrate `GET /api/customers/:id` for an in-company customer.
   - Verify a guessed or cross-company id returns the stable not found or permission-denied state.
   - Evidence may include status, selected customer id, visible section names, stable error label, and correlation id.

4. Contacts and locations
   - Verify `GET /api/customers/:id/contacts` and `GET /api/customers/:id/locations` return company-scoped arrays for the selected customer.
   - The Customers detail view must show contacts and locations without fake fallback rows.
   - Evidence may include contacts count, locations count, route, status, and correlation id.

5. Permission-gated billing and credit fields
   - Verify a permissioned finance operator can see allowed billing and credit fields.
   - Verify an unpermissioned operator receives redacted billing and credit fields and cannot inspect restricted values through the page, API response, export evidence, or browser console.
   - Evidence may include role, permission set, redacted-field list, route, status, and correlation id.

## Release Gate

Release is blocked when authenticated session, customer list, customer detail, contacts and locations, or permission-gated billing and credit fields fail. Release is also blocked by demo data, placeholder data, broken company scope, missing redaction, leaked restricted billing or credit values, stack traces, or missing route documentation.

## Evidence Hygiene

Use `CUSTOMERS_PUBLIC_BASE_URL`, `CUSTOMERS_SMOKE_EMAIL`, `CUSTOMERS_SMOKE_CUSTOMER_ID`, and `CUSTOMERS_SMOKE_REDACTED_ROLE` from the deployment environment or secure runner configuration. Do not store cookies, bearer values, session payloads, raw contact values, financial values, credit values, credentials, authorization headers, or database URLs in evidence.

## Local Contract

Run `scripts/customers-post-deploy-smoke.ps1` before release signoff to verify this checklist, `apiroutes.md`, and the local smoke contract stay aligned.
