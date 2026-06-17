$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$governancePath = Join-Path $root 'docs/documents-extended-governance.md'
$routesPath = Join-Path $root 'apiroutes.md'
$backendPath = Join-Path $root 'backend/src/api/documents.rs'
$packagePath = Join-Path $root 'package.json'
$readinessPath = Join-Path $root 'docs/documents-production-readiness-review.md'

foreach ($path in @($governancePath, $routesPath, $backendPath, $packagePath, $readinessPath)) {
    if (-not (Test-Path $path)) {
        throw "Missing Documents extended-governance input: $path"
    }
}

$governance = Get-Content $governancePath -Raw
$routes = Get-Content $routesPath -Raw
$backend = Get-Content $backendPath -Raw
$packageJson = Get-Content $packagePath -Raw
$readiness = Get-Content $readinessPath -Raw

function Assert-Contains($content, $term, $label) {
    if ($content -notmatch [regex]::Escape($term)) {
        throw "$label missing required term: $term"
    }
}

foreach ($route in @(
    'POST /api/documents/generate',
    'GET /api/documents/:id',
    'GET /api/documents/:id/audit',
    'GET /api/documents/:id/timeline',
    'GET /api/documents/:id/graph',
    'GET /api/documents/:id/compare',
    'GET /api/documents/:id/visibility',
    'PUT /api/documents/:id/visibility',
    'GET /api/documents/:id/preview',
    'POST /api/documents/:id/download',
    'POST /api/documents/:id/share',
    'GET /api/documents/:id/portal-publications',
    'POST /api/documents/:id/portal-publications',
    'POST /api/documents/:id/portal-publications/:publication_id/unpublish',
    'GET /api/documents/:id/corrections',
    'POST /api/documents/:id/corrections',
    'POST /api/documents/:id/review',
    'GET /api/documents/:id/matching-confidence',
    'PUT /api/documents/:id/matching-confidence',
    'GET /api/documents/:id/matching-conflicts',
    'POST /api/documents/:id/matching-conflicts/resolve',
    'POST /api/documents/:id/classify',
    'GET /api/documents/:id/versions',
    'POST /api/documents/:id/versions',
    'GET /api/documents/:id/versions/:version_id',
    'POST /api/documents/duplicates/validate',
    'POST /api/documents/:id/duplicates/mark',
    'POST /api/documents/merge',
    'POST /api/documents/:id/links',
    'DELETE /api/documents/:id/links/:link_id',
    'GET /api/documents/:id/expiration',
    'POST /api/documents/:id/expiration',
    'GET /api/documents/:id/retention',
    'POST /api/documents/:id/retention',
    'GET /api/documents/:id/legal-hold',
    'PUT /api/documents/:id/legal-hold',
    'POST /api/documents/:id/storage-lifecycle',
    'GET /api/documents?status=scan_failed',
    'GET /api/documents?status=scan_pending',
    'GET /api/documents?status=expired',
    'GET /api/documents?status=legal_hold',
    'POST /api/documents/bulk',
    'POST /api/documents/requests',
    'POST /api/documents/requests/:request_id/reminders',
    'POST /api/documents/requests/:request_id/documents'
)) {
    Assert-Contains $governance $route 'Documents extended-governance doc'
    Assert-Contains $routes $route 'apiroutes.md'
}

foreach ($term in @(
    'template_id',
    'template_version',
    'template_approval_state',
    'source_data_snapshot',
    'source_snapshot_redacted',
    'generated_by',
    'generated_at',
    'document_generated',
    'download_route',
    'export_route',
    'needs_review',
    'needs_regeneration',
    'stale',
    'superseded',
    'load',
    'ltl_order',
    'carrier',
    'customer',
    'shipper',
    'location',
    'claim',
    'invoice',
    'task',
    'tracking_event',
    'edi_tender',
    'manager_review_required',
    'downstream_update_pending',
    'actor',
    'action',
    'source',
    'destination',
    'timestamp',
    'route',
    'operation',
    'correlation_id',
    'hidden fields',
    'redacted pages',
    'omitted notes',
    'restricted documents',
    'watermarking',
    'recipient scope',
    'scan_pending',
    'scan_failed',
    'infected',
    'quarantined',
    'security_review',
    'safe_release',
    'scan_retry',
    'merge',
    'link',
    'supersede',
    'reject',
    'keep_separate',
    'mark_duplicate',
    'renewal_owner',
    'reminder_schedule',
    'replacement_upload',
    'grace_period',
    'expired_state',
    'compliance_impact',
    'task_id',
    'notification_state'
)) {
    Assert-Contains $governance $term 'Documents extended-governance doc'
}

foreach ($term in @(
    'document_generation_audit_event',
    'document_custody_evidence',
    'document_signed_url',
    'document_correction_audit_event',
    'document_visibility_audit_event',
    'document_duplicate_audit_event',
    'document_expiration_audit_event',
    'document_quality_audit_event'
)) {
    Assert-Contains $backend $term 'Documents backend governance surface'
}

foreach ($term in @(
    'docs/documents-extended-governance.md',
    'scripts/documents-extended-governance-check.ps1',
    'test:documents:extended-governance',
    'template governance',
    'stale-source detection',
    'correction approval',
    'chain of custody',
    'visibility preview',
    'malware quarantine',
    'duplicate resolution',
    'expiration renewal'
)) {
    Assert-Contains $routes $term 'apiroutes.md'
    Assert-Contains $readiness $term 'Documents production readiness review'
}

Assert-Contains $packageJson 'test:documents:extended-governance' 'package.json'

Write-Output 'Documents extended governance contract passed.'
