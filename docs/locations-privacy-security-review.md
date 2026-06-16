# Location Privacy And Security Review

## Scope

Location privacy and security review verifies protected Location data before production release. Review precise location, restricted instructions, gate/security fields, credential references, contacts, geofence events, and customer/carrier links, verify field-level redaction and export redaction, verify audit logs do not expose secrets or restricted values, and require signoff before production release.

The review is represented in the backend by `LocationPrivacySecurityReviewPolicy` and `LocationPrivacySecurityReviewCheck`, checked by `location_privacy_security_review_policies`, returned by `location_privacy_security_review_checks`, validated by `location_privacy_security_check_blocks_release`, surfaced by `location_privacy_security_review_rows`, and verified by `scripts/locations-privacy-security-review-check.ps1`.

This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_privacy_security_restricted_fields_review` | Review precise location, restricted instructions, gate/security fields, credential references, contacts, geofence events, and customer/carrier links. | `location_privacy_security_restricted_field_review_missing` | `location_privacy_security_fields_reviewed` |
| `location_privacy_security_field_redaction` | Verify field-level redaction and export redaction. | `location_privacy_security_field_redaction_missing` | `location_privacy_security_field_redaction_reviewed` |
| `location_privacy_security_export_redaction` | Verify export route redaction, row caps, company scope, permission evidence, and sanitized audit evidence. | `location_privacy_security_export_redaction_missing` | `location_privacy_security_export_redaction_reviewed` |
| `location_privacy_security_audit_secret_safety` | Verify audit logs do not expose secrets or restricted values. | `location_privacy_security_audit_secret_leak` | `location_privacy_security_audit_logs_reviewed` |
| `location_privacy_security_production_signoff` | Require signoff before production release. | `location_privacy_security_signoff_missing` | `location_privacy_security_production_signoff_recorded` |
| `location_privacy_security_route_impact` | Document route impact for every Location privacy and security review check. | `location_privacy_security_route_impact_missing` | `location_privacy_security_route_impact_documented` |

## Required Checks

1. `precise location review`
   - Review `latitude`, `longitude`, `geocode_confidence`, `coordinate_source`, and `timezone_source`.
   - Verify field-level redaction and export redaction for precise coordinates and raw geocode evidence.
   - Verify audit logs store coordinate redaction state and geocode source without raw provider payloads.
   - Require security owner and operations owner signoff before production release.

2. `restricted instructions review`
   - Review `restricted_instructions`, `driver_instructions`, `internal_notes`, and `security_notes`.
   - Verify field-level redaction and export redaction for restricted instructions and private notes.
   - Verify audit logs record changed field names and redaction state without restricted instruction values.
   - Require compliance owner and security owner signoff before production release.

3. `gate/security fields review`
   - Review `gate_code`, `guard_shack_process`, `badge_requirement`, `security_contact`, and `access_notes`.
   - Verify field-level redaction and export redaction for gate/security fields.
   - Verify audit logs capture access-rule decisions without gate codes or security contact values.
   - Require yard owner, compliance owner, and security owner signoff before production release.

4. `credential references review`
   - Review `credential_reference`, `secret_reference`, `portal_url`, and `appointment_system_credentials`.
   - Verify field-level redaction shows only safe credential reference labels and never secret material.
   - Verify export redaction excludes credentials, tokens, passwords, API keys, webhook secrets, and credential references without permission.
   - Require security owner and integration owner signoff before production release.

5. `contacts review`
   - Review `email`, `phone`, `after_hours_contact`, `private_contact`, and `do_not_contact`.
   - Verify field-level redaction masks private contact values without `locations.contact`.
   - Verify export redaction removes private contact values and do-not-contact reasons without permission.
   - Require operations owner and compliance owner signoff before production release.

6. `geofence events review`
   - Review `geofence_event_id`, `event_coordinate`, `arrival_time`, `departure_time`, `confidence`, and `raw_provider_payload`.
   - Verify field-level redaction and export redaction for geofence event coordinates and raw provider details.
   - Verify audit logs record event identifiers, confidence class, and redaction state without raw provider payloads.
   - Require operations owner, yard owner, and security owner signoff before production release.

7. `customer/carrier links review`
   - Review `linked_customer`, `linked_carrier`, `relationship_note`, `override_reason`, and `restriction_reason`.
   - Verify field-level redaction protects private relationship notes, override reasons, and restriction reasons.
   - Verify export redaction excludes private customer/carrier relationship notes and restricted override reasons.
   - Require customer operations owner, carrier operations owner, and compliance owner signoff before production release.

8. `audit log secret safety`
   - Verify Location mutation, import, export, task, merge, geocode, geofence, block, archive, restore, and duplicate review audit logs do not expose secrets or restricted values.
   - Restricted audit values include secrets, tokens, credentials, raw provider payloads, precise coordinates without permission, restricted instructions, raw export bodies, and cross-company data.
   - Require security owner and audit owner signoff before production release.

9. `production security signoff`
   - Require signoff before production release from security owner, compliance owner, operations owner, customer operations owner, carrier operations owner, and release owner.
   - Evidence must include restricted field review, field redaction, export redaction, audit log secrecy, route impact, manual QA, unresolved gaps, owner, reviewed_at, and approve or block decision.
   - Blocks release while any privacy/security gap remains unaccepted.

## Evidence Store

Document privacy and security review evidence in the production evidence packet. Evidence must include route, role, permission set, redacted fields, restricted field classes, export row count, active filters, selected ids hash when applicable, audit operation, stable error, owner, reviewer, reviewed_at, unresolved gaps, and approve or block decision.

Evidence must not include secrets, tokens, credentials, precise coordinates without permission, restricted instructions, private contact values, raw provider payloads, raw export bodies, raw SQL, private relationship notes, or cross-company data.

## Route Inventory

Browser route coverage includes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory for privacy and security review coverage: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-privacy-security-review-check.ps1` to verify the source contract, documentation contract, protected fields, redaction rules, audit safety rules, production signoff, and route inventory remain aligned. A successful local gate prints `Locations privacy/security review contract passed.`
