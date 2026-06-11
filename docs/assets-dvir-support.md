# Asset DVIR Support

Asset DVIR support is documented in `docs/assets-dvir-support.md` as the production contract for driver vehicle inspection reports. This document adds no IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Scope

- Track driver vehicle inspection reports for `pre_trip` and `post_trip`.
- Require driver signature evidence on every DVIR.
- Support defect lists, unresolved critical defects, mechanic review, repair certification, and release status.
- Put an Asset on hold when unresolved critical defects remain.
- Audit DVIR lifecycle changes with before and after evidence.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id/dvir` | Lists DVIR reports for the selected Asset, filterable by type or release status. | `assets.maintenance` |
| `POST /api/assets/:id/dvir` | Creates a pre-trip or post-trip DVIR with driver signature, defects, and hold behavior. | `assets.maintenance` |
| `PATCH /api/assets/:id/dvir/:dvir_id` | Updates mechanic review, repair certification, release status, and defect lifecycle evidence. | `assets.maintenance` |

## Data Contract

DVIR rows are stored in `asset_dvir_reports` and represented by `AssetDvirReportRecord`, `AssetDvirReportView`, and `AssetDvirReportMutationRequest`. Validation uses `validate_asset_dvir_report_request`.

Defects are stored as JSON. Each defect must include a description and may include severity `minor`, `major`, or `critical`; status may be `open`, `reviewed`, `repaired`, `certified`, or `released`. A critical defect with an unresolved status counts as an unresolved critical defect.

Release status can be `clear`, `hold`, `certified`, or `released`. Released DVIRs require mechanic review approval, repair certification, certifier, and certification timestamp. A DVIR cannot be released while unresolved critical defects remain.

## Hold Behavior

When unresolved critical defects exist, the mutation marks `asset hold applied`, refreshes maintenance hold evidence, sets dispatch/maintenance hold state, and links the hold route to `/assets/{asset_id}/maintenance-hold`.

## Audit

Audit uses `asset_dvir_report_audit_event`, operations `asset_dvir_report_created` and `asset_dvir_report_updated`, routes `POST /api/assets/:id/dvir` and `PATCH /api/assets/:id/dvir/:dvir_id`, before and after Asset snapshots, before and after DVIR snapshots, driver signature presence, mechanic review, repair certification, release status, unresolved critical defects, hold evidence, reason, and correlation id. Audit failures return stable code `asset_dvir_report_audit_failed`.

## Verification

Run `scripts/assets-dvir-support-check.ps1` before marking DVIR support production ready. Passing output is `Assets DVIR support contract passed.`
