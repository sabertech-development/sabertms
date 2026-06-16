# Location Operational Acceptance Criteria By Role

## Scope

Location operational acceptance criteria by role define production checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users. Define acceptance checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users. Include allowed actions, restricted actions, and expected visible fields. Link each role check to manual QA. Require role-based signoff.

The role criteria are represented in the backend by `LocationOperationalAcceptancePolicy` and `LocationOperationalAcceptanceRoleCheck`, checked by `location_operational_acceptance_policies`, returned by `location_operational_acceptance_role_checks`, validated by `location_operational_acceptance_role_blocks_release`, surfaced by `location_operational_acceptance_rows`, and verified by `scripts/locations-operational-acceptance-check.ps1`.

This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_operational_acceptance_role_matrix` | Define acceptance checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users. | `location_operational_acceptance_role_missing` | `location_operational_acceptance_roles_reviewed` |
| `location_operational_acceptance_allowed_actions` | Include allowed actions for every role check. | `location_operational_acceptance_allowed_actions_missing` | `location_operational_acceptance_allowed_actions_reviewed` |
| `location_operational_acceptance_restricted_actions` | Include restricted actions for every role check. | `location_operational_acceptance_restricted_actions_missing` | `location_operational_acceptance_restricted_actions_reviewed` |
| `location_operational_acceptance_visible_fields` | Include expected visible fields for every role check. | `location_operational_acceptance_visible_fields_missing` | `location_operational_acceptance_visible_fields_reviewed` |
| `location_operational_acceptance_manual_qa_link` | Link each role check to manual QA. | `location_operational_acceptance_manual_qa_missing` | `location_operational_acceptance_manual_qa_reviewed` |
| `location_operational_acceptance_role_signoff` | Require role-based signoff. | `location_operational_acceptance_signoff_missing` | `location_operational_acceptance_role_signoff_recorded` |
| `location_operational_acceptance_route_impact` | Document route impact for every Location operational acceptance role check. | `location_operational_acceptance_route_impact_missing` | `location_operational_acceptance_route_impact_documented` |

## Role Acceptance Matrix

| Role | Allowed actions | Restricted actions | Expected visible fields | Manual QA link | Required signoff |
| --- | --- | --- | --- | --- | --- |
| `dispatcher` | View location directory, open location inspector, view contacts, view hours, view appointment rules, view access rules, create location task, review load history. | Edit restricted instructions, edit access credentials, merge locations, archive location, block location, export restricted fields. | Location name, status, address, timezone, contacts, hours, appointment summary, redacted access labels, load history. | `location_manual_qa_dispatcher_role_acceptance` | Dispatcher owner and operations owner sign off before production release. |
| `customer operations` | Create location, edit location profile, manage linked customers, manage contacts, review import validation, export permitted fields. | Edit carrier links without permission, edit gate credentials, view restricted instructions, merge without approval, block location, export precise coordinates. | Location identity, customer links, contact summary, import validation results, export redaction state, `redacted_fields`. | `location_manual_qa_customer_operations_role_acceptance` | Customer operations owner and compliance owner sign off before production release. |
| `carrier operations` | View location directory, manage linked carriers, view access labels, view appointment rules, review open loads, create location task. | Edit customer links without permission, view raw gate codes, view credential references, archive location, merge location, export restricted instructions. | Location name, carrier links, appointment summary, redacted access labels, open loads, task state. | `location_manual_qa_carrier_operations_role_acceptance` | Carrier operations owner and operations owner sign off before production release. |
| `compliance` | View risk flags, view data quality, review documents, review restricted instructions, export permitted compliance fields, archive with approval. | Edit scheduling without permission, edit customer/carrier links, merge without admin approval, view credentials, export unredacted contacts. | Risk flags, data quality state, document status, restricted instruction labels, archive state, export redaction state. | `location_manual_qa_compliance_role_acceptance` | Compliance owner and security owner sign off before production release. |
| `yard user` | View yard location, view geofence, view access labels, view hours, view appointment windows, create yard task. | Edit profile, edit customer links, edit carrier links, view credentials, export locations, merge location. | Yard name, geofence state, dock or gate labels, hours, appointment windows, redacted access labels. | `location_manual_qa_yard_user_role_acceptance` | Yard owner and operations owner sign off before production release. |
| `admin` | Manage location profile, manage permissions, manage contacts, manage hours, manage appointment rules, manage access rules, manage geofence, import locations, export locations, merge locations, block and restore location. | Bypass company scope, bypass CSRF, bypass idempotency, view secrets in audit, export raw restricted values without permission. | Admin controls, permission labels, audit evidence, import validation state, export redaction state, merge state, block state. | `location_manual_qa_admin_role_acceptance` | Admin owner, security owner, and release owner sign off before production release. |
| `read-only` | View location directory, view location inspector, view permitted contacts, view permitted hours, view permitted documents, view permitted load history. | Create location, edit location, create contact, edit hours, edit appointment rules, edit access rules, edit geofence, import locations, export locations, create task, block location, merge location. | Location name, status, public contact labels, hours labels, document labels, load history summary, redacted restricted fields. | `location_manual_qa_read_only_role_acceptance` | Read-only owner and security owner sign off before production release. |

## Evidence Rules

Each role acceptance check must record authenticated user role, company scope, route, permission set, allowed actions, restricted actions, expected visible fields, visible control state, backend route result, stable error for denied actions, redacted fields, manual QA link, reviewer, reviewed_at, unresolved gaps, and approve or block decision.

Allowed actions must map to enabled UI controls and successful backend permissions. Restricted actions must map to hidden or disabled UI controls and backend denials without unsafe audit side effects. Expected visible fields must match field-level redaction and export redaction rules.

Manual QA evidence must use production-like Location data only. Demo locations, placeholder contacts, fake documents, fabricated geofences, fake access rules, invented audit rows, and browser-invented rows are not valid acceptance evidence.

## Release Blockers

Production release is blocked when any role is missing, any allowed action is not tested, any restricted action remains visible or enabled for the wrong role, any expected visible field is missing or overexposed, any manual QA link is missing, any role-based signoff is missing, or any affected route is absent from `apiroutes.md`.

## Route Inventory

Browser route coverage includes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory for operational acceptance coverage: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-operational-acceptance-check.ps1` to verify the source contract, documentation contract, role matrix, allowed actions, restricted actions, expected visible fields, manual QA links, signoff requirements, and route inventory remain aligned. A successful local gate prints `Locations operational acceptance contract passed.`
