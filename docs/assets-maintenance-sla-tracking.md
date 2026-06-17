# Assets Maintenance SLA Tracking

Maintenance SLA tracking is documented in `docs/assets-maintenance-sla-tracking.md`, checked by `scripts/assets-maintenance-sla-tracking-check.ps1`, stored through `backend/migrations/0403_asset_maintenance_sla_tracking.sql`, and exposed through the existing `GET /api/assets/:id`, `GET /api/assets/:id/maintenance`, `POST /api/assets/:id/maintenance`, and `PATCH /api/assets/:id/maintenance/:maintenance_id` route family.

Define SLA by maintenance severity, asset type, terminal, and vendor. Track due, due soon, overdue, and breached states. Route overdue maintenance to Tasks. Add tests for SLA calculations.

## SLA Policy

| Input | Rule | Evidence |
| --- | --- | --- |
| Maintenance severity | `critical` and `out_of_service` target 240 minutes, `high` targets 720 minutes, `medium` targets 1440 minutes, and `low` targets 4320 minutes. | `asset_maintenance_sla_target_minutes`, `sla_target_minutes` |
| Asset type | Reefer, temperature-controlled, or hazmat assets tighten the target; trailer, chassis, and container assets add handling time. | `asset_maintenance_sla_for_issue`, `sla_policy_key` |
| Terminal | Remote or outstation terminals add response time; hub or main terminals tighten response time. | `asset_maintenance_sla_for_issue`, `sla_policy_key` |
| Vendor | Preferred, fleet-shop, or dedicated vendors tighten response time; external or third-party vendors add response time. | `asset_maintenance_sla_for_issue`, `sla_policy_key` |

## SLA States

| State | Meaning | Task behavior |
| --- | --- | --- |
| `due` | The maintenance issue is inside its SLA window and not due soon. | No task is created. |
| `due_soon` | The issue is within 120 minutes of its SLA due time. | No task is created yet. |
| `overdue` | The issue is past `sla_due_at` but still inside the one-hour breach grace window. | `create_asset_maintenance_sla_task` creates or reuses a task with source `asset_maintenance_sla`. |
| `breached` | The issue is more than one hour past `sla_due_at`. | `create_asset_maintenance_sla_task` creates or reuses a high-priority maintenance task. |
| `satisfied` | The issue is closed. | No new task is created. |
| `cancelled` | The issue is cancelled. | No new task is created. |

## Response Fields

Maintenance issue responses include `sla_policy_key`, `sla_target_minutes`, `sla_due_at`, `sla_state`, `sla_breached`, and `sla_task_route`.

Maintenance summary responses include `sla_policy_key`, `sla_due_at`, `sla_state`, `sla_due_soon`, `sla_overdue`, `sla_breached`, and `sla_task_route`.

The frontend maintenance inspector renders `SLA policy`, `SLA due`, `SLA state`, `SLA due soon`, `SLA overdue`, `SLA breached`, and `SLA task` rows from the existing `/assets/:asset_id/maintenance` view.

## Task Routing

Overdue and breached maintenance issues route to Tasks through `/tasks?source=asset_maintenance_sla&issue_id={maintenance_issue_id}`. Duplicate active tasks are suppressed by company, asset, source, and maintenance issue id. Task creation failures return stable error `asset_maintenance_sla_task_create_failed`.

## Route Coverage

Assets maintenance SLA tracking evidence covers browser routes `/assets`, `/assets?selected_id={asset_id}`, `/assets?mode=create`, `/assets?mode=import`, `/assets?{filters}`, `/assets/:asset_id/assignments`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/shop-appointments`, `/assets/:asset_id/compliance`, `/assets/:asset_id/documents`, `/assets/:asset_id/tracking-provider`, `/assets/:asset_id/telematics`, `/assets/:asset_id/location-history`, `/assets/:asset_id/audit`, `/assets/:asset_id/setup-completeness`, `/tracking?asset={unit_number}`, and `/loads?asset={unit_number}`.

Assets maintenance SLA tracking evidence covers API routes `GET /api/auth/session`, `GET /api/assets`, `GET /api/assets/export`, `POST /api/assets`, `POST /api/assets/import/validate`, `POST /api/assets/import`, `GET /api/assets/inspection-templates`, `POST /api/assets/inspection-templates`, `PATCH /api/assets/inspection-templates/:template_id`, `GET /api/assets/:id`, `GET /api/assets/:id/events`, `PATCH /api/assets/:id`, `GET /api/assets/:id/hierarchy`, `PUT /api/assets/:id/hierarchy`, `GET /api/assets/:id/yard`, `PUT /api/assets/:id/yard`, `GET /api/assets/:id/reservations`, `POST /api/assets/:id/reservations`, `PATCH /api/assets/:id/reservations/:reservation_id`, `GET /api/assets/:id/compatibility`, `PUT /api/assets/:id/compatibility`, `GET /api/assets/:id/damage`, `POST /api/assets/:id/damage`, `PATCH /api/assets/:id/damage/:damage_id`, `GET /api/assets/:id/incidents`, `POST /api/assets/:id/incidents`, `PATCH /api/assets/:id/incidents/:incident_id`, `GET /api/assets/:id/fuel-energy`, `POST /api/assets/:id/fuel-energy`, `GET /api/assets/:id/reefer-controls`, `PUT /api/assets/:id/reefer-controls`, `GET /api/assets/:id/reefer-temperature-history`, `POST /api/assets/:id/reefer-temperature-history`, `GET /api/assets/:id/reefer-alarms`, `POST /api/assets/:id/reefer-alarms`, `PATCH /api/assets/:id/reefer-alarms/:alarm_id`, `GET /api/assets/:id/reefer-calibration`, `PUT /api/assets/:id/reefer-calibration`, `GET /api/assets/:id/tire-components`, `PUT /api/assets/:id/tire-components`, `GET /api/assets/:id/brake-components`, `PUT /api/assets/:id/brake-components`, `GET /api/assets/:id/parts-inventory`, `PUT /api/assets/:id/parts-inventory`, `GET /api/assets/:id/vendor-shops`, `PUT /api/assets/:id/vendor-shops`, `GET /api/assets/:id/warranties`, `PUT /api/assets/:id/warranties`, `GET /api/assets/:id/lease-lifecycle`, `PUT /api/assets/:id/lease-lifecycle`, `GET /api/assets/:id/lease-buyout-return`, `PUT /api/assets/:id/lease-buyout-return`, `GET /api/assets/:id/accounting-linkage`, `PUT /api/assets/:id/accounting-linkage`, `GET /api/assets/:id/depreciation`, `PUT /api/assets/:id/depreciation`, `GET /api/assets/:id/replacement-planning`, `PUT /api/assets/:id/replacement-planning`, `GET /api/assets/:id/security-theft`, `PUT /api/assets/:id/security-theft`, `GET /api/assets/:id/insurance-claims`, `PUT /api/assets/:id/insurance-claims`, `GET /api/assets/:id/jurisdiction-rules`, `PUT /api/assets/:id/jurisdiction-rules`, `GET /api/assets/:id/permit-routing`, `PUT /api/assets/:id/permit-routing`, `GET /api/assets/:id/environmental-compliance`, `PUT /api/assets/:id/environmental-compliance`, `GET /api/assets/:id/stale-data-review`, `PUT /api/assets/:id/stale-data-review`, `GET /api/assets/:id/ownership-labels`, `PUT /api/assets/:id/ownership-labels`, `GET /api/assets/:id/legal-hold`, `PUT /api/assets/:id/legal-hold`, `GET /api/assets/:id/record-lock`, `PUT /api/assets/:id/record-lock`, `GET /api/assets/:id/lifecycle-state`, `PUT /api/assets/:id/lifecycle-state`, `GET /api/assets/:id/approvals`, `PUT /api/assets/:id/approvals`, `GET /api/assets/:id/command-event-boundary`, `PUT /api/assets/:id/command-event-boundary`, `GET /api/assets/:id/downtime-reason`, `PUT /api/assets/:id/downtime-reason`, `GET /api/assets/:id/dvir`, `POST /api/assets/:id/dvir`, `PATCH /api/assets/:id/dvir/:dvir_id`, `GET /api/assets/:id/pre-trip-inspections`, `POST /api/assets/:id/pre-trip-inspections`, `PATCH /api/assets/:id/pre-trip-inspections/:inspection_id`, `GET /api/assets/:id/post-trip-inspections`, `POST /api/assets/:id/post-trip-inspections`, `PATCH /api/assets/:id/post-trip-inspections/:inspection_id`, `GET /api/assets/:id/driver-defects`, `POST /api/assets/:id/driver-defects`, `PATCH /api/assets/:id/driver-defects/:defect_id`, `GET /api/assets/:id/mobile-inspection-drafts`, `POST /api/assets/:id/mobile-inspection-drafts`, `PATCH /api/assets/:id/mobile-inspection-drafts/:draft_id`, `POST /api/assets/:id/mobile-inspection-drafts/:draft_id/submit`, `GET /api/assets/:id/risk-flags`, `GET /api/assets/:id/setup-completeness`, `GET /api/assets/:id/duplicate-candidates`, `POST /api/assets/:id/duplicate-review`, `GET /api/assets/:id/assignments`, `POST /api/assets/:id/assignments`, `PATCH /api/assets/:id/assignments/:assignment_id`, `GET /api/assets/:id/maintenance`, `POST /api/assets/:id/maintenance`, `PATCH /api/assets/:id/maintenance/:maintenance_id`, `GET /api/assets/:id/shop-appointments`, `POST /api/assets/:id/shop-appointments`, `PATCH /api/assets/:id/shop-appointments/:appointment_id`, `PUT /api/assets/:id/maintenance-schedule`, `GET /api/assets/:id/maintenance-documents`, `PUT /api/assets/:id/maintenance-documents`, `GET /api/assets/:id/maintenance-hold`, `PUT /api/assets/:id/maintenance-hold`, `GET /api/assets/:id/compliance`, `PUT /api/assets/:id/compliance`, `GET /api/assets/:id/compliance-hold`, `PUT /api/assets/:id/compliance-hold`, `GET /api/assets/:id/dispatch-hold`, `PUT /api/assets/:id/dispatch-hold`, `GET /api/assets/:id/retirement`, `PUT /api/assets/:id/retirement`, `POST /api/assets/:id/retirement/restore`, `GET /api/assets/:id/inspections`, `POST /api/assets/:id/inspections`, `GET /api/assets/:id/out-of-service`, `PUT /api/assets/:id/out-of-service`, `GET /api/assets/:id/documents`, `POST /api/assets/:id/documents`, `GET /api/assets/:id/tracking-provider`, `PUT /api/assets/:id/tracking-provider`, `GET /api/assets/:id/telematics`, `POST /api/assets/telematics/webhooks/:provider`, `GET /api/assets/:id/geofence-events`, `POST /api/assets/:id/geofence-events`, `GET /api/assets/:id/location-history`, `POST /api/assets/:id/location-history`, `GET /api/assets/:id/utilization`, `GET /api/assets/:id/utilization-forecast`, `PUT /api/assets/:id/utilization-forecast`, `GET /api/assets/:id/costs`, `PUT /api/assets/:id/costs`, `GET /api/assets/:id/load-history`, and `POST /api/assets/compliance/alerts/sync`.

## Local Gate

Run `scripts/assets-maintenance-sla-tracking-check.ps1` before Asset production signoff. The gate validates this document, `apiroutes.md`, `docs/assets-route-documentation.md`, `docs/assets-acceptance-criteria.md`, backend SLA calculation fields, frontend maintenance SLA rows, migration `backend/migrations/0403_asset_maintenance_sla_tracking.sql`, stable errors, task-link behavior, task bullets, and full Asset route coverage.

This maintenance SLA tracking pass adds no backend route, browser route, API route, IBM deployment, build step, commit, git push, or STLoads mutation.

Assets maintenance SLA tracking contract passed.

