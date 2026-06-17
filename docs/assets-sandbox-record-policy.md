# Assets Sandbox Record Policy

Contract document: `docs/assets-sandbox-record-policy.md`.

Assets Sandbox Record Policy defines how asset records are marked as sandbox or test data without letting those records leak into production workflows. This pass exists to Mark sandbox and test asset records explicitly, Prevent sandbox assets from production loads, exports, assignments, maintenance, compliance, and telematics automations, Hide sandbox records from default production views, and Audit sandbox record creation and use without adding a backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Controls

| Control | Route family | Marker fields | Production block | Default view behavior | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- | --- |
| `asset_sandbox_mark_record` | `POST /api/assets` and `PATCH /api/assets/:id` | `sandbox_record`, `test_record`, `sandbox_reason`, `sandbox_owner`, `sandbox_created_at`, `sandbox_created_by` | Marker changes require company scope, reason, actor, CSRF token, idempotency key, and correlation id. | Non-default views and detail inspectors show an explicit Sandbox marker. | `asset_sandbox_reason_required` | `asset_sandbox_record_policy_update` |
| `asset_sandbox_default_production_view` | `GET /api/assets` | `sandbox_record`, `test_record` | Default production list, dashboard, export preview, assignment search, maintenance queue, compliance queue, telematics automation, and load creation views exclude sandbox assets. | `asset_default_production_view_allows_record` returns false for sandbox and test assets. | `asset_sandbox_default_excludes_record` | `asset_sandbox_default_view_filtered` |
| `asset_sandbox_production_load_block` | Load creation, dispatch, open loads, load history, and STLoads handoff asset reads | `sandbox_record`, `test_record`, `production_blocked_actions` | Prevent production loads, load creation, dispatch, assignment to production freight, tender intake, route planning, and STLoads handoff. | Production load workflows hide sandbox assets unless a sandbox context is active. | `asset_sandbox_record_blocked` | `asset_sandbox_production_load_blocked` |
| `asset_sandbox_export_block` | `GET /api/assets/export` | `sandbox_record`, `test_record`, `sandbox_reason` | Prevent production exports unless an explicit sandbox export scope is requested and audited. | Default production exports exclude sandbox and test Asset rows. | `asset_sandbox_record_blocked` | `asset_sandbox_export_blocked` |
| `asset_sandbox_assignment_block` | Assignment routes | `sandbox_record`, `test_record`, assignment state, dispatch state, and `production_blocked_actions` | Prevent production assignments, driver assignments, carrier assignments, duplicate-active assignment creation, and assignment automation. | Assignment candidate views exclude sandbox assets by default. | `asset_sandbox_record_blocked` | `asset_sandbox_assignment_blocked` |
| `asset_sandbox_maintenance_compliance_block` | Maintenance, compliance, holds, inspections, DVIR, and compliance alert automation routes | `sandbox_record`, `test_record`, maintenance state, compliance state, inspection state, and `production_blocked_actions` | Prevent production maintenance automations, compliance automations, alert sync, inspection escalation, DVIR escalation, and hold automation. | Maintenance and compliance queues exclude sandbox assets by default. | `asset_sandbox_record_blocked` | `asset_sandbox_maintenance_compliance_blocked` |
| `asset_sandbox_telematics_automation_block` | Tracking provider, telematics webhook, geofence, location history, reefer, and utilization automation routes | `sandbox_record`, `test_record`, provider profile, geofence state, location state, and `production_blocked_actions` | Prevent production telematics automations, provider command automation, geofence automation, tracking alerts, reefer alerts, utilization forecasting automation, and customer-facing location updates. | Telematics automation queues exclude sandbox assets by default. | `asset_sandbox_record_blocked` | `asset_sandbox_telematics_automation_blocked` |
| `asset_sandbox_audit` | All Asset sandbox policy reads and writes | `sandbox_record`, `test_record`, `sandbox_reason`, `sandbox_owner`, `sandbox_created_at`, `sandbox_created_by`, `production_blocked_actions` | Audit evidence must be written before marker changes or blocked production-use decisions complete. | Audit rows remain company-scoped and visible in the Asset inspector audit context. | `asset_sandbox_audit_failed` | `asset_sandbox_record_policy_update` |

## Inspector

The backend contract uses `AssetSandboxRecordPolicy`, `AssetSandboxSummary`, `asset_sandbox_record_policies`, `asset_is_sandbox_record`, `asset_default_production_view_allows_record`, and `asset_sandbox_rows`. The frontend renders the Sandbox inspector section from the same `AssetSandboxSummary` shape. Supported marker and audit fields are `sandbox_record`, `test_record`, `sandbox_reason`, `sandbox_owner`, `sandbox_created_at`, `sandbox_created_by`, `production_blocked_actions`, `stable_error`, and `audit_operation`.

`asset_sandbox_rows` renders the Sandbox inspector evidence from real payload values. Production records display `Production record`; sandbox and test records display record type, reason, owner, creation evidence, blocked actions, and audit state.

## Route Coverage

Assets sandbox record policy evidence covers browser routes `/assets`, `/assets?selected_id={asset_id}`, `/assets?mode=create`, `/assets?mode=import`, `/assets/:asset_id/assignments`, `/assets/:asset_id/maintenance`, `/assets/:asset_id/shop-appointments`, `/assets/:asset_id/compliance`, `/assets/:asset_id/documents`, `/assets/:asset_id/tracking-provider`, `/assets/:asset_id/telematics`, `/assets/:asset_id/location-history`, `/assets/:asset_id/audit`, `/assets/:asset_id/setup-completeness`, `/tracking?asset={unit_number}`, and `/loads?asset={unit_number}`.

Assets sandbox record policy evidence covers every Asset API route listed in `docs/assets-route-documentation.md` and `apiroutes.md`; missing route coverage in either file is a release blocker.

## Local Gate

Run `scripts/assets-sandbox-record-policy-check.ps1` to verify the Asset sandbox policy contract, documentation, default production view behavior, inspector rows, stable errors, audit operations, and route inventory.

Assets sandbox record policy contract passed.

