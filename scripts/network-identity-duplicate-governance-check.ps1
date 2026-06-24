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
    'backend/src/api/locations.rs'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing identity/duplicate governance evidence input: $Path"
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
    'Batch 14 Address Normalization, Identity Resolution, And Duplicate Governance Evidence',
    'batch_14_status: evidence_complete_with_owner_signoff_pending',
    'identity_resolution_status: evidence_complete_with_owner_signoff_pending',
    'address_normalization_status: evidence_complete_with_owner_signoff_pending',
    'duplicate_governance_status: evidence_complete_with_owner_signoff_pending',
    'merge_repair_status: documented_with_unsafe_paths_blocked',
    'geocode_confidence_status: evidence_complete_with_owner_signoff_pending',
    'Identity and address matrix',
    'Duplicate and merge route matrix',
    'Merge and repair policy',
    'Address/geocode normalization policy',
    'Automatic merges are blocked',
    'Unmerge/repair is unsupported unless the owning module documents a route'
)

$RouteTerms = @(
    'Network Batch 14 address normalization',
    'GET /api/customers/duplicates',
    'POST /api/customers/duplicates/reviews',
    'GET /api/customers/merge/preview',
    'POST /api/customers/merge',
    'GET /api/shippers/:id/duplicate-candidates',
    'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge',
    'GET /api/assets/:id/duplicate-candidates',
    'POST /api/assets/:id/duplicate-review',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review',
    'POST /api/locations/:id/merge',
    'automatic merges are blocked'
)

$SourceTerms = @(
    'duplicate',
    'merge',
    'normalized',
    'address',
    'geocode',
    'timezone',
    'survivor',
    'idempotency',
    'CSRF',
    'audit'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms

if ($NetworkPlan.Contains('### Network Batch 14 - Address Normalization, Identity Resolution, And Duplicate Governance')) {
    $Missing += 'network.md: Batch 14 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network identity/duplicate governance evidence contract passed; batch=14; owner_signoff=pending'
