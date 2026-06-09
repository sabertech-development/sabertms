# Assets Reefer Alarm History

Asset reefer alarm history is documented in `docs/assets-reefer-alarm-history.md` as the production contract for reefer alarm lifecycle records on company-scoped Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Reefer alarm history tracks alarm code, severity, timestamp, cleared state, cleared by, and provider. It routes unresolved critical alarms to Tasks, links alarm records to maintenance issues, and shows recent alarms in the `/assets?selected_id={asset_id}` inspector section `Reefer Alarms`.

## Routes

| Route | Purpose | Permissions |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes recent reefer alarm history in Asset detail. | `assets.read` |
| `GET /api/assets/:id/reefer-alarms` | Returns recent alarms, unresolved critical count, Tasks route, and maintenance issue links. | `assets.read` |
| `POST /api/assets/:id/reefer-alarms` | Creates an alarm record with provider, severity, task routing, and optional maintenance issue link. | `assets.update` |
| `PATCH /api/assets/:id/reefer-alarms/:alarm_id` | Clears or updates an alarm record with cleared state, cleared by, cleared timestamp, maintenance issue link, and notes. | `assets.update` |

## Production Controls

- Validate alarm code, severity, timestamp, cleared state, cleared by, and provider before storage in `asset_reefer_alarms`.
- Route unresolved critical alarms to Tasks by requiring `task_id` on critical alarm creation and returning `Tasks route` links.
- Link alarm records to maintenance issues through `maintenance_issue_id` and `Maintenance issue` inspector evidence.
- Audit alarm clear actions through `asset_reefer_alarm_audit_event` with operation `asset_reefer_alarm_cleared`; failures surface `asset_reefer_alarm_audit_failed`.
- Keep severity labels stable through `asset_reefer_alarm_severity_label`.

## Local Gate

Run `scripts/assets-reefer-alarm-history-check.ps1` before marking reefer alarm history production ready. Passing output is `Assets reefer alarm history contract passed.`
