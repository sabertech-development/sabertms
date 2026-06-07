# Carriers Approval Matrix

Carrier approval matrix rules route carrier approvals to the correct owner and prevent unauthorized approvals. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Matrix Rules

| Rule | Carrier type | Risk level | Compliance state | Insurance state | Customer restriction | Payment profile state | Approver role | Owner queue | Unauthorized error | Audit operation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| standard_low_risk_clear | standard | low | clear | clear | none | verified | carrier operations owner | carrier-operations-approval | `carrier_approval_matrix_unauthorized_approval` | `carrier_approval_matrix_decision` |
| new_carrier_medium_risk | new | medium | clear | clear | none | verified | carrier sales manager | carrier-sales-approval | `carrier_approval_matrix_unauthorized_approval` | `carrier_approval_matrix_decision` |
| compliance_review_required | any | any | review | clear | none | verified | compliance owner | carrier-compliance-approval | `carrier_approval_matrix_compliance_approval_required` | `carrier_approval_matrix_compliance_decision` |
| compliance_hold_blocked | any | any | hold | any | any | any | compliance owner | carrier-compliance-approval | `carrier_approval_matrix_compliance_hold_blocks_approval` | `carrier_approval_matrix_blocked_decision` |
| insurance_review_required | any | any | clear | review | none | verified | insurance owner | carrier-insurance-approval | `carrier_approval_matrix_insurance_approval_required` | `carrier_approval_matrix_insurance_decision` |
| insurance_hold_blocked | any | any | any | hold | any | any | insurance owner | carrier-insurance-approval | `carrier_approval_matrix_insurance_hold_blocks_approval` | `carrier_approval_matrix_blocked_decision` |
| customer_restricted_carrier | any | medium | clear | clear | restricted | verified | customer operations owner | customer-carrier-restriction-approval | `carrier_approval_matrix_customer_restriction_approval_required` | `carrier_approval_matrix_customer_restriction_decision` |
| payment_profile_unverified | any | any | clear | clear | none | unverified | accounting owner | carrier-accounting-approval | `carrier_approval_matrix_payment_profile_approval_required` | `carrier_approval_matrix_payment_decision` |
| high_risk_or_claims | any | high | clear | clear | none | verified | risk owner | carrier-risk-approval | `carrier_approval_matrix_risk_approval_required` | `carrier_approval_matrix_risk_decision` |
| do_not_use_reactivation | any | critical | review | review | restricted | review | executive approver | carrier-executive-approval | `carrier_approval_matrix_executive_approval_required` | `carrier_approval_matrix_executive_decision` |

## Enforcement

- `GET /api/carriers/:id/approval` must expose the matched rule, current approver role, owner queue, approval state, blockers, and missing evidence without exposing restricted carrier values.
- `POST /api/carriers/:id/approval` must reject unauthorized approvals with the stable error from the matched rule.
- Approvals must be routed by carrier type, risk level, compliance state, insurance state, customer restriction, and payment profile state.
- Compliance hold and insurance hold rules block approval until the hold evidence is cleared through the compliance or insurance route.
- Payment profile review routes approvals to accounting owner before active assignment can proceed.
- Customer restriction approvals must not bypass customer-specific blocked-carrier or restricted-carrier evidence.
- Every approval matrix decision writes audit evidence with actor, approver role, owner queue, rule key, before state, after state, route, reason, idempotency key, and correlation id.
- Any matrix rule change must be reviewed before production release and audited as `carrier_approval_matrix_update`.

## Route Coverage

Approval matrix evidence is route-backed by `GET /api/carriers`, `GET /api/carriers/:id`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/onboarding`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, and `GET /api/carriers/export`. Full carrier route inventory remains listed in `apiroutes.md` and `docs/carriers-route-documentation.md`.

## Local Gate

Run `scripts/carriers-approval-matrix-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, and frontend `carrier_approval_matrix_rules`.
