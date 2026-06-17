# Doc Templates Batch 11 advanced governance contract

Batch 11 completes the advanced Doc Templates governance surface for reusable clauses, conditional logic, signatures, preview comparison, dependency mapping, deprecation, migration, render performance, data quality, and per-template-type acceptance gates. The work is route-backed and adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy action.

Route coverage:
- `GET /api/document-templates/clauses`
- `POST /api/document-templates/clauses`
- `POST /api/document-templates/clauses/:clause_id/approval`
- `POST /api/document-templates/:template_id/clauses/insert`
- `POST /api/document-templates/:template_id/conditions/validate`
- `POST /api/document-templates/:template_id/signatures/validate`
- `POST /api/document-templates/:template_id/preview/compare`
- `GET /api/document-templates/:template_id/dependency-map`
- `POST /api/document-templates/:template_id/deprecation`
- `POST /api/document-templates/:template_id/migration`
- `POST /api/document-templates/:template_id/render-performance/validate`
- `GET /api/document-templates/data-quality`
- `POST /api/document-templates/data-quality/bulk-review`
- `GET /api/document-templates/type-gates`
- `POST /api/document-templates/type-gates/:template_type/validate`

## Clause Library

`GET /api/document-templates/clauses`, `POST /api/document-templates/clauses`, `POST /api/document-templates/clauses/:clause_id/approval`, and `POST /api/document-templates/:template_id/clauses/insert` govern reusable legal, operational, customer, carrier, billing, claims, compliance, and signature clauses with owner, approval state, version, scope, and audit history. The clause library blocks unapproved, expired, restricted, incompatible, duplicated, ownerless, bodyless, and unversioned clauses before insertion. Stable blockers include `document_template_clause_id_required`, `document_template_clause_version_required`, `document_template_clause_body_required`, `document_template_clause_owner_required`, `document_template_clause_expired`, `document_template_clause_version_reason_required`, `document_template_clause_route_mismatch`, `invalid_document_template_clause_approval_action`, `document_template_clause_approval_reason_required`, `document_template_clause_unapproved`, `document_template_clause_incompatible`, and `document_template_restricted_clause_reason_required`. Audit operations include `document_template_clause_library_reviewed`, `document_template_clause_created`, `document_template_clause_versioned`, `document_template_clause_approval_recorded`, and `document_template_clause_inserted`.

## Conditional Governance

`POST /api/document-templates/:template_id/conditions/validate` defines safe rules for sections, clauses, fields, tables, signatures, and disclaimers that show or hide based on source data. It requires safe sample data, selected source records, explicit fallback behavior, render output, no silent failures, and publish blocking when there are invalid conditions, missing data, missing selected records, invalid fallback, or silent-failure risk. Stable blockers include `invalid_document_template_condition`, `invalid_document_template_condition_syntax`, `document_template_condition_sample_data_required`, `document_template_condition_selected_record_required`, and `invalid_document_template_condition_fallback`.

## Signature Governance

`POST /api/document-templates/:template_id/signatures/validate` defines signer roles, required signatures, optional signatures, signature date rules, signer labels, signature order, missing-signature blockers, and audit evidence. It applies the same signature governance to BOL, rate confirmation, claim packet, compliance packet, customer packet, carrier packet, LTL packet, and custom customer document workflows. Stable blockers include `document_template_e_signature_template_required`, `document_template_signature_block_required`, `document_template_signature_required_role_missing`, `document_template_signature_label_missing`, and `invalid_document_template_signature_date_rule`.

## Preview Compare

`POST /api/document-templates/:template_id/preview/compare` compares old and new rendered output before publishing a new template version. It highlights changed clauses, variables, redactions, page count, signatures, terms, layout, and generated document risk, then blocks approval when the risk set is non-empty until evidence is reviewed. Audit evidence is `document_template_preview_compare_reviewed`.

## Dependency Map

`GET /api/document-templates/:template_id/dependency-map` shows packets, customers, carriers, lanes, document types, workflows, generated documents, scheduled jobs, and selection rules that depend on a template. Dependency evidence feeds rollback, disable, deprecation, migration, and release review, with permission redaction preserved for sensitive dependency records.

## Deprecation Workflow

`POST /api/document-templates/:template_id/deprecation` deprecates templates without breaking existing generated documents, active workflows, packet generation, or audit lineage. It tracks replacement template, effective date, reason, owner, affected workflows, generated-document preservation, migration state, and audit evidence. Stable blockers include `document_template_deprecation_template_required`, `document_template_deprecation_reason_required`, `document_template_deprecation_owner_required`, `document_template_deprecation_replacement_or_exception_required`, `document_template_deprecation_replacement_invalid`, and `document_template_deprecation_migration_failed`.

## Migration Tool

`POST /api/document-templates/:template_id/migration` moves selected document generation workflows, selection rules, customer scopes, carrier scopes, and packet rules from an old template version to a new version. It requires preview confirmation, affected-record lists, rollback plan, approval, audit history, partial-failure detection, permission checks, and generated document lineage preservation. Stable blockers include `document_template_migration_route_mismatch`, `document_template_migration_template_required`, `document_template_migration_target_invalid`, `document_template_migration_preview_required`, `document_template_migration_rollback_plan_required`, `document_template_migration_approval_required`, `document_template_migration_audit_history_required`, and `document_template_migration_partial_failure`.

## Render Performance Guard

`POST /api/document-templates/:template_id/render-performance/validate` prevents huge templates, broken loops, runaway conditions, excessive pages, unsupported assets, and slow renders from degrading production. It enforces render timeouts, payload limits, page limits, asset limits, safe failure states, degraded no blank screen output, complexity limits, repeating depth limits, output file size limits, and generation time limits. Stable blockers include `document_template_performance_limit_exceeded`, `document_template_complexity_limit_exceeded`, `document_template_repeating_depth_limit_exceeded`, `document_template_output_file_size_limit_exceeded`, and `document_template_generation_time_limit_exceeded`.

## Data Quality Dashboard

`GET /api/document-templates/data-quality` and `POST /api/document-templates/data-quality/bulk-review` surface missing approvals, invalid variables, stale legal terms, duplicate active templates, render failures, broken selection rules, deprecated template use, and missing lineage. The dashboard provides safe remediation actions, bulk review, false-positive suppression with reason, permissions, tenant isolation, and audit events. Stable blockers include `invalid_document_template_data_quality_bulk_action` and `document_template_data_quality_suppression_reason_required`.

## Type Gates

`GET /api/document-templates/type-gates` and `POST /api/document-templates/type-gates/:template_type/validate` define final acceptance gates for BOL, labels, rate confirmation, invoice packet, claim packet, compliance packet, customer packet, carrier packet, LTL packet, and custom customer documents. Each type gate requires render evidence, data-source contract evidence, validation evidence, approval evidence, lineage, redaction, export/download, accessibility, route documentation, permission check, non-stale evidence, and release blocker reporting. Stable blockers include `invalid_document_template_type_gate`, `document_template_type_gate_evidence_missing`, `document_template_type_gate_route_documentation_missing`, `document_template_type_gate_stale_evidence`, and `document_template_type_gate_permission_missing`.

Required static evidence:
- `DocumentTemplateClauseLibraryRecord`
- `document_template_clause_library_review`
- `document_template_insert_clause`
- `document_template_condition_governance`
- `document_template_signature_governance`
- `document_template_preview_compare`
- `document_template_dependency_map`
- `document_template_deprecation_workflow`
- `document_template_migration`
- `document_template_render_performance_guard`
- `document_template_data_quality_dashboard`
- `document_template_type_gate_validate`
- `document_template_clauses_route`
- `document_template_condition_governance_route`
- `document_template_signature_governance_route`
- `document_template_preview_compare_route`
- `document_template_dependency_map_route`
- `document_template_deprecation_route`
- `document_template_migration_route`
- `document_template_render_performance_route`
- `document_template_data_quality_route`
- `document_template_type_gates_route`
- `docs/document-templates-batch11-advanced-governance-contract.md`
- `scripts/document-templates-batch11-check.ps1`
- `test:document-templates:batch11`
