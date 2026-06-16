# Asset Environmental Compliance

Asset environmental compliance is documented in `docs/assets-environmental-compliance.md` and checked by `scripts/assets-environmental-compliance-check.ps1`.

## Scope

Environmental Compliance adds `GET /api/assets/:id/environmental-compliance` and `PUT /api/assets/:id/environmental-compliance`.

The workflow stores one tenant-scoped `asset_environmental_compliance_profiles` record per Asset. It tracks emissions class, fuel type, clean-air restrictions, CARB or jurisdictional requirements, and reporting eligibility. It surfaces environmental compliance blockers by region and permission-gates regulatory report exports.

## Reporting And Blockers

Environmental compliance blockers surface when clean-air restrictions apply, CARB is required without matching jurisdictional requirements, or an operator explicitly marks the profile blocked. Regulatory report exports are available only to users with environmental export, compliance export, asset admin, or search admin visibility.

## Audit

Environmental compliance updates write `asset_environmental_compliance_updated` with before/after profile snapshots, before/after Asset snapshots, emissions class, fuel type, clean-air restrictions, CARB, jurisdictional requirements, reporting eligibility, environmental compliance blockers, regulatory report exports, changed fields, reason, route, and correlation id. Audit failures return `asset_environmental_compliance_audit_failed`.

## Production Notes

This asset environmental compliance support adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

Run `scripts/assets-environmental-compliance-check.ps1`, `scripts/assets-route-documentation-check.ps1`, and `scripts/assets-acceptance-criteria-check.ps1` before production signoff.
