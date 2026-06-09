$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-tire-component-tracking.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0314_asset_tire_component_tracking.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset tire component tracking is documented in `docs/assets-tire-component-tracking.md`',
    'tire position, serial, install date, tread depth, pressure, inspection date, and replacement state',
    'Surface tire defects and overdue inspections',
    'Link tire issues to maintenance',
    'Audit tire component changes',
    'asset_tire_components',
    'AssetTireComponentRecord',
    'AssetTireComponentView',
    'AssetTireComponentsResponse',
    'AssetTireComponentUpdateRequest',
    'validate_asset_tire_component_update_request',
    'asset_tire_component_status_label',
    'asset_tire_component_requires_maintenance',
    'asset_tire_component_audit_event',
    'asset_tire_component_updated',
    'asset_tire_component_audit_failed',
    'GET /api/assets/:id/tire-components',
    'PUT /api/assets/:id/tire-components',
    '/assets?selected_id={asset_id}',
    'Tire Components',
    'Tread depth',
    'Maintenance issue',
    'Assets tire component tracking contract passed.'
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
        $Missing += "asset tire component tracking term: $Term"
    }
}

foreach ($Term in @('scripts/assets-tire-component-tracking-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset tire component tracking script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden tire component tracking docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets tire component tracking contract passed.'
