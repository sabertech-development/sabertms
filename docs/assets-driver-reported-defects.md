# Asset Driver Reported Defects

Asset driver reported defects are documented in `docs/assets-driver-reported-defects.md`.

## Scope

The workflow adds `asset_driver_reported_defects` as the production record for driver reported defects. It allows drivers or operators to report defects against an asset and tracks severity, category, notes, photos, asset hold recommendation, maintenance work order linkage, status, and audit evidence.

## Routes

- `GET /api/assets/:id/driver-defects` lists driver reported defects for the same-company asset with optional status, severity, and maintenance work order filters.
- `POST /api/assets/:id/driver-defects` creates a defect report and applies an asset hold when severity or recommendation requires it.
- `PATCH /api/assets/:id/driver-defects/:defect_id` revises defect status, routing, work order linkage, resolution notes, and hold recommendation evidence.

## Production Behavior

Creates and updates require driver, timestamp, severity, category, notes, and reason. Severity values are low, medium, high, critical, and out_of_service. Categories cover brake, tire, reefer, engine, lights, body, safety, trailer, cab, and other. Photos are bounded and deduplicated.

Critical or out_of_service defects automatically set the asset hold recommendation and apply a maintenance hold while the defect remains open or routed. Routed defects require a maintenance work order or maintenance issue link. Resolved or closed defects require resolution notes. The response exposes maintenance work order and maintenance issue routes for operators.

Audit events use `asset_driver_reported_defect_created` and `asset_driver_reported_defect_updated`; failed audit writes return `asset_driver_reported_defect_audit_failed`. Audit metadata includes driver, timestamp, severity, category, notes, photos, asset hold recommendation, maintenance work order, maintenance issue, status, before/after asset snapshots, changed fields, reason, route, actor, company, and correlation id.

## Non-Scope Guardrails

This task adds no IBM deployment route.
This task adds no STLoads mutation route.
This task adds no build step.
This task adds no commit.
This task adds no git push.
