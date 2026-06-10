# Carrier Operational Acceptance Criteria By Role

## Scope

Carrier operational acceptance criteria by role define production checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users. Define acceptance checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users. Include allowed actions, restricted actions, and expected visible fields. Link each role check to manual QA. Require role-based signoff.

The role criteria are represented in the frontend by `CarrierOperationalAcceptancePolicy` and `CarrierOperationalAcceptanceRoleCheck`, checked by `carrier_operational_acceptance_policies`, surfaced by `carrier_operational_acceptance_rows`, and verified by `scripts/carriers-operational-acceptance-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_operational_acceptance_role_matrix` | Define acceptance checks for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users. | `carrier_operational_acceptance_role_missing` | `carrier_operational_acceptance_roles_reviewed` |
| `carrier_operational_acceptance_allowed_actions` | Include allowed actions for every role check. | `carrier_operational_acceptance_allowed_actions_missing` | `carrier_operational_acceptance_allowed_actions_reviewed` |
| `carrier_operational_acceptance_restricted_actions` | Include restricted actions for every role check. | `carrier_operational_acceptance_restricted_actions_missing` | `carrier_operational_acceptance_restricted_actions_reviewed` |
| `carrier_operational_acceptance_visible_fields` | Include expected visible fields for every role check. | `carrier_operational_acceptance_visible_fields_missing` | `carrier_operational_acceptance_visible_fields_reviewed` |
| `carrier_operational_acceptance_manual_qa_link` | Link each role check to manual QA. | `carrier_operational_acceptance_manual_qa_missing` | `carrier_operational_acceptance_manual_qa_reviewed` |
| `carrier_operational_acceptance_role_signoff` | Require role-based signoff. | `carrier_operational_acceptance_signoff_missing` | `carrier_operational_acceptance_role_signoff_recorded` |
| `carrier_operational_acceptance_route_impact` | Document route impact for every carrier operational acceptance role check. | `carrier_operational_acceptance_route_impact_missing` | `carrier_operational_acceptance_route_impact_documented` |

## Role Acceptance Matrix

| Role | Allowed actions | Restricted actions | Expected visible fields | Manual QA link | Required signoff |
| --- | --- | --- | --- | --- | --- |
| `dispatcher` | View carrier directory, open carrier inspector, view contacts, view lanes, view performance, create carrier task, review load and tender history. | Edit compliance, edit insurance, edit rates, approve carrier, block or restore carrier, merge carrier, export restricted fields. | Carrier name, status, dispatch contact, lane summary, performance score, load history, assignment blockers. | `carrier_manual_qa_dispatcher_role_acceptance` | Dispatcher owner and operations owner sign off before production release. |
| `carrier sales` | Create carrier, edit carrier profile, manage contacts, manage lanes, review onboarding, request approval, review duplicate candidates. | View raw banking, edit compliance, edit insurance, resolve claims, override fraud hold, export restricted fields. | Carrier identity, contact summary, lane preferences, equipment, onboarding state, approval state, duplicate review state. | `carrier_manual_qa_carrier_sales_role_acceptance` | Carrier sales owner and operations owner sign off before production release. |
| `compliance` | View compliance, edit compliance, view insurance, edit insurance, view authority, edit authority, review documents, approve compliance holds. | Edit banking, edit rates, resolve accounting holds, merge carrier, export financial fields. | Compliance state, insurance state, authority state, document status, expiration dates, hold reason, audit evidence. | `carrier_manual_qa_compliance_role_acceptance` | Compliance owner and security owner sign off before production release. |
| `accounting` | View rates, edit rates, review remittance, review payment holds, export permitted accounting fields, review packet status. | Edit compliance, edit insurance, approve carrier identity, resolve fraud holds, view unrestricted claim strategy. | Rate status, payment hold state, remittance verification state, factoring label, packet status, redacted banking reference, export redaction state. | `carrier_manual_qa_accounting_role_acceptance` | Accounting owner and finance owner sign off before production release. |
| `claims` | View claims and incidents, update claims and incidents, create carrier task, review load history, review communication history, review block state. | Edit rates, edit banking, edit compliance, approve carrier, merge carrier without admin approval, export restricted financial fields. | Claim state, incident severity, linked load, task state, communication summary, block state, redacted sensitive notes. | `carrier_manual_qa_claims_role_acceptance` | Claims owner and compliance owner sign off before production release. |
| `admin` | Manage carrier profile, manage permissions, manage compliance and insurance, manage rates, import carriers, export carriers, block and restore carrier, merge carrier. | Bypass company scope, bypass CSRF, bypass idempotency, view secrets in audit, export raw restricted values without permission. | Admin controls, permission labels, audit evidence, import validation state, export redaction state, merge state, block state. | `carrier_manual_qa_admin_role_acceptance` | Admin owner, security owner, and release owner sign off before production release. |
| `read-only` | View carrier directory, view carrier inspector, view permitted contacts, view permitted compliance, view permitted insurance, view permitted performance. | Create carrier, edit carrier, create contact, upload document, edit compliance, edit insurance, edit rates, import carriers, export carriers, create task, approve carrier, block carrier, merge carrier. | Carrier name, status, public contact labels, compliance labels, insurance labels, performance summary, redacted restricted fields. | `carrier_manual_qa_read_only_role_acceptance` | Read-only owner and security owner sign off before production release. |

## Evidence Rules

Each role acceptance check must record authenticated user role, company scope, route, permission set, allowed actions, restricted actions, expected visible fields, visible control state, backend route result, stable error for denied actions, redacted fields, manual QA link, reviewer, reviewed_at, unresolved gaps, and approve or block decision.

Allowed actions must map to enabled UI controls and successful backend permissions. Restricted actions must map to hidden or disabled UI controls and backend denials without unsafe audit side effects. Expected visible fields must match field-level redaction and export redaction rules.

Manual QA evidence must use production-like carrier data only. Demo carriers, placeholder contacts, fake documents, fabricated rates, fake claims, fake incidents, invented audit rows, and browser-invented rows are not valid acceptance evidence.

## Release Blockers

Production release is blocked when any role is missing, any allowed action is not tested, any restricted action remains visible or enabled for the wrong role, any expected visible field is missing or overexposed, any manual QA link is missing, any role-based signoff is missing, or any affected route is absent from `apiroutes.md`.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-operational-acceptance-check.ps1` to verify the source contract, documentation contract, role matrix, allowed actions, restricted actions, expected visible fields, manual QA links, signoff requirements, and route inventory remain aligned.
