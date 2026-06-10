# Carrier Data Dictionary

## Scope

Carrier data dictionary defines every carrier field group, data type, nullable state, source of truth, permission class, and owning route used by the Carriers tab. It covers list, detail, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, payment, fraud, and audit fields.

The dictionary is represented in the frontend by `CarrierDataDictionaryPolicy` and `CarrierDataDictionaryEntry`, checked by `carrier_data_dictionary_policies`, surfaced by `carrier_data_dictionary_rows`, and verified by `scripts/carriers-data-dictionary-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_data_dictionary_field_contract` | Define every carrier field, data type, nullable state, source of truth, permission class, and owning route. | `carrier_data_dictionary_entry_missing` | `carrier_data_dictionary_fields_reviewed` |
| `carrier_data_dictionary_required_sections` | Include list, detail, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, payment, fraud, and audit fields. | `carrier_data_dictionary_section_missing` | `carrier_data_dictionary_sections_reviewed` |
| `carrier_data_dictionary_machine_label_boundary` | Keep machine values and operator-facing labels separate. | `carrier_data_dictionary_machine_label_mixed` | `carrier_data_dictionary_machine_label_reviewed` |
| `carrier_data_dictionary_documentation_blocker` | Treat missing dictionary entries as a documentation blocker. | `carrier_data_dictionary_documentation_blocked` | `carrier_data_dictionary_documentation_block_recorded` |
| `carrier_data_dictionary_route_impact` | Document route impact for every carrier data dictionary field. | `carrier_data_dictionary_route_impact_missing` | `carrier_data_dictionary_route_impact_documented` |

## Field Dictionary

| Field group | Data type | Nullable state | Source of truth | Permission class | Owning route | Machine value | Operator label |
| --- | --- | --- | --- | --- | --- | --- | --- |
| list `status` | enum string | required | `carriers.status` | `carriers.read` | `GET /api/carriers` | `active`, `onboarding`, `blocked`, `compliance_hold`, `insurance_hold`, `do_not_use` | Active, Onboarding, Blocked, Compliance Hold, Insurance Hold, Do Not Use |
| detail `carrier identity fields` | uuid and text | id and name required; MC, DOT, SCAC, email, and phone nullable | carriers profile record | `carriers.read` | `GET /api/carriers/:id` | `id`, `name`, `mc_number`, `dot_number`, `scac`, `email`, `phone` | Carrier ID, Name, MC Number, DOT Number, SCAC, Email, Phone |
| `contacts` | array of contact records | defaults to empty array | company-scoped contacts linked to carrier | `carriers.contact` | `GET /api/carriers/:id/contacts` | `contact_id`, `name`, `role`, `email`, `phone`, `active`, `do_not_contact` | Contact, Role, Email, Phone, Active, Do Not Contact |
| `compliance` | object | section nullable until route hydrates; booleans default false when absent | `carrier_compliance` and authority evidence | `carriers.compliance` | `GET /api/carriers/:id/compliance` | `compliance_state`, `assignment_eligible`, `w9_on_file`, `carrier_agreement_on_file`, `blockers` | Compliance State, Assignment Eligible, W-9 On File, Agreement On File, Blockers |
| `insurance` | object with policy array | section nullable; policies default to empty array | `carrier_insurance_policies` | `carriers.compliance` | `GET /api/carriers/:id/insurance` | `insurance_state`, `policy_type`, `verification_state`, `expires_at`, `required`, `expired`, `expiring` | Insurance State, Policy Type, Verification, Expires, Required, Expired, Expiring |
| `documents` | array of document records | defaults to empty array | documents and carrier document links | `carriers.document` | `GET /api/carriers/:id/documents` | `document_id`, `document_type`, `status`, `virus_scan_status`, `sensitive`, `restricted` | Document, Type, Status, Virus Scan, Sensitive, Restricted |
| `lanes and equipment` | arrays of lane and equipment values | defaults to empty arrays | `carrier_lanes` and `carrier_equipment` | `carriers.update` | `GET /api/carriers/:id/lanes` | `lane_type`, `origin`, `destination`, `equipment_codes` | Lane Type, Origin, Destination, Equipment |
| `performance` | object with metrics | metric values nullable when no source records exist | `carrier_performance_snapshots` and company-scoped load/tender history | `carriers.read` | `GET /api/carriers/:id/performance` | `on_time_percent`, `tender_acceptance_percent`, `tracking_responsiveness_state`, `claim_rate` | On-Time %, Tender Acceptance %, Tracking Responsiveness, Claim Rate |
| `rates` | array of rate records | defaults to empty array; amounts nullable when redacted | `carrier_rate_agreements` | `carriers.rates` | `GET /api/carriers/:id/rates` | `agreement_type`, `lane`, `rate_cents`, `currency`, `effective_at`, `expires_at` | Agreement Type, Lane, Rate, Currency, Effective, Expires |
| `onboarding` | object with checklist rows | section nullable until onboarding route hydrates; checklist defaults to empty array | `carrier_packets`, onboarding actions, and related carrier tasks | `carriers.onboarding` | `GET /api/carriers/:id/onboarding` | `readiness_state`, `checklist_item_key`, `state`, `blockers`, `task_ids` | Readiness, Checklist Item, State, Blockers, Tasks |
| `payment profile` | object | nullable until verified or unavailable to role | carrier payment, remittance, banking, and factoring records | `carriers.payment` | `PATCH /api/carriers/:id` | `payment_method`, `payment_terms`, `quick_pay_eligible`, `payment_hold_state`, `verification_state` | Payment Method, Payment Terms, Quick Pay, Payment Hold, Verification |
| `fraud` | object | nullable until fraud screening runs | fraud screening and identity verification evidence | `carriers.compliance` | `GET /api/carriers/:id` | `screening_status`, `risk_score`, `risk_reason`, `override_state`, `assignment_blockers` | Screening Status, Risk Score, Risk Reason, Override, Assignment Blockers |
| `audit` | array of audit facts | defaults to empty array for reads; required for mutations | `search_audit_log` and `carrier_audit_events` | `carriers.admin` | carrier mutation routes | `operation`, `actor`, `route`, `before`, `after`, `reason`, `correlation_id` | Operation, Actor, Route, Before, After, Reason, Correlation ID |

## Documentation Blocker

Treat missing dictionary entries as a documentation blocker. A route, field, export column, import field, inspector section, or manual QA workflow is not production ready when the field group lacks data type, nullable state, source of truth, permission class, owning route, machine value, operator label, and route impact.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-data-dictionary-check.ps1` to verify the source contract, documentation contract, dictionary sections, machine/operator label boundary, documentation blocker, and route inventory remain aligned.
