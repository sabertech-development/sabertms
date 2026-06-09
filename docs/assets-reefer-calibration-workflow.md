# Assets Reefer Calibration Workflow

Asset reefer calibration workflow is documented in `docs/assets-reefer-calibration-workflow.md` as the production contract for calibration records on company-scoped reefer Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Reefer calibration tracks calibration date, expiration, certificate document, provider, and result. It surfaces expiring and expired calibration in the `/assets?selected_id={asset_id}` inspector section `Reefer Calibration`, puts an Asset on compliance hold when required, and audits calibration updates.

## Routes

| Route | Purpose | Permissions |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes focused reefer calibration state in Asset detail. | `assets.read` |
| `GET /api/assets/:id/reefer-calibration` | Returns calibration status, certificate document route, provider, result, and compliance hold state. | `assets.read` |
| `PUT /api/assets/:id/reefer-calibration` | Upserts calibration date, expiration, certificate document, provider, result, and compliance hold requirement. | `assets.update` |

## Production Controls

- Validate calibration date, expiration, certificate document, provider, and result before storage in `asset_reefer_calibrations`.
- Surface expiring and expired calibration through `asset_reefer_calibration_status_label`.
- Put asset on compliance hold when required through `asset_reefer_calibration_requires_hold` and compliance-hold asset updates.
- Link the Certificate document through the Asset document route.
- Audit calibration updates through `asset_reefer_calibration_audit_event` with operation `asset_reefer_calibration_updated`; failures surface `asset_reefer_calibration_audit_failed`.

## Local Gate

Run `scripts/assets-reefer-calibration-workflow-check.ps1` before marking reefer calibration workflow production ready. Passing output is `Assets reefer calibration workflow contract passed.`
