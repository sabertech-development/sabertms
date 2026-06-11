$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-accounting-linkage.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0323_asset_accounting_linkage.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset accounting linkage is documented in `docs/assets-accounting-linkage.md`',
    'Store accounting asset id, depreciation group, cost center, acquisition date, disposal date, and financial owner',
    'Permission-gate accounting fields',
    'Link asset state to accounting exports where applicable',
    'Audit accounting linkage changes',
    'asset_accounting_links',
    'AssetAccountingLinkageRecord',
    'AssetAccountingLinkageView',
    'AssetAccountingLinkageResponse',
    'AssetAccountingLinkageUpdateRequest',
    'validate_asset_accounting_linkage_update_request',
    'asset_accounting_linkage_view',
    'asset_accounting_export_route',
    'asset_accounting_linkage_audit_event',
    'asset_accounting_linkage_updated',
    'asset_accounting_linkage_audit_failed',
    'GET /api/assets/:id/accounting-linkage',
    'PUT /api/assets/:id/accounting-linkage',
    '/assets?selected_id={asset_id}',
    'Accounting Linkage',
    'Accounting asset id',
    'Depreciation group',
    'Cost center',
    'Financial owner',
    'Accounting fields restricted',
    'Assets accounting linkage contract passed.'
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
        $Missing += "asset accounting linkage term: $Term"
    }
}

foreach ($Term in @('scripts/assets-accounting-linkage-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset accounting linkage script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden accounting linkage docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets accounting linkage contract passed.'
