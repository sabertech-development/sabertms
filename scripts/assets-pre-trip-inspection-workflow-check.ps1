$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0327_asset_pre_trip_inspection_workflow.sql',
    'docs/assets-pre-trip-inspection-workflow.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required pre-trip inspection workflow file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset pre-trip inspection workflow is documented in `docs/assets-pre-trip-inspection-workflow.md`',
    'asset_pre_trip_inspections',
    'AssetPreTripInspectionRecord',
    'AssetPreTripInspectionView',
    'AssetPreTripInspectionMutationRequest',
    'validate_asset_pre_trip_inspection_request',
    'asset_pre_trip_inspection_audit_event',
    'asset_pre_trip_inspection_created',
    'asset_pre_trip_inspection_updated',
    'asset_pre_trip_inspection_audit_failed',
    'pre-trip checklist',
    'driver',
    'timestamp',
    'odometer',
    'defects',
    'photos',
    'signature',
    'dispatch blocked',
    'load assignment',
    'GET /api/assets/:id/pre-trip-inspections',
    'POST /api/assets/:id/pre-trip-inspections',
    'PATCH /api/assets/:id/pre-trip-inspections/:inspection_id',
    'Pre-trip'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing pre-trip inspection workflow contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-pre-trip-inspection-workflow.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Pre-trip inspection workflow documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets pre-trip inspection workflow contract passed.'
