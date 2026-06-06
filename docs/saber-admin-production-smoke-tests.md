# Saber Tech Admin Production Smoke Tests

This document defines the repeatable production smoke coverage for the Saber Tech administrative center. These checks protect trial lead capture, internal follow-up, admin-only visibility, and export workflows before a Code Engine revision is treated as production ready.

## Scope

Smoke coverage must verify this authenticated browser route:

- `/saber-admin`

Smoke coverage must verify these API routes and contracts:

- `GET /api/auth/session`
- `GET /api/saber-admin/leads`
- `GET /api/saber-admin/leads/export`
- `GET /api/saber-admin/leads/:id`
- `GET /api/saber-admin/leads/:id/usage`
- `PATCH /api/saber-admin/leads/:id/workflow`
- `GET /api/saber-admin/system-health`

## Required Checks

1. Internal admin login:
   - A Saber Tech internal admin can sign in and reach `/saber-admin`.
   - `GET /api/auth/session` returns an authenticated user with `sabertech.admin.access`.
   - Ordinary customer-company users, carrier users, trial users, and operators without the admin permission receive forbidden access for a non-admin user without lead data.

2. Admin navigation:
   - The Saber Tech admin navigation item is visible only to sessions with `sabertech.admin.access`.
   - Direct route access by non-admin users renders a generic unavailable state and does not disclose admin route details.
   - Browser console smoke has no panics, failed-resource loops, raw 403 spam, or auth redirect loops.

3. Lead list:
   - `GET /api/saber-admin/leads` loads a company-safe lead list for the internal admin role.
   - Filters for status, company, owner, date range, and limit are preserved in the route.
   - Empty results render `No records` and do not create browser-invented rows.

4. Lead detail:
   - `GET /api/saber-admin/leads/:id` returns selected lead identity, safe activity, consent state, usage summary, notes, follow-up tasks, and conversion state.
   - `GET /api/saber-admin/leads/:id/usage` returns safe usage counts and hot lead signals without credentials, private customer data, margin, or raw audit payloads.

5. Lead update:
   - `PATCH /api/saber-admin/leads/:id/workflow` requires `x-sabertms-csrf`, `idempotency-key`, permission, and reason.
   - Owner assignment, lead status, follow-up date, internal note, contacted state, converted state, and follow-up task creation are audited.
   - Failed mutations show plain operator-safe errors.

6. Export:
   - `GET /api/saber-admin/leads/export` works for CSV and Excel-compatible output.
   - Export requires permission, export reason, rate limiting, and audit logging.
   - Exported files include safe lead identity, follow-up fields, and summary usage counts only.

7. Suppression:
   - Suppression requires `sabertech.suppression`.
   - Suppression sets do-not-contact state and blocks follow-up task creation.
   - Suppression writes workflow event evidence and audit records without exposing private note content.

8. System health:
   - `GET /api/saber-admin/system-health` returns sanitized status, database configured state, route scope, redacted secrets marker, health widgets, and deployment state.
   - Degraded health returns a safe degraded response instead of causing browser panics or failed-resource loops.

9. Demo and placeholder protection:
   - Production accounts must show no demo or placeholder lead data.
   - Demo pack data remains isolated to explicitly approved internal demo accounts only.
   - Empty states must be true empty, denied, unavailable, degraded, or failed states.

10. Release decision:
   - Release is blocked when login fails, admin navigation is exposed to non-admin users, lead list/detail/update/export/suppression/system-health fails, forbidden access leaks lead data, browser console contains panics, failed-resource loops, raw 403 spam, auth redirect loops, route documentation is stale, or demo/placeholder lead data appears in production accounts.
   - Evidence must record environment, commit, image, migration set, smoke account role, route results, browser console result, failed checks, and owner signoff.

## Repeatable Script

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/saber-admin-production-smoke-check.ps1
```

The script verifies that this document and `apiroutes.md` contain the required admin smoke-test coverage. Live browser or HTTP execution can be layered on top of this gate with environment-provided credentials only.

## Credential Policy

Smoke credentials must come from approved secret sources such as environment variables or an external secret manager. Do not store credentials, cookies, bearer tokens, screenshots with private lead data, database URLs, provider payloads, margin, cost, private notes, or registry secrets in the repository.

## Expected Evidence Artifacts

Release evidence must include the command used, route list, pass or fail result, git commit, migration set, browser console result, and owner signoff. Browser traces, screenshots, and reports may be retained only when they do not contain restricted data.
