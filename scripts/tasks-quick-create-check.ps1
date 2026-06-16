$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/tasks-quick-create.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$PackageJson = Get-Content -Raw -LiteralPath $PackagePath

Write-Output 'Tasks quick create validation'

$RequiredDocTerms = @(
    'Tasks quick create',
    'GET /api/auth/session',
    'POST /api/tasks',
    'global header',
    'Command Center',
    'Loads',
    'Tracking',
    'Documents',
    'EDI/Tenders',
    'Load Boards',
    'LTL Orders',
    'Customers',
    'Carriers',
    'Shippers',
    'Locations',
    'Assets',
    'Search',
    'required-field validation',
    'source prefill',
    'owner defaults',
    'permission denial',
    'duplicate prevention',
    'idempotency',
    'audit events',
    'duplicate_active_task',
    'task_create',
    'STLoads remains the loadboard of record'
)

$RequiredRouteTerms = @(
    'Tasks quick create:',
    'GET /api/auth/session',
    'POST /api/tasks',
    'docs/tasks-quick-create.md',
    'scripts/tasks-quick-create-check.ps1',
    'npm run test:tasks:quick-create',
    'global header',
    'Command Center',
    'Load Boards',
    'duplicate_active_task',
    'task_create'
)

$RequiredPackageTerms = @(
    '"test:tasks:quick-create"',
    'scripts/tasks-quick-create-check.ps1'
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

Write-Output 'Tasks quick create validation passed.'
