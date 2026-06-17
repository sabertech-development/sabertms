# Doc Templates Batch 08 core contract

Batch 08 makes the Doc Templates core production surface explicit for route-backed operation. It covers the v1 production surface, reload-safe detail route, structured editor, variable registry, data-source contracts, versioning, approval workflow, and test render. This contract uses the existing Doc Templates route family plus the added detail route and does not add a browser-only placeholder workflow.

Route coverage:
- `GET /api/document-templates`
- `POST /api/document-templates`
- `GET /api/document-templates/:template_id`
- `GET /api/document-templates/categories`
- `GET /api/document-templates/merge-fields`
- `PUT /api/document-templates/merge-fields`
- `GET /api/document-templates/permissions`
- `GET /api/document-templates/settings`
- `PUT /api/document-templates/settings`
- `GET /api/document-templates/:template_id/editor`
- `PUT /api/document-templates/:template_id/editor`
- `POST /api/document-templates/:template_id/merge-fields/validate`
- `POST /api/document-templates/:template_id/preview`
- `POST /api/document-templates/:template_id/generate/pdf`
- `GET /api/document-templates/:template_id/versions`
- `POST /api/document-templates/:template_id/versions/compare`
- `POST /api/document-templates/:template_id/rollback`
- `POST /api/document-templates/:template_id/state`
- `POST /api/document-templates/:template_id/approval`
- `GET /api/document-templates/:template_id/usage`
- `POST /api/document-templates/:template_id/usage`
- `GET /api/document-templates/:template_id/dependencies`
- `GET /api/document-templates/:template_id/required-documents`
- `POST /api/documents/generate`
- `GET /api/documents?source=generated_template&template_id={template_id}`

## V1 Production Surface

The `/document-templates` browser route and `GET /api/document-templates` API support route-backed views for `active`, `draft`, `needs_review`, `approved`, `rejected`, `disabled`, and `archived` templates. The list route is company-scoped, template-type scoped, permission-aware, empty-state safe, and must not fabricate placeholder rows or demo rows. Base seed templates are production defaults and are company-scoped before returning to the operator surface.

Required evidence:
- `document_templates.view`
- `document_template_company_scope_required`
- `document_template_sort_token`
- `document_template_filter_library`
- `document_template_seed_library_records`
- `active`
- `draft`
- `needs_review`
- `approved`
- `rejected`
- `disabled`
- `archived`
- no placeholder rows
- no demo rows

## Reload-Safe Detail Route

`GET /api/document-templates/:template_id` is the reload-safe detail route. It returns template summary, preview hydration, editor draft, fields, variable registry, version history, approval state, usage, scope, linked generated documents, dependencies, required-document workflows, route map, and redacted audit evidence. Missing templates, restricted templates, disabled templates, archived templates, invalid versions, and permission denial must return stable plain-English states without exposing cross-company data.

Detail states:
- `ready`
- `draft`
- `needs_review`
- `approved`
- `rejected`
- `disabled`
- `archived`
- `not_found`
- `invalid_version`
- `document_template_permission_forbidden`

## Structured Editor

The editor route pair `GET /api/document-templates/:template_id/editor` and `PUT /api/document-templates/:template_id/editor` covers document sections, fields, variables, tables, terms, signatures, page layout, headers, footers, legal sections, customer terms, carrier terms, and conditional blocks. Saving validates unsupported markup, unsafe variables, broken conditions, invalid signatures, page settings, and layout-breaking edits before versioning the draft.

Required editor sections:
- `template_body`
- `header`
- `footer`
- `logo`
- `signature_blocks`
- `legal_sections`
- `page_settings`
- `terms`

## Variable Registry

`GET /api/document-templates/merge-fields`, `PUT /api/document-templates/merge-fields`, and `POST /api/document-templates/:template_id/merge-fields/validate` define the variable registry. Variables must include source module, data type, required or optional state, formatting rules, fallback behavior, redaction state, sensitivity, external visibility, deprecation state, display labels, and route-owned audit evidence. Unknown, restricted, deprecated, unsafe, duplicate, or cross-company variables are blocked before publish or generation.

Required variable evidence:
- `document_template_merge_field_catalog`
- `validate_document_template_merge_fields`
- `required_merge_field_missing`
- `unknown_merge_field`
- `restricted_merge_field`
- `deprecated_merge_field`
- `invalid_document_template_merge_field_data_type`
- `invalid_document_template_merge_field_sensitivity`
- `document_template_merge_field_external_visibility_forbidden`

## Data-Source Contracts

Data-source contracts cover Loads, LTL Orders, Customers, Carriers, Shippers, Locations, Documents, Claims, Billing, Assets, and EDI/Tenders before preview, publish, and document generation. Missing data, type mismatches, redaction requirements, tenant isolation, incompatible source records, and generated document compatibility must block unsafe output.

Required source contracts:
- `loads`
- `ltl_orders`
- `customers`
- `carriers`
- `shippers`
- `locations`
- `documents`
- `claims`
- `billing`
- `assets`
- `edi_tenders`
- `document_template_preview_load_data`
- `document_template_sample_preview_data`
- `document_template_data_source_contracts`

## Versioning

Versioning supports draft, approved version, active version, superseded version, disabled version, archived version, rollback, version notes, source diff, and generated document lineage. Active templates cannot change silently; editor saves create a new version and rollback creates a new draft with audit evidence.

Required version evidence:
- `document_template_create_version`
- `document_template_next_version`
- `document_template_compare_versions`
- `document_template_rollback_version`
- `document_template_version_history_after_save`
- `template_version`
- `source_data_snapshot`
- `generated_document_id`

## Approval Workflow

Approval supports reviewer assignment, approval, rejection, requested changes, publish gate, change reason, effective date, approval SLA, and audit history. Unapproved templates are blocked from production generation unless the request is a permitted sample-data or sandbox test render.

Required approval evidence:
- `document_template_approval_record`
- `document_template_approval_change_request_record`
- `document_template_publish_transition`
- `document_template_approval_required`
- `document_template_publish_approval`
- `document_template_approval_sla`
- `document_template_audit_event`

## Test Render

Test render uses `POST /api/document-templates/:template_id/preview` with safe sample data or selected permitted source records and never creates production documents. It shows missing variables, redacted values, page overflow, conditional sections, layout warnings, recipient mode, sample notice, and no production side effects before publish.

Required test-render evidence:
- `sample_data`
- `sample_preview`
- `sample_notice`
- `missing_fields`
- `redacted`
- `page overflow`
- `conditional sections`
- `layout warnings`
- `document_template_preview_sample`
- `render_document_template_preview_sample`

Release is blocked when Doc Templates route docs, permissions, company scope, editor validation, variable validation, source contracts, versioning, approval, test render, generated-document lineage, audit evidence, or no-demo-row evidence is missing.

This adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
