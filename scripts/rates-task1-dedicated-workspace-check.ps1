$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$RatesPath = Join-Path $Root 'frontend/src/pages/rates.rs'
$AppPath = Join-Path $Root 'frontend/src/app.rs'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PlanPath = Join-Path $Root 'rates.md'

foreach ($Path in @($RatesPath, $AppPath, $RoutesPath, $PlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Rates Task 1 input: $Path"
    }
}

$Rates = Get-Content -Raw -LiteralPath $RatesPath
$App = Get-Content -Raw -LiteralPath $AppPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$Plan = Get-Content -Raw -LiteralPath $PlanPath

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

$RatesTerms = @(
    'RATES_BROWSER_ROUTE',
    'RATES_READ_API_ROUTE',
    'RATES_WORKSPACE_KIND',
    'RATES_ROUTE_BACKED_SAFE_STATES',
    'RatesWorkspace',
    'rates_page_spec',
    'dedicated-rates-workspace',
    '/rates',
    '/api/finance/rates',
    'loading',
    'empty',
    'no-result',
    'denied',
    'degraded',
    'stale-version',
    'conflict',
    'import-failed',
    'export-empty',
    'support-denied'
)

$RouteTerms = @(
    'Rates Task 1 dedicated workspace route impact',
    'browser route `/rates`',
    'GET /api/finance/rates',
    'RatesWorkspace',
    'dedicated-rates-workspace',
    'loading, empty, no-result, denied, degraded, stale-version, conflict, import-failed, export-empty, and support-denied',
    'adds no backend API route, browser route, database migration'
)

Require-Terms -Name 'frontend/src/pages/rates.rs' -Content $Rates -Terms $RatesTerms
Require-Terms -Name 'frontend/src/app.rs' -Content $App -Terms @('<Route path="/rates" view=rates::RatesPage/>')
Require-Terms -Name 'apiroutes.md' -Content $Routes -Terms $RouteTerms

if ($Rates.Contains('pub fn RatesPage() -> impl IntoView {') -and $Rates.Contains('view! { <FeaturePage spec=PageSpec')) {
    $Missing += 'frontend/src/pages/rates.rs: RatesPage still uses the one-line generic FeaturePage entrypoint'
}

if ($Plan.Contains('### Task 1 - Replace Generic Rates Scaffold With Dedicated Workspace')) {
    $Missing += 'rates.md: Task 1 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Rates Task 1 dedicated workspace contract passed.'
