$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$SourceFiles = @(
    'frontend/src/pages/loads.rs',
    'frontend/src/pages/accounting.rs',
    'frontend/src/pages/carrier_payments.rs',
    'frontend/src/pages/compliance.rs',
    'frontend/src/pages/documents.rs',
    'frontend/src/pages/reporting.rs',
    'frontend/src/pages/search.rs',
    'frontend/src/pages/messages.rs',
    'frontend/src/pages/contact_log.rs',
    'backend/src/api/loadboard.rs',
    'backend/src/api/search.rs',
    'backend/src/api/documents.rs'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing consumer contract evidence input: $Path"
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
    'Batch 16 Consumer Contracts For Operations, Finance, Compliance, Search, Reporting, And Portals Evidence',
    'batch_16_status: evidence_complete_with_owner_signoff_pending',
    'consumer_contract_status: evidence_complete_with_owner_signoff_pending',
    'downstream_dependency_status: evidence_complete_with_owner_signoff_pending',
    'blocked_state_behavior_status: evidence_complete_with_owner_signoff_pending',
    'redaction_inheritance_status: evidence_complete_with_owner_signoff_pending',
    'fail_closed_status: evidence_complete_with_owner_signoff_pending',
    'Consumer contract matrix',
    'Downstream dependency and blocked-state matrix',
    'Redaction inheritance and audit matrix',
    'Consumers must not infer readiness from display labels or local-only UI state',
    'Unsupported reverse mutations'
)

$RouteTerms = @(
    'Network Batch 16 consumer contracts',
    'GET /api/operations/command-center',
    'POST /api/loadboard/loads',
    'GET /api/admin/compliance',
    'GET /api/documents',
    'GET /api/search',
    '/messages/:message_id',
    '/contact-log/:contact_id',
    'required Network readiness',
    'fail closed',
    'strictest redaction policy',
    'unsupported reverse mutations'
)

$SourceTerms = @(
    '/api/loadboard/loads',
    '/api/admin/compliance',
    '/api/documents',
    '/api/search',
    'redaction',
    'permission',
    'customer_id',
    'carrier',
    'location',
    'stable'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 16 - Consumer Contracts For Operations, Finance, Compliance, Search, Reporting, And Portals')) {
    $Missing += 'network.md: Batch 16 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network consumer contracts evidence contract passed; batch=16; owner_signoff=pending'
