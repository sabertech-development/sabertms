$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$docPath = Join-Path $root 'docs/document-templates-batch11-advanced-governance-contract.md'
$routesPath = Join-Path $root 'apiroutes.md'
$backendPath = Join-Path $root 'backend/src/api/document_templates.rs'
$frontendPath = Join-Path $root 'frontend/src/pages/document_templates.rs'
$packagePath = Join-Path $root 'package.json'

foreach ($path in @($docPath, $routesPath, $backendPath, $frontendPath, $packagePath)) {
    if (-not (Test-Path $path)) {
        throw "Missing Doc Templates Batch 11 input: $path"
    }
}

$doc = Get-Content $docPath -Raw
$routes = Get-Content $routesPath -Raw
$backend = Get-Content $backendPath -Raw
$frontend = Get-Content $frontendPath -Raw
$packageJson = Get-Content $packagePath -Raw

function Assert-Contains($content, $term, $label) {
    if ($content -notmatch [regex]::Escape($term)) {
        throw "$label missing required term: $term"
    }
}

foreach ($route in @(
    'GET /api/document-templates/clauses',
    'POST /api/document-templates/clauses',
    'POST /api/document-templates/clauses/:clause_id/approval',
    'POST /api/document-templates/:template_id/clauses/insert',
    'POST /api/document-templates/:template_id/conditions/validate',
    'POST /api/document-templates/:template_id/signatures/validate',
    'POST /api/document-templates/:template_id/preview/compare',
    'GET /api/document-templates/:template_id/dependency-map',
    'POST /api/document-templates/:template_id/deprecation',
    'POST /api/document-templates/:template_id/migration',
    'POST /api/document-templates/:template_id/render-performance/validate',
    'GET /api/document-templates/data-quality',
    'POST /api/document-templates/data-quality/bulk-review',
    'GET /api/document-templates/type-gates',
    'POST /api/document-templates/type-gates/:template_type/validate'
)) {
    Assert-Contains $doc $route 'Doc Templates Batch 11 contract'
    Assert-Contains $routes $route 'apiroutes.md'
}

foreach ($term in @(
    'reusable legal',
    'operational',
    'customer',
    'carrier',
    'billing',
    'claims',
    'compliance',
    'signature clauses',
    'owner',
    'approval state',
    'version',
    'scope',
    'audit history',
    'unapproved',
    'expired',
    'restricted',
    'incompatible',
    'document_template_clause_created',
    'document_template_clause_versioned',
    'document_template_clause_approval_recorded',
    'document_template_clause_inserted',
    'safe rules',
    'sample data',
    'selected source records',
    'fallback behavior',
    'render output',
    'no silent failures',
    'signer roles',
    'required signatures',
    'optional signatures',
    'signature date rules',
    'signer labels',
    'signature order',
    'missing-signature blockers',
    'changed clauses',
    'variables',
    'redactions',
    'page count',
    'signatures',
    'terms',
    'layout',
    'generated document risk',
    'packets',
    'customers',
    'carriers',
    'lanes',
    'document types',
    'workflows',
    'generated documents',
    'scheduled jobs',
    'selection rules',
    'rollback',
    'disable',
    'deprecation',
    'migration',
    'replacement template',
    'effective date',
    'affected workflows',
    'audit lineage',
    'preview confirmation',
    'rollback plan',
    'partial-failure detection',
    'generated document lineage preservation',
    'huge templates',
    'broken loops',
    'runaway conditions',
    'excessive pages',
    'unsupported assets',
    'slow renders',
    'render timeouts',
    'payload limits',
    'page limits',
    'asset limits',
    'safe failure states',
    'degraded no blank screen',
    'missing approvals',
    'invalid variables',
    'stale legal terms',
    'duplicate active templates',
    'render failures',
    'broken selection rules',
    'deprecated template use',
    'missing lineage',
    'safe remediation actions',
    'false-positive suppression',
    'tenant isolation',
    'BOL',
    'labels',
    'rate confirmation',
    'invoice packet',
    'claim packet',
    'compliance packet',
    'customer packet',
    'carrier packet',
    'LTL packet',
    'custom customer documents',
    'render evidence',
    'data-source contract evidence',
    'validation evidence',
    'approval evidence',
    'lineage',
    'redaction',
    'export/download',
    'accessibility',
    'route documentation',
    'permission check',
    'release blocker reporting',
    'document_template_type_gate_evidence_missing'
)) {
    Assert-Contains $doc $term 'Doc Templates Batch 11 contract'
}

foreach ($term in @(
    'DocumentTemplateClauseLibraryRecord',
    'DocumentTemplateConditionGovernanceRequest',
    'DocumentTemplateSignatureGovernanceRequest',
    'DocumentTemplatePreviewCompareRequest',
    'DocumentTemplateDependencyMapResponse',
    'DocumentTemplateDeprecationWorkflowRequest',
    'DocumentTemplateMigrationRequest',
    'DocumentTemplateRenderPerformanceGuardRequest',
    'DocumentTemplateDataQualityDashboardResponse',
    'DocumentTemplateTypeGateValidationRequest',
    'document_template_clause_library_review',
    'document_template_save_clause',
    'document_template_approve_clause',
    'document_template_insert_clause',
    'document_template_condition_governance',
    'document_template_signature_governance',
    'document_template_preview_compare',
    'document_template_dependency_map',
    'document_template_deprecation_workflow',
    'document_template_migration',
    'document_template_render_performance_guard',
    'document_template_data_quality_dashboard',
    'document_template_data_quality_bulk_review',
    'document_template_type_gate_records',
    'document_template_type_gate_validate',
    'list_document_template_clauses_route',
    'save_document_template_clause_route',
    'approve_document_template_clause_route',
    'insert_document_template_clause_route',
    'validate_document_template_condition_governance_route',
    'validate_document_template_signature_governance_route',
    'compare_document_template_preview_route',
    'get_document_template_dependency_map_route',
    'deprecate_document_template_route',
    'migrate_document_template_route',
    'validate_document_template_render_performance_route',
    'get_document_template_data_quality',
    'review_document_template_data_quality_bulk',
    'list_document_template_type_gates',
    'validate_document_template_type_gate_route',
    'document_template_batch11_clause_library_versions_approves_and_blocks_insertion_risks',
    'document_template_batch11_conditions_and_signatures_block_unsafe_publish_paths',
    'document_template_batch11_compare_dependency_deprecation_and_migration_are_gated',
    'document_template_batch11_performance_quality_and_type_gates_block_missing_evidence'
)) {
    Assert-Contains $backend $term 'Doc Templates backend'
}

foreach ($term in @(
    'document_template_clauses_route',
    'document_template_clause_insert_route',
    'document_template_condition_governance_route',
    'document_template_signature_governance_route',
    'document_template_preview_compare_route',
    'document_template_dependency_map_route',
    'document_template_deprecation_route',
    'document_template_migration_route',
    'document_template_render_performance_route',
    'document_template_data_quality_route',
    'document_template_data_quality_bulk_review_route',
    'document_template_type_gates_route',
    'document_template_type_gate_validate_route',
    'Clause Library',
    'Preview Compare',
    'Deprecation',
    'Migration',
    'Performance Guard',
    'Data Quality',
    'Type Gates',
    'Clause library',
    'Clause insertion',
    'Conditional governance',
    'Signature governance',
    'Preview compare',
    'Dependency map',
    'Deprecation workflow',
    'Migration tool',
    'Performance guard',
    'Data quality',
    'Type gates'
)) {
    Assert-Contains $frontend $term 'Doc Templates frontend'
}

foreach ($term in @(
    'docs/document-templates-batch11-advanced-governance-contract.md',
    'scripts/document-templates-batch11-check.ps1',
    'test:document-templates:batch11',
    'Doc Templates Batch 11'
)) {
    Assert-Contains $routes $term 'apiroutes.md'
}

Assert-Contains $packageJson 'test:document-templates:batch11' 'package.json'

Write-Output 'Doc Templates Batch 11 advanced governance contract passed.'
