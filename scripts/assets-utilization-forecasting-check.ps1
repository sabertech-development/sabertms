$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0333_asset_utilization_forecasting.sql',
    'docs/assets-utilization-forecasting.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset utilization forecasting file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset utilization forecasting is documented in `docs/assets-utilization-forecasting.md`',
    'asset_utilization_forecasts',
    'AssetUtilizationForecastRecord',
    'AssetUtilizationForecastView',
    'AssetUtilizationForecastMutationRequest',
    'validate_asset_utilization_forecast_request',
    'calculate_asset_utilization_forecast',
    'asset_utilization_forecast_audit_event',
    'asset_utilization_forecast_updated',
    'asset_utilization_forecast_audit_failed',
    'current load',
    'planned load',
    'maintenance schedule',
    'reservations',
    'compliance expirations',
    'forecasted availability date',
    'forecast blockers',
    'forecast calculation',
    'GET /api/assets/:id/utilization-forecast',
    'PUT /api/assets/:id/utilization-forecast',
    'Utilization Forecast'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset utilization forecasting contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-utilization-forecasting.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset utilization forecasting documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets utilization forecasting contract passed.'
