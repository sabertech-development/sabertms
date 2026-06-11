# Shipper Data Dictionary

## Scope

`docs/shippers-data-dictionary.md` defines every shipper field group, data type, nullable state, source of truth, permission class, and owning route used by the Shippers tab. It covers list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields.

The dictionary is represented in the frontend by `ShipperDataDictionaryPolicy` and `ShipperDataDictionaryEntry`, checked by `shipper_data_dictionary_policies`, returned by `shipper_data_dictionary_entries`, validated by `shipper_data_dictionary_entry_has_required_metadata` and `shipper_data_dictionary_keeps_machine_labels_separate`, surfaced by `shipper_data_dictionary_rows`, and verified by `scripts/shippers-data-dictionary-check.ps1`. Each `ShipperDataDictionaryEntry` records `field_key`, `field_name`, `data_type`, `nullable_state`, `source_of_truth`, `permission_class`, `owning_route`, `machine_value`, `operator_label`, and `route_impact`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_data_dictionary_field_contract` | Define every shipper field, data type, nullable state, source of truth, permission class, and owning route. | `shipper_data_dictionary_entry_missing` | `shipper_data_dictionary_fields_reviewed` |
| `shipper_data_dictionary_required_sections` | Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields. | `shipper_data_dictionary_section_missing` | `shipper_data_dictionary_sections_reviewed` |
| `shipper_data_dictionary_machine_label_boundary` | Keep machine values and operator-facing labels separate. | `shipper_data_dictionary_machine_label_mixed` | `shipper_data_dictionary_machine_label_reviewed` |
| `shipper_data_dictionary_documentation_blocker` | Treat missing dictionary entries as a documentation blocker. | `shipper_data_dictionary_documentation_blocked` | `shipper_data_dictionary_documentation_block_recorded` |
| `shipper_data_dictionary_route_impact` | Document route impact for every shipper data dictionary field. | `shipper_data_dictionary_route_impact_missing` | `shipper_data_dictionary_route_impact_documented` |

## Field Dictionary

| Field group | Data type | Nullable state | Source of truth | Permission class | Owning route | Machine value | Operator label | Route impact |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| list `status` | enum string | required | `shippers.status` | `shippers.read` | `GET /api/shippers` | `active`, `onboarding`, `blocked`, `needs_review`, `archived` | Active, Onboarding, Blocked, Needs Review, Archived | Shipper List Status |
| detail `shipper identity fields` | uuid and text | id and name required; contact fields nullable | shippers profile record | `shippers.read` | `GET /api/shippers/:id` | `id`, `name`, `linked_customer`, `primary_pickup_location` | Shipper ID, Name, Linked Customer, Primary Pickup Location | Shipper Detail Identity |
| `contacts` | array of contact records | defaults to empty array | `shipper_contacts` | `shippers.contact` | `GET /api/shippers/:id/contacts` | `contact_id`, `role`, `email`, `phone`, `active` | Contact, Role, Email, Phone, Active | Shipper Contacts |
| `pickup locations` | array of location records | defaults to empty array | `shipper_pickup_locations` | `shippers.location` | `GET /api/shippers/:id/locations` | `location_id`, `dock`, `hours`, `geofence_id` | Location, Dock, Hours, Geofence | Shipper Pickup Locations |
| `pickup rules` | object | nullable until route hydrates | `shipper_pickup_rules` | `shippers.rules` | `GET /api/shippers/:id/pickup-rules` | `appointment_required`, `lead_time_minutes`, `dock_window` | Appointment Required, Lead Time, Dock Window | Shipper Pickup Rules |
| `access rules` | object | nullable until route hydrates | `shipper_access_rules` | `shippers.restricted` | `GET /api/shippers/:id/access-rules` | `gate_code`, `driver_instruction_key`, `restricted_note` | Gate Code, Driver Instruction, Restricted Note | Shipper Access Rules |
| `commodity rules` | object | nullable until route hydrates | `shipper_commodity_rules` | `shippers.rules` | `GET /api/shippers/:id/commodity-rules` | `commodity_code`, `temp_min`, `temp_max`, `packaging_key` | Commodity, Minimum Temperature, Maximum Temperature, Packaging | Shipper Commodity Rules |
| `document requirements` | array of document requirement records | defaults to empty array | `shipper_document_requirements` | `shippers.document` | `GET /api/shippers/:id/document-requirements` | `document_type`, `required`, `timing`, `validation_rule` | Document Type, Required, Timing, Validation Rule | Shipper Document Requirements |
| `load defaults` | object | nullable until route hydrates | `shipper_load_defaults` | `shippers.update` | `GET /api/shippers/:id/load-defaults` | `equipment_type`, `service_level`, `reference_rule` | Equipment Type, Service Level, Reference Rule | Shipper Load Defaults |
| `performance` | object with metrics | metric values nullable when no source records exist | `shipper_performance_snapshots` | `shippers.read` | `GET /api/shippers/:id/performance` | `missed_pickup_rate`, `detention_minutes`, `load_count` | Missed Pickup Rate, Detention Minutes, Load Count | Shipper Performance |
| `risk` | array of risk flags | defaults to empty array | `shipper_risk_flags` | `shippers.restricted` | `GET /api/shippers/:id/risk-flags` | `risk_key`, `severity`, `active`, `review_required` | Risk, Severity, Active, Review Required | Shipper Risk |
| `audit` | array of audit facts | defaults to empty array for reads; required for mutations | `shipper_audit_events` | `shippers.admin` | `PATCH /api/shippers/:id` | `operation`, `actor`, `route`, `before`, `after`, `reason`, `correlation_id` | Operation, Actor, Route, Before, After, Reason, Correlation ID | Shipper Audit Evidence |

## Documentation Blocker

Treat missing dictionary entries as a documentation blocker. A route, field, export column, import field, inspector section, or manual QA workflow is not production ready when the field group lacks data type, nullable state, source of truth, permission class, owning route, machine value, operator label, and route impact.

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-data-dictionary-check.ps1` to verify the source contract, documentation contract, dictionary sections, machine/operator label boundary, documentation blocker, and route inventory remain aligned. A successful local gate prints `Shippers data dictionary contract passed.`
