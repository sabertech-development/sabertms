$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/tasks-count-reconciliation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$PackageJson = Get-Content -Raw -LiteralPath $PackagePath

$RequiredTerms = @(
    'Tasks count reconciliation validation',
    'Tasks count reconciliation',
    'GET /api/tasks/count-reconciliation',
    'sidebar badges',
    'queue cards',
    'table totals',
    'Dashboard counts',
    'Command Center counts',
    'API totals',
    'matching counts',
    'filtered counts',
    'stale counts',
    'cross-module counts',
    'tenant isolation',
    'count refresh behavior',
    'degraded-state warning',
    'task_count_mismatch',
    'STLoads remains the loadboard of record'
)

$RequiredRouteTerms = @(
    'Tasks count reconciliation:',
    'GET /api/tasks/count-reconciliation',
    'docs/tasks-count-reconciliation.md',
    'scripts/tasks-count-reconciliation-check.ps1',
    'npm run test:tasks:counts',
    'sidebar badges',
    'Dashboard counts',
    'Command Center counts',
    'task_count_mismatch'
)

$RequiredPackageTerms = @(
    '"test:tasks:counts"',
    'scripts/tasks-count-reconciliation-check.ps1'
)

$Missing = @()
foreach ($Term in $RequiredTerms) {
    if ($Doc.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "doc: $Term"
    }
}

foreach ($Term in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Term"
    }
}

foreach ($Term in $RequiredPackageTerms) {
    if ($PackageJson.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "package.json: $Term"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Tasks count reconciliation validation passed.'
