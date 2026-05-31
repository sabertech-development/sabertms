# Tracking role matrix

This matrix is the production permission contract for the Tracking tab. UI controls must be hidden or disabled when the session lacks the matching permission, and backend routes must enforce the same permission before reading restricted data or writing side effects.

Status values:

- `yes`: role may perform the action.
- `limited`: role may perform the action only inside normal operator limits, redaction rules, customer visibility rules, stale-write checks, idempotency, and audit requirements.
- `no`: role must not see an enabled control and backend routes must return a permission denial.

## Action permissions

| Action | Permission | Primary routes |
| --- | --- | --- |
| View tracking | `loads.tracking.read` | `GET /api/loadboard/loads/tracking`, `GET /api/loadboard/loads/:id/tracking`, `GET /api/loadboard/loads/:id/tracking/events`, `GET /api/loadboard/loads/tracking/dashboard` |
| View contact details | `loads.tracking.contact` | Tracking list, inspector, contact rows, customer-safe exports |
| View precise map/location | `loads.tracking.map` | Tracking map, GPS rows, precise coordinate display |
| Create check call | `loads.tracking.check_call` | `POST /api/loadboard/loads/:id/tracking/check-calls` |
| Update ETA | `loads.tracking.eta` | `POST /api/loadboard/loads/:id/tracking/eta` |
| Update location | `loads.tracking.location` | `POST /api/loadboard/loads/:id/tracking/location`, `POST /api/loadboard/loads/:id/tracking/gps/refresh` |
| Mark milestones | `loads.tracking.milestone` | `POST /api/loadboard/loads/:id/tracking/milestones`, `POST /api/loadboard/loads/:id/tracking/geofence-events` |
| Manage exceptions | `loads.tracking.exception` | `POST /api/loadboard/loads/:id/tracking/exceptions`, `PATCH /api/loadboard/loads/:id/tracking/exceptions/:exception_id`, `POST /api/loadboard/loads/:id/tracking/exceptions/:exception_id/resolve` |
| Send customer updates | `loads.tracking.customer_update` | `POST /api/loadboard/loads/:id/tracking/customer-updates` |
| Retry integrations | `loads.tracking.retry` | `POST /api/loadboard/loads/:id/tracking/gps/retry`, `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/retry`, `POST /api/loadboard/loads/:id/tracking/integration-failures/:failure_id/suppress` |
| Export tracking | `loads.tracking.export` | `GET /api/loadboard/loads/tracking/export` |
| Manage provider settings | `loads.tracking.admin` | `GET /api/loadboard/loads/tracking/providers`, `POST /api/loadboard/loads/tracking/providers`, `PATCH /api/loadboard/loads/tracking/providers/:provider_id` |
| Manage geofences | `loads.tracking.admin` | `GET /api/loadboard/loads/tracking/geofences`, `POST /api/loadboard/loads/tracking/geofences`, `PATCH /api/loadboard/loads/tracking/geofences/:geofence_id` |

`loads.tracking.admin` grants all Tracking tab actions. The legacy broad mutation permission `loads.tracking` may satisfy ordinary tracking mutations for compatibility, but it must not become the documented role permission for new role assignments.

## Role matrix

| Role | View | Contact | ETA | Location | Milestone | Check call | Exceptions | Customer update | Retry integrations | Export | Provider settings | Geofences |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| dispatcher | yes | yes | yes | limited | limited | yes | limited | limited | no | limited | no | no |
| tracking_specialist | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | no | no |
| supervisor | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | limited | limited |
| admin | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| read_only | yes | no | no | no | no | no | no | no | no | no | no | no |

## UI alignment

- Read-only users may browse permitted tracking rows but must not see enabled mutation, export, provider, or geofence controls.
- Contact and precise location values render only when the session has the matching permission or tracking admin permission.
- ETA, location, milestone, check-call, exception, customer-update, retry, and export commands use the same permission tokens as the backend route policy.
- Provider settings and geofence management remain admin-only. A supervisor can perform those actions only when the role assignment includes `loads.tracking.admin`.
- Disabled controls must use plain operator language and may not expose internal permission names to normal users.

## Test coverage

Backend permission tests must cover every role/action pair in this matrix, including denial for read-only users, denial for dispatcher retry/admin actions, positive specialist mutation coverage, and admin fallback. Frontend tests must cover command visibility, disabled state, restricted contact/location display, inspector action links, export controls, provider settings controls, geofence controls, and route targets for this matrix.

This document is production documentation. Any Tracking role, route permission, compatibility alias, UI control, customer visibility rule, or redaction change must update this file and `apiroutes.md` before release.
