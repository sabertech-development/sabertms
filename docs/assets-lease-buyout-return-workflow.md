# Asset Lease Buyout And Return Workflow

Asset lease buyout and return workflow is documented in `docs/assets-lease-buyout-return-workflow.md` as the production contract for completing lease buyouts and returns from Assets. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

- Support buyout review, return inspection, return documents, final mileage, damage review, and approval.
- Require approval before buyout or return completion.
- Link decisions to documents and audit.
- Prevent dispatch after completed return.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Hydrates the selected Asset detail with `lease_buyout_return` and the `Lease Buyout Return` inspector section. | `assets.read` |
| `GET /api/assets/:id/lease-buyout-return` | Returns buyout review, return inspection, return documents, final mileage, damage review, approval, and dispatch-block evidence. | `assets.read` |
| `PUT /api/assets/:id/lease-buyout-return` | Upserts the Asset lease buyout and return workflow and blocks dispatch when a return is completed. | `assets.update` |

## Production Rules

The workflow is stored in `asset_lease_buyout_return_workflows` and represented by `AssetLeaseBuyoutReturnRecord`, `AssetLeaseBuyoutReturnView`, `AssetLeaseBuyoutReturnResponse`, and `AssetLeaseBuyoutReturnUpdateRequest`. Backend validation uses `validate_asset_lease_buyout_return_update_request`, `asset_lease_buyout_return_status_label`, and `asset_lease_buyout_return_requires_dispatch_block`.

Buyout or return completion requires `approval_state=approved`, approver identity, approval timestamp, final mileage, return document, and decision document. Return completion also requires completed inspection, resolved damage review, and dispatch-blocked state. Completed returns update Asset availability evidence so dispatch cannot assign the returned Asset.

Audit uses `asset_lease_buyout_return_audit_event`, operation `asset_lease_buyout_return_updated`, route `PUT /api/assets/:id/lease-buyout-return`, before and after workflow snapshots, return and decision document routes, before and after Asset snapshots, reason, and correlation id. Audit failures return stable code `asset_lease_buyout_return_audit_failed`.

Browser route coverage includes `/assets?selected_id={asset_id}`. The inspector surfaces `Lease Buyout Return`, `Buyout review`, `Return inspection`, and `Dispatch blocked` evidence for operator review.

## Verification

Run `scripts/assets-lease-buyout-return-workflow-check.ps1` before marking lease buyout and return workflow production ready. Passing output is `Assets lease buyout and return workflow contract passed.`
