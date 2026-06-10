$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-vendor-shop-linkage.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0318_asset_vendor_shop_linkage.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset vendor and shop management linkage is documented in `docs/assets-vendor-shop-linkage.md`',
    'Link maintenance records to repair vendors and shops',
    'Track vendor contact, location, status, estimate, invoice, and performance',
    'Surface preferred vendors by terminal or asset type',
    'Audit vendor assignment changes',
    'asset_vendor_shop_links',
    'AssetVendorShopLinkRecord',
    'AssetVendorShopLinkView',
    'AssetVendorShopResponse',
    'AssetVendorShopUpdateRequest',
    'validate_asset_vendor_shop_update_request',
    'asset_vendor_shop_status_label',
    'asset_vendor_shop_preference_label',
    'asset_vendor_shop_audit_event',
    'asset_vendor_shop_updated',
    'asset_vendor_shop_audit_failed',
    'GET /api/assets/:id/vendor-shops',
    'PUT /api/assets/:id/vendor-shops',
    '/assets?selected_id={asset_id}',
    'Vendor Shops',
    'Repair vendor',
    'Preferred vendor',
    'Assets vendor and shop linkage contract passed.'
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
        $Missing += "asset vendor and shop linkage term: $Term"
    }
}

foreach ($Term in @('scripts/assets-vendor-shop-linkage-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset vendor and shop linkage script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden vendor and shop linkage docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets vendor and shop linkage contract passed.'
