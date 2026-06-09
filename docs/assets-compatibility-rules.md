# Assets Compatibility Rules

Asset compatibility rules are the production contract for matching assets against customer, commodity, lane, equipment, carrier, compliance, capability, and temperature requirements before assignment.

## Route Contract

- `GET /api/assets/:id` includes `compatibility_rules` and `compatibility_decision` for the selected Asset inspector.
- `GET /api/assets/:id/compatibility` returns the focused compatibility rule record and decision.
- `PUT /api/assets/:id/compatibility` replaces the active company-scoped rule record after validation and writes mutation audit evidence.

## Matching Requirements

Compatibility decisions combine the durable Asset profile with optional rule requirements. Dimensions, capacity, and temperature use `validate_asset_load_compatibility`; equipment and capability requirements compare against equipment class, equipment type, operational capabilities, and capability flags; carrier requirements compare against the assigned carrier; compliance requirements block when compliance hold or compliance flags require review. Customer, commodity, and lane requirements surface assignment blockers for dispatcher review because those policies often depend on customer contracts, commodity handling rules, and lane restrictions outside the Asset row.

## Assignment Blockers And Override

Assignment blockers are returned as stable codes in `compatibility_decision.blockers`, including equipment, carrier, compliance, capability, and temperature blockers plus review-required blockers for customer, commodity, and lane policies. A permissioned override is allowed only when `override_allowed` is true. When `override_requires_reason` is true, the operator must provide a reason before policy permits the assignment override.

## Audit compatibility changes

Rule updates audit `asset_compatibility_rules_update` on `PUT /api/assets/:id/compatibility` with before and after rule snapshots, compatibility decisions, availability snapshots, changed fields, reason, actor, company scope, and correlation id. Audit failures return `asset_compatibility_audit_failed` so a policy update cannot silently bypass evidence capture.

## Local Gate

Run `scripts/assets-compatibility-rules-check.ps1` before release signoff. The gate verifies route documentation, backend and frontend contract terms, migration coverage, assignment blockers, permissioned override with reason, and audit compatibility changes.
