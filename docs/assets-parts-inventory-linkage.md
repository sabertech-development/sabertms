# Assets Parts Inventory Linkage

Asset parts inventory linkage is documented in `docs/assets-parts-inventory-linkage.md` as the production contract for connecting Asset maintenance work to inventory records. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Workflow

Parts inventory linkage connects maintenance issues and repair orders to parts inventory records. It tracks requested, allocated, used, returned, and unavailable parts, surfaces parts blockers in maintenance, and audits parts usage.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Hydrates `parts_inventory` for the selected Asset inspector. | `assets.read` |
| `GET /api/assets/:id/parts-inventory` | Returns maintenance issue links, repair order links, inventory part links, quantities, status labels, and blocker state. | `assets.read` |
| `PUT /api/assets/:id/parts-inventory` | Replaces the Asset parts usage/linkage set for maintenance and repair-order work. | `assets.update` |

## Production Controls

- Link maintenance issues and repair orders to parts inventory records through `maintenance_issue_id`, `repair_order_id`, and `inventory_part_id`.
- Track requested, allocated, used, returned, and unavailable parts in `asset_parts_inventory_links`.
- Surface parts blockers in maintenance through `asset_parts_inventory_has_blocker` and `Parts blocker` inspector evidence.
- Audit parts usage through `asset_parts_inventory_audit_event` with operation `asset_parts_inventory_updated`; failures surface `asset_parts_inventory_audit_failed`.
- Do not store provider secrets, raw credentials, or unrelated external payloads in parts inventory records or route docs.

## Local Gate

Run `scripts/assets-parts-inventory-linkage-check.ps1` before marking parts inventory linkage production ready. Passing output is `Assets parts inventory linkage contract passed.`
