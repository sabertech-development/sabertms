# Assets Lease Lifecycle Workflow

Asset lease lifecycle workflow is documented in `docs/assets-lease-lifecycle-workflow.md` as the production contract for lease term, renewal, and return tracking tied to Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Lease lifecycle workflow tracks lease start, lease end, lessor, return requirements, mileage limits, buyout option, renewal state, and return state. It surfaces expiring leases, routes lease renewal or return tasks, and audits lease lifecycle changes.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes `lease_lifecycle` for the selected Asset detail inspector. | `assets.read` |
| `GET /api/assets/:id/lease-lifecycle` | Returns lease term, lessor, limit, buyout, renewal, return, expiring lease, and task-route evidence. | `assets.read` |
| `PUT /api/assets/:id/lease-lifecycle` | Upserts the Asset lease lifecycle workflow state for renewal and return planning. | `assets.update` |

Browser route coverage remains `/assets?selected_id={asset_id}` through the Asset detail inspector section `Lease Lifecycle`.

## Production Controls

- Track lease start, lease end, lessor, return requirements, mileage limits, buyout option, renewal state, and return state in `asset_lease_lifecycle_states`.
- Surface expiring leases through `asset_lease_lifecycle_status_label` and `Expiring lease` inspector evidence.
- Route lease renewal or return tasks through `asset_lease_lifecycle_task_route`, `Renewal task`, and `Return task` evidence.
- Audit lease lifecycle changes through `asset_lease_lifecycle_audit_event` with operation `asset_lease_lifecycle_updated`; failures surface `asset_lease_lifecycle_audit_failed`.
- Do not store provider secrets, raw credentials, unrestricted lease payloads, or unrelated external payloads in lease lifecycle records or route docs.

## Local Gate

Run `scripts/assets-lease-lifecycle-workflow-check.ps1` before marking lease lifecycle workflow production ready. Passing output is `Assets lease lifecycle workflow contract passed.`
