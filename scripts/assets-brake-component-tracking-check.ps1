$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-brake-component-tracking.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0315_asset_brake_component_tracking.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset brake component tracking is documented in `docs/assets-brake-component-tracking.md`',
    'brake inspection date, component state, defect state, repair date, and next due date',
    'Put asset on hold for critical brake defects',
    'Link brake records to inspection documents',
    'Audit brake updates',
    'asset_brake_components',
    'AssetBrakeComponentRecord',
    'AssetBrakeComponentView',
    'AssetBrakeComponentsResponse',
    'AssetBrakeComponentUpdateRequest',
    'validate_asset_brake_component_update_request',
    'asset_brake_component_status_label',
    'asset_brake_component_requires_hold',
    'asset_brake_component_audit_event',
    'asset_brake_component_updated',
    'asset_brake_component_audit_failed',
    'GET /api/assets/:id/brake-components',
    'PUT /api/assets/:id/brake-components',
    '/assets?selected_id={asset_id}',
    'Brake Components',
    'Inspection document',
    'Maintenance hold',
    'Assets brake component tracking contract passed.'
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
        $Missing += "asset brake component tracking term: $Term"
    }
}

foreach ($Term in @('scripts/assets-brake-component-tracking-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset brake component tracking script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden brake component tracking docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets brake component tracking contract passed.'
