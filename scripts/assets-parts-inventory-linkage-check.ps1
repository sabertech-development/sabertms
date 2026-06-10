$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-parts-inventory-linkage.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0317_asset_parts_inventory_linkage.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset parts inventory linkage is documented in `docs/assets-parts-inventory-linkage.md`',
    'Link maintenance issues and repair orders to parts inventory records',
    'requested, allocated, used, returned, and unavailable parts',
    'Surface parts blockers in maintenance',
    'Audit parts usage',
    'asset_parts_inventory_links',
    'AssetPartsInventoryLinkRecord',
    'AssetPartsInventoryLinkView',
    'AssetPartsInventoryResponse',
    'AssetPartsInventoryUpdateRequest',
    'validate_asset_parts_inventory_update_request',
    'asset_parts_inventory_status_label',
    'asset_parts_inventory_has_blocker',
    'asset_parts_inventory_audit_event',
    'asset_parts_inventory_updated',
    'asset_parts_inventory_audit_failed',
    'GET /api/assets/:id/parts-inventory',
    'PUT /api/assets/:id/parts-inventory',
    '/assets?selected_id={asset_id}',
    'Parts Inventory',
    'Repair order',
    'Parts blocker',
    'Assets parts inventory linkage contract passed.'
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
        $Missing += "asset parts inventory linkage term: $Term"
    }
}

foreach ($Term in @('scripts/assets-parts-inventory-linkage-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset parts inventory linkage script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden parts inventory linkage docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets parts inventory linkage contract passed.'
