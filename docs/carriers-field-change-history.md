# Carrier Field Change History

Carrier field-level change history is stored through route-owned carrier audit evidence and surfaced as `field_change_history` in the carrier detail sections. Each history row stores `field_name`, previous value, new value, actor, timestamp, route, reason, `value_redacted`, `correlation_id`, and `idempotency_key`. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Stored Evidence

- `PATCH /api/carriers/:id` stores changed profile fields through `carrier_update_audit_event`.
- `PATCH /api/carriers/:id/contacts/:contact_id` stores contact field changes through `carrier_contact_update_audit_event`.
- `PUT /api/carriers/:id/compliance` stores compliance field changes through `carrier_compliance_update_audit_event`.
- `PUT /api/carriers/:id/insurance` stores insurance field changes through `carrier_insurance_verification_audit_event`.
- `PUT /api/carriers/:id/authority` stores authority field changes through `carrier_authority_verification_audit_event`.
- `PATCH /api/carriers/:id/lanes/:lane_id` stores lane field changes through `carrier_lane_update_audit_event`.
- `PUT /api/carriers/:id/packet` stores packet field changes through `carrier_packet_update_audit_event`.
- `POST /api/carriers/:id/approval`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, and `POST /api/carriers/:id/restore` store lifecycle decision field changes through their carrier audit events.
- `PUT /api/carriers/:id/claims-incidents` stores claims and incident changes through `carrier_claims_incidents_audit_event`.
- `PUT /api/carriers/:id/rates` stores rate agreement changes through `write_carrier_rates_audit`.

## Row Contract

Every field-level carrier change history row must include:

| Field | Requirement |
| --- | --- |
| `field_name` | Canonical changed carrier field name. |
| `previous_value` | Previous value when the actor has permission and the value is not sensitive. |
| `new_value` | New value when the actor has permission and the value is not sensitive. |
| `actor` | Actor email or route-owned actor label. |
| `timestamp` | Route-owned audit timestamp. |
| `route` | Carrier route that recorded the change. |
| `reason` | Operator reason, status reason, approval reason, override reason, hold reason, or empty state note where the route does not require a reason. |
| `value_redacted` | True when previous and new values are hidden. |
| `correlation_id` | Correlation id from request headers when present. |
| `idempotency_key` | Idempotency key for mutating routes when present. |

## Redaction

Redact sensitive previous and new values when permission is missing. Sensitive carrier fields include `tax_id`, `banking_profile`, `remittance_address`, `risk_notes`, `claims_status`, `linehaul_rate`, and `accessorial_terms`.

- Tax and banking values require carrier admin or accounting permission.
- Rate and accessorial values require carrier rate permission.
- Claims, risk, fraud, and incident notes require claims, risk, or carrier admin permission.
- Contact values require carrier contact permission when the contact is inactive, after-hours-only, or marked do-not-contact.
- Redacted rows must keep `value_redacted: true`, show `Restricted` in the carrier inspector, and omit both previous value and new value from the rendered row.

## Inspector

Show change history in the carrier inspector as `Change History`. The section renders recent field-level carrier change history rows with field label, previous-to-new value summary, actor, timestamp, route, and reason. If no rows are available, show `No field-level carrier change history`; do not invent placeholder rows.

## Stable Errors

- `carrier_change_history_query_failed`: the carrier detail route could not hydrate field-level carrier change history from route-owned audit evidence.
- `carrier_change_history_redaction_failed`: a restricted previous or new value could not be safely redacted.

## Route Coverage

Field-level change history evidence covers browser routes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

Field-level change history evidence covers API routes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Local Gate

Run `scripts/carriers-field-change-history-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, frontend `CarrierFieldChangeHistoryRecord`, backend route-owned audit storage, inspector rendering, and redaction contract.
