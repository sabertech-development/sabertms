$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-reefer-temperature-history.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0311_asset_reefer_temperature_history.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset reefer temperature history is documented in `docs/assets-reefer-temperature-history.md`',
    'temperature readings, setpoint, source, timestamp, probe, and alarm state',
    'recent temperature history in the inspector',
    'Link temperature exceptions to Tracking and Tasks',
    'asset_reefer_temperature_readings',
    'AssetReeferTemperatureReadingRecord',
    'AssetReeferTemperatureReadingView',
    'AssetReeferTemperatureHistoryResponse',
    'AssetReeferTemperatureReadingCreateRequest',
    'validate_asset_reefer_temperature_reading_create_request',
    'asset_reefer_temperature_state_label',
    'asset_reefer_temperature_history_audit_event',
    'asset_reefer_temperature_reading_created',
    'asset_reefer_temperature_audit_failed',
    'GET /api/assets/:id/reefer-temperature-history',
    'POST /api/assets/:id/reefer-temperature-history',
    '/assets?selected_id={asset_id}',
    'Reefer Temperature',
    'Tracking route',
    'Tasks route',
    'Assets reefer temperature history contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredArtifactTerms) {
    if (
        $Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0
    ) {
        $Missing += "asset reefer temperature history term: $Term"
    }
}

foreach ($Term in @('scripts/assets-reefer-temperature-history-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset reefer temperature history script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden reefer temperature history docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets reefer temperature history contract passed.'
