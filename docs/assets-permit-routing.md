# Asset Permit Routing

Asset permit routing is documented in `docs/assets-permit-routing.md` and checked by `scripts/assets-permit-routing-check.ps1`.

## Scope

Permit Routing adds `GET /api/assets/:id/permit-routing` and `PUT /api/assets/:id/permit-routing`.

The workflow stores one tenant-scoped `asset_permit_routing_rules` record per Asset. It evaluates required permits based on asset type, lane, state, jurisdiction, commodity, size, and weight. It surfaces missing permit blockers during assignment and links permit documents to compliance.

## Matching And Blockers

Permit matching requires asset type, lane, state, jurisdiction, and required permit type. Missing permit documents create missing permit blockers and block assignment until a permit document is linked.

## Audit

Permit routing updates write `asset_permit_routing_updated` with before/after rule snapshots, before/after Asset snapshots, asset type, lane, state, jurisdiction, commodity, size, weight, missing permit blockers, permit documents, permit matching, assignment blocker state, changed fields, reason, route, and correlation id. Audit failures return `asset_permit_routing_audit_failed`.

## Production Notes

This asset permit routing support adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.

Run `scripts/assets-permit-routing-check.ps1`, `scripts/assets-route-documentation-check.ps1`, and `scripts/assets-acceptance-criteria-check.ps1` before production signoff.
