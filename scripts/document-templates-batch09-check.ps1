$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$docPath = Join-Path $root 'docs/document-templates-batch09-governance-contract.md'
$routesPath = Join-Path $root 'apiroutes.md'
$backendPath = Join-Path $root 'backend/src/api/document_templates.rs'
$frontendPath = Join-Path $root 'frontend/src/pages/document_templates.rs'
$packagePath = Join-Path $root 'package.json'

foreach ($path in @($docPath, $routesPath, $backendPath, $frontendPath, $packagePath)) {
    if (-not (Test-Path $path)) {
        throw "Missing Doc Templates Batch 09 input: $path"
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
    'GET /api/document-templates/validation-dashboard',
    'POST /api/document-templates/:template_id/merge-fields/validate',
    'GET /api/document-templates/permissions',
    'GET /api/document-templates/assignments',
    'PUT /api/document-templates/assignments',
    'POST /api/document-templates/assignments/resolve',
    'POST /api/document-templates/:template_id/impact-review',
    'GET /api/document-templates/:template_id/analytics',
    'GET /api/document-templates/:template_id/usage',
    'POST /api/document-templates/:template_id/usage',
    'POST /api/document-templates/import',
    'POST /api/document-templates/:template_id/export',
    'POST /api/document-templates/:template_id/export/docx',
    'POST /api/documents/generate',
    'GET /api/documents?source=generated_template&template_id={template_id}'
)) {
    Assert-Contains $doc $route 'Doc Templates Batch 09 contract'
    Assert-Contains $routes $route 'apiroutes.md'
}

foreach ($term in @(
    'missing variables',
    'invalid sections',
    'unsupported fields',
    'broken conditions',
    'page overflow',
    'invalid signatures',
    'unsupported tables',
    'incompatible source contracts',
    'fix guidance',
    'required_merge_field_missing',
    'unknown_merge_field',
    'restricted_merge_field',
    'deprecated_merge_field',
    'document_template_pdf_output_validation_failed',
    'document_templates.view',
    'document_templates.create',
    'document_templates.edit',
    'document_templates.approve',
    'document_templates.publish',
    'document_templates.disable',
    'document_templates.archive',
    'document_templates.use',
    'document_templates.test_render',
    'document_templates.import',
    'document_templates.export',
    'document_templates.rollback',
    'document_templates.analytics',
    'document_templates.generate',
    'document_templates.admin',
    'customer_id',
    'carrier_id',
    'load_type',
    'mode',
    'equipment',
    'branch',
    'service_type',
    'commodity',
    'lane',
    'compliance_profile',
    'effective_date',
    'document_type',
    'invoice',
    'BOL',
    'rate confirmation',
    'customer quote',
    'carrier packet',
    'compliance',
    'billing',
    'legal',
    'matched specificity',
    'generated document id',
    'source template id',
    'source template version',
    'immutable draft snapshot',
    'source data snapshot',
    'correction flow',
    'active generation flows',
    'document packets',
    'scheduled jobs',
    'document_template_impact_reason_required',
    'document_template_impact_confirmation_required',
    'failed generations',
    'render errors',
    'output validation failures',
    'stale template count',
    'override frequency',
    'approval cycle minutes',
    'most-used templates',
    'package version',
    'package name',
    'merge-field compatibility',
    'secret safety',
    'disabled or archived status'
)) {
    Assert-Contains $doc $term 'Doc Templates Batch 09 contract'
}

foreach ($term in @(
    'DocumentTemplateImpactReviewRequest',
    'DocumentTemplateImpactReviewResponse',
    'document_template_impact_review',
    'document_template_impact_action_permission',
    'DocumentTemplateUsageAnalyticsResponse',
    'document_template_usage_analytics',
    'document_template_assignment_specificity_fields',
    'service_type',
    'commodity',
    'lane',
    'compliance_profile',
    'effective_date',
    'document_templates.import',
    'document_templates.export',
    'document_templates.rollback',
    'document_templates.analytics',
    '/:template_id/impact-review',
    '/:template_id/analytics',
    'document_template_api_contract_matrix',
    'document_template_impact_review_requires_reason_confirmation_and_specific_permission',
    'document_template_usage_analytics_summarizes_redacted_operational_signals'
)) {
    Assert-Contains $backend $term 'Doc Templates backend'
}

foreach ($term in @(
    'document_template_analytics_route',
    'document_template_impact_review_route',
    'document_template_assignment_specificity_fields',
    'service_type',
    'commodity',
    'lane',
    'compliance_profile',
    'effective_date',
    'document_templates.import',
    'document_templates.export',
    'document_templates.rollback',
    'document_templates.analytics',
    'Impact Review',
    'Analytics'
)) {
    Assert-Contains $frontend $term 'Doc Templates frontend'
}

foreach ($term in @(
    'docs/document-templates-batch09-governance-contract.md',
    'scripts/document-templates-batch09-check.ps1',
    'test:document-templates:batch09',
    'Doc Templates Batch 09'
)) {
    Assert-Contains $routes $term 'apiroutes.md'
}

Assert-Contains $packageJson 'test:document-templates:batch09' 'package.json'

Write-Output 'Doc Templates Batch 09 governance contract passed.'
