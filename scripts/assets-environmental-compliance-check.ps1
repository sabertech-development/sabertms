$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0383_asset_environmental_compliance.sql',
    'docs/assets-environmental-compliance.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset environmental compliance file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset environmental compliance is documented in `docs/assets-environmental-compliance.md`',
    'asset_environmental_compliance_profiles',
    'AssetEnvironmentalComplianceRecord',
    'AssetEnvironmentalComplianceView',
    'AssetEnvironmentalComplianceMutationRequest',
    'validate_asset_environmental_compliance_request',
    'asset_environmental_compliance_view',
    'asset_environmental_compliance_audit_event',
    'asset_environmental_compliance_updated',
    'asset_environmental_compliance_audit_failed',
    'emissions class',
    'fuel type',
    'clean-air restrictions',
    'CARB',
    'jurisdictional requirements',
    'reporting eligibility',
    'environmental compliance blockers',
    'regulatory report exports',
    'GET /api/assets/:id/environmental-compliance',
    'PUT /api/assets/:id/environmental-compliance',
    'Environmental Compliance'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset environmental compliance contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-environmental-compliance.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset environmental compliance documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets environmental compliance contract passed.'
