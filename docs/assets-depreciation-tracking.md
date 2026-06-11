# Asset Depreciation Tracking

Asset depreciation tracking is documented in `docs/assets-depreciation-tracking.md` as the production contract for recording depreciation method, useful life, book value evidence, and lifecycle links for Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

- Track depreciation method, useful life, salvage value, book value when permissioned, and depreciation status.
- Redact financial values when permission is missing.
- Link depreciation to asset retirement and disposal.
- Add tests for redaction.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Hydrates selected Asset detail with redacted or visible `depreciation` evidence for the `Depreciation` inspector section. | `assets.read` |
| `GET /api/assets/:id/depreciation` | Returns depreciation method, useful life, depreciation status, retirement and disposal links, and redacted financial values when permission is missing. | `assets.read` |
| `PUT /api/assets/:id/depreciation` | Upserts depreciation method, useful life, salvage value, book value, currency, depreciation status, retirement linkage, and disposal linkage. | `assets.cost` plus depreciation/accounting visibility |

## Production Rules

The workflow is stored in `asset_depreciation_profiles` and represented by `AssetDepreciationProfileRecord`, `AssetDepreciationProfileView`, `AssetDepreciationProfileResponse`, and `AssetDepreciationProfileUpdateRequest`. Backend validation uses `validate_asset_depreciation_profile_update_request`; response shaping uses `asset_depreciation_profile_view`, `asset_depreciation_retirement_route`, and `asset_depreciation_disposal_route`.

Financial values are permission-gated. Operators without depreciation visibility receive `Depreciation fields restricted` evidence while salvage value, book value, currency, and notes are withheld. Retirement status requires a retirement link, and disposed status requires a disposal link.

Audit uses `asset_depreciation_profile_audit_event`, operation `asset_depreciation_profile_updated`, route `PUT /api/assets/:id/depreciation`, before and after depreciation snapshots, before and after Asset snapshots, retirement route, disposal route, reason, and correlation id. Audit failures return stable code `asset_depreciation_profile_audit_failed`.

Browser route coverage includes `/assets?selected_id={asset_id}`. The inspector surfaces `Depreciation`, `Depreciation method`, `Useful life`, `Salvage value`, `Book value`, and `Depreciation fields restricted` evidence.

## Verification

Run `scripts/assets-depreciation-tracking-check.ps1` before marking depreciation tracking production ready. Passing output is `Assets depreciation tracking contract passed.`
