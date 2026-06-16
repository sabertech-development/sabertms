# Location Stale Data Review

## Scope

`docs/locations-stale-data-review.md` defines the stale data review cycle for the Locations tab. Flag locations whose profile, contacts, hours, appointment rules, access rules, geofence, customer links, or carrier links have not been reviewed within policy. Route stale data reviews to location owners. Track review completion and next review date. Audit review outcomes.

The stale data review contract is represented in the backend by `LocationStaleDataReviewPolicy` and `LocationStaleDataReviewCheck`, checked by `location_stale_data_review_policies`, returned by `location_stale_data_review_checks`, validated by `location_stale_data_review_check_has_required_controls` and `location_stale_data_review_check_tracks_completion`, surfaced by `location_stale_data_review_rows`, and verified by `scripts/locations-stale-data-review-check.ps1`.

Each `LocationStaleDataReviewCheck` records `review_key`, `review_area`, `review_policy`, `owner_route`, `completion_tracking`, `next_review_date_rule`, `audit_outcome`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_stale_data_review_policy` | Flag locations whose profile, contacts, hours, appointment rules, access rules, geofence, customer links, or carrier links have not been reviewed within policy. | `location_stale_data_review_policy_missing` | `location_stale_data_review_policy_reviewed` |
| `location_stale_data_review_owner_routing` | Route stale data reviews to location owners. | `location_stale_data_review_owner_missing` | `location_stale_data_review_owner_routing_recorded` |
| `location_stale_data_review_completion_tracking` | Track review completion. | `location_stale_data_review_completion_missing` | `location_stale_data_review_completion_recorded` |
| `location_stale_data_review_next_review_date` | Track next review date. | `location_stale_data_review_next_date_missing` | `location_stale_data_review_next_date_recorded` |
| `location_stale_data_review_audit_outcome` | Audit review outcomes. | `location_stale_data_review_audit_missing` | `location_stale_data_review_outcome_audited` |
| `location_stale_data_review_route_impact` | Document route impact for each Location stale data review area. | `location_stale_data_review_route_impact_missing` | `location_stale_data_review_route_impact_documented` |

## Review Matrix

| Review area | Policy | Owner route | Completion and audit |
| --- | --- | --- | --- |
| `profile` | profile reviewed within policy every 90 days | location owners and operations owner | review completion, next review date, and Audit review outcomes for profile corrections |
| `contacts` | contacts reviewed within policy every 60 days | location owners and contact owner | review completion, next review date, and Audit review outcomes for safe contact verification |
| `hours` | hours reviewed within policy every 60 days | location owners and dispatcher owner | review completion, next review date, and Audit review outcomes for hours and calendar corrections |
| `appointment rules` | appointment rules reviewed within policy every 60 days | location owners and facility scheduling owner | review completion, next review date, and Audit review outcomes for appointment rule changes |
| `access rules` | access rules reviewed within policy every 60 days | location owners, yard owner, and compliance | review completion, next review date, and Audit review outcomes for access and restricted instruction changes |
| `geofence` | geofence reviewed within policy every 90 days | location owners, yard owner, and geofence owner | review completion, next review date, and Audit review outcomes for geofence corrections |
| `customer links` | customer links reviewed within policy every 90 days | location owners and customer operations | review completion, next review date, and Audit review outcomes for customer link corrections |
| `carrier links` | carrier links reviewed within policy every 90 days | location owners and carrier operations | review completion, next review date, and Audit review outcomes for carrier link corrections |

## Route Inventory

Browser routes remain `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-stale-data-review-check.ps1` to verify source contract, stale data review documentation, route inventory, review policy, location owners, review completion, next review date, and Audit review outcomes remain aligned. A successful local gate prints `Locations stale data review contract passed.`
