# Assets Warranty Tracking

Asset warranty tracking is documented in `docs/assets-warranty-tracking.md` as the production contract for warranty coverage tied to Asset maintenance. This document adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or external provider mutation.

## Scope

Warranty tracking records provider, coverage type, start date, expiration date, mileage or hour limits, claim number, and claim status. It surfaces warranty eligibility on maintenance issues, links warranty documents, and audits warranty changes.

## Routes

| Route | Purpose | Permission |
| --- | --- | --- |
| `GET /api/assets/:id` | Includes `warranties` for the selected Asset detail inspector. | `assets.read` |
| `GET /api/assets/:id/warranties` | Returns coverage, limit, claim, document, and maintenance eligibility evidence. | `assets.read` |
| `PUT /api/assets/:id/warranties` | Replaces the Asset warranty tracking set for maintenance and claim workflows. | `assets.update` |

Browser route coverage remains `/assets?selected_id={asset_id}` through the Asset detail inspector section `Warranties`.

## Production Controls

- Track warranty provider, coverage type, start date, expiration date, mileage or hour limits, claim number, and claim status in `asset_warranty_links`.
- Surface warranty eligibility on maintenance issues through `maintenance_issue_id`, `asset_warranty_eligibility_label`, and `Warranty eligibility` inspector evidence.
- Link warranty documents through `warranty_document_id` and `Warranty document` route evidence.
- Audit warranty changes through `asset_warranty_audit_event` with operation `asset_warranty_updated`; failures surface `asset_warranty_audit_failed`.
- Do not store provider secrets, raw credentials, unrestricted warranty payloads, or unrelated external payloads in warranty records or route docs.

## Local Gate

Run `scripts/assets-warranty-tracking-check.ps1` before marking warranty tracking production ready. Passing output is `Assets warranty tracking contract passed.`
