# Asset Post-Trip Inspection Workflow

Asset post-trip inspection workflow is documented in `docs/assets-post-trip-inspection-workflow.md`.

## Scope

The workflow adds `asset_post_trip_inspections` as the production record for driver post-trip inspection actions. It captures the post-trip checklist, driver, timestamp, odometer, defects, photos, signature, maintenance routing, completed load assignment link, and audit evidence.

## Routes

- `GET /api/assets/:id/post-trip-inspections` lists post-trip inspections for the same-company asset with optional result, completed load assignment, and maintenance routing filters.
- `POST /api/assets/:id/post-trip-inspections` creates an inspection and updates `assets.last_inspection`.
- `PATCH /api/assets/:id/post-trip-inspections/:inspection_id` revises an inspection, preserving before/after audit evidence.

## Production Behavior

Creates and updates require a driver, timestamp, odometer, non-empty post-trip checklist, signature, result, and reason. Checklist items require labels and pass/fail-style status. Defects are structured JSON records with description, severity, and status. Photo ids are bounded and deduplicated.

Reported defects and failed checklist items mark `maintenance_required`. Supplying a maintenance issue id marks the inspection as routed to maintenance and exposes the maintenance issue route. Failed or critical-open-defect inspections apply an asset maintenance hold and mark the asset unavailable. The completed load assignment id links the inspection to the load assignment completed before the post-trip inspection.

Audit events use `asset_post_trip_inspection_created` and `asset_post_trip_inspection_updated`; failed audit writes return `asset_post_trip_inspection_audit_failed`. Audit metadata includes checklist, driver, timestamp, odometer, defects, photos, signature presence, maintenance routing, completed load assignment, before/after asset snapshots, changed fields, reason, route, actor, company, and correlation id.

## Non-Scope Guardrails

This task adds no IBM deployment route.
This task adds no STLoads mutation route.
This task adds no build step.
This task adds no commit.
This task adds no git push.
