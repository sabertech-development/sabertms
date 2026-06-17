$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$docPath = Join-Path $root 'docs/document-templates-batch10-release-contract.md'
$routesPath = Join-Path $root 'apiroutes.md'
$backendPath = Join-Path $root 'backend/src/api/document_templates.rs'
$frontendPath = Join-Path $root 'frontend/src/pages/document_templates.rs'
$packagePath = Join-Path $root 'package.json'

foreach ($path in @($docPath, $routesPath, $backendPath, $frontendPath, $packagePath)) {
    if (-not (Test-Path $path)) {
        throw "Missing Doc Templates Batch 10 input: $path"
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
    'POST /api/document-templates/duplicate-candidates',
    'POST /api/document-templates/:template_id/legal-brand/validate',
    'POST /api/document-templates/:template_id/localization/preview',
    'GET /api/document-templates/failure-matrix',
    'GET /api/document-templates/visual-contract',
    'GET /api/document-templates/accessibility',
    'GET /api/document-templates/post-deploy-smoke',
    'POST /api/document-templates/production-gate',
    'GET /api/document-templates',
    'GET /api/document-templates/:template_id',
    'POST /api/document-templates',
    'PUT /api/document-templates/:template_id/editor',
    'POST /api/document-templates/:template_id/merge-fields/validate',
    'POST /api/document-templates/:template_id/preview',
    'POST /api/document-templates/:template_id/approval',
    'POST /api/document-templates/:template_id/state',
    'POST /api/document-templates/:template_id/rollback',
    'POST /api/document-templates/import',
    'POST /api/document-templates/:template_id/export',
    'GET /api/document-templates/:template_id/analytics',
    'POST /api/document-templates/assignments/resolve'
)) {
    Assert-Contains $doc $route 'Doc Templates Batch 10 contract'
    Assert-Contains $routes $route 'apiroutes.md'
}

foreach ($term in @(
    'duplicate names',
    'same document type and scope',
    'conflicting active templates',
    'duplicate variables',
    'conflicting selection rules',
    'merge',
    'rename',
    'disable',
    'keep_separate',
    'document_template_duplicate_reviewed',
    'document_template_duplicate_decision_reason_required',
    'approved logos',
    'legal terms',
    'required footer blocks',
    'disclaimers',
    'signature clauses',
    'customer-specific legal language',
    'brand-safe formatting',
    'document_template_approved_logo_required',
    'document_template_legal_terms_required',
    'document_template_required_footer_block_missing',
    'date',
    'time',
    'currency',
    'unit',
    'address',
    'timezone',
    'phone',
    'locale',
    'ambiguous appointment windows',
    'wrong timezone display',
    'wrong currency',
    'incorrect unit conversion',
    'empty',
    'loading',
    'degraded',
    'unauthorized',
    'forbidden',
    'validation failure',
    'conflict',
    'render failure',
    'server failure',
    'unavailable',
    'stale-source',
    'retry behavior',
    'disabled unsafe actions',
    'permission denial',
    'no blank screen',
    'template list',
    'editor',
    'preview panel',
    'validation panel',
    'version history',
    'approval workflow',
    'usage panel',
    'action bars',
    'raw API labels',
    'raw variable noise',
    'weak outlines',
    'giant empty boxes',
    'clipped columns',
    'overlapping labels',
    'inconsistent buttons',
    'HTML-looking links',
    'keyboard editor',
    'validation messages',
    'approval modals',
    'import/export',
    'rollback review',
    'accessible names',
    'focus order',
    'focus indicators',
    'contrast compliance',
    'reduced-motion behavior',
    'semantic labels',
    'screen-reader-friendly validation messages',
    'confirmation dialogs',
    'loading Doc Templates',
    'filtering views',
    'opening detail',
    'creating draft',
    'preview render',
    'smoke script pass',
    'stale evidence',
    'route coverage mismatch',
    'route documentation',
    'permission tests',
    'render tests',
    'generated-document lineage',
    'legal/brand checks',
    'rollback evidence',
    'smoke coverage',
    'visual checks',
    'accessibility',
    'no demo data',
    'no raw API labels',
    'owner approval',
    'document_template_production_gate_evidence_missing'
)) {
    Assert-Contains $doc $term 'Doc Templates Batch 10 contract'
}

foreach ($term in @(
    'DocumentTemplateDuplicateReviewRequest',
    'document_template_duplicate_review',
    'document_template_legal_brand_compliance',
    'document_template_localization_preview',
    'document_template_route_failure_matrix',
    'document_template_visual_contract',
    'document_template_accessibility_contract',
    'document_template_post_deploy_smoke_contract',
    'document_template_production_gate',
    'review_document_template_duplicates',
    'validate_document_template_legal_brand_route',
    'preview_document_template_localization_route',
    'get_document_template_failure_matrix',
    'get_document_template_visual_contract',
    'get_document_template_accessibility_contract',
    'get_document_template_post_deploy_smoke_contract',
    'review_document_template_production_gate',
    'document_template_duplicate_review_detects_conflicts_and_requires_decision_reason',
    'document_template_legal_brand_compliance_blocks_publish_when_required_evidence_is_missing',
    'document_template_localization_preview_formats_and_blocks_ambiguous_values',
    'document_template_release_contracts_cover_failure_visual_accessibility_smoke_and_gate'
)) {
    Assert-Contains $backend $term 'Doc Templates backend'
}

foreach ($term in @(
    'document_template_duplicate_candidates_route',
    'document_template_legal_brand_route',
    'document_template_localization_route',
    'document_template_failure_matrix_route',
    'document_template_visual_contract_route',
    'document_template_accessibility_route',
    'document_template_post_deploy_smoke_route',
    'document_template_production_gate_route',
    'Duplicate Review',
    'Legal Brand',
    'Production Gate',
    'Failure matrix',
    'Visual contract',
    'Accessibility',
    'Post-deploy smoke'
)) {
    Assert-Contains $frontend $term 'Doc Templates frontend'
}

foreach ($term in @(
    'docs/document-templates-batch10-release-contract.md',
    'scripts/document-templates-batch10-check.ps1',
    'test:document-templates:batch10',
    'Doc Templates Batch 10'
)) {
    Assert-Contains $routes $term 'apiroutes.md'
}

Assert-Contains $packageJson 'test:document-templates:batch10' 'package.json'

Write-Output 'Doc Templates Batch 10 release contract passed.'
