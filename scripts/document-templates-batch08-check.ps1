$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$docPath = Join-Path $root 'docs/document-templates-batch08-core-contract.md'
$routesPath = Join-Path $root 'apiroutes.md'
$backendPath = Join-Path $root 'backend/src/api/document_templates.rs'
$frontendPath = Join-Path $root 'frontend/src/pages/document_templates.rs'
$packagePath = Join-Path $root 'package.json'

foreach ($path in @($docPath, $routesPath, $backendPath, $frontendPath, $packagePath)) {
    if (-not (Test-Path $path)) {
        throw "Missing Doc Templates Batch 08 input: $path"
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
    'GET /api/document-templates',
    'POST /api/document-templates',
    'GET /api/document-templates/:template_id',
    'GET /api/document-templates/categories',
    'GET /api/document-templates/merge-fields',
    'PUT /api/document-templates/merge-fields',
    'GET /api/document-templates/permissions',
    'GET /api/document-templates/settings',
    'PUT /api/document-templates/settings',
    'GET /api/document-templates/:template_id/editor',
    'PUT /api/document-templates/:template_id/editor',
    'POST /api/document-templates/:template_id/merge-fields/validate',
    'POST /api/document-templates/:template_id/preview',
    'POST /api/document-templates/:template_id/generate/pdf',
    'GET /api/document-templates/:template_id/versions',
    'POST /api/document-templates/:template_id/versions/compare',
    'POST /api/document-templates/:template_id/rollback',
    'POST /api/document-templates/:template_id/state',
    'POST /api/document-templates/:template_id/approval',
    'GET /api/document-templates/:template_id/usage',
    'POST /api/document-templates/:template_id/usage',
    'GET /api/document-templates/:template_id/dependencies',
    'GET /api/document-templates/:template_id/required-documents',
    'POST /api/documents/generate',
    'GET /api/documents?source=generated_template&template_id={template_id}'
)) {
    Assert-Contains $doc $route 'Doc Templates Batch 08 contract'
    Assert-Contains $routes $route 'apiroutes.md'
}

foreach ($term in @(
    'active',
    'draft',
    'needs_review',
    'approved',
    'rejected',
    'disabled',
    'archived',
    'document_templates.view',
    'document_template_company_scope_required',
    'document_template_seed_library_records',
    'no placeholder rows',
    'no demo rows',
    'ready',
    'not_found',
    'invalid_version',
    'document_template_permission_forbidden',
    'template_body',
    'signature_blocks',
    'legal_sections',
    'page_settings',
    'document_template_merge_field_catalog',
    'validate_document_template_merge_fields',
    'required_merge_field_missing',
    'unknown_merge_field',
    'restricted_merge_field',
    'deprecated_merge_field',
    'loads',
    'ltl_orders',
    'customers',
    'carriers',
    'shippers',
    'locations',
    'documents',
    'claims',
    'billing',
    'assets',
    'edi_tenders',
    'document_template_data_source_contracts',
    'document_template_create_version',
    'document_template_compare_versions',
    'document_template_rollback_version',
    'source_data_snapshot',
    'generated_document_id',
    'document_template_approval_record',
    'document_template_approval_change_request_record',
    'document_template_publish_transition',
    'document_template_approval_required',
    'sample_data',
    'sample_preview',
    'sample_notice',
    'missing_fields',
    'redacted',
    'page overflow',
    'conditional sections',
    'layout warnings',
    'render_document_template_preview_sample'
)) {
    Assert-Contains $doc $term 'Doc Templates Batch 08 contract'
}

foreach ($term in @(
    'get_document_template_detail',
    'delete_document_template',
    'DocumentTemplateDetailResponse',
    'DocumentTemplateDetailState',
    'document_template_detail_response',
    'document_template_detail_routes',
    'document_template_data_source_contracts',
    'document_template_seed_library_records',
    'document_template_api_contract_matrix',
    'GET',
    '/api/document-templates/:template_id'
)) {
    Assert-Contains $backend $term 'Doc Templates backend'
}

foreach ($term in @(
    'document_template_detail_route',
    'document_template_detail_browser_route',
    'document_template_selected_id_from_query',
    'read_document_template_selected_id_from_url',
    '/document-templates?selected_id=',
    '/api/document-templates/'
)) {
    Assert-Contains $frontend $term 'Doc Templates frontend'
}

foreach ($term in @(
    'docs/document-templates-batch08-core-contract.md',
    'scripts/document-templates-batch08-check.ps1',
    'test:document-templates:batch08',
    'Doc Templates Batch 08'
)) {
    Assert-Contains $routes $term 'apiroutes.md'
}

Assert-Contains $packageJson 'test:document-templates:batch08' 'package.json'

Write-Output 'Doc Templates Batch 08 core contract passed.'
