$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$SourceFiles = @(
    'backend/src/api/search.rs',
    'backend/src/api/search_quality.rs',
    'backend/src/api/admin_search_quality.rs',
    'backend/src/api/admin_audit.rs',
    'backend/src/api/admin_compliance.rs',
    'backend/src/api/documents.rs',
    'backend/src/api/loadboard.rs',
    'backend/src/search/audit.rs',
    'frontend/src/pages/search.rs',
    'frontend/src/pages/search_quality.rs',
    'frontend/src/pages/audit.rs',
    'frontend/src/pages/compliance.rs'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing repair/recovery evidence input: $Path"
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
    'Batch 17 Data Repair, Disaster Recovery, And Search/Provider Replay Evidence',
    'batch_17_status: evidence_complete_with_owner_signoff_pending',
    'Network Batch 17 data repair disaster recovery',
    'data_repair_status: evidence_complete_with_unsafe_paths_blocked',
    'disaster_recovery_status: evidence_complete_with_owner_signoff_pending',
    'search_replay_status: evidence_complete_with_owner_signoff_pending',
    'provider_replay_status: evidence_complete_with_owner_signoff_pending',
    'rollback_limit_status: evidence_complete_with_owner_signoff_pending',
    'Repair, replay, and recovery contract matrix',
    'Route and permission matrix',
    'Rollback and runbook matrix',
    'Unsupported repairs return stable unavailable or unsupported errors',
    'Database readiness impact is SELECT-only'
)

$RouteTerms = @(
    'Network Batch 17 data repair disaster recovery',
    'GET /api/search',
    'Search Quality reindex routes',
    'admin audit routes',
    'admin compliance/legal-hold routes',
    'support diagnostics routes',
    'support/admin permission',
    'CSRF',
    'idempotency where retryable',
    'tenant isolation',
    'route-owned audit',
    'rollback limit',
    'replay limit',
    'SELECT-only database readiness impact'
)

$SourceTerms = @(
    '/api/search',
    'audit',
    'redact',
    'permission',
    'forbidden',
    'company',
    'csrf',
    'idempotency'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 17 - Data Repair, Disaster Recovery, And Search/Provider Replay')) {
    $Missing += 'network.md: Batch 17 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network repair/recovery/replay evidence contract passed; batch=17; owner_signoff=pending'
