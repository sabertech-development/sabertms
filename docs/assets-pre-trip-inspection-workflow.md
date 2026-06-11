# Asset Pre-Trip Inspection Workflow

Asset pre-trip inspection workflow is documented in `docs/assets-pre-trip-inspection-workflow.md`.

## Scope

The workflow adds `asset_pre_trip_inspections` as the production record for driver pre-trip inspection actions. It captures the pre-trip checklist, driver, timestamp, odometer, defects, photos, signature, dispatch blocked state, load assignment link, and audit evidence.

## Routes

- `GET /api/assets/:id/pre-trip-inspections` lists pre-trip inspections for the same-company asset with optional result and load assignment filters.
- `POST /api/assets/:id/pre-trip-inspections` creates an inspection and updates `assets.last_inspection`.
- `PATCH /api/assets/:id/pre-trip-inspections/:inspection_id` revises an inspection, preserving before/after audit evidence.

## Production Behavior

Creates and updates require a driver, timestamp, non-empty pre-trip checklist, signature, result, and reason. Checklist items require labels and pass/fail-style status. Defects are structured JSON records with description, severity, and status. Photo ids are bounded and deduplicated.

Failed or blocked results, failed checklist items, and open critical defects force `dispatch blocked` to true, apply a maintenance hold, mark the asset unavailable, and keep assignment validation protected by the existing hold checks. The optional load assignment id links the inspection to the dispatched load assignment that required it.

Audit events use `asset_pre_trip_inspection_created` and `asset_pre_trip_inspection_updated`; failed audit writes return `asset_pre_trip_inspection_audit_failed`. Audit metadata includes checklist, driver, timestamp, odometer, defects, photos, signature presence, dispatch block state, load assignment id, before/after asset snapshots, changed fields, reason, route, actor, company, and correlation id.

## Non-Scope Guardrails

This task adds no IBM deployment route.
This task adds no STLoads mutation route.
This task adds no build step.
This task adds no commit.
This task adds no git push.
