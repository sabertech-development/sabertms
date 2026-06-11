# Shipper Stale Data Review

## Scope

`docs/shippers-stale-data-review.md` defines the stale data review cycle for the Shippers tab. Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy. Route stale data reviews to shipper owners. Track review completion and next review date. Audit review outcomes.

The stale data review contract is represented in the frontend by `ShipperStaleDataReviewPolicy` and `ShipperStaleDataReviewCheck`, checked by `shipper_stale_data_review_policies`, returned by `shipper_stale_data_review_checks`, validated by `shipper_stale_data_review_check_has_required_controls` and `shipper_stale_data_review_check_tracks_completion`, surfaced by `shipper_stale_data_review_rows`, and verified by `scripts/shippers-stale-data-review-check.ps1`.

Each `ShipperStaleDataReviewCheck` records `review_key`, `review_area`, `review_policy`, `owner_route`, `completion_tracking`, `next_review_date_rule`, `audit_outcome`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_stale_data_review_policy` | Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy. | `shipper_stale_data_review_policy_missing` | `shipper_stale_data_review_policy_reviewed` |
| `shipper_stale_data_review_owner_routing` | Route stale data reviews to shipper owners. | `shipper_stale_data_review_owner_missing` | `shipper_stale_data_review_owner_routing_recorded` |
| `shipper_stale_data_review_completion_tracking` | Track review completion. | `shipper_stale_data_review_completion_missing` | `shipper_stale_data_review_completion_recorded` |
| `shipper_stale_data_review_next_review_date` | Track next review date. | `shipper_stale_data_review_next_date_missing` | `shipper_stale_data_review_next_date_recorded` |
| `shipper_stale_data_review_audit_outcome` | Audit review outcomes. | `shipper_stale_data_review_audit_missing` | `shipper_stale_data_review_outcome_audited` |
| `shipper_stale_data_review_route_impact` | Document route impact for each stale data review area. | `shipper_stale_data_review_route_impact_missing` | `shipper_stale_data_review_route_impact_documented` |

## Review Matrix

| Review area | Policy | Owner route | Completion and audit |
| --- | --- | --- | --- |
| `profile` | profile reviewed within policy every 90 days | shipper owners in customer operations | review completion, next review date, and Audit review outcomes for profile changes |
| `contacts` | contacts reviewed within policy every 60 days | shipper owners and contact owner | review completion, next review date, and Audit review outcomes for safe contact verification |
| `pickup locations` | pickup locations reviewed within policy every 90 days | shipper owners and warehouse operations | review completion, next review date, and Audit review outcomes for facility and geofence evidence |
| `pickup rules` | pickup rules reviewed within policy every 60 days | shipper owners and dispatch owner | review completion, next review date, and Audit review outcomes for pickup and appointment rules |
| `access rules` | access rules reviewed within policy every 60 days | shipper owners, warehouse operations, and compliance | review completion, next review date, and Audit review outcomes for restricted instruction redaction |
| `commodity rules` | commodity rules reviewed within policy every 120 days | shipper owners and compliance | review completion, next review date, and Audit review outcomes for hazmat or packaging changes |
| `document requirements` | document requirements reviewed within policy every 90 days | shipper owners and compliance | review completion, next review date, and Audit review outcomes for requirement corrections |
| `load defaults` | load defaults reviewed within policy every 90 days | shipper owners and dispatch owner | review completion, next review date, and Audit review outcomes for default and reference changes |
| `customer links` | customer links reviewed within policy every 90 days | shipper owners and customer operations | review completion, next review date, and Audit review outcomes for duplicate review and merge decisions |

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-stale-data-review-check.ps1` to verify source contract, stale data review documentation, route inventory, review policy, shipper owners, review completion, next review date, and Audit review outcomes remain aligned. A successful local gate prints `Shippers stale data review contract passed.`
