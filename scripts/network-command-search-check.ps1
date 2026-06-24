$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$AppPath = Join-Path $Root 'frontend/src/app.rs'
$FeaturesPath = Join-Path $Root 'frontend/src/features.rs'
$OperationsPath = Join-Path $Root 'frontend/src/pages/operations.rs'
$SearchPath = Join-Path $Root 'frontend/src/pages/search.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $AppPath,
    $FeaturesPath,
    $OperationsPath,
    $SearchPath
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Network command/search evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$App = Get-Content -Raw -LiteralPath $AppPath
$Features = Get-Content -Raw -LiteralPath $FeaturesPath
$Operations = Get-Content -Raw -LiteralPath $OperationsPath
$Search = Get-Content -Raw -LiteralPath $SearchPath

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
    'Batch 12 Network Command Center And Universal Search Evidence',
    'batch_12_status: evidence_complete_with_owner_signoff_pending',
    'network_command_center_status: route_alias_registered_with_owner_signoff_pending',
    'network_search_status: route_alias_registered_with_owner_signoff_pending',
    'command_center_api_status: backed_by_existing_operations_routes',
    'universal_search_api_status: backed_by_existing_search_routes',
    'Registered browser routes',
    'Command-center route contract',
    'Universal search route contract',
    'Redaction and sensitive identifier evidence',
    'Sensitive exact-match identifiers must not expose existence across tenant or permission boundaries',
    'No fake/local-only Network command-center or Search rows'
)

$RouteTerms = @(
    '/network',
    '/network/search',
    'GET /api/operations/command-center',
    'GET /api/search',
    'POST /api/search/open',
    'GET /api/search/export',
    'GET /api/operations/saved-views',
    'POST /api/operations/bulk-review',
    'permission-filtered search',
    'strictest module redaction'
)

$AppTerms = @(
    '<Route path="/network" view=operations::OperationsPage/>',
    '<Route path="/network/search" view=search::SearchPage/>'
)

$FeatureTerms = @(
    '"/network" => Some("/operations")',
    '"/network/search" => Some("/search")'
)

$OperationsTerms = @(
    'GET /api/operations/command-center',
    'stale',
    'degraded',
    'permission',
    'redaction'
)

$SearchTerms = @(
    '/api/search',
    'network',
    'redaction',
    'permission',
    'no-result'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'frontend app routes' -Content $App -Terms $AppTerms
Require-Terms -Name 'feature aliases' -Content $Features -Terms $FeatureTerms
Require-Terms -Name 'operations source' -Content $Operations -Terms $OperationsTerms
Require-Terms -Name 'search source' -Content $Search -Terms $SearchTerms

if ($NetworkPlan.Contains('### Network Batch 12 - Network Command Center And Universal Search')) {
    $Missing += 'network.md: Batch 12 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network command/search evidence contract passed; batch=12; owner_signoff=pending'
