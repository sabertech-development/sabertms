$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/operations-post-deploy-browser-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredSmokeDocs = @(
    'Operations Post-Deploy Browser Smoke',
    'Command Center deployed smoke proof',
    'Command Center LTL dependency smoke gate',
    'e2e/operations_post_deploy_smoke.spec.ts',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1',
    'authenticated post-deploy',
    'public health check',
    'database health verification',
    'GET /api/health',
    'GET /api/dashboard/health',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    '/operations',
    'Command Center render',
    'operational metrics',
    'queue tabs',
    'route-backed filters',
    'row selection',
    'selected-row inspector',
    'permitted actions',
    'exports',
    'empty state',
    'degraded state',
    'LTL-present',
    'LTL-empty',
    'LTL-degraded',
    'linked-route behavior',
    '/ltl-orders',
    'LTL API data is unavailable',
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
    'auth loop',
    'raw API text',
    'no-op buttons',
    'release blocked'
)

$RequiredRouteDocs = @(
    'docs/operations-post-deploy-browser-smoke.md',
    'e2e/operations_post_deploy_smoke.spec.ts',
    'scripts/operations-post-deploy-browser-smoke-check.ps1',
    'scripts/operations-authenticated-post-deploy-smoke.ps1',
    'operations_command_center_deployed_smoke_proof',
    'operations_command_center_ltl_dependency_smoke_gate',
    'operations_post_deploy_browser_smoke_has_repeatable_gate',
    'operations_authenticated_post_deploy_smoke_runner',
    'GET /api/health',
    'GET /api/dashboard/health',
    'GET /api/auth/session',
    'POST /api/auth/login',
    'GET /api/operations/command-center',
    'GET /api/operations/preferences',
    'POST /api/operations/exports',
    'GET /api/operations/command-center/:item_id/permitted-actions',
    'GET /api/operations/command-center/:item_id/activity',
    'GET /api/operations/command-center/:item_id/audit',
    'GET /api/operations/command-center/:item_id/related-records',
    'GET /api/operations/command-center/:item_id/source-summary',
    'GET /api/ltl/orders',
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
    'SMOKE_PASSWORD',
    'SMOKE_COMPANY',
    'SMOKE_EXPECT_DEMO',
    'GET /api/health',
    'GET /api/dashboard/health',
    'POST /api/auth/login',
    'docs/operations-post-deploy-browser-smoke.md',
    'scripts/operations-authenticated-post-deploy-smoke.ps1',
    'apiroutes.md',
    'Operations post-deploy browser smoke check passed.',
    'operations_post_deploy_browser_smoke_has_repeatable_gate'
)

$RunnerPath = Join-Path $Root 'scripts/operations-authenticated-post-deploy-smoke.ps1'
$RunnerDocs = if (Test-Path -LiteralPath $RunnerPath) {
    Get-Content -Raw -LiteralPath $RunnerPath
} else {
    ''
}

$RequiredRunnerTerms = @(
    'PUBLIC_BASE_URL',
    'SMOKE_EMAIL',
    'SMOKE_PASSWORD',
    'SMOKE_COMPANY',
    'SMOKE_EXPECT_DEMO',
    'POST /api/auth/login',
    'GET /api/auth/session',
    'GET /api/operations/command-center',
    'GET /api/operations/preferences',
    'GET /api/operations/activity',
    'GET /api/operations/audit',
    '/operations',
    'Invoke-WebRequest',
    'WebRequestSession',
    'Do not store smoke credentials',
    'Operations authenticated post-deploy smoke passed.'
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

foreach ($Fragment in $RequiredRunnerTerms) {
    if ($RunnerDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "authenticated post-deploy smoke runner: $Fragment"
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
