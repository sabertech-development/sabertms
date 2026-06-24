$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$SourceFiles = @(
    'backend/src/api/search.rs',
    'backend/src/api/customers.rs',
    'backend/src/api/shippers.rs',
    'backend/src/api/carriers.rs',
    'backend/src/api/assets.rs',
    'backend/src/api/locations.rs',
    'backend/src/search/query.rs',
    'backend/src/search/providers.rs',
    'frontend/src/pages/search.rs',
    'frontend/src/pages/customers.rs',
    'frontend/src/pages/carriers.rs',
    'frontend/src/pages/assets.rs',
    'frontend/src/pages/locations.rs'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing security/identifier evidence input: $Path"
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
    'Batch 18 Security Boundary Tests And External Identifier Governance Evidence',
    'batch_18_status: evidence_complete_with_owner_signoff_pending',
    'Network Batch 18 security boundary identifier governance',
    'security_boundary_status: evidence_complete_with_owner_signoff_pending',
    'identifier_governance_status: evidence_complete_with_owner_signoff_pending',
    'negative_path_status: evidence_complete_with_owner_signoff_pending',
    'hidden_match_protection_status: evidence_complete_with_owner_signoff_pending',
    'external_identifier_redaction_status: evidence_complete_with_owner_signoff_pending',
    'Security boundary matrix',
    'External identifier governance matrix',
    'Negative-path evidence matrix',
    'cross-tenant access',
    'hidden search matches',
    'provider payload leakage'
)

$RouteTerms = @(
    'Network Batch 18 security boundary identifier governance',
    '/network/search',
    'GET /api/search',
    'support diagnostics routes',
    'portal response route families',
    'MC',
    'DOT',
    'EIN',
    'SCAC',
    'VIN',
    'ELD/device IDs',
    'exact-match search behavior',
    'hidden search match',
    'bulk permission bypass',
    'export redaction'
)

$SourceTerms = @(
    'company',
    'permission',
    'redact',
    'search',
    'customer',
    'carrier',
    'asset',
    'location',
    'forbidden',
    'export'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 18 - Security Boundary Tests And External Identifier Governance')) {
    $Missing += 'network.md: Batch 18 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network security/identifier governance evidence contract passed; batch=18; owner_signoff=pending'
