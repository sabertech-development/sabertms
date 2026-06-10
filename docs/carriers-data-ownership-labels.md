# Carrier Data Ownership Labels

## Scope

Carrier data ownership labels label each carrier section with accountable owner group. Use ownership labels in tasks, approvals, data quality issues, and audit. Show ownership in the inspector. Add tests for owner routing.

The labels are represented in the frontend by `CarrierDataOwnershipLabelPolicy` and `CarrierDataOwnershipLabel`, checked by `carrier_data_ownership_label_policies`, surfaced by `carrier_data_ownership_rows`, and verified by `scripts/carriers-data-ownership-labels-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_data_ownership_section_labels` | Label each carrier section with accountable owner group. | `carrier_data_ownership_section_missing`, `carrier_data_ownership_owner_missing` | `carrier_data_ownership_sections_reviewed` |
| `carrier_data_ownership_task_routing` | Use ownership labels in tasks. | `carrier_data_ownership_task_route_missing` | `carrier_data_ownership_task_route_reviewed` |
| `carrier_data_ownership_approval_routing` | Use ownership labels in approvals. | `carrier_data_ownership_approval_route_missing` | `carrier_data_ownership_approval_route_reviewed` |
| `carrier_data_ownership_data_quality_routing` | Use ownership labels in data quality issues. | `carrier_data_ownership_data_quality_route_missing` | `carrier_data_ownership_data_quality_route_reviewed` |
| `carrier_data_ownership_audit_payload` | Use ownership labels in audit. | `carrier_data_ownership_audit_missing` | `carrier_data_ownership_audit_payload_reviewed` |
| `carrier_data_ownership_inspector_visibility` | Show ownership in the inspector. | `carrier_data_ownership_inspector_missing` | `carrier_data_ownership_inspector_reviewed` |
| `carrier_data_ownership_route_impact` | Add tests for owner routing and document route impact. | `carrier_data_ownership_route_impact_missing` | `carrier_data_ownership_route_impact_documented` |

## Ownership Matrix

| Section | Accountable owner group | Supporting owner groups | Task queue | Approval queue | Data quality queue | Audit owner | Inspector surface |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `profile` | carrier operations owner | carrier sales owner, security owner | `carrier_profile_data_quality` | `carrier_profile_approval` | `carrier_profile_data_quality` | carrier audit owner | Ownership > Profile |
| `contacts` | carrier sales owner | operations owner, security owner | `carrier_contacts_follow_up` | `carrier_contacts_approval` | `carrier_contacts_data_quality` | carrier audit owner | Ownership > Contacts |
| `compliance` | compliance owner | operations owner, release owner | `carrier_compliance_tasks` | `carrier_compliance_approval` | `carrier_compliance_data_quality` | compliance audit owner | Ownership > Compliance |
| `insurance` | compliance owner | document owner, security owner | `carrier_insurance_tasks` | `carrier_insurance_approval` | `carrier_insurance_data_quality` | compliance audit owner | Ownership > Insurance |
| `documents` | document owner | compliance owner, security owner | `carrier_document_tasks` | `carrier_document_approval` | `carrier_document_data_quality` | document audit owner | Ownership > Documents |
| `lanes` | carrier sales owner | operations owner, data quality owner | `carrier_lanes_tasks` | `carrier_lanes_approval` | `carrier_lanes_data_quality` | carrier audit owner | Ownership > Lanes |
| `equipment` | operations owner | carrier sales owner, compliance owner | `carrier_equipment_tasks` | `carrier_equipment_approval` | `carrier_equipment_data_quality` | operations audit owner | Ownership > Equipment |
| `performance` | operations owner | claims owner, carrier sales owner | `carrier_performance_tasks` | `carrier_performance_review` | `carrier_performance_data_quality` | operations audit owner | Ownership > Performance |
| `rates` | accounting owner | finance owner, carrier sales owner | `carrier_rates_tasks` | `carrier_rates_approval` | `carrier_rates_data_quality` | finance audit owner | Ownership > Rates |
| `payment profile` | accounting owner | finance owner, security owner | `carrier_payment_tasks` | `carrier_payment_approval` | `carrier_payment_data_quality` | finance audit owner | Ownership > Payment profile |
| `onboarding` | carrier sales owner | compliance owner, accounting owner, release owner | `carrier_onboarding_tasks` | `carrier_onboarding_approval` | `carrier_onboarding_data_quality` | carrier audit owner | Ownership > Onboarding |
| `claims and incidents` | claims owner | compliance owner, security owner | `carrier_claims_tasks` | `carrier_claims_approval` | `carrier_claims_data_quality` | claims audit owner | Ownership > Claims and incidents |

## Routing Rules

Owner routing tests must prove that each ownership label can route carrier tasks, approvals, data quality issues, and audit payloads. Task routing uses `task_queue`; approval routing uses `approval_queue`; data quality routing uses `data_quality_queue`; audit payloads include `accountable_owner_group`, `supporting_owner_groups`, `audit_owner_group`, route, operation, actor, company, carrier id, and correlation id.

Inspector visibility must show section, accountable owner group, supporting owner groups, task queue, approval queue, data quality queue, and audit owner group to authorized users. Restricted values remain redacted; ownership labels must not expose private contact values, raw tax values, banking values, claim strategy, incident details, unrestricted rates, raw document contents, or cross-company data.

Production release is blocked when a required carrier section lacks an accountable owner group, task routing, approval routing, data quality routing, audit owner routing, inspector visibility, or route impact evidence.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-data-ownership-labels-check.ps1` to verify the source contract, documentation contract, section labels, task routing, approval routing, data quality routing, audit payloads, inspector visibility, owner routing tests, and route inventory remain aligned.
