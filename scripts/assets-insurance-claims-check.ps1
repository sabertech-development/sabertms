$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0338_asset_insurance_claims.sql',
    'docs/assets-insurance-claims.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset insurance claims file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset insurance claims are documented in `docs/assets-insurance-claims.md`',
    'asset_insurance_claims',
    'AssetInsuranceClaimRecord',
    'AssetInsuranceClaimView',
    'AssetInsuranceClaimMutationRequest',
    'validate_asset_insurance_claim_request',
    'asset_insurance_claim_view',
    'asset_insurance_claim_audit_event',
    'asset_insurance_claim_updated',
    'asset_insurance_claim_audit_failed',
    'accidents',
    'damage',
    'maintenance',
    'documents',
    'accounting references',
    'claim number',
    'carrier',
    'amount',
    'status',
    'owner',
    'resolution',
    'claim financial fields',
    'Audit claim updates',
    'GET /api/assets/:id/insurance-claims',
    'PUT /api/assets/:id/insurance-claims',
    'Insurance Claims'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset insurance claims contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-insurance-claims.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset insurance claims documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets insurance claims contract passed.'

