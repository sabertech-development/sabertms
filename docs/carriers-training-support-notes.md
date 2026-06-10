# Carrier Training And Support Notes

## Scope

Carrier training and support notes document how operators use directory, filters, inspector, contacts, compliance, insurance, documents, lanes, onboarding, performance, import, and export. Include common failure states and support escalation path. Keep notes terse and production-focused. Review notes before rollout.

The notes are represented in the frontend by `CarrierTrainingSupportPolicy` and `CarrierTrainingSupportNote`, checked by `carrier_training_support_policies`, surfaced by `carrier_training_support_rows`, and verified by `scripts/carriers-training-support-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_training_support_operator_workflows` | Document how operators use directory, filters, inspector, contacts, compliance, insurance, documents, lanes, onboarding, performance, import, and export. | `carrier_training_support_workflow_missing` | `carrier_training_support_workflows_reviewed` |
| `carrier_training_support_failure_states` | Include common failure states and support escalation path. | `carrier_training_support_failure_states_missing` | `carrier_training_support_failure_states_reviewed` |
| `carrier_training_support_escalation_path` | Include support escalation path for every workflow note. | `carrier_training_support_escalation_missing` | `carrier_training_support_escalation_reviewed` |
| `carrier_training_support_terse_notes` | Keep notes terse and production-focused. | `carrier_training_support_notes_too_verbose` | `carrier_training_support_terse_notes_reviewed` |
| `carrier_training_support_rollout_review` | Review notes before rollout. | `carrier_training_support_rollout_review_missing` | `carrier_training_support_rollout_reviewed` |
| `carrier_training_support_route_impact` | Document route impact for every carrier training and support note. | `carrier_training_support_route_impact_missing` | `carrier_training_support_route_impact_documented` |

## Workflow Notes

| Workflow | Operator note | Common failure states | Support escalation path | Rollout review |
| --- | --- | --- | --- | --- |
| `directory` | Use the carrier directory to find company-scoped carriers, confirm status, open the inspector, and avoid action when blockers appear. | Empty company scope, permission denied, route unavailable, stale carrier status. | Support captures filters, selected carrier id, stable error, and correlation id; escalate persistent list failures to operations owner. | Operations owner reviews directory note before rollout. |
| `filters` | Use filters to narrow by status, hold, compliance, insurance, onboarding, lane, performance, and assignment state. | Invalid filters, empty filtered result, permission-filtered counts, stale saved view. | Support captures active filters, role, result count, and route response; escalate filter mismatches to operations owner. | Operations owner reviews filters note before rollout. |
| `inspector` | Use the inspector to review route-owned profile, sections, blockers, tasks, history, and redaction states. | Detail hydration failed, section unavailable, redacted fields, cross-company denial. | Support captures carrier id, section, role, stable error, and correlation id; escalate detail failures to carrier route owner. | Operations owner reviews inspector note before rollout. |
| `contacts` | Use contacts for dispatch, after-hours, billing, compliance, and escalation contacts; never copy private values into support notes. | Contact permission denied, private contact redacted, do-not-contact active, contact update failed. | Support captures contact id, role, redacted fields, stable error, and correlation id; escalate privacy issues to security owner. | Carrier sales owner reviews contacts note before rollout. |
| `compliance` | Use compliance to confirm authority, certificates, safety status, holds, expiration dates, and release blockers. | Compliance hold active, expired certificate, authority mismatch, compliance update denied. | Support captures compliance route, hold reason, expiration state, stable error, and correlation id; escalate blockers to compliance owner. | Compliance owner reviews compliance note before rollout. |
| `insurance` | Use insurance to confirm policy state, coverage, expiration, document evidence, and insurance holds. | Insurance hold active, expired policy, document missing, insurance update denied. | Support captures policy id, coverage state, expiration, stable error, and correlation id; escalate coverage gaps to compliance owner. | Compliance owner reviews insurance note before rollout. |
| `documents` | Use documents to review uploaded evidence, packet status, virus scan state, compliance links, and insurance links. | Document missing, virus scan pending, document permission denied, restricted metadata redacted. | Support captures document id, document type, scan state, stable error, and correlation id; escalate upload or redaction issues to document owner. | Document owner reviews documents note before rollout. |
| `lanes` | Use lanes to confirm preferred regions, equipment, restrictions, service lanes, and assignment fit. | Lane unavailable, lane update denied, equipment mismatch, assignment blocker active. | Support captures lane id, origin, destination, equipment, stable error, and correlation id; escalate lane gaps to carrier sales owner. | Carrier sales owner reviews lanes note before rollout. |
| `onboarding` | Use onboarding to track packet progress, approvals, missing evidence, payment verification, compliance readiness, and next action. | Onboarding blocker active, approval missing, packet incomplete, onboarding action denied. | Support captures onboarding state, blocker, action, stable error, and correlation id; escalate stuck onboarding to carrier sales owner. | Carrier sales owner reviews onboarding note before rollout. |
| `performance` | Use performance to review service, tender, tracking, claims, and lane performance signals before assignment or coaching. | Performance unavailable, stale performance snapshot, tracking signal missing, claims signal redacted. | Support captures carrier id, performance panel, snapshot date, stable error, and correlation id; escalate stale performance to operations owner. | Operations owner reviews performance note before rollout. |
| `import` | Use import validation before import, resolve duplicate and required-field errors, and import only production-safe carrier data. | Import validation failed, duplicate carrier, required field missing, parser error. | Support captures import batch id, validation result, stable errors, and correlation id; escalate parser or duplicate failures to operations owner. | Operations owner reviews import note before rollout. |
| `export` | Use export only when permitted, confirm filters and row caps, verify `redacted_fields`, and never attach raw export bodies to tickets. | Export permission denied, row cap exceeded, redaction missing, export audit failed. | Support captures filters, row count, redacted fields, stable error, and correlation id; escalate redaction or audit failures to security owner. | Security owner reviews export note before rollout. |

## Support Evidence

Support evidence must include workflow, route, role, selected carrier id when applicable, active filters, stable error, redacted fields, correlation id, support owner, escalation owner, reviewed_at, unresolved gap, and approve or block decision.

Evidence must not include credentials, tokens, raw tax identifiers, raw banking values, private contact values, claim strategy, incident sensitive detail, raw rate values, raw document contents, raw export bodies, provider payloads, SQL, stack traces, or cross-company data.

## Rollout Review

Review notes before rollout with operations, carrier sales, compliance, document, security, and release owners. Production release is blocked when any required workflow note is missing, common failure states are absent, support escalation path is unclear, notes are verbose or demo-driven, rollout review is missing, or route impact is incomplete.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-training-support-check.ps1` to verify the source contract, documentation contract, workflow notes, failure states, escalation paths, rollout review, terse note expectations, and route inventory remain aligned.
