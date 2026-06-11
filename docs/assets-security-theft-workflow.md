# Asset Security And Theft Workflow

Asset security and theft workflow is documented in `docs/assets-security-theft-workflow.md`.

## Scope

Security/Theft adds `GET /api/assets/:id/security-theft` and `PUT /api/assets/:id/security-theft`.

The workflow tracks stolen, suspected theft, recovered, police report, last known location, owner, and resolution in `asset_security_theft_cases`.

## Dispatch Prevention

Prevent dispatch while theft state is active. Active states are `suspected_theft` and `stolen`; updates in those states set dispatch blocked evidence so operators cannot treat the asset as available.

## Sensitive Details

Sensitive security details and police report evidence are permission-gated. Operators without asset sensitive, incident sensitive, security, admin, or search-admin permissions receive redacted indicators instead of raw details.

## Audit

Audit security status changes with `asset_security_theft_audit_event`, operation `asset_security_theft_status_updated`, before/after case snapshots, before/after Asset snapshots, dispatch prevention state, reason, route, and correlation id.

## Production Notes

This feature adds no IBM deployment route.
This feature adds no STLoads mutation route.
This feature adds no build step.
This feature adds no commit.
This feature adds no git push.

## Verification

Run `./scripts/assets-security-theft-check.ps1` to verify backend contracts, migration coverage, browser inspector wording, route documentation, acceptance criteria, and API route inventory entries.
