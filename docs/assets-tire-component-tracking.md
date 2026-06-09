# Assets Tire Component Tracking

Asset tire component tracking is documented in `docs/assets-tire-component-tracking.md` as the production contract for tire records on company-scoped Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Workflow

Tire component tracking stores tire position, serial, install date, tread depth, pressure, inspection date, and replacement state. It surfaces tire defects and overdue inspections in `/assets?selected_id={asset_id}` through the inspector section `Tire Components`, links tire issues to maintenance, and audits tire component changes.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Hydrates `tire_components` for the selected Asset inspector. | `assets.read` |
| `GET /api/assets/:id/tire-components` | Returns tire position, serial, install date, tread depth, pressure, inspection date, replacement state, defect state, status label, and maintenance issue route. | `assets.read` |
| `PUT /api/assets/:id/tire-components` | Replaces the asset tire component set and records the reason for component changes. | `assets.update` |

## Production Controls

- Validate tire position, serial, install date, tread depth, pressure, inspection date, and replacement state before storage in `asset_tire_components`.
- Surface tire defects and overdue inspections through `asset_tire_component_status_label`.
- Link tire issues to maintenance through `maintenance_issue_id` and Maintenance issue route evidence when `asset_tire_component_requires_maintenance` is true.
- Audit tire component changes through `asset_tire_component_audit_event` with operation `asset_tire_component_updated`; failures surface `asset_tire_component_audit_failed`.
- Do not store provider secrets, raw credentials, or unrelated external payloads in tire component records or route docs.

## Local Gate

Run `scripts/assets-tire-component-tracking-check.ps1` before marking tire component tracking production ready. Passing output is `Assets tire component tracking contract passed.`
