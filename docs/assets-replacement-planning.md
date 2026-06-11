# Asset Replacement Planning

Asset replacement planning is documented in `docs/assets-replacement-planning.md`.

## Scope

Replacement Planning adds `GET /api/assets/:id/replacement-planning` and `PUT /api/assets/:id/replacement-planning`.

The workflow tracks age, mileage, maintenance cost, downtime, utilization, lease expiration, and replacement recommendation in `asset_replacement_plans`. Planning rows can link replacement recommendations to Tasks through `planning_task_id` and expose a task route for operator follow-up.

## Financial Values

Financial recommendation values include maintenance cost and replacement budget. They are permission-gated and redacted unless the operator can view asset cost, depreciation, accounting, or admin financial fields.

## Audit

Audit planning decisions with `asset_replacement_plan_audit_event`, operation `asset_replacement_plan_updated`, before/after planning snapshots, replacement recommendation, task linkage, reason, route, and correlation id.

## Production Notes

This feature adds no IBM deployment route.
This feature adds no STLoads mutation route.
This feature adds no build step.
This feature adds no commit.
This feature adds no git push.

## Verification

Run `./scripts/assets-replacement-planning-check.ps1` to verify backend contracts, migration coverage, browser inspector wording, route documentation, acceptance criteria, and API route inventory entries.
