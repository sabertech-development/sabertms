$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0329_asset_driver_reported_defects.sql',
    'docs/assets-driver-reported-defects.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required driver reported defects file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset driver reported defects are documented in `docs/assets-driver-reported-defects.md`',
    'asset_driver_reported_defects',
    'AssetDriverReportedDefectRecord',
    'AssetDriverReportedDefectView',
    'AssetDriverReportedDefectMutationRequest',
    'validate_asset_driver_reported_defect_request',
    'asset_driver_reported_defect_audit_event',
    'asset_driver_reported_defect_created',
    'asset_driver_reported_defect_updated',
    'asset_driver_reported_defect_audit_failed',
    'driver reported defects',
    'severity',
    'category',
    'notes',
    'photos',
    'asset hold recommendation',
    'maintenance work order',
    'GET /api/assets/:id/driver-defects',
    'POST /api/assets/:id/driver-defects',
    'PATCH /api/assets/:id/driver-defects/:defect_id',
    'Driver Defects'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing driver reported defects contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-driver-reported-defects.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Driver reported defects documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets driver reported defects contract passed.'
