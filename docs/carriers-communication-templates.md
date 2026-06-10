# Carrier Communication Templates

## Scope

Store templates for onboarding packet requests, insurance requests, tracking updates, compliance corrections, rate requests, and load assignment messages. This template profile is represented in the frontend by `CarrierCommunicationTemplate`, governed by `CarrierCommunicationTemplatePolicy`, surfaced through `carrier_communication_template_rows`, and checked by `scripts/carriers-communication-templates-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_communication_template_store` | Store `template_key`, `template_type`, `channel`, `subject_template`, `body_template`, `merge_fields`, `restricted_merge_fields`, `approval_state`, `active`, `approved_by`, `approved_at`, and `audit_state`. | `carrier_communication_template_update_failed` | `carrier_communication_template_update` |
| `carrier_communication_template_activation_approval` | Support approval before template activation; active carrier-facing templates require approved state, approver, approval timestamp, and audit evidence. | `carrier_communication_template_activation_approval_required` | `carrier_communication_template_activation_approved` |
| `carrier_communication_template_restricted_merge_fields` | Redact restricted merge fields by permission before preview, send, history, export, or audit evidence can expose resolved values. | `carrier_communication_template_restricted_merge_field_forbidden` | `carrier_communication_template_restricted_field_redacted` |
| `carrier_communication_template_workflow_surface` | Surface approved templates for onboarding packet requests, insurance requests, tracking updates, compliance corrections, rate requests, load assignment messages, and follow-up tasks. | `carrier_communication_template_workflow_surface_missing` | `carrier_communication_template_workflow_selected` |
| `carrier_communication_template_audit` | Audit template changes with before state, after state, actor, route, reason, idempotency key, correlation id, changed fields, template key, template type, approval state, active state, and restricted merge fields. | `carrier_communication_template_audit_failed` | `carrier_communication_template_audit` |

## Activation

`carrier_communication_template_activation_allowed` allows use only when the template is active, `approval_state=approved`, `approved_by` is present, and `approved_at` is present. Pending, rejected, inactive, or unreviewed templates remain unavailable to onboarding, compliance, insurance, tracking, rate, and load assignment workflows.

## Restricted Merge Fields

Restricted merge fields include rate, tax, banking, remittance, risk, claim, private contact, and internal-note values. Users without sensitive carrier permission see redacted restricted merge-field values, while normal merge-field names remain visible so operators can understand why a template requires restricted access.

## Inspector Behavior

The Communication Templates inspector section reads `CarrierCommunicationTemplate` rows from the carrier detail envelope. Empty templates render `No carrier communication templates`; present templates show template key, type, channel, activation state, approval state, subject/body configuration, merge fields, restricted merge fields, approval actor, approval timestamp, and audit state.

## Audit Requirements

Audit template changes for `carrier_communication_template_update`, `carrier_communication_template_activation_approved`, `carrier_communication_template_restricted_field_redacted`, `carrier_communication_template_workflow_selected`, and `carrier_communication_template_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, changed fields, template key, template type, approval state, active state, restricted merge-field names, workflow selection, and redaction state without storing resolved restricted values, credentials, tokens, raw provider payloads, SQL, stack traces, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-communication-templates-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
