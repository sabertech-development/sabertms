# Location Data Dictionary

## Scope

`docs/locations-data-dictionary.md` defines every location field, data type, nullable state, source of truth, permission class, and owning route used by the Locations tab. It covers list, detail, contacts, hours, calendars, appointment rules, access rules, geofence, links, documents, load history, risk, and audit fields.

The dictionary is represented in the backend by `LocationDataDictionaryPolicy` and `LocationDataDictionaryEntry`, checked by `location_data_dictionary_policies`, returned by `location_data_dictionary_entries`, validated by `location_data_dictionary_entry_has_required_metadata`, `location_data_dictionary_required_section`, `location_data_dictionary_sections_complete`, `location_data_dictionary_keeps_machine_labels_separate`, and `location_data_dictionary_documentation_blocked`, surfaced by `location_data_dictionary_rows`, and verified by `scripts/locations-data-dictionary-check.ps1`. Each `LocationDataDictionaryEntry` records `field_key`, `field_name`, `section`, `data_type`, `nullable_state`, `source_of_truth`, `permission_class`, `owning_route`, `machine_value`, `operator_label`, and `route_impact`.

This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_data_dictionary_field_contract` | Define every location field, data type, nullable state, source of truth, permission class, and owning route. | `location_data_dictionary_entry_missing` | `location_data_dictionary_fields_reviewed` |
| `location_data_dictionary_required_sections` | Include list, detail, contacts, hours, calendars, appointment rules, access rules, geofence, links, documents, load history, risk, and audit fields. | `location_data_dictionary_section_missing` | `location_data_dictionary_sections_reviewed` |
| `location_data_dictionary_machine_label_boundary` | Keep machine values and operator-facing labels separate. | `location_data_dictionary_machine_label_mixed` | `location_data_dictionary_machine_label_reviewed` |
| `location_data_dictionary_documentation_blocker` | Treat missing dictionary entries as a documentation blocker. | `location_data_dictionary_documentation_blocked` | `location_data_dictionary_documentation_block_recorded` |
| `location_data_dictionary_route_impact` | Document route impact for every location data dictionary field. | `location_data_dictionary_route_impact_missing` | `location_data_dictionary_route_impact_documented` |

## Field Dictionary

| Field group | Section | Data type | Nullable state | Source of truth | Permission class | Owning route | Machine value | Operator label | Route impact |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `list_status` | list | enum string | required | `locations.status` | `locations.read` | `GET /api/locations?q={query}&limit={limit}` | `active`, `needs_review`, `blocked`, `archived` | Active, Needs Review, Blocked, Archived | Location List Status |
| `detail_identity` | detail | uuid and text | id, company, and name required; profile fields nullable | locations profile record | `locations.read` | `GET /api/locations/:id` | `id`, `name`, `location_type`, `address`, `timezone` | Location ID, Name, Type, Address, Timezone | Location Detail Identity |
| `contacts` | contacts | array of contact records | defaults to empty array | contacts and location contact links | `locations.contact` | `GET /api/locations/:id/contacts` | `contact_id`, `role`, `email`, `phone`, `active` | Contact, Role, Email, Phone, Active | Location Contacts |
| `hours` | hours | weekly schedule object | nullable until route hydrates | `location_hours` | `locations.schedule` | `GET /api/locations/:id/hours` | `weekday`, `open_time`, `close_time`, `closed` | Day, Opens, Closes, Closed | Location Hours |
| `calendars` | calendars | calendar exception array | defaults to empty array | `location_calendars` | `locations.schedule` | `GET /api/locations/:id/calendar` | `date`, `open_state`, `reason`, `capacity_override` | Date, Open State, Reason, Capacity Override | Location Calendar |
| `appointment_rules` | appointment rules | appointment rule object | nullable until route hydrates | `location_appointment_rules` | `locations.appointment` | `GET /api/locations/:id/appointment-rules` | `appointment_required`, `lead_time_minutes`, `dock_window` | Appointment Required, Lead Time, Dock Window | Location Appointment Rules |
| `access_rules` | access rules | restricted access object | nullable until route hydrates | `location_access_rules` | `locations.restricted` | `GET /api/locations/:id/access-rules` | `gate_code_key`, `driver_instruction_key`, `credential_reference` | Gate Code, Driver Instruction, Credential Reference | Location Access Rules |
| `geofence` | geofence | geometry object | nullable until configured | `location_geofences` and `location_geofence_events` | `locations.geofence` | `GET /api/locations/:id/geofence` | `polygon`, `radius_meters`, `event_type`, `confidence` | Boundary, Radius, Event Type, Confidence | Location Geofence |
| `links` | links | array of company-scoped links | defaults to empty arrays | `location_customer_links` and `location_carrier_links` | `locations.link` | `GET /api/locations/:id/customers` | `customer_id`, `carrier_id`, `relationship_type`, `active` | Customer, Carrier, Relationship, Active | Location Customer and Carrier Links |
| `documents` | documents | array of document links | defaults to empty array | `location_document_links` | `locations.document` | `GET /api/locations/:id/documents` | `document_id`, `document_type`, `status`, `visibility` | Document, Type, Status, Visibility | Location Documents |
| `load_history` | load history | array of load references | defaults to empty array | loads joined through location references | `locations.read` | `GET /api/locations/:id/load-history` | `load_id`, `stop_type`, `status`, `completed_at` | Load, Stop Type, Status, Completed | Location Load History |
| `risk` | risk | array of risk and data-quality facts | defaults to empty array | location risk flags and data quality checks | `locations.restricted` | `GET /api/locations/:id/risk-flags` | `risk_key`, `severity`, `active`, `review_required` | Risk, Severity, Active, Review Required | Location Risk |
| `audit` | audit | array of audit facts | defaults to empty array for reads; required for mutations | `location_audit_events` and `search_audit_log` | `locations.admin` | `PATCH /api/locations/:id` | `operation`, `actor`, `route`, `before`, `after`, `reason`, `correlation_id` | Operation, Actor, Route, Before, After, Reason, Correlation ID | Location Audit Evidence |

## Documentation Blocker

Treat missing dictionary entries as a documentation blocker. A route, field, export column, import field, inspector section, manual QA workflow, or production signoff artifact is not production ready when the field group lacks data type, nullable state, source of truth, permission class, owning route, machine value, operator label, and route impact.

## Route Inventory

Full Location API inventory for data dictionary coverage: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-data-dictionary-check.ps1` to verify the source contract, documentation contract, dictionary sections, machine/operator label boundary, documentation blocker, and route inventory remain aligned. A successful local gate prints `Locations data dictionary contract passed.`
