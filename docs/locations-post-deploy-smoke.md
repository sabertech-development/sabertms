# Locations Post-Deploy Smoke

This checklist verifies the Locations surface after deployment without creating routes, deploying to IBM, mutating STLoads, creating loads, or publishing external data. Run it with environment-provided credentials only and record sanitized evidence.

## Required Checks

1. Authenticated session
   - Verify `GET /api/auth/session` returns an authenticated operator session with company scope and Location permissions.
   - Evidence may include status, company-safe label, permission summary, role, and correlation id only.

2. Location list
   - Verify `/locations` renders from `GET /api/locations?q={query}&limit={limit}` with company-scoped rows or a valid empty state.
   - The list must contain no demo records, no placeholder records, no stack traces, and no cross-company data.
   - Evidence may include status, row count, active filters, next cursor state, and correlation id.

3. Location detail
   - Verify `/locations/:location_id` and `/locations?selected_id={location_id}` hydrate `GET /api/locations/:id` for an in-company Location.
   - Verify a guessed or cross-company id returns the stable not found or permission-denied state.
   - Evidence may include status, selected Location id, visible section names, stable error label, and correlation id.

4. Contacts, hours, appointment rules, and access rules
   - Verify `GET /api/locations/:id/contacts`, `GET /api/locations/:id/hours`, `GET /api/locations/:id/appointment-rules`, and `GET /api/locations/:id/access-rules` hydrate operator-visible sections.
   - Empty, configured, and denied states must be stable and must not expose restricted instruction bodies.
   - Evidence may include section counts, route, status, redaction state, and correlation id.

5. Geofence and permission-gated coordinates
   - Verify `GET /api/locations/:id/geofence` returns a company-scoped geofence state or stable empty state.
   - Verify precise coordinates are visible only to permissioned operators and are redacted for unpermissioned operators in page state, API response, exports, browser console output, and evidence.
   - Evidence may include permission state, redacted-field list, route, status, and correlation id.

6. Linked customers, linked carriers, and load history
   - Verify `GET /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, and `GET /api/locations/:id/load-history` return bounded company-scoped responses or stable empty states.
   - Linked records and load history must not leak margin, cost, private notes, or cross-company identifiers to unpermissioned operators.
   - Evidence may include counts, route, status, permission set, and correlation id.

7. Permission-gated restricted instructions
   - Verify `GET /api/locations/:id/restricted-instructions` returns allowed restricted instructions only to permissioned operators.
   - Verify an unpermissioned operator receives redacted restricted instructions and cannot inspect restricted values through the page, API response, export evidence, or browser console.
   - Evidence may include role, permission set, redacted-field list, route, status, and correlation id.

## Route Inventory

Core smoke routes are `/locations`, `/locations/:location_id`, `/locations?selected_id={location_id}`, `GET /api/auth/session`, `GET /api/locations?q={query}&limit={limit}`, `GET /api/locations/:id`, `GET /api/locations/:id/contacts`, `GET /api/locations/:id/hours`, `GET /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `GET /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, and `GET /api/locations/:id/restricted-instructions`.

The full Location API inventory remains smoke-documentation aware: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Release Gate

release is blocked when authenticated session, location list, location detail, contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, load history, permission-gated coordinates, or permission-gated restricted instructions fail. Release is also blocked by demo data, placeholder data, broken company scope, missing redaction, leaked restricted instructions, leaked precise coordinates, stack traces, raw SQL errors, unsafe permission denials, or missing route documentation.

## Evidence Hygiene

Use `LOCATIONS_PUBLIC_BASE_URL`, `LOCATIONS_SMOKE_EMAIL`, `LOCATIONS_SMOKE_LOCATION_ID`, `LOCATIONS_SMOKE_COORDINATE_DENY_ROLE`, and `LOCATIONS_SMOKE_RESTRICTED_DENY_ROLE` from the deployment environment or secure runner configuration. Do not store cookies, bearer values, session payloads, raw contact values, restricted instruction values, precise coordinates, credentials, authorization headers, provider payloads, private notes, margin, cost, or database URLs in evidence.

## Local Contract

Run `scripts/locations-post-deploy-smoke.ps1` before release signoff to verify this checklist, `apiroutes.md`, and the local smoke contract stay aligned.
