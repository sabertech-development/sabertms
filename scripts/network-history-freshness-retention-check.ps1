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
    'backend/src/api/documents.rs',
    'backend/src/api/admin_audit.rs',
    'backend/src/api/admin_compliance.rs',
    'frontend/src/pages/customers.rs',
    'frontend/src/pages/carriers.rs',
    'frontend/src/pages/assets.rs',
    'frontend/src/pages/locations.rs',
    'frontend/src/pages/reporting.rs'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing history/freshness evidence input: $Path"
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
    'Batch 19 Event History, Confidence/Freshness, Retention, And Historical Snapshots Evidence',
    'batch_19_status: evidence_complete_with_owner_signoff_pending',
    'Network Batch 19 event history freshness retention snapshots',
    'event_history_status: evidence_complete_with_owner_signoff_pending',
    'confidence_freshness_status: evidence_complete_with_owner_signoff_pending',
    'retention_legal_hold_status: evidence_complete_with_owner_signoff_pending',
    'historical_snapshot_status: evidence_complete_with_owner_signoff_pending',
    'snapshot_immutability_status: evidence_complete_with_owner_signoff_pending',
    'Event history matrix',
    'Confidence/freshness matrix',
    'Retention, legal hold, purge, and snapshot matrix',
    'Later profile edits must not silently rewrite operational, financial, compliance, export, portal, integration, or audit history'
)

$RouteTerms = @(
    'Network Batch 19 event history freshness retention snapshots',
    'event/timeline route families',
    'legal hold/purge route families',
    'repair/replay route families',
    'GET /api/search',
    'append-only or immutable events',
    'source route family',
    'confidence level',
    'last verified timestamp',
    'next review date',
    'stale state',
    'conflict reason',
    'retention windows',
    'purge eligibility',
    'snapshot read/write contracts'
)

$SourceTerms = @(
    'audit',
    'created_at',
    'updated_at',
    'company',
    'redact',
    'permission',
    'status',
    'export',
    'document',
    'history'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 19 - Event History, Confidence/Freshness, Retention, And Historical Snapshots')) {
    $Missing += 'network.md: Batch 19 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network history/freshness/retention evidence contract passed; batch=19; owner_signoff=pending'
