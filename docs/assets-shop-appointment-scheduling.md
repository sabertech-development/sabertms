# Assets Shop Appointment Scheduling

Shop appointment scheduling is documented in `docs/assets-shop-appointment-scheduling.md`, checked by `scripts/assets-shop-appointment-scheduling-check.ps1`, stored through `backend/migrations/0404_asset_shop_appointment_scheduling.sql`, and exposed through `GET /api/assets/:id/shop-appointments`, `POST /api/assets/:id/shop-appointments`, `PATCH /api/assets/:id/shop-appointments/:appointment_id`, `GET /api/assets/:id`, and browser route `/assets/:asset_id/shop-appointments`.

Store shop appointment date, vendor, location, status, owner, and required work. Link appointments to maintenance issues and asset availability. Surface appointment conflicts. Audit appointment changes.

## Data Contract

| Field | Rule | Evidence |
| --- | --- | --- |
| `appointment_at` | Required on create; timestamp or `YYYY-MM-DD`; reschedules require `reason`. | `asset_shop_appointment_date_required`, `asset_shop_appointment_date_invalid` |
| `vendor` | Required non-empty shop or vendor name. | `asset_shop_appointment_vendor_required` |
| `location` | Required non-empty shop location or bay. | `asset_shop_appointment_location_required` |
| `status` | One of `scheduled`, `confirmed`, `in_shop`, `completed`, `cancelled`, `missed`, or `rescheduled`. | `normalize_asset_shop_appointment_status`, `asset_shop_appointment_status_invalid` |
| `owner` | Required appointment owner. | `asset_shop_appointment_owner_required` |
| `required_work` | Required operator-visible work scope. | `asset_shop_appointment_required_work_required` |
| `maintenance_issue_id` | Optional UUID that must belong to the same company and same asset. | `asset_shop_appointment_maintenance_issue_invalid` |
| `availability_status` and `availability_blocked` | Snapshotted from current asset load, maintenance hold, compliance hold, dispatch hold, and availability state. | `asset_shop_appointment_availability_status`, `asset_shop_appointment_availability_blocked` |
| `conflict` and `conflict_reason` | Set when another active appointment for the same asset falls inside the two-hour appointment window. | `fetch_asset_shop_appointment_conflict`, `asset_shop_appointment_conflict_lookup_failed` |

## Route Coverage

Browser coverage includes `/assets`, `/assets?selected_id={asset_id}`, `/assets/:asset_id/maintenance`, and `/assets/:asset_id/shop-appointments`.

API coverage includes `GET /api/assets/:id`, `GET /api/assets/:id/maintenance`, `POST /api/assets/:id/maintenance`, `PATCH /api/assets/:id/maintenance/:maintenance_id`, `GET /api/assets/:id/shop-appointments`, `POST /api/assets/:id/shop-appointments`, and `PATCH /api/assets/:id/shop-appointments/:appointment_id`.

## Auditing

Successful creates audit `asset_shop_appointment_created` with the appointment snapshot, maintenance issue route, availability snapshot, conflict state, actor, company, route, and correlation id.

Successful updates audit `asset_shop_appointment_updated` with before and after appointment snapshots, changed fields, required reason for reschedules or terminal status changes, maintenance issue route, availability snapshot, conflict state, actor, company, route, and correlation id.

## Local Gate

Run `scripts/assets-shop-appointment-scheduling-check.ps1` before Asset production signoff. The gate validates this document, `apiroutes.md`, `docs/assets-route-documentation.md`, `docs/assets-acceptance-criteria.md`, backend route and audit implementation, frontend browser route and inspector rows, migration `backend/migrations/0404_asset_shop_appointment_scheduling.sql`, stable errors, and route coverage.

This shop appointment scheduling pass does not build, deploy to IBM, commit, push to git, mutate STLoads, or publish external records.

Assets shop appointment scheduling contract passed.
