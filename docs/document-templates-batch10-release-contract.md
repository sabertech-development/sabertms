# Doc Templates Batch 10 release contract

Batch 10 completes the Doc Templates release-readiness surface for duplicate detection, legal and brand compliance, localization and timezone formatting, route failure handling, visual cleanup, accessibility, post-deploy smoke, and final production acceptance. The contract is route-backed and adds no IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy action.

Route coverage:
- `POST /api/document-templates/duplicate-candidates`
- `POST /api/document-templates/:template_id/legal-brand/validate`
- `POST /api/document-templates/:template_id/localization/preview`
- `GET /api/document-templates/failure-matrix`
- `GET /api/document-templates/visual-contract`
- `GET /api/document-templates/accessibility`
- `GET /api/document-templates/post-deploy-smoke`
- `POST /api/document-templates/production-gate`
- `GET /api/document-templates`
- `GET /api/document-templates/:template_id`
- `POST /api/document-templates`
- `PUT /api/document-templates/:template_id/editor`
- `POST /api/document-templates/:template_id/merge-fields/validate`
- `POST /api/document-templates/:template_id/preview`
- `POST /api/document-templates/:template_id/approval`
- `POST /api/document-templates/:template_id/state`
- `POST /api/document-templates/:template_id/rollback`
- `POST /api/document-templates/import`
- `POST /api/document-templates/:template_id/export`
- `GET /api/document-templates/:template_id/analytics`
- `POST /api/document-templates/assignments/resolve`

## Duplicate Detection

`POST /api/document-templates/duplicate-candidates` detects duplicate names, same document type and scope, conflicting active templates, duplicate variables, and conflicting selection rules. It returns issue records with route, blocking state, record ids, and plain-English messages. Permitted decisions are `merge`, `rename`, `disable`, and `keep_separate`; each decision requires a reason and records `document_template_duplicate_reviewed`. Stable blockers include `document_template_duplicate_decision_reason_required`, `invalid_document_template_duplicate_decision`, `duplicate_name`, `same_document_type_scope_conflict`, `duplicate_variable`, and `conflicting_selection_rule`.

## Legal And Brand Compliance

`POST /api/document-templates/:template_id/legal-brand/validate` enforces approved logos, current brand identity, legal terms, required footer blocks, disclaimers, signature clauses, customer-specific legal language, and brand-safe formatting. Publish remains blocked until `document_template_approved_logo_required`, `document_template_brand_identity_current_required`, `document_template_legal_terms_required`, `document_template_required_footer_block_missing`, `document_template_approved_disclaimer_required`, `document_template_signature_clause_required`, `document_template_customer_legal_language_required`, and `document_template_brand_safe_formatting_required` are resolved.

## Localization And Timezone Formatting

`POST /api/document-templates/:template_id/localization/preview` formats date, time, currency, unit, address, timezone, phone, and locale output by company, customer, shipment, and document type. It prevents ambiguous appointment windows, wrong timezone display, wrong currency, and incorrect unit conversion with `document_template_appointment_timezone_required`, `invalid_document_template_timezone`, `invalid_document_template_currency`, `invalid_document_template_unit_system`, and `document_template_locale_fallback_applied`.

## Route Failure Matrix

`GET /api/document-templates/failure-matrix` covers list, detail, create, edit, validate, preview, test render, approve, publish, disable, archive, rollback, import, export, usage analytics, and selection routes. The matrix requires empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, render failure, server failure, unavailable, stale-source, retry behavior, disabled unsafe actions, permission denial, and no blank screen behavior.

## Visual Contract

`GET /api/document-templates/visual-contract` documents the production Saber visual contract for the template list, editor, preview panel, validation panel, version history, approval workflow, usage panel, and action bars. It blocks raw API labels, raw variable noise, weak outlines, giant empty boxes, clipped columns, overlapping labels, inconsistent buttons, HTML-looking links, and blank screens across desktop, tablet, keyboard focus, hover, disabled, loading, selected, and error states.

## Accessibility

`GET /api/document-templates/accessibility` covers keyboard editor, preview, validation messages, approval modals, version history, import/export, rollback review, and action buttons. Required checks include accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic labels, screen-reader-friendly validation messages, keyboard-only workflow, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions.

## Post-Deploy Smoke

`GET /api/document-templates/post-deploy-smoke` defines deployed-app smoke coverage for loading Doc Templates, filtering views, opening detail, creating draft, preview render, validation, approval, disable, export, degraded state, and no blank screen. Required smoke evidence includes route coverage, environment, image tag, tested user, unresolved blocker notes, smoke script pass, smoke script failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting.

## Final Production Acceptance Gate

`POST /api/document-templates/production-gate` requires route documentation, permission tests, render tests, validation evidence, approval evidence, generated-document lineage, legal/brand checks, rollback evidence, smoke coverage, visual checks, accessibility, no demo data, no raw API labels, and owner approval. It blocks production signoff with `document_template_production_gate_evidence_missing` when evidence is missing, stale, or inconsistent with implemented routes.

Required static evidence:
- `DocumentTemplateDuplicateReviewRequest`
- `document_template_duplicate_review`
- `document_template_legal_brand_compliance`
- `document_template_localization_preview`
- `document_template_route_failure_matrix`
- `document_template_visual_contract`
- `document_template_accessibility_contract`
- `document_template_post_deploy_smoke_contract`
- `document_template_production_gate`
- `document_template_duplicate_candidates_route`
- `document_template_legal_brand_route`
- `document_template_localization_route`
- `document_template_failure_matrix_route`
- `document_template_visual_contract_route`
- `document_template_accessibility_route`
- `document_template_post_deploy_smoke_route`
- `document_template_production_gate_route`
- `docs/document-templates-batch10-release-contract.md`
- `scripts/document-templates-batch10-check.ps1`
- `test:document-templates:batch10`
