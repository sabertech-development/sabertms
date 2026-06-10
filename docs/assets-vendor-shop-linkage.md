# Assets Vendor And Shop Management Linkage

Asset vendor and shop management linkage is documented in `docs/assets-vendor-shop-linkage.md` as the production contract for connecting Asset maintenance work to repair vendors and shops. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Vendor and shop linkage connects maintenance records to repair vendors and shops. It tracks vendor contact, location, status, estimate, invoice, and performance, surfaces preferred vendors by terminal or asset type, and audits vendor assignment changes.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes `vendor_shops` for the selected Asset detail inspector. | `assets.read` |
| `GET /api/assets/:id/vendor-shops` | Returns maintenance issue links, repair order links, repair vendor links, shop location evidence, contact, status, estimate, invoice, performance, and preferred vendor state. | `assets.read` |
| `PUT /api/assets/:id/vendor-shops` | Replaces the Asset vendor/shop assignment set for maintenance and repair-order work. | `assets.update` |

Browser route coverage remains `/assets?selected_id={asset_id}` through the Asset detail inspector section `Vendor Shops`.

## Production Controls

- Link maintenance records to repair vendors and shops through `maintenance_issue_id`, `repair_order_id`, `vendor_id`, and optional `shop_location_id`.
- Track vendor contact, location, status, estimate, invoice, and performance in `asset_vendor_shop_links`.
- Surface preferred vendors by terminal or asset type through `asset_vendor_shop_preference_label` and `Preferred vendor` inspector evidence.
- Audit vendor assignment changes through `asset_vendor_shop_audit_event` with operation `asset_vendor_shop_updated`; failures surface `asset_vendor_shop_audit_failed`.
- Do not store provider secrets, raw credentials, unrestricted vendor payloads, or unrelated external payloads in vendor/shop linkage records or route docs.

## Local Gate

Run `scripts/assets-vendor-shop-linkage-check.ps1` before marking vendor and shop linkage production ready. Passing output is `Assets vendor and shop linkage contract passed.`
