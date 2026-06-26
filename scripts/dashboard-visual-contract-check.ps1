$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$StylesPath = Join-Path $Root 'frontend/styles.css'
$SpecPath = Join-Path $Root 'e2e/dashboard_visual_contract.spec.ts'
$DocsPath = Join-Path $Root 'docs/dashboard-visual-contract.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Missing = @()
foreach ($Path in @($StylesPath, $SpecPath, $DocsPath, $RoutesPath, $PackagePath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing file: $Path"
    }
}

$Styles = if (Test-Path -LiteralPath $StylesPath) { Get-Content -Raw -LiteralPath $StylesPath } else { '' }
$Spec = if (Test-Path -LiteralPath $SpecPath) { Get-Content -Raw -LiteralPath $SpecPath } else { '' }
$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Package = Get-Content -Raw -LiteralPath $PackagePath

$RequiredStyleTerms = @(
    'dashboard-visual-contract-task-77',
    '--dashboard-panel-border-strong',
    '--dashboard-command-min-target',
    '.dashboard-summary-grid',
    '.dashboard-command-bar',
    '.dashboard-exception-command-strip',
    '.dashboard-panel',
    '.dashboard-table-wrap',
    '.dashboard-inspector',
    '.dashboard-empty-state',
    'minmax(0, 1fr)',
    'overflow-x: auto',
    'scrollbar-gutter: stable',
    'focus-visible',
    '@media (max-width: 1180px)',
    '@media (max-width: 900px)',
    '@media (max-width: 640px)',
    'min-height: var(--dashboard-command-min-target)'
)

$RequiredSpecTerms = @(
    'Dashboard visual contract',
    'desktop',
    'laptop',
    'tablet',
    'narrow',
    '/operations/dashboard',
    'visual regression',
    'no overlap',
    'no layout shift',
    'focus states',
    'contrast',
    'responsive tables',
    'clean empty states',
    'PLAYWRIGHT_SKIP_WEB_SERVER=1'
)

$RequiredDocsTerms = @(
    'Dashboard Visual Contract',
    'KPI strips',
    'panel borders',
    'table widths',
    'scroll behavior',
    'inspector alignment',
    'empty states',
    'action placement',
    'responsive wrapping',
    'raw route labels',
    'layout overlap',
    'focus states',
    'contrast',
    'desktop',
    'laptop',
    'tablet',
    'narrow viewport',
    'release blocked'
)

$RequiredRouteTerms = @(
    'Dashboard visual contract cleanup',
    'docs/dashboard-visual-contract.md',
    'scripts/dashboard-visual-contract-check.ps1',
    'e2e/dashboard_visual_contract.spec.ts',
    'test:e2e:dashboard:visual-contract',
    'GET /api/dashboard',
    'GET /api/auth/session',
    '/operations/dashboard'
)

$RequiredPackageTerms = @(
    'test:e2e:dashboard:visual-contract',
    'dashboard_visual_contract.spec.ts',
    'test:dashboard:visual-contract',
    'dashboard-visual-contract-check.ps1'
)

foreach ($Term in $RequiredStyleTerms) {
    if ($Styles.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "styles: $Term"
    }
}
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

Write-Output 'Dashboard visual contract check passed.'
