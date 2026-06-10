# Carrier Fraud and Risk Screening

## Scope

Track fraud screening provider, screening status, risk score, risk reason, reviewed by, reviewed at, and resolution for carrier safety and assignment decisions. This screening profile is represented in the frontend by `CarrierFraudRiskScreening`, governed by `CarrierFraudRiskScreeningPolicy`, surfaced through `carrier_fraud_risk_screening_rows`, and checked by `scripts/carriers-fraud-risk-screening-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_fraud_risk_screening_store` | Store `fraud_screening_provider`, `screening_status`, `risk_score`, `risk_reason`, `reviewed_by`, `reviewed_at`, `resolution`, `override_state`, `assignment_blockers`, and `audit_state`. | `carrier_fraud_risk_screening_update_failed` | `carrier_fraud_risk_screening_update` |
| `carrier_fraud_risk_screening_assignment_block` | Prevent assignment when fraud screening blocks carrier use through blocked status, high or critical score, or open assignment blockers. | `carrier_fraud_risk_screening_assignment_blocked` | `carrier_fraud_risk_screening_assignment_checked` |
| `carrier_fraud_risk_screening_permission_gate` | Permission-gate sensitive risk details including provider evidence, risk reason, reviewer, resolution, and override details. | `carrier_fraud_risk_screening_permission_denied` | `carrier_fraud_risk_screening_permission_denied` |
| `carrier_fraud_risk_screening_override` | Require approved and audited override evidence before a fraud or high-risk block can be cleared for assignment. | `carrier_fraud_risk_screening_override_required` | `carrier_fraud_risk_screening_override_decision` |
| `carrier_fraud_risk_screening_audit` | Audit screening and override actions with before state, after state, actor, route, reason, idempotency key, correlation id, changed fields, risk status, override state, and blockers. | `carrier_fraud_risk_screening_audit_failed` | `carrier_fraud_risk_screening_audit` |

## Assignment Blocking

`carrier_fraud_risk_assignment_blocked` blocks assignment when `screening_status` is `blocked`, `fraud_blocked`, or `review_required`; when `risk_score` is `high`, `critical`, or `fraud_blocked`; or when any assignment blocker remains open. An override clears the assignment block only when `override_state=approved` and the audit state records `carrier_fraud_risk_screening_override_decision`.

## Inspector Behavior

The Fraud Risk inspector section reads the optional `CarrierFraudRiskScreening` envelope. Missing screening renders `No fraud and risk screening`; present screening shows provider, status, risk score, risk reason, reviewer, review timestamp, resolution, override state, assignment decision, blockers, and audit state.

Sensitive values use the existing carrier risk-note permission model. Users without `carriers.risk`, `carriers.claims`, `carriers.admin`, or `search.admin` see `Restricted` for provider, risk reason, reviewer, resolution, and override details. High-level status, risk score, assignment block state, and blocker labels remain visible so dispatch cannot silently use a blocked carrier.

## Audit Requirements

Audit screening and override actions for `carrier_fraud_risk_screening_update`, `carrier_fraud_risk_screening_assignment_checked`, `carrier_fraud_risk_screening_permission_denied`, `carrier_fraud_risk_screening_override_decision`, and `carrier_fraud_risk_screening_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, changed fields, before/after screening state, risk status, risk score, blocker list, override state, resolution, and redaction state without exposing raw provider payloads, private risk notes, credentials, SQL, stack traces, tokens, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-fraud-risk-screening-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
