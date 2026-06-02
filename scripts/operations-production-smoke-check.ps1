$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/operations-production-smoke-tests.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredSmokeDocs = @(
    'Operations Production Smoke Tests',
    'GET /api/auth/session',
    '/dashboard',
    '/loads',
    '/tasks',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    '/document-templates',
    '/customers',
    '/carriers',
    '/shippers',
    '/locations',
    '/assets',
    'normal accounts',
    'info@xyzxpressltd.com',
    'demo pack isolation',
    'no placeholder data',
    'no browser-invented records',
    'authentication_required',
    'company scoped',
    'release blocked'
)

$RequiredRouteDocs = @(
    'docs/operations-production-smoke-tests.md',
    'scripts/operations-production-smoke-check.ps1',
    'operations_production_smoke_tests_have_repeatable_gate',
    'GET /api/auth/session',
    '/dashboard',
    '/loads',
    '/tasks',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    '/document-templates',
    '/customers',
    '/carriers',
    '/shippers',
    '/locations',
    '/assets'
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

Write-Output 'Operations production smoke check passed.'
