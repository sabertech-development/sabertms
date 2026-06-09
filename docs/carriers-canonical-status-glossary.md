# Carrier Canonical Status Glossary

Carrier canonical status glossary defines every production carrier machine status, operator-facing label, status category, and allowed transitions where applicable. It covers lifecycle, compliance, insurance, onboarding, payment, fraud, and assignment eligibility states. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Status Glossary

| Machine status | Operator-facing label | Category | Allowed transitions |
| --- | --- | --- | --- |
| onboarding | Onboarding | lifecycle | active; inactive |
| active | Active | lifecycle | inactive; blocked; compliance_hold; insurance_hold; do_not_use |
| inactive | Inactive | lifecycle | active; archived |
| blocked | Blocked | lifecycle | restored |
| compliance_hold | Compliance Hold | lifecycle | active |
| insurance_hold | Insurance Hold | lifecycle | active |
| do_not_use | Do Not Use | lifecycle | restored |
| archived | Archived | lifecycle | restored |
| restored | Restored | lifecycle | active |
| compliance_clear | Compliance Clear | compliance | compliance_review; compliance_hold |
| compliance_review | Compliance Review | compliance | compliance_clear; compliance_hold |
| compliance_hold | Compliance Hold | compliance | compliance_review; compliance_clear |
| insurance_clear | Insurance Clear | insurance | insurance_review; insurance_hold |
| insurance_review | Insurance Review | insurance | insurance_clear; insurance_hold |
| insurance_hold | Insurance Hold | insurance | insurance_review; insurance_clear |
| packet_not_started | Packet Not Started | onboarding | packet_in_progress |
| packet_in_progress | Packet In Progress | onboarding | packet_ready |
| packet_ready | Packet Ready | onboarding | packet_approved |
| packet_approved | Packet Approved | onboarding | active |
| payment_unverified | Payment Unverified | payment | payment_review; payment_verified |
| payment_review | Payment Review | payment | payment_verified; payment_unverified |
| payment_verified | Payment Verified | payment | payment_review |
| fraud_clear | Fraud Clear | fraud | fraud_review; fraud_blocked |
| fraud_review | Fraud Review | fraud | fraud_clear; fraud_blocked |
| fraud_blocked | Fraud Blocked | fraud | fraud_review |
| assignment_eligible | Assignment Eligible | assignment eligibility | assignment_blocked; assignment_override_available |
| assignment_blocked | Assignment Blocked | assignment eligibility | assignment_eligible; assignment_override_available |
| assignment_override_available | Assignment Override Available | assignment eligibility | assignment_eligible; assignment_blocked |

## Enforcement

- Use the machine status in API payloads and persisted evidence.
- Use the operator-facing label in the carrier table, carrier inspector, route docs, QA evidence, and production runbooks.
- Do not introduce a new machine status without adding it to `CarrierCanonicalStatus`, `carrier_canonical_status_glossary`, this document, `apiroutes.md`, and the local checker.
- Lifecycle transitions must stay aligned with `docs/carriers-lifecycle-state-machine.md`.
- Compliance and insurance hold states block assignment until the corresponding route clears the hold evidence.
- Payment and fraud states are governance states; they must not silently bypass approval, block, or assignment eligibility checks.
- Assignment eligibility states are derived from status, approval, compliance, insurance, authority, onboarding, payment, fraud, customer restrictions, and active block evidence.

## Stable Errors

- `invalid_carrier_status`: a carrier mutation supplied a lifecycle status outside the canonical set.
- `carrier_status_blocked`: the carrier cannot be assigned because the canonical status or derived assignment eligibility blocks dispatch.
- `carrier_change_history_query_failed`: status history evidence could not be hydrated for inspector review.
- `carrier_lifecycle_active_prerequisites_missing`: active status prerequisites are missing.

## Route Coverage

Canonical status evidence covers browser routes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

Canonical status evidence covers API routes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Local Gate

Run `scripts/carriers-canonical-status-glossary-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, frontend `CarrierCanonicalStatus`, `carrier_canonical_status_glossary`, and status label mapping.
