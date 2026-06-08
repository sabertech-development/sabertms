# Saber Tech Admin Production Smoke Tests

This runbook defines the repeatable production smoke coverage for the Saber Tech administrative center. It protects trial lead capture, internal follow-up, admin-only visibility, audit evidence, and export workflows before a Code Engine revision is treated as production ready.

## Scope

Smoke coverage must verify these browser routes:

- `/saber-admin/login`
- `/saber-admin`

Smoke coverage must verify these API routes and contracts:

- `POST /api/auth/login`
- `GET /api/auth/session`
- `GET /api/saber-admin/leads`
- `GET /api/saber-admin/lead-metrics`
- `GET /api/saber-admin/leads/export`
- `GET /api/saber-admin/leads/:id`
- `GET /api/saber-admin/leads/:id/usage`
- `GET /api/saber-admin/audit`
- `PATCH /api/saber-admin/leads/:id/workflow`
- `POST /api/saber-admin/leads/:id/notes`
- `POST /api/saber-admin/leads/:id/follow-ups`
- `PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete`
- `POST /api/saber-admin/leads/:id/contact-events`
- `GET /api/saber-admin/system-health`

## Credential Policy

Smoke credentials must come from environment-provided credentials only:

- `SABER_ADMIN_SMOKE_BASE_URL`
- `SABER_ADMIN_SMOKE_EMAIL`
- `SABER_ADMIN_SMOKE_PASSWORD`
- `SABER_ADMIN_SMOKE_LEAD_ID` for mutation smoke
- `SABER_ADMIN_SMOKE_EXPECT_COMPANY` optional
- `SABER_ADMIN_SMOKE_MUTATION=1` to permit note, contact event, follow-up, and workflow mutations against the dedicated smoke lead
- `SABER_ADMIN_SMOKE_EXPORT_DENY_EMAIL` and `SABER_ADMIN_SMOKE_EXPORT_DENY_PASSWORD` optional for export denial coverage

Never store admin credentials in repo. Do not commit passwords, cookies, bearer tokens, screenshots with private lead data, database URLs, provider payloads, margin, cost, private notes, registry secrets, or smoke evidence containing restricted data.

## Required Checks

1. Internal admin login:
   - A Saber Tech internal admin signs in through `POST /api/auth/login`.
   - The browser route `/saber-admin/login` is reachable without rendering the TMS operator shell.
   - `GET /api/auth/session` returns an authenticated user with `sabertech.admin.access`.
   - Ordinary customer-company users, carrier users, trial users, and operators without the admin permission receive forbidden access for a non-admin user without lead data.

2. Admin navigation:
   - The Saber Tech admin navigation item is visible only to sessions with `sabertech.admin.access`.
   - Direct route access by non-admin users renders a generic unavailable state and does not disclose admin route details.
   - Browser console smoke has no panics, failed-resource loops, raw 403 spam, or auth redirect loops.

3. Lead list and metrics:
   - `GET /api/saber-admin/leads` loads a safe lead list for the internal admin role.
   - `GET /api/saber-admin/lead-metrics` returns real persisted counts for total leads, new, contacted, follow-up due, hot, converted, do-not-contact, and failed signups.
   - Filters for status, company, owner, date range, and limit are preserved in the route.
   - Empty results render `No records` and do not create browser-invented rows.

4. Lead detail:
   - `GET /api/saber-admin/leads/:id` returns selected lead identity, safe activity, consent state, usage summary, notes, follow-up tasks, contact history, and conversion state.
   - `GET /api/saber-admin/leads/:id/usage` returns safe usage counts and hot lead signals without credentials, private customer data, margin, or raw audit payloads.

5. Note creation:
   - `POST /api/saber-admin/leads/:id/notes` requires `x-sabertms-csrf: saber-admin.v1`, `idempotency-key`, permission, and note body.
   - The smoke note must be terse, clearly marked as release smoke, and must not contain lead private data.
   - The detail route must hydrate the note after creation.

6. Contact event creation:
   - `POST /api/saber-admin/leads/:id/contact-events` requires `x-sabertms-csrf: saber-admin.v1`, `idempotency-key`, permission, contacted_at, contact_method, outcome, contacted_by, and note_body.
   - The detail route must hydrate the contact event after creation.

7. Follow-up scheduling:
   - `POST /api/saber-admin/leads/:id/follow-ups` requires `x-sabertms-csrf: saber-admin.v1`, `idempotency-key`, permission, owner, due_at, priority, reminder_state, reason, and duplicate-active protection.
   - `PATCH /api/saber-admin/leads/:id/follow-ups/:task_id/complete` is covered when the smoke creates a dedicated follow-up task.

8. Lead update:
   - `PATCH /api/saber-admin/leads/:id/workflow` requires `x-sabertms-csrf: saber-admin.v1`, `idempotency-key`, permission, and reason.
   - Owner assignment, lead status, follow-up date, internal note, contacted state, converted state, and follow-up task creation are audited.
   - Failed mutations show plain operator-safe errors.

9. Export denial:
   - Export denial uses `SABER_ADMIN_SMOKE_EXPORT_DENY_EMAIL` and `SABER_ADMIN_SMOKE_EXPORT_DENY_PASSWORD` when provided.
   - `GET /api/saber-admin/leads/export` without export permission must return a safe forbidden response without lead data, credentials, cookies, tokens, private notes, margin, cost, or internal payloads.

10. Export allow:
   - `GET /api/saber-admin/leads/export` works for CSV and Excel-compatible output for an authorized admin with an explicit reason.
   - Export requires permission, export reason, rate limiting, and audit logging.
   - Exported files include safe lead identity, workflow fields, follow-up fields, hot-lead state, and summary usage counts only.

11. Suppression:
   - Suppression requires `sabertech.suppression`.
   - Suppression sets do-not-contact state and blocks follow-up task creation.
   - Suppression writes workflow event evidence and audit records without exposing private note content.

12. Audit trail:
   - `GET /api/saber-admin/audit` returns read-only audit rows filtered by route, operation, actor, lead, and date.
   - Audit rows include actor, route, operation, lead id, correlation id, timestamp, reason, and safe before/after or result state.
   - There is no UI or API path for audit mutation.

13. System health:
   - `GET /api/saber-admin/system-health` returns sanitized status, database configured state, route scope, redacted secrets marker, health widgets, and deployment state.
   - Degraded health returns a safe degraded response instead of causing browser panics or failed-resource loops.

14. Demo and placeholder protection:
   - Production accounts must show no demo or placeholder lead data.
   - Demo pack data remains isolated to explicitly approved internal demo accounts only.
   - Empty states must be true empty, denied, unavailable, degraded, or failed states.

15. Release decision:
   - Release is blocked when login fails, admin navigation is exposed to non-admin users, lead list/detail/note/contact event/follow-up/workflow/export denial/export allow/suppression/audit/system-health fails, forbidden access leaks lead data, browser console contains panics, failed-resource loops, raw 403 spam, auth redirect loops, route documentation is stale, or demo/placeholder lead data appears in production accounts.
   - Evidence must record environment, commit, image, migration set, smoke account role, route results, browser console result, failed checks, and owner signoff.

## Repeatable Script

Run the static documentation and route gate:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/saber-admin-production-smoke-check.ps1
```

Run the live credential-driven smoke after deploy:

```powershell
$env:SABER_ADMIN_SMOKE_BASE_URL = "https://sabertms.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud"
$env:SABER_ADMIN_SMOKE_EMAIL = "<from secret manager>"
$env:SABER_ADMIN_SMOKE_PASSWORD = "<from secret manager>"
$env:SABER_ADMIN_SMOKE_LEAD_ID = "<dedicated smoke lead id>"
$env:SABER_ADMIN_SMOKE_MUTATION = "1"
powershell -ExecutionPolicy Bypass -File scripts/saber-admin-production-smoke-check.ps1 -Live
```

The live script uses a PowerShell `WebRequestSession`, signs in with `POST /api/auth/login`, verifies `GET /api/auth/session`, opens `/saber-admin`, checks all read routes, runs mutation checks only when `SABER_ADMIN_SMOKE_MUTATION=1`, and never writes credentials or cookies to the repository.

## Expected Evidence Artifacts

Release evidence must include the command used, route list, pass or fail result, git commit, migration set, browser console result, export denial result, export allow result, mutation opt-in state, smoke lead id reference, and owner signoff. Browser traces, screenshots, and reports may be retained only when they do not contain restricted data.
