$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/operations-post-deploy-browser-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredSmokeDocs = @(
    'Operations Post-Deploy Browser Smoke',
    'authenticated post-deploy',
    'public health check',
    'database health verification',
    'GET /api/health',
    'GET /api/dashboard/health',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    '/operations',
    '/loads',
    '/tasks',
    '/tracking',
    '/edi',
    '/documents',
    '/load-boards',
    '/customers',
    '/shippers',
    '/assets',
    '/carriers',
    '/locations',
    'placeholder rows',
    'demo leakage',
    'unreachable buttons',
    'WASM panics',
    '403 loops',
    '500 responses',
    'layout-breaking panels',
    'release blocked'
)

$RequiredRouteDocs = @(
    'docs/operations-post-deploy-browser-smoke.md',
    'scripts/operations-post-deploy-browser-smoke-check.ps1',
    'operations_post_deploy_browser_smoke_has_repeatable_gate',
    'GET /api/health',
    'GET /api/dashboard/health',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    '/operations',
    '/loads',
    '/tasks',
    '/tracking',
    '/edi',
    '/documents',
    '/load-boards',
    '/customers',
    '/shippers',
    '/assets',
    '/carriers',
    '/locations'
)

$RequiredScriptTerms = @(
    'PUBLIC_BASE_URL',
    'SMOKE_EMAIL',
    'GET /api/health',
    'GET /api/dashboard/health',
    'docs/operations-post-deploy-browser-smoke.md',
    'apiroutes.md',
    'Operations post-deploy browser smoke check passed.',
    'operations_post_deploy_browser_smoke_has_repeatable_gate'
)

$ForbiddenSmokeTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredSmokeDocs) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "post-deploy smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($PSCommandPath -and ((Get-Content -Raw -LiteralPath $PSCommandPath).IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0)) {
        $Missing += "post-deploy smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden post-deploy smoke docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations post-deploy browser smoke check passed.'
