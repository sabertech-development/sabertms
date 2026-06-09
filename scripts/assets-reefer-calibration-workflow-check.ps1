$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-reefer-calibration-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0313_asset_reefer_calibration_workflow.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset reefer calibration workflow is documented in `docs/assets-reefer-calibration-workflow.md`',
    'calibration date, expiration, certificate document, provider, and result',
    'Surface expiring and expired calibration',
    'Put asset on compliance hold when required',
    'Audit calibration updates',
    'asset_reefer_calibrations',
    'AssetReeferCalibrationRecord',
    'AssetReeferCalibrationView',
    'AssetReeferCalibrationResponse',
    'AssetReeferCalibrationUpdateRequest',
    'validate_asset_reefer_calibration_update_request',
    'asset_reefer_calibration_status_label',
    'asset_reefer_calibration_requires_hold',
    'asset_reefer_calibration_audit_event',
    'asset_reefer_calibration_updated',
    'asset_reefer_calibration_audit_failed',
    'GET /api/assets/:id/reefer-calibration',
    'PUT /api/assets/:id/reefer-calibration',
    '/assets?selected_id={asset_id}',
    'Reefer Calibration',
    'Certificate document',
    'Compliance hold',
    'Assets reefer calibration workflow contract passed.'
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
        $Missing += "asset reefer calibration workflow term: $Term"
    }
}

foreach ($Term in @('scripts/assets-reefer-calibration-workflow-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset reefer calibration workflow script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden reefer calibration workflow docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets reefer calibration workflow contract passed.'
