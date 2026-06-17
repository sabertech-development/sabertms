$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$matrixPath = Join-Path $root 'docs/documents-route-failure-matrix.md'
$routesPath = Join-Path $root 'apiroutes.md'

if (-not (Test-Path $matrixPath)) {
    throw "Missing Documents route failure matrix: $matrixPath"
}

$matrix = Get-Content $matrixPath -Raw
$routes = Get-Content $routesPath -Raw

$requiredRoutes = @(
    'GET /api/documents',
    'POST /api/documents',
    'POST /api/documents/generate',
    'POST /api/documents/email/ingest',
    'POST /api/documents/export',
    'POST /api/documents/packages',
    'POST /api/documents/packages/:package_id/download',
    'POST /api/documents/subscription-events',
    'POST /api/documents/webhooks/deliveries',
    'GET /api/documents/webhooks/deliveries/:delivery_id',
    'POST /api/documents/imports/legacy',
    'GET /api/documents/imports/legacy/:batch_id',
    'GET /api/documents/intake',
    'GET /api/documents/tags',
    'GET /api/documents/classification-rules',
    'POST /api/documents/classification-rules',
    'GET /api/documents/compliance/validation-rules',
    'POST /api/documents/compliance/validation-rules',
    'POST /api/documents/merge',
    'GET /api/documents/:id',
    'GET /api/documents/:id/preview',
    'POST /api/documents/:id/download',
    'GET /api/documents/:id/photo-metadata',
    'PUT /api/documents/:id/photo-metadata',
    'GET /api/documents/:id/photo-evidence',
    'PUT /api/documents/:id/photo-evidence',
    'GET /api/documents/:id/quality',
    'PUT /api/documents/:id/quality',
    'GET /api/documents/:id/recognized-codes',
    'POST /api/documents/:id/recognized-codes',
    'POST /api/documents/:id/compliance/validate',
    'GET /api/documents/:id/portal-publications',
    'POST /api/documents/:id/portal-publications',
    'POST /api/documents/:id/portal-publications/:publication_id/unpublish',
    'POST /api/documents/:id/archive',
    'POST /api/documents/:id/delete',
    'POST /api/documents/:id/restore',
    'POST /api/documents/:id/purge',
    'POST /api/documents/:id/split',
    'POST /api/documents/:id/page-operations',
    'POST /api/documents/:id/share',
    'GET /api/documents/:id/tags',
    'PUT /api/documents/:id/tags',
    'POST /api/documents/:id/storage-lifecycle'
)

foreach ($route in $requiredRoutes) {
    if ($matrix -notmatch [regex]::Escape($route)) {
        throw "Documents route failure matrix missing route: $route"
    }
    if ($routes -notmatch [regex]::Escape($route)) {
        throw "apiroutes.md missing Documents route: $route"
    }
}

$requiredStates = @(
    'empty',
    'loading',
    'degraded',
    'unauthorized',
    'forbidden',
    'validation failures',
    'conflict',
    'stale-source',
    'unsafe file',
    'scan pending',
    'scan failed',
    'server failure',
    'unavailable',
    'retention',
    'legal hold',
    'no blank screen',
    'no raw API labels'
)

foreach ($state in $requiredStates) {
    if ($matrix -notmatch [regex]::Escape($state)) {
        throw "Documents route failure matrix missing state coverage: $state"
    }
}

foreach ($docReference in @(
    'docs/documents-route-failure-matrix.md',
    'documents_route_failure_rendered',
    'documents_route_failure_retry_offered',
    'documents_route_failure_action_disabled'
)) {
    if ($routes -notmatch [regex]::Escape($docReference)) {
        throw "apiroutes.md missing Documents route failure reference: $docReference"
    }
}

Write-Output 'Documents route failure matrix contract passed.'
