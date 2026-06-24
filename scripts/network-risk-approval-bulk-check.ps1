$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$SourceFiles = @(
    'backend/src/api/customers.rs',
    'backend/src/api/shippers.rs',
    'backend/src/api/carriers.rs',
    'backend/src/api/assets.rs',
    'backend/src/api/locations.rs',
    'frontend/src/pages/operations.rs'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing risk/approval/bulk evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$SourceCorpus = ($SourceFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"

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
    'Batch 15 Risk Watchlist, Approvals, Bulk Operations, And Ownership Queues Evidence',
    'batch_15_status: evidence_complete_with_owner_signoff_pending',
    'risk_watchlist_status: module_scoped_routes_documented_with_owner_signoff_pending',
    'approval_workflow_status: module_scoped_routes_documented_with_owner_signoff_pending',
    'bulk_governance_status: evidence_complete_with_unsupported_paths_blocked',
    'ownership_queue_status: evidence_complete_with_owner_signoff_pending',
    'separation_of_duties_status: documented_for_owner_review',
    '/network/risk and /network/approvals are not registered',
    'Risk and approval route matrix',
    'Bulk governance matrix',
    'Ownership and escalation matrix',
    'Bulk operations are blocked unless an owning route documents explicit selected rows',
    'Separation of duties is required'
)

$RouteTerms = @(
    'Network Batch 15 risk watchlist',
    'GET /api/shippers/:id/risk-flags',
    'POST /api/shippers/:id/needs-review',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/assets/:id/risk-flags',
    'GET /api/assets/:id/ownership-labels',
    'GET /api/assets/:id/approvals',
    'GET /api/locations/:id/risk-flags',
    'GET /api/locations/:id/data-quality',
    'POST /api/locations/:id/needs-review',
    'selected rows',
    'row caps',
    'partial failure',
    'separation of duties'
)

$SourceTerms = @(
    'risk',
    'approval',
    'owner',
    'review',
    'bulk',
    'partial',
    'legal-hold',
    'purge',
    'idempotency',
    'audit'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 15 - Risk Watchlist, Approvals, Bulk Operations, And Ownership Queues')) {
    $Missing += 'network.md: Batch 15 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network risk/approval/bulk evidence contract passed; batch=15; owner_signoff=pending'
