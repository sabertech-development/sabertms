# Shippers Canonical Status And Type Glossary

The canonical Shipper glossary in `docs/shippers-canonical-status-type-glossary.md` defines every machine status, machine type, and operator-facing label used by the Shippers tab and its API contract. It is checked by `scripts/shippers-canonical-status-type-glossary-check.ps1`, mirrored in frontend `ShipperCanonicalStatusTypeGlossaryEntry` entries returned from `shipper_canonical_status_type_glossary_entries`, and referenced by `apiroutes.md`.

## Contract

Define every machine status, machine type, and operator-facing label. Include lifecycle, pickup rule, access, document, commodity, review, and risk states. Document allowed transitions where applicable. Add tests for label mapping.

Machine statuses and types stay separate from operator labels. API requests, persisted rows, imports, exports, and audits use `machine_code`; browser labels use `operator_label`; route, docs, and frontend checks use `glossary_key`, `category`, and `allowed_transition`. Unknown or unmapped machine values fail closed with stable errors `shipper_canonical_glossary_unknown_code`, `shipper_canonical_glossary_label_required`, and `shipper_canonical_glossary_transition_required`. Glossary edits audit as `shipper_canonical_glossary_update`.

## Glossary Entries

| glossary_key | machine_code | operator_label | category | allowed_transition |
| --- | --- | --- | --- | --- |
| status_onboarding | onboarding | Onboarding | lifecycle | active,inactive |
| status_active | active | Active | lifecycle | inactive,blocked,needs_review,archived |
| status_inactive | inactive | Inactive | lifecycle | restored,archived |
| status_blocked | blocked | Blocked | lifecycle | restored |
| status_needs_review | needs_review | Needs review | lifecycle | active |
| status_archived | archived | Archived | lifecycle | restored |
| type_standard | standard | Standard | shipper type |  |
| type_warehouse | warehouse | Warehouse | shipper type |  |
| type_manufacturer | manufacturer | Manufacturer | shipper type |  |
| pickup_rule_appointment_required | appointment_required | Appointment required | pickup rule |  |
| access_rule_guard_shack | guard_shack | Guard shack | access rule |  |
| document_requirement_bol | bol | Bill of lading | document requirement |  |
| commodity_rule_temperature_controlled | temperature_controlled | Temperature controlled | commodity rule |  |
| review_state_pending | pending | Pending review | review state | approved,rejected |
| risk_state_high | high | High risk | risk state | mitigated,blocked |

## Route Coverage

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

This canonical glossary pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

Shippers canonical status and type glossary contract passed.
