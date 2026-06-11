# Locations Canonical Status And Type Glossary

The canonical Location glossary defines every machine status, machine type, and operator-facing label used by Location profile, lifecycle, geocode, appointment, access, geofence, risk, and review workflows. It is checked by `scripts/locations-canonical-status-type-glossary-check.ps1`, mirrored in backend `LocationCanonicalStatusTypeGlossaryEntry` entries returned from `location_canonical_status_type_glossary_entries`, and referenced by `apiroutes.md`. This document adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, git push, or STLoads mutation path.

Machine statuses and types stay separate from operator labels. API requests, persisted rows, imports, exports, and audits use `machine_code`; browser and operator-facing copy use `operator_label`; route, docs, and backend checks use `glossary_key`, `category`, and `allowed_transition`. Unknown status and type writes fail closed with stable errors `invalid_location_status` and `invalid_location_type`; status changes that require explanation fail with `location_status_reason_required`. Glossary changes audit as `location_canonical_glossary_update` when the reference contract is revised.

Define every machine status, machine type, and operator-facing label. Include lifecycle, geocode, appointment, access, geofence, risk, and review states. Document allowed transitions where applicable. Add tests for label mapping.

## Glossary

| Key | Machine code | Operator label | Category | Allowed transition |
| --- | --- | --- | --- | --- |
| status_active | active | Active | lifecycle | inactive; blocked; needs_review; archived; geocode_review |
| status_inactive | inactive | Inactive | lifecycle | restored; archived |
| status_blocked | blocked | Blocked | lifecycle | restored |
| status_needs_review | needs_review | Needs Review | lifecycle | active; archived |
| status_archived | archived | Archived | lifecycle | restored |
| status_geocode_review | geocode_review | Geocode Review | lifecycle | restored; active |
| status_restored | restored | Restored | lifecycle | active; inactive |
| type_shipper | shipper | Shipper | location type | none |
| type_receiver | receiver | Receiver | location type | none |
| type_yard | yard | Yard | location type | none |
| type_terminal | terminal | Terminal | location type | none |
| type_port | port | Port | location type | none |
| type_rail_ramp | rail_ramp | Rail ramp | location type | none |
| type_warehouse | warehouse | Warehouse | location type | none |
| type_cross_dock | cross_dock | Cross-dock | location type | none |
| type_shop | shop | Shop | location type | none |
| type_customer_facility | customer_facility | Customer facility | location type | none |
| type_carrier_facility | carrier_facility | Carrier facility | location type | none |
| type_other | other | Other | location type | none |
| geocode_missing | missing | Missing | geocode | low_confidence; verified; geocode_review |
| geocode_low_confidence | low_confidence | Low Confidence | geocode | verified; geocode_review |
| geocode_verified | verified | Verified | geocode | geocode_review |
| appointment_required | appointment_required | Appointment Required | appointment | appointment_optional; appointment_portal |
| appointment_optional | appointment_optional | Appointment Optional | appointment | appointment_required |
| appointment_portal | appointment_portal | Appointment Portal | appointment | appointment_required; appointment_optional |
| access_driver_check_in | driver_check_in | Driver Check In | access | credentialed_gate; yard_check_in; manual_access |
| access_credentialed_gate | credentialed_gate | Credentialed Gate | access | driver_check_in; manual_access |
| access_yard_check_in | yard_check_in | Yard Check In | access | driver_check_in; manual_access |
| access_manual | manual_access | Manual Access | access | driver_check_in; credentialed_gate; yard_check_in |
| geofence_enabled | geofence_enabled | Geofence Enabled | geofence | geofence_disabled; geofence_override |
| geofence_disabled | geofence_disabled | Geofence Disabled | geofence | geofence_enabled; geofence_missing |
| geofence_missing | geofence_missing | Geofence Missing | geofence | geofence_enabled |
| geofence_override | geofence_override | Geofence Override | geofence | geofence_enabled; geofence_disabled |
| risk_low | low | Low | risk | medium; high |
| risk_medium | medium | Medium | risk | low; high; critical |
| risk_high | high | High | risk | medium; critical |
| risk_critical | critical | Critical | risk | high |
| review_open | review_open | Review Open | review | review_completed; review_overdue |
| review_completed | review_completed | Review Completed | review | review_open |
| review_overdue | review_overdue | Review Overdue | review | review_completed |

## Route Coverage

Canonical glossary evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Canonical glossary evidence covers API routes `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-canonical-status-type-glossary-check.ps1` before Location production signoff. The gate validates this document, `apiroutes.md`, backend `LocationCanonicalStatusTypeGlossaryEntry`, `location_canonical_status_type_glossary_entries`, and label mapping.

Locations canonical status and type glossary contract passed.
