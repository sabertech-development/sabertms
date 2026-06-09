# Assets Reefer Controls

Asset reefer controls document the production contract for temperature-control command state on company-scoped Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Reefer controls store reefer setpoint, operating mode, fuel state, alarm state, temperature range, and command availability for a selected Asset. The data is exposed on `GET /api/assets/:id`, `GET /api/assets/:id/reefer-controls`, and `PUT /api/assets/:id/reefer-controls`, and appears in the `/assets?selected_id={asset_id}` inspector section `Reefer Controls`.

## Routes

| Route | Purpose | Permissions |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes the permission-filtered reefer control read model in Asset detail. | `assets.read` |
| `GET /api/assets/:id/reefer-controls` | Returns focused reefer controls for the selected same-company Asset. | `assets.read` |
| `PUT /api/assets/:id/reefer-controls` | Updates setpoint, mode, state, command availability, provider key, and command result metadata. | `assets.update`; remote commands also require `assets.reefer.command`, `assets.telematics.command`, `assets.admin`, or `search.admin` |

## Production Controls

- Permission-gate remote commands so operators without command permission see restricted command state and cannot send remote command mutations.
- Audit setpoint and mode changes through `asset_reefer_controls_audit_event` with operation `asset_reefer_controls_updated`.
- Surface command failures without exposing provider secrets by returning stable command status and error codes while redacting provider payloads.
- Validate temperature bounds, temperature range ordering, operating mode, fuel state, alarm state, command status, and update reason before writing `asset_reefer_controls`.

## Local Gate

Run `scripts/assets-reefer-controls-check.ps1` before marking reefer controls production ready. Passing output is `Assets reefer controls contract passed.`
