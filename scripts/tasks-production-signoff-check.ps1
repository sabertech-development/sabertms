$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocPath = Join-Path $Root 'docs/tasks-production-signoff-checklist.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$PackagePath = Join-Path $Root 'package.json'

$Doc = Get-Content -Raw -LiteralPath $DocPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$PackageJson = Get-Content -Raw -LiteralPath $PackagePath

$EvidenceCategories = @(
    'route documentation',
    'permissions',
    'migrations',
    'smoke tests',
    'exports',
    'visual checks',
    'accessibility',
    'performance',
    'observability',
    'no demo data',
    'no raw API labels',
    'rollback',
    'owner approval'
)

$SignoffOutcomes = @(
    'signoff pass',
    'signoff failure',
    'stale evidence',
    'missing owner',
    'missing route docs',
    'release blocker reporting'
)

$RequiredDocTerms = @(
    'Tasks production signoff validation',
    'Final signoff checklist',
    'Block production signoff when evidence is missing, stale, or inconsistent with implemented routes',
    'engineering signoff',
    'ops signoff',
    'dispatcher signoff',
    'business signoff',
    'release documentation',
    'signoff status',
    'GET /api/auth/session',
    'GET /api/dashboard/tasks',
    'GET /api/tasks',
    'GET /api/tasks/performance-targets',
    'GET /api/tasks/degradation-policy',
    'GET /api/dashboard/export?section=tasks',
    'POST /api/tasks/import/validate',
    'POST /api/dashboard/bulk',
    'scripts/tasks-production-signoff-check.ps1',
    'npm run test:tasks:signoff',
    'Tasks production signoff validation passed.',
    'STLoads remains the loadboard of record'
) + $EvidenceCategories + $SignoffOutcomes

$RequiredRouteTerms = @(
    'Tasks production signoff checklist:',
    'docs/tasks-production-signoff-checklist.md',
    'scripts/tasks-production-signoff-check.ps1',
    'npm run test:tasks:signoff',
    'GET /api/auth/session',
    'GET /api/dashboard/tasks',
    'GET /api/tasks',
    'GET /api/tasks/performance-targets',
    'GET /api/tasks/degradation-policy',
    'GET /api/dashboard/export?section=tasks',
    'engineering signoff',
    'ops signoff',
    'dispatcher signoff',
    'business signoff'
) + $EvidenceCategories + $SignoffOutcomes

$RequiredPackageTerms = @(
    '"test:tasks:signoff"',
    'scripts/tasks-production-signoff-check.ps1'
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

Write-Output 'Tasks production signoff validation passed.'
