$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-warranty-tracking.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0318_asset_warranty_tracking.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset warranty tracking is documented in `docs/assets-warranty-tracking.md`',
    'Track warranty provider, coverage type, start date, expiration date, mileage or hour limits, claim number, and claim status',
    'Surface warranty eligibility on maintenance issues',
    'Link warranty documents',
    'Audit warranty changes',
    'asset_warranty_links',
    'AssetWarrantyRecord',
    'AssetWarrantyView',
    'AssetWarrantyResponse',
    'AssetWarrantyUpdateRequest',
    'validate_asset_warranty_update_request',
    'asset_warranty_status_label',
    'asset_warranty_eligibility_label',
    'asset_warranty_audit_event',
    'asset_warranty_updated',
    'asset_warranty_audit_failed',
    'GET /api/assets/:id/warranties',
    'PUT /api/assets/:id/warranties',
    '/assets?selected_id={asset_id}',
    'Warranties',
    'Warranty eligibility',
    'Warranty document',
    'Assets warranty tracking contract passed.'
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
        $Missing += "asset warranty tracking term: $Term"
    }
}

foreach ($Term in @('scripts/assets-warranty-tracking-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset warranty tracking script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden warranty tracking docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets warranty tracking contract passed.'
