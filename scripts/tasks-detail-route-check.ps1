$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/tasks-detail-route.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$PackageJson = Get-Content -Raw -LiteralPath $PackagePath

Write-Output 'Tasks detail route validation'

$RequiredDocTerms = @(
    'Tasks detail route',
    'GET /api/tasks/:id/detail',
    'direct URL load',
    'reload',
    'source navigation',
    'missing task',
    'restricted task',
    'archived task',
    'permission denial',
    'deleted source record',
    'summary',
    'source links',
    'checklist',
    'comments',
    'attachments',
    'audit',
    'available actions',
    'plain-English states',
    'task_detail_forbidden',
    'task_source_record_deleted',
    'STLoads remains the loadboard of record'
)

$RequiredRouteTerms = @(
    'Tasks detail route:',
    'GET /api/tasks/:id/detail',
    'docs/tasks-detail-route.md',
    'scripts/tasks-detail-route-check.ps1',
    'npm run test:tasks:detail',
    'task_detail_forbidden',
    'task_source_record_deleted'
)

$RequiredPackageTerms = @(
    '"test:tasks:detail"',
    'scripts/tasks-detail-route-check.ps1'
)

$Missing = @()
foreach ($Term in $RequiredDocTerms) {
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

Write-Output 'Tasks detail route validation passed.'
