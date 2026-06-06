$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/saber-admin-production-smoke-tests.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredSmokeDocs = @(
    'Saber Tech Admin Production Smoke Tests',
    '/saber-admin',
    'GET /api/auth/session',
    'GET /api/saber-admin/leads',
    'GET /api/saber-admin/leads/export',
    'GET /api/saber-admin/leads/:id',
    'GET /api/saber-admin/leads/:id/usage',
    'PATCH /api/saber-admin/leads/:id/workflow',
    'GET /api/saber-admin/system-health',
    'internal admin login',
    'admin navigation',
    'lead list',
    'lead detail',
    'lead update',
    'export',
    'suppression',
    'forbidden access for a non-admin user',
    'no panics',
    'failed-resource loops',
    'raw 403 spam',
    'auth redirect loops',
    'no demo or placeholder lead data',
    'scripts/saber-admin-production-smoke-check.ps1',
    'environment-provided credentials'
)

$RequiredRouteDocs = @(
    'Saber Tech admin production smoke coverage',
    'docs/saber-admin-production-smoke-tests.md',
    'scripts/saber-admin-production-smoke-check.ps1',
    'saber_admin_production_smoke_coverage_is_repeatable_and_route_documented',
    '/saber-admin',
    'GET /api/auth/session',
    'GET /api/saber-admin/leads',
    'GET /api/saber-admin/leads/export',
    'GET /api/saber-admin/leads/:id',
    'GET /api/saber-admin/leads/:id/usage',
    'PATCH /api/saber-admin/leads/:id/workflow',
    'GET /api/saber-admin/system-health',
    'forbidden access for a non-admin user',
    'raw 403 spam',
    'placeholder lead data'
)

$Missing = @()
foreach ($Fragment in $RequiredSmokeDocs) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Saber Tech admin production smoke check passed.'
