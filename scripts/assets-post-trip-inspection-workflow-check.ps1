$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0328_asset_post_trip_inspection_workflow.sql',
    'docs/assets-post-trip-inspection-workflow.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required post-trip inspection workflow file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset post-trip inspection workflow is documented in `docs/assets-post-trip-inspection-workflow.md`',
    'asset_post_trip_inspections',
    'AssetPostTripInspectionRecord',
    'AssetPostTripInspectionView',
    'AssetPostTripInspectionMutationRequest',
    'validate_asset_post_trip_inspection_request',
    'asset_post_trip_inspection_audit_event',
    'asset_post_trip_inspection_created',
    'asset_post_trip_inspection_updated',
    'asset_post_trip_inspection_audit_failed',
    'post-trip checklist',
    'driver',
    'timestamp',
    'odometer',
    'defects',
    'photos',
    'signature',
    'maintenance',
    'completed load assignment',
    'GET /api/assets/:id/post-trip-inspections',
    'POST /api/assets/:id/post-trip-inspections',
    'PATCH /api/assets/:id/post-trip-inspections/:inspection_id',
    'Post-trip'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing post-trip inspection workflow contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-post-trip-inspection-workflow.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Post-trip inspection workflow documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets post-trip inspection workflow contract passed.'
