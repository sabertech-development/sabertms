# Asset Downtime Reason Codes

Asset downtime reason codes are documented for production in this file and checked by `scripts/assets-downtime-reason-codes-check.ps1`.

Implemented routes:

- `GET /api/assets/:id/downtime-reason`
- `PUT /api/assets/:id/downtime-reason`
- `GET /api/assets/:id`

The workflow stores tenant-scoped downtime reason evidence in `asset_downtime_reason_codes` and surfaces `Downtime Reason` in the Asset inspector. Standard downtime reasons are `maintenance`, `compliance`, `accident`, `damage`, `telematics`, `dispatch_hold`, `yard_hold`, and `unknown`. Unavailable assets require a concrete reason instead of `unknown`, reportable downtime exposes a report route, and updates audit `asset_downtime_reason_updated`.

Stable errors include `asset_downtime_reason_update_reason_required`, `asset_downtime_reason_required`, `asset_downtime_reason_invalid`, `asset_downtime_reason_owner_required`, `asset_downtime_reason_required_when_unavailable`, `asset_downtime_reason_query_failed`, `asset_downtime_reason_update_failed`, and `asset_downtime_reason_audit_failed`.

This downtime reason code work adds no IBM deployment route, adds no STLoads mutation route, adds no build step, adds no commit, and adds no git push.
