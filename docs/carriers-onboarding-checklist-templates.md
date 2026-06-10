# Carrier Onboarding Checklist Templates

## Scope

Create checklist templates by carrier type, equipment type, compliance profile, and risk level so onboarding can apply the right checklist and task set before approval. This template profile is represented in the frontend by `CarrierOnboardingChecklistTemplate`, governed by `CarrierOnboardingChecklistTemplatePolicy`, surfaced through `carrier_onboarding_checklist_template_rows`, and checked by `scripts/carriers-onboarding-checklist-templates-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_onboarding_checklist_template_store` | Store `template_key`, `carrier_type`, `equipment_type`, `compliance_profile`, `risk_level`, `template_tasks`, `completion_owner`, `completion_state`, `applied_at`, and `audit_state`. | `carrier_onboarding_checklist_template_update_failed` | `carrier_onboarding_checklist_template_update` |
| `carrier_onboarding_checklist_template_assignment` | Select checklist templates by carrier type, equipment type, compliance profile, and risk level before onboarding tasks are applied. | `carrier_onboarding_checklist_template_assignment_missing` | `carrier_onboarding_checklist_template_assigned` |
| `carrier_onboarding_checklist_template_task_application` | Apply template tasks during carrier onboarding and link generated tasks to checklist item keys without duplicating active tasks. | `carrier_onboarding_checklist_template_task_application_failed` | `carrier_onboarding_checklist_template_tasks_applied` |
| `carrier_onboarding_checklist_template_completion_owner` | Track checklist completion and owner before the checklist can be treated as complete. | `carrier_onboarding_checklist_template_completion_owner_required` | `carrier_onboarding_checklist_template_completion_tracked` |
| `carrier_onboarding_checklist_template_audit` | Audit checklist template changes with before state, after state, actor, route, reason, idempotency key, correlation id, changed fields, template key, generated tasks, owner, and completion state. | `carrier_onboarding_checklist_template_audit_failed` | `carrier_onboarding_checklist_template_audit` |

## Template Assignment

`carrier_onboarding_checklist_template_applies` matches templates by carrier type, equipment type, compliance profile, and risk level. Any omitted selector acts as a wildcard, while an explicit selector must match the carrier onboarding context. Missing or ambiguous assignment keeps onboarding in review until an owner selects a template.

## Inspector Behavior

The Checklist Template inspector section reads the optional `CarrierOnboardingChecklistTemplate` envelope. Missing template state renders `No onboarding checklist template`; present template state shows template key, carrier type, equipment type, compliance profile, risk level, template tasks, completion owner, completion state, applied timestamp, and audit state.

Template tasks are bounded and labelized for operator readability. Completion owner and completion state are visible because they are operational checklist accountability, not banking, tax, or private risk evidence.

## Audit Requirements

Audit checklist template changes for `carrier_onboarding_checklist_template_update`, `carrier_onboarding_checklist_template_assigned`, `carrier_onboarding_checklist_template_tasks_applied`, `carrier_onboarding_checklist_template_completion_tracked`, and `carrier_onboarding_checklist_template_audit`. Evidence must include actor, company, route, correlation id, idempotency key when present, changed fields, template key, selector fields, generated task keys, checklist item keys, owner, completion state, and redaction state without exposing credentials, raw provider payloads, SQL, stack traces, tokens, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-onboarding-checklist-templates-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
