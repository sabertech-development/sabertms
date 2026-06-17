$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$packetPath = Join-Path $root 'docs/documents-packet-url-data-quality.md'
$typeGatePath = Join-Path $root 'docs/documents-document-type-acceptance-gates.md'
$routesPath = Join-Path $root 'apiroutes.md'
$backendPath = Join-Path $root 'backend/src/api/documents.rs'
$frontendPath = Join-Path $root 'frontend/src/pages/documents.rs'
$packagePath = Join-Path $root 'package.json'
$readinessPath = Join-Path $root 'docs/documents-production-readiness-review.md'

foreach ($path in @($packetPath, $typeGatePath, $routesPath, $backendPath, $frontendPath, $packagePath, $readinessPath)) {
    if (-not (Test-Path $path)) {
        throw "Missing Documents document-type gate input: $path"
    }
}

$packet = Get-Content $packetPath -Raw
$typeGate = Get-Content $typeGatePath -Raw
$routes = Get-Content $routesPath -Raw
$backend = Get-Content $backendPath -Raw
$frontend = Get-Content $frontendPath -Raw
$packageJson = Get-Content $packagePath -Raw
$readiness = Get-Content $readinessPath -Raw

function Assert-Contains($content, $term, $label) {
    if ($content -notmatch [regex]::Escape($term)) {
        throw "$label missing required term: $term"
    }
}

foreach ($route in @(
    'GET /api/documents',
    'POST /api/documents',
    'POST /api/documents/generate',
    'POST /api/documents/export',
    'POST /api/documents/bulk',
    'POST /api/documents/packages',
    'POST /api/documents/packages/:package_id/download',
    'POST /api/documents/billing/packet-readiness',
    'POST /api/documents/claims/packet-readiness',
    'POST /api/documents/compliance/handoff',
    'POST /api/documents/compliance/validation-rules',
    'POST /api/documents/:id/compliance/validate',
    'GET /api/documents/:id',
    'GET /api/documents/:id/preview',
    'POST /api/documents/:id/download',
    'GET /api/documents/:id/quality',
    'PUT /api/documents/:id/quality',
    'GET /api/documents/:id/matching-confidence',
    'PUT /api/documents/:id/matching-confidence',
    'GET /api/documents/:id/recognized-codes',
    'POST /api/documents/:id/recognized-codes',
    'GET /api/documents/:id/visibility',
    'PUT /api/documents/:id/visibility',
    'GET /api/documents/:id/portal-publications',
    'POST /api/documents/:id/portal-publications',
    'POST /api/documents/:id/share',
    'GET /api/documents/:id/expiration',
    'POST /api/documents/:id/expiration',
    'GET /api/documents/:id/retention',
    'POST /api/documents/:id/retention',
    'GET /api/documents/:id/legal-hold',
    'PUT /api/documents/:id/legal-hold',
    'GET /api/documents/:id/timeline',
    'GET /api/documents/:id/audit',
    'POST /api/documents/observability/events'
)) {
    Assert-Contains $routes $route 'apiroutes.md'
}

foreach ($route in @(
    'GET /api/documents',
    'POST /api/documents/export',
    'POST /api/documents/bulk',
    'POST /api/documents/packages',
    'POST /api/documents/packages/:package_id/download',
    'POST /api/documents/billing/packet-readiness',
    'POST /api/documents/claims/packet-readiness',
    'POST /api/documents/compliance/handoff',
    'GET /api/documents/:id/quality',
    'GET /api/documents/:id/audit',
    'POST /api/documents/observability/events'
)) {
    Assert-Contains $packet $route 'Documents packet, signed URL, and data quality doc'
}

foreach ($route in @(
    'POST /api/documents',
    'POST /api/documents/generate',
    'POST /api/documents/export',
    'POST /api/documents/packages',
    'POST /api/documents/packages/:package_id/download',
    'POST /api/documents/billing/packet-readiness',
    'POST /api/documents/claims/packet-readiness',
    'POST /api/documents/compliance/handoff',
    'POST /api/documents/compliance/validation-rules',
    'POST /api/documents/:id/compliance/validate',
    'GET /api/documents/:id/preview',
    'POST /api/documents/:id/download',
    'GET /api/documents/:id/audit',
    'GET /api/documents/:id/timeline'
)) {
    Assert-Contains $typeGate $route 'Documents document-type acceptance gate doc'
}

foreach ($term in @(
    'Packet PDF Assembly Rules',
    'order',
    'cover page',
    'table of contents',
    'bookmarks',
    'page numbers',
    'watermarks',
    'redaction',
    'missing-document placeholders',
    'billing packet',
    'claims packet',
    'compliance packet',
    'customer packet',
    'carrier packet',
    'load packet',
    'LTL packet',
    'session_scoped_15m',
    'temporary',
    'action-scoped',
    'user-scoped',
    'tenant-scoped',
    'object-key scoped',
    'session-scoped',
    'url',
    'expires_at',
    'action',
    'tenant',
    'user',
    'object',
    'document_id',
    'recipient_scope',
    'download_limit',
    'revocation_state',
    'audit_state',
    'missing_source',
    'missing_type',
    'low_ocr_confidence',
    'unmatched_document',
    'duplicate_document',
    'expired_document',
    'failed_scan',
    'stale_generated_document',
    'missing_package_requirement',
    'broken_external_share',
    'unsafe_portal_publication',
    'missing_template_lineage',
    'missing_custody_evidence',
    'signed_url_policy_drift',
    'assign owner',
    'request correction',
    'request replacement',
    'retry scan',
    'mark duplicate',
    'keep separate',
    'create package requirement',
    'update visibility',
    'revoke share',
    'unpublish portal record',
    'update expiration',
    'apply retention or legal hold'
)) {
    Assert-Contains $packet $term 'Documents packet, signed URL, and data quality doc'
}

foreach ($term in @(
    'bol',
    'pod',
    'rate_confirmation',
    'invoice_packet',
    'claim_packet',
    'compliance_packet',
    'carrier_packet',
    'customer_packet',
    'ltl_packet',
    'route documentation',
    'generation or upload evidence',
    'preview evidence',
    'redaction evidence',
    'export or download evidence',
    'package inclusion evidence',
    'permission evidence',
    'retention or legal hold evidence',
    'smoke evidence',
    'stale evidence',
    'permission failure',
    'route documentation mismatch',
    'unresolved blocker state'
)) {
    Assert-Contains $typeGate $term 'Documents document-type acceptance gate doc'
}

foreach ($term in @(
    'document_preview_route',
    'document_download_route',
    'document_expiration_route',
    'document_retention_route',
    'document_legal_hold_route',
    'document_duplicate_validate_route'
)) {
    Assert-Contains $frontend $term 'Documents frontend route helpers'
}

foreach ($term in @(
    'document_package_download_response',
    'document_billing_packet_readiness_response',
    'document_claims_packet_readiness_response',
    'document_signed_url',
    'session_scoped_15m',
    'normalize_document_package_type'
)) {
    Assert-Contains $backend $term 'Documents backend packet and signed URL surface'
}

foreach ($term in @(
    'docs/documents-packet-url-data-quality.md',
    'docs/documents-document-type-acceptance-gates.md',
    'scripts/documents-type-gates-check.ps1',
    'test:documents:type-gates',
    'packet PDF assembly rules',
    'signed URL',
    'data quality dashboard',
    'document-type acceptance gates'
)) {
    Assert-Contains $routes $term 'apiroutes.md'
    Assert-Contains $readiness $term 'Documents production readiness review'
}

Assert-Contains $packageJson 'test:documents:type-gates' 'package.json'

Write-Output 'Documents document-type gate contracts passed.'
