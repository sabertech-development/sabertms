# Shipper Data Ownership Labels

## Scope

`docs/shippers-data-ownership-labels.md` defines data ownership labels for the Shippers tab. Label each shipper section with accountable owner group. Use ownership labels in tasks, approvals, data quality issues, and audit. Show ownership in the inspector. Add tests for owner routing.

The data ownership label contract is represented in the frontend by `ShipperDataOwnershipLabelPolicy` and `ShipperDataOwnershipLabel`, checked by `shipper_data_ownership_label_policies`, returned by `shipper_data_ownership_labels`, validated by `shipper_data_ownership_label_has_required_controls` and `shipper_data_ownership_label_routes_to_owner`, surfaced by `shipper_data_ownership_label_rows`, and verified by `scripts/shippers-data-ownership-labels-check.ps1`.

Each `ShipperDataOwnershipLabel` records `label_key`, `shipper_section`, `accountable_owner_group`, `task_routing`, `approval_routing`, `data_quality_routing`, `audit_scope`, `inspector_visibility`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_data_ownership_section_labels` | Label each shipper section with accountable owner group. | `shipper_data_ownership_label_missing` | `shipper_data_ownership_section_labels_reviewed` |
| `shipper_data_ownership_accountable_owner` | Assign one accountable owner group per Shipper data section. | `shipper_data_ownership_accountable_owner_missing` | `shipper_data_ownership_accountable_owner_recorded` |
| `shipper_data_ownership_task_approval_routing` | Use ownership labels in tasks and approvals. | `shipper_data_ownership_task_approval_route_missing` | `shipper_data_ownership_task_approval_routing_recorded` |
| `shipper_data_ownership_data_quality_audit` | Use ownership labels in data quality issues and audit. | `shipper_data_ownership_data_quality_audit_missing` | `shipper_data_ownership_data_quality_audit_recorded` |
| `shipper_data_ownership_inspector_visibility` | Show ownership in the inspector. | `shipper_data_ownership_inspector_missing` | `shipper_data_ownership_inspector_visibility_recorded` |
| `shipper_data_ownership_route_impact` | Document route impact for every data ownership label. | `shipper_data_ownership_route_impact_missing` | `shipper_data_ownership_route_impact_documented` |

## Ownership Matrix

| Shipper section | Accountable owner group | Routing and visibility |
| --- | --- | --- |
| `profile` | customer operations | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `contacts` | customer operations | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `pickup locations` | warehouse operations | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `pickup rules` | dispatch | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `access rules` | warehouse operations and compliance | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `commodity rules` | compliance | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `document requirements` | compliance | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `load defaults` | dispatch | tasks, approvals, data quality issues, audit, inspector, owner routing |
| `customer links` | customer operations | tasks, approvals, data quality issues, audit, inspector, owner routing |

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-data-ownership-labels-check.ps1` to verify source contract, data ownership label documentation, route inventory, accountable owner group labels, tasks, approvals, data quality issues, audit, inspector visibility, and owner routing remain aligned. A successful local gate prints `Shippers data ownership labels contract passed.`
