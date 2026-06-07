$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/carriers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRoutes = @(
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    'GET /api/carriers',
    'GET /api/carriers/export',
    'POST /api/carriers',
    'POST /api/carriers/import',
    'POST /api/carriers/import/validate',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'POST /api/carriers/:id/contacts',
    'PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents',
    'POST /api/carriers/:id/documents',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/authority',
    'PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes',
    'POST /api/carriers/:id/lanes',
    'PATCH /api/carriers/:id/lanes/:lane_id',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/:id/packet',
    'PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding',
    'POST /api/carriers/:id/onboarding/actions',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history',
    'GET /api/carriers/:id/tender-history',
    'GET /api/carriers/:id/communication-history',
    'GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents',
    'PUT /api/carriers/:id/claims-incidents'
)

$RequiredDocTerms = @(
    'Carriers Route Documentation',
    'browser routes and API routes',
    'request fields',
    'response fields',
    'permissions',
    'stable errors',
    'audit requirements',
    'route dependencies',
    'Missing route documentation is a production blocker',
    'apiroutes.md',
    'docs/carriers-release-blockers.md',
    'scripts/carriers-route-documentation-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Carrier route documentation is maintained in `docs/carriers-route-documentation.md`',
    'scripts/carriers-route-documentation-check.ps1',
    'carrier_route_documentation_entries',
    'request fields, response fields, permissions, stable errors, audit requirements, and route dependencies',
    'missing route documentation remains a carrier production blocker'
)

$RequiredFrontendTerms = @(
    'CarrierRouteDocumentationEntry',
    'carrier_route_documentation_entries',
    'request_fields',
    'response_fields',
    'permissions',
    'stable_errors',
    'audit_requirement',
    'dependencies',
    'carrier_route_documentation_contract_covers_browser_and_api_routes'
)

$RequiredScriptTerms = @(
    'docs/carriers-route-documentation.md',
    'apiroutes.md',
    'backend/src/api/carriers.rs',
    'frontend/src/pages/carriers.rs',
    'Carriers route documentation contract passed.'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "carrier route documentation docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes route: $Route"
    }
    if ($Frontend.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "frontend route documentation route: $Route"
    }
}

foreach ($Route in $RequiredRoutes | Where-Object { $_ -like '*api/carriers*' }) {
    if ($Backend.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "backend route token: $Route"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier route documentation docs term: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes term: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend carrier route documentation term: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier route documentation script term: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden carrier route documentation docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers route documentation contract passed.'
