$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SpecPath = Join-Path $Root 'e2e/search_post_deploy_smoke.spec.ts'
$DocsPath = Join-Path $Root 'docs/search-post-deploy-browser-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Spec = Get-Content -Raw -LiteralPath $SpecPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Package = Get-Content -Raw -LiteralPath $PackagePath

$RequiredSpecTerms = @(
    'PLAYWRIGHT_BASE_URL',
    'PLAYWRIGHT_SKIP_WEB_SERVER',
    'deployed Search smoke must not target localhost',
    '/search?q=SBR&scope=loads',
    'GET /api/auth/session',
    'GET /api/search',
    'GET /api/search/export',
    'POST /api/search/open',
    'GET /api/search/views',
    'POST /api/search/views',
    'POST /api/search/views/:id/apply',
    'GET /api/search/recent',
    'POST /api/search/recent',
    'GET /api/search/alerts',
    'POST /api/search/alerts',
    'POST /api/search/alerts/:id/test',
    'Saved Views',
    'Recent',
    'Alerts',
    'Export',
    'Select Load result SBR-1001',
    'Open'
)

$RequiredDocsTerms = @(
    'Search Post-Deploy Browser Smoke',
    'e2e/search_post_deploy_smoke.spec.ts',
    'PLAYWRIGHT_BASE_URL',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1',
    '/search',
    'query',
    'scope tabs',
    'filters',
    'saved views',
    'recent searches',
    'alerts',
    'export',
    'selected result',
    'inspector',
    'open-result navigation',
    'blank screen',
    'panics',
    'raw API copy',
    'permission-denied leaks',
    'demo rows',
    'broken buttons',
    'broken export',
    'unreachable source links',
    'release blocked'
)

$RequiredRouteTerms = @(
    'Task 52 Search post-deploy smoke',
    'e2e/search_post_deploy_smoke.spec.ts',
    'scripts/search-post-deploy-browser-smoke-check.ps1',
    'docs/search-post-deploy-browser-smoke.md',
    'GET /api/auth/session',
    'GET /api/search',
    'GET /api/search/export',
    'POST /api/search/open',
    'GET /api/search/views',
    'POST /api/search/views',
    'POST /api/search/views/:id/apply',
    'GET /api/search/recent',
    'POST /api/search/recent',
    'GET /api/search/alerts',
    'POST /api/search/alerts',
    'POST /api/search/alerts/:id/test'
)

$RequiredPackageTerms = @(
    'test:e2e:post-deploy:search',
    'search-post-deploy-browser-smoke-check.ps1',
    'search_post_deploy_smoke.spec.ts'
)

$Missing = @()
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

Write-Output 'Search post-deploy browser smoke check passed.'
