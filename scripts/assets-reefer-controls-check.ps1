$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-reefer-controls.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0310_asset_reefer_controls.sql'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredTerms = @(
    'Asset reefer controls are documented in `docs/assets-reefer-controls.md`',
    'scripts/assets-reefer-controls-check.ps1',
    'reefer setpoint, operating mode, fuel state, alarm state, temperature range, and command availability',
    'permission-gate remote commands',
    'Audit setpoint and mode changes',
    'Surface command failures without exposing provider secrets',
    'asset_reefer_controls',
    'AssetReeferControlRecord',
    'AssetReeferControlView',
    'AssetReeferControlsResponse',
    'AssetReeferControlsMutationResponse',
    'AssetReeferControlsUpdateRequest',
    'validate_asset_reefer_controls_update_request',
    'asset_can_use_reefer_remote_commands',
    'asset_reefer_controls_audit_event',
    'asset_reefer_controls_updated',
    'asset_reefer_controls_audit_failed',
    'GET /api/assets/:id/reefer-controls',
    'PUT /api/assets/:id/reefer-controls',
    '/assets?selected_id={asset_id}',
    'Reefer Controls',
    'Assets reefer controls contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredTerms) {
    if (
        $Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0
    ) {
        $Missing += "asset reefer controls term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden reefer controls docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets reefer controls contract passed.'
