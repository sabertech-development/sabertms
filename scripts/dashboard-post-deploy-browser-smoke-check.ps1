$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SpecPath = Join-Path $Root 'e2e/dashboard_post_deploy_smoke.spec.ts'
$DocsPath = Join-Path $Root 'docs/dashboard-post-deploy-browser-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Missing = @()
foreach ($Path in @($SpecPath, $DocsPath, $RoutesPath, $PackagePath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing file: $Path"
    }
}

$Spec = if (Test-Path -LiteralPath $SpecPath) { Get-Content -Raw -LiteralPath $SpecPath } else { '' }
$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Package = Get-Content -Raw -LiteralPath $PackagePath

$RequiredSpecTerms = @(
    'PLAYWRIGHT_BASE_URL',
    'PLAYWRIGHT_SKIP_WEB_SERVER',
    'deployed Dashboard smoke must not target localhost',
    '/operations/dashboard',
    'GET /api/auth/session',
    'GET /api/dashboard',
    'POST /api/dashboard/refresh',
    'GET /api/dashboard/preferences',
    'PUT /api/dashboard/preferences',
    'GET /api/dashboard/layouts',
    'POST /api/dashboard/layouts',
    'GET /api/dashboard/records/:record_kind/:record_id',
    'POST /api/dashboard/actions/create-task',
    'POST /api/dashboard/bulk/review',
    'POST /api/dashboard/bulk',
    'GET /api/dashboard/export',
    'POST /api/dashboard/export/review',
    'GET /api/dashboard/alert-rules',
    'POST /api/dashboard/alert-rules',
    'POST /api/dashboard/alert-rules/evaluate',
    'role modes',
    'command strip',
    'bulk preview',
    'no blank screen'
)

$RequiredDocsTerms = @(
    'Dashboard Post-Deploy Browser Smoke',
    'e2e/dashboard_post_deploy_smoke.spec.ts',
    'PLAYWRIGHT_BASE_URL',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1',
    '/operations/dashboard',
    'login',
    'Dashboard load',
    'refresh',
    'filters',
    'inspector',
    'role modes',
    'command strip',
    'actions',
    'bulk preview',
    'exports',
    'layouts',
    'preferences',
    'alerts',
    'no blank screen',
    'panics',
    'disposed signals',
    'unreachable buttons',
    'raw API copy',
    'demo rows',
    'broken exports',
    'missing route docs',
    'layout overlap',
    'permission leaks',
    'release blocked'
)

$RequiredRouteTerms = @(
    'Dashboard deployed post-release smoke',
    'e2e/dashboard_post_deploy_smoke.spec.ts',
    'scripts/dashboard-post-deploy-browser-smoke-check.ps1',
    'docs/dashboard-post-deploy-browser-smoke.md',
    'GET /api/auth/session',
    'GET /api/dashboard',
    'POST /api/dashboard/refresh',
    'GET /api/dashboard/preferences',
    'PUT /api/dashboard/preferences',
    'GET /api/dashboard/layouts',
    'POST /api/dashboard/layouts',
    'GET /api/dashboard/records/:record_kind/:record_id',
    'POST /api/dashboard/actions/create-task',
    'POST /api/dashboard/bulk/review',
    'POST /api/dashboard/bulk',
    'GET /api/dashboard/export',
    'POST /api/dashboard/export/review',
    'GET /api/dashboard/alert-rules',
    'POST /api/dashboard/alert-rules',
    'POST /api/dashboard/alert-rules/evaluate'
)

$RequiredPackageTerms = @(
    'test:e2e:post-deploy:dashboard',
    'dashboard-post-deploy-browser-smoke-check.ps1',
    'test:e2e:post-deploy:dashboard:browser',
    'dashboard_post_deploy_smoke.spec.ts'
)

foreach ($Term in $RequiredSpecTerms) {
    if ($Spec.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "spec: $Term"
    }
}
foreach ($Term in $RequiredDocsTerms) {
    if ($Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs: $Term"
    }
}
foreach ($Term in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Term"
    }
}
foreach ($Term in $RequiredPackageTerms) {
    if ($Package.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "package: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Dashboard post-deploy browser smoke check passed.'
