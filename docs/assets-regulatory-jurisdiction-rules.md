# Asset Regulatory Jurisdiction Rules

Asset regulatory jurisdiction rules are documented in `docs/assets-regulatory-jurisdiction-rules.md` and checked by `scripts/assets-regulatory-jurisdiction-rules-check.ps1`.

## Scope

Jurisdiction Rules adds `GET /api/assets/:id/jurisdiction-rules` and `PUT /api/assets/:id/jurisdiction-rules`.

The workflow stores one tenant-scoped `asset_regulatory_jurisdiction_rules` record per Asset. It stores jurisdiction requirements by asset type, operating region, permit type, inspection rule, and compliance document. It evaluates jurisdiction blockers during assignment and surfaces missing permits or expired requirements.

## Matching And Blockers

Jurisdiction matching requires asset type, operating region, permit type, and inspection rule. Missing compliance documents create missing permits blockers. Expired requirement status creates expired requirements blockers. Either blocker marks assignment as blocked.

## Audit

Rule updates write `asset_regulatory_jurisdiction_updated` with before/after rule snapshots, before/after Asset snapshots, asset type, operating region, permit type, inspection rule, compliance document presence, jurisdiction blockers, assignment blocker state, missing permits, expired requirements, jurisdiction matching, changed fields, reason, route, and correlation id. Audit failures return `asset_regulatory_jurisdiction_audit_failed`.

## Production Notes

This asset regulatory jurisdiction rules support adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

Run `scripts/assets-regulatory-jurisdiction-rules-check.ps1`, `scripts/assets-route-documentation-check.ps1`, and `scripts/assets-acceptance-criteria-check.ps1` before production signoff.
