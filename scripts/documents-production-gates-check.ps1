$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$routes = Get-Content (Join-Path $root 'apiroutes.md') -Raw
$packageJson = Get-Content (Join-Path $root 'package.json') -Raw
$styles = Get-Content (Join-Path $root 'frontend/styles.css') -Raw
$frontend = Get-Content (Join-Path $root 'frontend/src/pages/documents.rs') -Raw
$readiness = Get-Content (Join-Path $root 'docs/documents-production-readiness-review.md') -Raw

$gateFiles = @(
    'docs/documents-visual-contract.md',
    'docs/documents-accessibility-pass.md',
    'docs/documents-post-deploy-smoke.md',
    'docs/documents-final-production-acceptance-gate.md',
    'docs/documents-route-failure-matrix.md'
)

foreach ($relativePath in $gateFiles) {
    $path = Join-Path $root $relativePath
    if (-not (Test-Path $path)) {
        throw "Missing Documents production gate file: $relativePath"
    }
}

$visual = Get-Content (Join-Path $root 'docs/documents-visual-contract.md') -Raw
$accessibility = Get-Content (Join-Path $root 'docs/documents-accessibility-pass.md') -Raw
$smoke = Get-Content (Join-Path $root 'docs/documents-post-deploy-smoke.md') -Raw
$acceptance = Get-Content (Join-Path $root 'docs/documents-final-production-acceptance-gate.md') -Raw

$visualTerms = @(
    '.documents-page',
    '.documents-library-layout',
    '.documents-library-table',
    '.document-upload-panel',
    '.document-review-panel',
    '.document-preview-panel',
    '.document-preview-frame',
    '.document-download-panel',
    '.document-retention-panel',
    '.document-legal-hold-panel',
    'desktop',
    'tablet',
    'no raw API text',
    'no demo rows'
)

foreach ($term in $visualTerms) {
    if ($visual -notmatch [regex]::Escape($term)) {
        throw "Documents visual contract missing term: $term"
    }
}

foreach ($selector in @(
    '.documents-library-table',
    '.documents-page',
    '.document-upload-panel',
    '.document-preview-panel',
    '.document-preview-frame',
    '.document-retention-panel',
    '.document-legal-hold-panel'
)) {
    if ($styles -notmatch [regex]::Escape($selector)) {
        throw "Documents CSS contract missing selector: $selector"
    }
}

foreach ($term in @(
    'keyboard-only workflow',
    'focus order',
    'focus traps',
    'Accessible names',
    'semantic table labels',
    'screen-reader status messages',
    'WCAG 2.2 AA',
    'disabled states',
    'confirmation dialogs',
    'no inaccessible actions'
)) {
    if ($accessibility -notmatch [regex]::Escape($term)) {
        throw "Documents accessibility pass missing term: $term"
    }
}

foreach ($term in @(
    'environment',
    'image tag',
    'tested user',
    'route coverage',
    'unresolved blocker notes',
    'documents_post_deploy_smoke_passed',
    'documents_post_deploy_smoke_blocked',
    'no blank screen'
)) {
    if ($smoke -notmatch [regex]::Escape($term)) {
        throw "Documents post-deploy smoke missing term: $term"
    }
}

foreach ($term in @(
    'route documentation',
    'permission tests',
    'storage evidence',
    'scan-state evidence',
    'retention',
    'legal hold',
    'generated documents',
    'package readiness',
    'export verification',
    'visual contract evidence',
    'accessibility evidence',
    'no demo data',
    'no raw API labels',
    'rollback',
    'owner approval'
)) {
    if ($acceptance -notmatch [regex]::Escape($term)) {
        throw "Documents final acceptance gate missing term: $term"
    }
}

foreach ($reference in $gateFiles) {
    if ($routes -notmatch [regex]::Escape($reference)) {
        throw "apiroutes.md missing Documents production gate reference: $reference"
    }
}

foreach ($reference in @(
    'scripts/documents-route-failure-matrix-check.ps1',
    'scripts/documents-production-gates-check.ps1',
    'test:documents:failure-matrix',
    'test:documents:production-gates'
)) {
    if ($packageJson -notmatch [regex]::Escape($reference) -and $routes -notmatch [regex]::Escape($reference) -and $acceptance -notmatch [regex]::Escape($reference)) {
        throw "Documents production gate missing script reference: $reference"
    }
}

foreach ($term in @(
    'photo metadata/evidence',
    'split/merge/page operations',
    'external share and portal publication',
    'email ingestion',
    'webhook and subscription events',
    'retention/legal hold/purge/restore',
    'route failure matrix',
    'visual contract',
    'accessibility',
    'post-deploy smoke',
    'final production acceptance gate'
)) {
    if ($readiness -notmatch [regex]::Escape($term)) {
        throw "Documents production readiness review missing Batch 06 term: $term"
    }
}

foreach ($frontendTerm in @(
    'document_preview_route',
    'document_download_route',
    'document_retention_route',
    'document_legal_hold_route',
    'document_library_rows_are_compact_and_readable'
)) {
    if ($frontend -notmatch [regex]::Escape($frontendTerm)) {
        throw "Documents frontend contract missing term: $frontendTerm"
    }
}

Write-Output 'Documents production gate contracts passed.'
