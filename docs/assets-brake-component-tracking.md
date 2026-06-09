# Assets Brake Component Tracking

Asset brake component tracking is documented in `docs/assets-brake-component-tracking.md` as the production contract for brake records on company-scoped Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Workflow

Brake component tracking stores brake inspection date, component state, defect state, repair date, and next due date. It puts an Asset on hold for critical brake defects, links brake records to inspection documents, and audits brake updates.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Hydrates `brake_components` for the selected Asset inspector. | `assets.read` |
| `GET /api/assets/:id/brake-components` | Returns brake inspection date, component state, defect state, repair date, next due date, inspection document route, status label, and maintenance hold state. | `assets.read` |
| `PUT /api/assets/:id/brake-components` | Replaces the asset brake component set and applies maintenance hold when required. | `assets.update` |

## Production Controls

- Validate brake inspection date, component state, defect state, repair date, and next due date before storage in `asset_brake_components`.
- Put asset on hold for critical brake defects through `asset_brake_component_requires_hold` and maintenance-hold asset updates.
- Link brake records to inspection documents through `inspection_document_id` and Inspection document route evidence.
- Audit brake updates through `asset_brake_component_audit_event` with operation `asset_brake_component_updated`; failures surface `asset_brake_component_audit_failed`.
- Do not store provider secrets, raw credentials, or unrelated external payloads in brake component records or route docs.

## Local Gate

Run `scripts/assets-brake-component-tracking-check.ps1` before marking brake component tracking production ready. Passing output is `Assets brake component tracking contract passed.`
