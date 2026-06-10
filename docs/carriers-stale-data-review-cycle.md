# Carrier Stale Data Review Cycle

## Scope

Carrier stale data review cycle flags carriers whose profile, contacts, compliance, insurance, lanes, equipment, payment profile, or onboarding data has not been reviewed within policy. Route stale data reviews to carrier owners. Track review completion and next review date. Audit review outcomes.

The cycle is represented in the frontend by `CarrierStaleDataReviewPolicy` and `CarrierStaleDataReviewSection`, checked by `carrier_stale_data_review_policies`, surfaced by `carrier_stale_data_review_rows`, and verified by `scripts/carriers-stale-data-review-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_stale_data_review_policy_window` | Flag carriers whose profile, contacts, compliance, insurance, lanes, equipment, payment profile, or onboarding data has not been reviewed within policy. | `carrier_stale_data_review_policy_missing` | `carrier_stale_data_review_policy_reviewed` |
| `carrier_stale_data_review_owner_routing` | Route stale data reviews to carrier owners. | `carrier_stale_data_review_owner_missing` | `carrier_stale_data_review_owner_routed` |
| `carrier_stale_data_review_completion_tracking` | Track review completion and next review date. | `carrier_stale_data_review_completion_missing` | `carrier_stale_data_review_completion_recorded` |
| `carrier_stale_data_review_next_review_date` | Track valid next review date for every stale data review section. | `carrier_stale_data_review_next_date_missing` | `carrier_stale_data_review_next_date_recorded` |
| `carrier_stale_data_review_audit_outcomes` | Audit review outcomes. | `carrier_stale_data_review_audit_missing` | `carrier_stale_data_review_outcome_audited` |
| `carrier_stale_data_review_route_impact` | Document route impact for every carrier stale data review section. | `carrier_stale_data_review_route_impact_missing` | `carrier_stale_data_review_route_impact_documented` |

## Section Review Matrix

| Section | Policy window | Stale when | Owner route | Completion and next review | Audit outcome |
| --- | --- | --- | --- | --- | --- |
| `profile` | Review every 180 days or when profile source `updated_at` changes. | Never reviewed, last reviewed outside policy, or profile source updated after review. | Carrier profile owner group through carrier owner labels and carrier tasks. | Store reviewer, reviewed_at, profile fields checked, completion state, and next_review_at. | `carrier_stale_data_profile_reviewed` |
| `contacts` | Review every 120 days or when contact source `updated_at` changes. | Never reviewed, contact update after review, do-not-contact state changed, or private contact redaction changed. | Carrier sales owner group with security escalation for private contact redaction. | Store reviewer, reviewed_at, contact ids checked, redaction state, and next_review_at. | `carrier_stale_data_contacts_reviewed` |
| `compliance` | Review every 90 days or when compliance, authority, certificate, or hold source changes. | Never reviewed, expired certificate, authority source changed, or compliance hold changed. | Compliance owner group with release escalation for active holds. | Store reviewer, reviewed_at, compliance status, authority status, hold decision, and next_review_at. | `carrier_stale_data_compliance_reviewed` |
| `insurance` | Review every 90 days or when policy, coverage, document, or expiration source changes. | Never reviewed, expired policy, coverage changed, or insurance document changed. | Compliance owner group with document owner support for certificate evidence. | Store reviewer, reviewed_at, policy ids checked, coverage decision, document evidence, and next_review_at. | `carrier_stale_data_insurance_reviewed` |
| `lanes` | Review every 180 days or when lane, equipment fit, restriction, or service area source changes. | Never reviewed, lane source changed, equipment mismatch reported, or assignment blocker changed. | Carrier sales owner group with operations escalation for assignment blockers. | Store reviewer, reviewed_at, lane ids checked, equipment fit, assignment decision, and next_review_at. | `carrier_stale_data_lanes_reviewed` |
| `equipment` | Review every 180 days or when equipment capability, hazmat, reefer, or service fit source changes. | Never reviewed, equipment source changed, hazmat capability changed, or service fit conflict reported. | Operations owner group with compliance escalation for regulated equipment. | Store reviewer, reviewed_at, equipment fields checked, capability decision, and next_review_at. | `carrier_stale_data_equipment_reviewed` |
| `payment profile` | Review every 90 days or when rates, remittance, factoring, banking reference, packet, or payment hold source changes. | Never reviewed, payment source changed, factoring assignment changed, payment hold changed, or packet source changed. | Accounting owner group with finance and security escalation for payment redaction issues. | Store reviewer, reviewed_at, payment fields checked, redaction state, payment decision, and next_review_at. | `carrier_stale_data_payment_profile_reviewed` |
| `onboarding` | Review every 60 days while onboarding is open or when packet, approval, blocker, or action source changes. | Never reviewed, onboarding blocker changed, approval state changed, or packet incomplete after policy window. | Carrier sales owner group with compliance, accounting, and release owner escalation for blocked activation. | Store reviewer, reviewed_at, onboarding state, blockers checked, approval decision, and next_review_at. | `carrier_stale_data_onboarding_reviewed` |

## Review Rules

Stale review evidence must include carrier id, company scope, section, owner route, policy window, stale reason, source updated date, last reviewed date, reviewer, reviewed_at, completion state, completion notes, next_review_at, task id when routed, audit operation, stable error when blocked, and approve or block decision.

Carrier owner routing must send stale review work to the accountable section owner and supporting owner group. Carrier tasks remain the operator work queue for review follow-up. Reviews are blocked when owner route, completion evidence, next review date, or audit outcome is missing.

Review evidence must not include credentials, tokens, raw tax identifiers, raw banking values, private contact values, claim strategy, incident sensitive detail, unrestricted rates, raw document contents, raw export bodies, SQL, stack traces, or cross-company data.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-stale-data-review-check.ps1` to verify the source contract, documentation contract, stale sections, policy windows, owner routing, completion tracking, next review dates, audit outcomes, and route inventory remain aligned.
