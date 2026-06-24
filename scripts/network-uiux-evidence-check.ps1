$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$PageFiles = @{
    Customers = 'frontend/src/pages/customers.rs'
    Shippers = 'frontend/src/pages/shippers.rs'
    Carriers = 'frontend/src/pages/carriers.rs'
    Assets = 'frontend/src/pages/assets.rs'
    Locations = 'frontend/src/pages/locations.rs'
}

foreach ($Path in @($EvidencePath, $RoutesPath, $NetworkPlanPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Network UI/UX evidence input: $Path"
    }
}

foreach ($Relative in $PageFiles.Values) {
    $Path = Join-Path $Root $Relative
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Network page source: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath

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

$EvidenceTerms = @(
    'Batch 2 UI UX And Accessibility Evidence',
    'batch_2_status: evidence_complete_with_runtime_limitations',
    'runtime_browser_smoke_status: not_run_by_instruction',
    'viewport_coverage_status: source_verified_only',
    'accessibility_status: source_verified_only',
    'compact headers',
    'summary strips',
    'route-backed tables',
    'filters and saved views',
    'right inspectors',
    'scoped actions',
    'confirmation modal contracts',
    'import readiness',
    'export readiness',
    'redaction labels',
    'collapsed support details',
    'stable loading, empty, denied, degraded, and unavailable states',
    'keyboard navigation',
    'visible focus states',
    'aria-label',
    'role="grid"',
    'screen-reader labels',
    'selected-row state',
    'color-independent status text',
    'reduced-motion policy',
    'mobile and desktop no-overlap policy',
    'table horizontal overflow containment',
    'inspector scroll containment',
    'modal focus trap contract',
    'e2e/network_visual_smoke.spec.ts',
    'No backend route, browser route, database migration, provider route, IBM deployment route, build step, compile step, commit, git push, or deploy is added'
)

$BrowserRoutes = @(
    '/customers',
    '/customers/:customer_id',
    '/shippers',
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    '/assets',
    '/assets/:asset_id/maintenance',
    '/assets/:asset_id/shop-appointments',
    '/assets/:asset_id/assignments',
    '/locations',
    '/locations/:location_id'
)

$ApiRoutes = @(
    'GET /api/customers',
    'GET /api/shippers',
    'GET /api/carriers',
    'GET /api/assets',
    'GET /api/locations'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $BrowserRoutes + $ApiRoutes)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $BrowserRoutes + $ApiRoutes)

$PageTerms = @(
    'aria-label',
    'filter',
    'inspector',
    'table',
    'export',
    'role="grid"'
)

foreach ($Entry in $PageFiles.GetEnumerator()) {
    $Content = Get-Content -Raw -LiteralPath (Join-Path $Root $Entry.Value)
    Require-Terms -Name $Entry.Key -Content $Content -Terms $PageTerms
}

$CrossPageTerms = @(
    'keyboard',
    'focus',
    'screen-reader',
    'overlap',
    'support',
    'redact',
    'permission',
    'empty',
    'unavailable'
)

$AllPages = ($PageFiles.Values | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"
Require-Terms -Name 'network page corpus' -Content $AllPages -Terms $CrossPageTerms

if ($NetworkPlan.Contains('### Network Batch 2 - Network UI/UX Evidence And Accessibility Pass')) {
    $Missing += 'network.md: Batch 2 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network UI/UX evidence contract passed; batch=2; source_verified_pages=5; runtime_browser_smoke=not_run_by_instruction'
