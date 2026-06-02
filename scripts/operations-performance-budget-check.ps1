$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BudgetPath = Join-Path $Root 'docs/operations-performance-budgets.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$BudgetDocs = Get-Content -Raw -LiteralPath $BudgetPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath

$RequiredBudgetDocs = @(
    'Operations Performance Budgets',
    'API latency',
    'initial render',
    'refresh',
    'export',
    'search',
    'bulk-action',
    'row-count targets',
    'regression thresholds',
    'load-test',
    'production volumes',
    'p50',
    'p95',
    'p99',
    'max latency',
    'error rate',
    'timeout count',
    'Code Engine CPU',
    'database CPU',
    'GET /api/operations/command-center',
    'GET /api/operations/exceptions',
    'POST /api/operations/bulk-review',
    'POST /api/operations/exports',
    'GET /api/operations/observability',
    '/dashboard',
    '/loads',
    '/tasks',
    '/load-boards',
    '/tracking',
    '/edi',
    '/documents',
    'release blocked',
    'no placeholder data',
    'no browser-invented records'
)

$RequiredRouteDocs = @(
    'docs/operations-performance-budgets.md',
    'scripts/operations-performance-budget-check.ps1',
    'operations_performance_budgets_cover_latency_volume_and_regression_gates',
    'GET /api/operations/command-center',
    'GET /api/operations/exceptions',
    'POST /api/operations/bulk-review',
    'POST /api/operations/exports',
    'GET /api/operations/observability',
    'API latency',
    'initial render',
    'row-count targets',
    'regression thresholds'
)

$Missing = @()
foreach ($Fragment in $RequiredBudgetDocs) {
    if ($BudgetDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "budget docs: $Fragment"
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

Write-Output 'Operations performance budget check passed.'
