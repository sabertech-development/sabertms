# Asset Insurance Claims

Asset insurance claims are documented in `docs/assets-insurance-claims.md` and checked by `scripts/assets-insurance-claims-check.ps1`.

## Scope

Insurance Claims adds `GET /api/assets/:id/insurance-claims` and `PUT /api/assets/:id/insurance-claims`.

The workflow stores one tenant-scoped `asset_insurance_claims` record per Asset. It links insurance claims to accidents, damage, maintenance, documents, and accounting references while tracking claim number, carrier, amount, status, owner, and resolution.

## Permissions

Read access requires `assets.read`. Updates require `assets.update`.

Claim financial fields are permission-gated. Claim amount and currency are returned only to users with asset cost, accounting, claims financial, admin, or search-admin visibility. Users without that visibility receive `claim_financial_fields_restricted`.

## Audit

Claim updates write `asset_insurance_claim_updated` with before/after claim snapshots, before/after Asset snapshots, changed fields, accident reference, damage link, maintenance link, document links, accounting reference, claim number, carrier, amount presence, status, owner, resolution presence, reason, route, and correlation id. Audit failures return `asset_insurance_claim_audit_failed`.

## Production Notes

This asset insurance claims support adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

Run `scripts/assets-insurance-claims-check.ps1`, `scripts/assets-route-documentation-check.ps1`, and `scripts/assets-acceptance-criteria-check.ps1` before production signoff.
