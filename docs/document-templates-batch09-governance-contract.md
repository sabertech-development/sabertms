# Doc Templates Batch 09 governance contract

Batch 09 completes the Doc Templates governance surface for production operation. It covers validation, split permissions, scoped defaults, selection rules, generated-document lineage, rollback and disable impact review, usage analytics, and import/export controls. The contract is route-backed and does not add an IBM deploy, build, git push, or placeholder workflow.

Route coverage:
- `GET /api/document-templates/validation-dashboard`
- `POST /api/document-templates/:template_id/merge-fields/validate`
- `GET /api/document-templates/permissions`
- `GET /api/document-templates/assignments`
- `PUT /api/document-templates/assignments`
- `POST /api/document-templates/assignments/resolve`
- `POST /api/document-templates/:template_id/impact-review`
- `GET /api/document-templates/:template_id/analytics`
- `GET /api/document-templates/:template_id/usage`
- `POST /api/document-templates/:template_id/usage`
- `POST /api/document-templates/import`
- `POST /api/document-templates/:template_id/export`
- `POST /api/document-templates/:template_id/export/docx`
- `POST /api/documents/generate`
- `GET /api/documents?source=generated_template&template_id={template_id}`

## Validation

`GET /api/document-templates/validation-dashboard` and `POST /api/document-templates/:template_id/merge-fields/validate` expose pre-publish and pre-generation checks. Validation must detect missing variables, invalid sections, unsupported fields, broken conditions, page overflow, invalid signatures, unsupported tables, incompatible source contracts, output validation failures, redaction issues, stale branding, blocked assignments, dependency blockers, and fix guidance. Operators must see stable codes such as `required_merge_field_missing`, `unknown_merge_field`, `restricted_merge_field`, `deprecated_merge_field`, `document_template_pdf_output_validation_failed`, `document_template_validation_dashboard`, and route-owned issue links.

## Permissions

`GET /api/document-templates/permissions` returns split actions for `view`, `create`, `edit`, `approve`, `publish`, `disable`, `archive`, `use`, `test_render`, `import`, `export`, `rollback`, `analytics`, `generate`, and `admin`. Backend and frontend gates must map to `document_templates.view`, `document_templates.create`, `document_templates.edit`, `document_templates.approve`, `document_templates.publish`, `document_templates.disable`, `document_templates.archive`, `document_templates.use`, `document_templates.test_render`, `document_templates.import`, `document_templates.export`, `document_templates.rollback`, `document_templates.analytics`, `document_templates.generate`, and `document_templates.admin`. Legacy `search.documents` remains accepted for compatible document-template actions.

## Scoped Defaults

`GET /api/document-templates/assignments`, `PUT /api/document-templates/assignments`, and `POST /api/document-templates/assignments/resolve` support customer and carrier scoped templates across `customer_id`, `carrier_id`, `load_type`, `mode`, `equipment`, `branch`, `service_type`, `commodity`, `lane`, `compliance_profile`, `effective_date`, and `document_type`. Assignment saves require a reason, normalize fields, validate target templates, avoid cross-company leakage, and record `document_template_assignment_updated` audit evidence.

## Selection Rules

Selection rules resolve invoice, BOL, rate confirmation, customer quote, carrier packet, compliance, billing, legal, and custom document types by specificity. Overrides must carry reason, user, timestamp, resolved assignment, matched specificity, template id, route, and audit lineage. Selection must prefer the most specific active match and return stable not-found behavior instead of fabricated defaults.

## Generated-Document Lineage

Generated documents must keep source template id, source template version, immutable draft snapshot, source data snapshot, generated document id, load id, document type, actor, generated timestamp, output validation, render warnings, external send policy, email body policy, regeneration policy, storage policy, correction flow, and audit correlation id. `POST /api/documents/generate` and `GET /api/documents?source=generated_template&template_id={template_id}` provide the linked document trail.

## Rollback Impact Review

`POST /api/document-templates/:template_id/impact-review` is the preflight for rollback, disable, archive, activate, and publish operations. It summarizes generated documents, active generation flows, customers, carriers, document packets, scheduled jobs, required permission, confirmation requirement, reason requirement, blockers, allowed state, and audit operation. Risky changes return `document_template_impact_reason_required` and `document_template_impact_confirmation_required` until the operator provides a reason and confirmation.

## Usage Analytics

`GET /api/document-templates/:template_id/analytics` summarizes generated document count, usage events, failed generations, render errors, output validation failures, stale template count, override frequency, approval cycle minutes, most-used templates, redacted analytics state, and empty state. Analytics require `document_templates.analytics` and must not expose cross-company or sensitive merge-field payloads.

## Import And Export

`POST /api/document-templates/import`, `POST /api/document-templates/:template_id/export`, and `POST /api/document-templates/:template_id/export/docx` enforce explicit `document_templates.import` and `document_templates.export` permissions. Import/export packages must validate package version, package name, template id, template type, template version, assignment rules, merge-field compatibility, source contracts, redaction, secret safety, disabled or archived status, and audit evidence before moving templates between environments.

Required static evidence:
- `DocumentTemplateImpactReviewRequest`
- `DocumentTemplateImpactReviewResponse`
- `document_template_impact_review`
- `document_template_impact_action_permission`
- `DocumentTemplateUsageAnalyticsResponse`
- `document_template_usage_analytics`
- `document_template_assignment_specificity_fields`
- `document_template_permission_catalog`
- `document_template_api_contract_matrix`
- `document_template_analytics_route`
- `document_template_impact_review_route`
- `docs/document-templates-batch09-governance-contract.md`
- `scripts/document-templates-batch09-check.ps1`
- `test:document-templates:batch09`
