$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-depreciation-tracking.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0324_asset_depreciation_tracking.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset depreciation tracking is documented in `docs/assets-depreciation-tracking.md`',
    'Track depreciation method, useful life, salvage value, book value when permissioned, and depreciation status',
    'Redact financial values when permission is missing',
    'Link depreciation to asset retirement and disposal',
    'Add tests for redaction',
    'asset_depreciation_profiles',
    'AssetDepreciationProfileRecord',
    'AssetDepreciationProfileView',
    'AssetDepreciationProfileResponse',
    'AssetDepreciationProfileUpdateRequest',
    'validate_asset_depreciation_profile_update_request',
    'asset_depreciation_profile_view',
    'asset_depreciation_retirement_route',
    'asset_depreciation_disposal_route',
    'asset_depreciation_profile_audit_event',
    'asset_depreciation_profile_updated',
    'asset_depreciation_profile_audit_failed',
    'GET /api/assets/:id/depreciation',
    'PUT /api/assets/:id/depreciation',
    '/assets?selected_id={asset_id}',
    'Depreciation',
    'Depreciation method',
    'Useful life',
    'Salvage value',
    'Book value',
    'Depreciation fields restricted',
    'Assets depreciation tracking contract passed.'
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
        $Missing += "asset depreciation tracking term: $Term"
    }
}

foreach ($Term in @('scripts/assets-depreciation-tracking-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset depreciation tracking script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden depreciation docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets depreciation tracking contract passed.'
