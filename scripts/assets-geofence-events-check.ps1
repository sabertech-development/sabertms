$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0332_asset_geofence_events.sql',
    'docs/assets-geofence-events.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset geofence events file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset geofence events are documented in `docs/assets-geofence-events.md`',
    'asset_geofence_events',
    'AssetGeofenceEventRecord',
    'AssetGeofenceEventView',
    'AssetGeofenceEventMutationRequest',
    'validate_asset_geofence_event_request',
    'asset_geofence_event_audit_event',
    'asset_geofence_event_recorded',
    'asset_geofence_event_duplicate_suppressed',
    'asset_geofence_event_audit_failed',
    'yard entry',
    'yard exit',
    'customer facility arrival',
    'customer facility departure',
    'shop arrival',
    'shop departure',
    'availability',
    'assignments',
    'tracking',
    'Suppress duplicate geofence events',
    'geofence event classification',
    'GET /api/assets/:id/geofence-events',
    'POST /api/assets/:id/geofence-events',
    'Geofence Events'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset geofence events contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-geofence-events.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset geofence events documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets geofence events contract passed.'
