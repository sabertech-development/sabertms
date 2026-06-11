# Shipper Privacy And Security Review

## Scope

`docs/shippers-privacy-security-review.md` defines the production privacy and security review for Shippers. Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links. Verify field-level redaction and export redaction. Verify audit logs do not expose secrets or restricted values. Require signoff before production release.

The review is represented in the frontend by `ShipperPrivacySecurityPolicy` and `ShipperPrivacySecurityReviewItem`, checked by `shipper_privacy_security_policies`, returned by `shipper_privacy_security_review_items`, validated by `shipper_privacy_security_item_has_required_controls` and `shipper_privacy_security_item_blocks_release`, surfaced by `shipper_privacy_security_rows`, and verified by `scripts/shippers-privacy-security-check.ps1`.

Each `ShipperPrivacySecurityReviewItem` records `review_key`, `review_area`, `sensitive_fields`, `redaction_requirement`, `export_redaction`, `audit_safety`, `signoff_role`, `release_blocker`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_privacy_security_review_scope` | Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links. | `shipper_privacy_security_review_missing` | `shipper_privacy_security_reviewed` |
| `shipper_privacy_security_field_redaction` | Verify field-level redaction. | `shipper_privacy_security_redaction_missing` | `shipper_privacy_security_field_redaction_reviewed` |
| `shipper_privacy_security_export_redaction` | Verify export redaction. | `shipper_privacy_security_export_redaction_missing` | `shipper_privacy_security_export_redaction_reviewed` |
| `shipper_privacy_security_audit_safety` | Verify audit logs do not expose secrets or restricted values. | `shipper_privacy_security_audit_leak` | `shipper_privacy_security_audit_safety_reviewed` |
| `shipper_privacy_security_signoff` | Require signoff before production release. | `shipper_privacy_security_signoff_missing` | `shipper_privacy_security_signoff_recorded` |
| `shipper_privacy_security_route_impact` | Document route impact for every privacy and security review area. | `shipper_privacy_security_route_impact_missing` | `shipper_privacy_security_route_impact_documented` |

## Review Areas

| Review area | Sensitive fields | Redaction requirement | Export redaction | Audit safety | Signoff |
| --- | --- | --- | --- | --- | --- |
| `restricted instructions` | `restricted_instructions`, `driver_facing_instructions`, `pickup_instructions`, `internal_notes` | field-level redaction hides restricted instructions unless approved permission is present | export redaction removes restricted instructions and internal notes | audit logs record redaction state without restricted values | compliance owner |
| `gate/security fields` | `gate_code`, `guard_shack_process`, `security_contact`, `restricted_entrance`, `badge_requirement` | field-level redaction masks gate/security fields for unauthorized roles | export redaction excludes gate codes, guard procedures, security contacts, and restricted entrances | audit logs preserve changed field names without values | security owner |
| `credential references` | `credential_reference`, `credentials_reference`, `secret_reference`, `portal_url`, `webhook_secret` | field-level redaction shows only safe credential reference labels | export redaction excludes credentials, tokens, passwords, API keys, and webhook secrets | audit logs capture version and rotation state without secret values | security owner |
| `contacts` | `email`, `phone`, `after_hours_contact`, `private_contact`, `do_not_contact` | field-level redaction masks private contact values without `shippers.contact` | export redaction removes private contact values | audit logs avoid full private contact values | compliance owner |
| `internal notes` | `internal_notes`, `private_notes`, `audit_summary`, `reason`, `resolution` | field-level redaction restricts internal notes and private notes | export redaction excludes private notes, raw reasons, and audit summaries | audit logs store safe reason classifications only | compliance owner |
| `EDI/API mappings` | `inbound_shipper_code`, `mapped_shipper_id`, `mapped_pickup_location_id`, `mapping_state`, `conflict_reasons` | field-level redaction hides integration identifiers and conflict details | export redaction excludes raw EDI/API payload fragments and mapping secrets | audit logs record mapping decisions without raw payloads or secrets | security owner |
| `customer/carrier links` | `linked_customer`, `linked_customers`, `customer_override`, `carrier_restriction`, `preferred_carrier` | field-level redaction protects restricted customer overrides and carrier restrictions | export redaction excludes private relationship notes and override reasons | audit logs record ids and redaction state without private notes | compliance owner |

Every review area is a release blocker until field-level redaction, export redaction, audit logs, signoff_role, release_blocker, and route_impact evidence are current.

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-privacy-security-check.ps1` to verify the source contract, privacy and security documentation, route inventory, redaction requirements, audit safety, signoff, and release blockers remain aligned. A successful local gate prints `Shippers privacy security review contract passed.`
