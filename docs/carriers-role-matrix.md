# Carrier Role Matrix

Carrier role matrix defines roles for dispatcher, carrier sales, compliance, accounting, claims, admin, and read-only users. It maps each role to carrier permissions, documents restricted fields by role, and provides the permission matrix used for production signoff. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Role Permissions

| Role key | Operator role | Default carrier permissions | Restricted fields | Allowed actions | Denied actions |
| --- | --- | --- | --- | --- | --- |
| dispatcher | dispatcher | `carriers.read`; `carriers.contact`; `carriers.lane`; `carriers.performance` | tax_id; banking_profile; remittance_address; risk_notes; claim_amount; linehaul_rate; accessorial_terms | read directory, view assignment blockers, view safe contacts, view lanes, view performance, create tasks | create carrier, export restricted fields, edit compliance, edit insurance, edit rates, merge, block, restore, admin |
| carrier_sales | carrier sales | `carriers.read`; `carriers.create`; `carriers.update`; `carriers.contact`; `carriers.onboarding`; `carriers.approve` | tax_id; banking_profile; claim_amount; risk_notes | create carrier, update profile, manage contacts, run onboarding, request approval | edit compliance hold, edit insurance, edit rates, claims financials, merge, admin |
| compliance | compliance | `carriers.read`; `carriers.compliance`; `carriers.insurance`; `carriers.document`; `carriers.approve` | banking_profile; linehaul_rate; accessorial_terms; claim_amount | view carrier, update compliance, update authority, verify insurance, upload compliance documents, approve compliance holds | edit rates, export financial fields, merge carriers, admin |
| accounting | accounting | `carriers.read`; `carriers.rate`; `carriers.export`; `carriers.sensitive` | risk_notes; sensitive_contact; claim_amount | view payment profile, view tax_id, view banking_profile, view remittance_address, view rates, export permitted finance fields | edit compliance, edit insurance, approve carrier, block carrier, merge, admin |
| claims | claims | `carriers.read`; `carriers.claims`; `carriers.document` | tax_id; banking_profile; remittance_address; linehaul_rate; accessorial_terms | view claims, update claims incidents, view claim_amount, view claims documents, view risk notes | create carrier, edit rates, edit insurance, approve carrier, export finance fields, admin |
| admin | admin | `carriers.admin`; `carriers.read`; `carriers.create`; `carriers.update`; `carriers.contact`; `carriers.compliance`; `carriers.insurance`; `carriers.document`; `carriers.lane`; `carriers.rate`; `carriers.performance`; `carriers.onboarding`; `carriers.approve`; `carriers.block`; `carriers.export`; `carriers.merge`; `carriers.claims`; `carriers.sensitive` | none | all carrier read, create, update, import, export, compliance, insurance, rate, claims, merge, block, restore, and admin actions | none |
| read_only | read-only | `carriers.read` | tax_id; banking_profile; remittance_address; risk_notes; claim_amount; linehaul_rate; accessorial_terms; sensitive_contact | read directory, read safe profile fields, read safe status and assignment state | create, update, contact mutation, compliance mutation, insurance mutation, rate mutation, export, claims mutation, merge, block, restore, admin |

## Restricted Fields

Restricted fields include `tax_id`, `banking_profile`, `remittance_address`, `risk_notes`, `claim_amount`, `linehaul_rate`, `accessorial_terms`, and `sensitive_contact`. Routes and browser controls must redact or hide these fields unless the role has the matching permission. Unauthorized role/action attempts return `carrier_role_matrix_permission_denied`.

## Permission Matrix Rules

- `carriers.admin` is the administrative override for carrier workflows.
- Read-only users must never mutate carrier records, export carrier data, view restricted fields, or trigger workflow side effects.
- Dispatcher users can work operational views but cannot see finance, tax, banking, risk-note, or claims financial fields.
- Carrier sales users can create and update profiles but cannot bypass compliance, insurance, accounting, claims, merge, or admin controls.
- Compliance users can manage compliance, authority, insurance, and document evidence but cannot see or edit finance-only fields.
- Accounting users can see finance and sensitive payment fields but cannot change compliance, insurance, approval, block, merge, or admin state.
- Claims users can manage claims and incidents but cannot see tax, banking, remittance, or rate terms without additional permissions.

## Route Coverage

Carrier role matrix evidence covers browser routes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

Carrier role matrix evidence covers API routes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Local Gate

Run `scripts/carriers-role-matrix-check.ps1` before carrier production signoff. The gate validates this document, `apiroutes.md`, frontend `CarrierRoleMatrixEntry`, `carrier_role_matrix_entries`, role permissions, restricted fields, and permission matrix coverage.
