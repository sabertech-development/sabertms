# Location Data Ownership Labels

## Scope

`docs/locations-data-ownership-labels.md` defines data ownership labels for the Locations tab. Label each location section with accountable owner group. Use ownership labels in tasks, approvals, data quality issues, and audit. Show ownership in the inspector. Add tests for owner routing.

The data ownership label contract is represented in the backend by `LocationDataOwnershipLabelPolicy` and `LocationDataOwnershipLabel`, checked by `location_data_ownership_label_policies`, returned by `location_data_ownership_labels`, validated by `location_data_ownership_label_has_required_controls` and `location_data_ownership_label_routes_to_owner`, surfaced by `location_data_ownership_label_rows`, and verified by `scripts/locations-data-ownership-labels-check.ps1`.

Each `LocationDataOwnershipLabel` records `label_key`, `location_section`, `accountable_owner_group`, `task_routing`, `approval_routing`, `data_quality_routing`, `audit_scope`, `inspector_visibility`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_data_ownership_section_labels` | Label each location section with accountable owner group. | `location_data_ownership_label_missing` | `location_data_ownership_section_labels_reviewed` |
| `location_data_ownership_accountable_owner` | Assign one accountable owner group per Location data section. | `location_data_ownership_accountable_owner_missing` | `location_data_ownership_accountable_owner_recorded` |
| `location_data_ownership_task_approval_routing` | Use ownership labels in tasks and approvals. | `location_data_ownership_task_approval_route_missing` | `location_data_ownership_task_approval_routing_recorded` |
| `location_data_ownership_data_quality_audit` | Use ownership labels in data quality issues and audit. | `location_data_ownership_data_quality_audit_missing` | `location_data_ownership_data_quality_audit_recorded` |
| `location_data_ownership_inspector_visibility` | Show ownership in the inspector. | `location_data_ownership_inspector_missing` | `location_data_ownership_inspector_visibility_recorded` |
| `location_data_ownership_route_impact` | Document route impact for every Location data ownership label. | `location_data_ownership_route_impact_missing` | `location_data_ownership_route_impact_documented` |

## Ownership Matrix

| Location section | Accountable owner group | Routing and visibility |
| --- | --- | --- |
| `profile` | operations | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `contacts` | customer operations | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `hours` | dispatch | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `appointment rules` | dispatch | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `access rules` | compliance | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `geofence` | yard | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `customer links` | customer operations | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `carrier links` | carrier operations | tasks, approvals, data quality issues, audit, inspector, owner routing |

## Route Inventory

Browser routes remain `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-data-ownership-labels-check.ps1` to verify source contract, data ownership label documentation, route inventory, accountable owner group labels, tasks, approvals, data quality issues, audit, inspector visibility, and owner routing remain aligned. A successful local gate prints `Locations data ownership labels contract passed.`
