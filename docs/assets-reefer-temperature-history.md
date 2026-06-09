# Assets Reefer Temperature History

Asset reefer temperature history is documented in `docs/assets-reefer-temperature-history.md` as the production contract for recorded reefer temperatures on company-scoped Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Reefer temperature history stores temperature readings, setpoint, source, timestamp, probe, and alarm state for a selected Asset. It exposes recent temperature history in the inspector through `Reefer Temperature` rows and links warning or critical temperature exceptions to Tracking and Tasks.

## Routes

| Route | Purpose | Permissions |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes recent permission-safe reefer temperature history in Asset detail. | `assets.read` |
| `GET /api/assets/:id/reefer-temperature-history` | Returns recent readings, latest state label, exception count, Tracking route links, and Tasks route links. | `assets.read` |
| `POST /api/assets/:id/reefer-temperature-history` | Creates an audited temperature reading with source, timestamp, probe, alarm state, and required exception links. | `assets.update` |

## Production Controls

- Validate temperature readings, setpoint, source, timestamp, probe, and alarm state before storage in `asset_reefer_temperature_readings`.
- Link temperature exceptions to Tracking and Tasks by requiring `tracking_event_id` and `task_id` when alarm state is `warning` or `critical`.
- Surface `Tracking route` and `Tasks route` values in the API and inspector without provider secrets.
- Audit created readings with `asset_reefer_temperature_history_audit_event` and operation `asset_reefer_temperature_reading_created`; failures surface `asset_reefer_temperature_audit_failed`.
- Keep state label coverage in frontend tests through `asset_reefer_temperature_state_label`.

## Local Gate

Run `scripts/assets-reefer-temperature-history-check.ps1` before marking reefer temperature history production ready. Passing output is `Assets reefer temperature history contract passed.`
