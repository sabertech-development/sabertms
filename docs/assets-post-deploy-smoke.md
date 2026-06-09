# Assets Post-Deploy Smoke

This checklist verifies the deployed Assets surface without creating routes, deploying to IBM, mutating STLoads, creating loads, publishing external data, or storing secrets. Run it with environment-provided credentials only and record sanitized evidence.

## Required Checks

Check keys covered by this smoke contract: `authenticated_session`, `asset_list`, `asset_detail`, `assignments_section`, `maintenance_section`, `compliance_section`, `documents_section`, `telematics_section`, `permission_gated_cost_fields`, and `permission_gated_precise_location`.

1. Authenticated session
   - Verify `GET /api/auth/session` returns an authenticated operator session with company scope and the intended Assets permissions.
   - Evidence may include status, company-safe label, permission summary, smoke role, environment label, and correlation id only.

2. Asset list
   - Verify `/assets` renders from `GET /api/assets` with company-scoped rows or a valid empty state.
   - The list must contain no demo records, no placeholder records, no stack traces, no raw SQL, no credentials, no tokens, no precise location, no cost values, no raw provider payloads, and no cross-company data.
   - Evidence may include status, row count, selected filters, next cursor state, browser route, and correlation id.

3. Asset detail
   - Verify `/assets?selected_id={asset_id}` hydrates `GET /api/assets/:id` for an in-company Asset.
   - Verify guessed or cross-company ids return stable not found or permission-denied states.
   - Evidence may include selected Asset id, status, visible Profile and Availability sections, stable error label, and correlation id.

4. Assignments section
   - Verify `GET /api/assets/:id/assignments` returns bounded company-scoped assignment history for the selected Asset.
   - Verify `/assets/:asset_id/assignments` links stay route-safe and load/tracking links appear only when returned by the API.
   - Evidence may include assignment count, active assignment state, route, status, and correlation id.

5. Maintenance section
   - Verify `GET /api/assets/:id/maintenance`, `GET /api/assets/:id/maintenance-documents`, `GET /api/assets/:id/maintenance-hold`, `GET /api/assets/:id/inspections`, and `GET /api/assets/:id/out-of-service` render configured, empty, denied, or stable error states.
   - Maintenance smoke must not fabricate maintenance issues, PM schedules, documents, holds, inspections, or out-of-service rows.

6. Compliance section
   - Verify `GET /api/assets/:id/compliance`, `GET /api/assets/:id/compliance-hold`, and `GET /api/assets/:id/documents` render compliance summary, hold state, required document state, and expiration evidence.
   - Evidence may include compliance status, expired/hold state, document count, redaction state, route status, and correlation id.

7. Documents section
   - Verify `GET /api/assets/:id/documents` returns company-scoped documents and redacts sensitive document ids, names, URLs, and scan-pending content for unpermissioned roles.
   - Evidence may include document count, sensitive redaction flag, scan state, route status, and correlation id.

8. Telematics section
   - Verify `GET /api/assets/:id/tracking-provider`, `GET /api/assets/:id/telematics`, `GET /api/assets/:id/location-history`, and `GET /api/assets/:id/load-history` render tracking provider, latest telematics, location history, tracking links, and load links.
   - Stable stale, offline, failed, denied, and not-found states must not expose raw provider payloads, provider secrets, or fabricated GPS rows.

9. Permission-gated cost fields
   - Verify `GET /api/assets/:id/costs` and `GET /api/assets/:id/utilization` hide cost, revenue, margin, lease cost, operating cost, and utilization financial values from the redacted smoke role.
   - A permissioned cost/accounting/admin role may verify expected cost visibility, but evidence must record only field names, redaction state, route, status, and correlation id.

10. Permission-gated precise location fields
    - Verify `GET /api/assets/:id/telematics` and `GET /api/assets/:id/location-history` hide precise latitude/longitude from ordinary Assets read roles.
    - A permissioned precise-location role may verify expected precise location visibility, but evidence must record only redaction flags, route, status, and correlation id.

## Route Inventory

Browser routes covered by this smoke are `/assets`, `/assets?selected_id={asset_id}`, `/assets/:asset_id/assignments`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/compliance`, `/assets/:asset_id/documents`, `/assets/:asset_id/tracking-provider`, `/assets/:asset_id/telematics`, `/assets/:asset_id/location-history`, `/assets/:asset_id/audit`, `/assets/:asset_id/setup-completeness`, `/tracking?asset={unit_number}`, and `/loads?asset={unit_number}`.

API routes covered by this smoke are `GET /api/auth/session`, `GET /api/assets`, `GET /api/assets/:id`, `GET /api/assets/:id/assignments`, `GET /api/assets/:id/maintenance`, `GET /api/assets/:id/maintenance-documents`, `GET /api/assets/:id/maintenance-hold`, `GET /api/assets/:id/inspections`, `GET /api/assets/:id/out-of-service`, `GET /api/assets/:id/compliance`, `GET /api/assets/:id/compliance-hold`, `GET /api/assets/:id/documents`, `GET /api/assets/:id/tracking-provider`, `GET /api/assets/:id/telematics`, `GET /api/assets/:id/location-history`, `GET /api/assets/:id/utilization`, `GET /api/assets/:id/costs`, and `GET /api/assets/:id/load-history`.

## Release Gate

release is blocked when authenticated session, asset list, asset detail, assignments, maintenance, compliance, documents, telematics, permission-gated cost fields, permission-gated precise location fields, credential references, route documentation, or smoke evidence fails. Release is also blocked by demo records, placeholder records, broken company scope, leaked cost values, leaked precise location, leaked provider payloads, leaked credential references, stack traces, raw SQL errors, missing redaction, or missing owner signoff.

## Evidence Hygiene

Use `ASSETS_PUBLIC_BASE_URL`, `ASSETS_SMOKE_EMAIL`, `ASSETS_SMOKE_ASSET_ID`, `ASSETS_SMOKE_REDACTED_ROLE`, optional `ASSETS_SMOKE_COST_ROLE`, and optional `ASSETS_SMOKE_PRECISE_LOCATION_ROLE` from the deployment environment or secure runner configuration. Do not store cookies, bearer values, session payloads, raw Asset values, exact coordinates, cost values, provider payloads, provider secret references, credentials, authorization headers, or database URLs in evidence.

## Local Contract

Run `scripts/assets-post-deploy-smoke.ps1` before release signoff to verify this checklist, `apiroutes.md`, and the local smoke contract stay aligned.
