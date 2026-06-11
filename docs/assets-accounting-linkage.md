# Asset Accounting Linkage

Asset accounting linkage is documented in `docs/assets-accounting-linkage.md` as the production contract for tying fleet Assets to accounting-owned asset records and export evidence. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

- Store accounting asset id, depreciation group, cost center, acquisition date, disposal date, and financial owner.
- Permission-gate accounting fields.
- Link asset state to accounting exports where applicable.
- Audit accounting linkage changes.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Hydrates selected Asset detail with redacted or visible `accounting_linkage` evidence for the `Accounting Linkage` inspector section. | `assets.read` |
| `GET /api/assets/:id/accounting-linkage` | Returns accounting linkage metadata, with accounting fields restricted unless the operator has cost/accounting visibility. | `assets.read` |
| `PUT /api/assets/:id/accounting-linkage` | Upserts accounting asset id, depreciation group, cost center, acquisition date, disposal date, financial owner, and accounting export state. | `assets.cost` plus accounting visibility |

## Production Rules

The workflow is stored in `asset_accounting_links` and represented by `AssetAccountingLinkageRecord`, `AssetAccountingLinkageView`, `AssetAccountingLinkageResponse`, and `AssetAccountingLinkageUpdateRequest`. Backend validation uses `validate_asset_accounting_linkage_update_request`; response shaping uses `asset_accounting_linkage_view` and `asset_accounting_export_route`.

Accounting fields are permission-gated. Operators without accounting visibility receive `Accounting fields restricted` evidence while accounting asset id, depreciation group, cost center, acquisition date, disposal date, financial owner, and notes are withheld. Export linkage uses `asset_accounting_export_route` to connect Asset state to accounting exports where applicable.

Audit uses `asset_accounting_linkage_audit_event`, operation `asset_accounting_linkage_updated`, route `PUT /api/assets/:id/accounting-linkage`, before and after linkage snapshots, before and after Asset snapshots, accounting export route, reason, and correlation id. Audit failures return stable code `asset_accounting_linkage_audit_failed`.

Browser route coverage includes `/assets?selected_id={asset_id}`. The inspector surfaces `Accounting Linkage`, `Accounting asset id`, `Depreciation group`, `Cost center`, `Financial owner`, and `Accounting fields restricted` evidence.

## Verification

Run `scripts/assets-accounting-linkage-check.ps1` before marking accounting linkage production ready. Passing output is `Assets accounting linkage contract passed.`
