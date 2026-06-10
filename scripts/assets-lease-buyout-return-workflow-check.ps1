$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-lease-buyout-return-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0320_asset_lease_buyout_return_workflow.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset lease buyout and return workflow is documented in `docs/assets-lease-buyout-return-workflow.md`',
    'Support buyout review, return inspection, return documents, final mileage, damage review, and approval',
    'Require approval before buyout or return completion',
    'Link decisions to documents and audit',
    'Prevent dispatch after completed return',
    'asset_lease_buyout_return_workflows',
    'AssetLeaseBuyoutReturnRecord',
    'AssetLeaseBuyoutReturnView',
    'AssetLeaseBuyoutReturnResponse',
    'AssetLeaseBuyoutReturnUpdateRequest',
    'validate_asset_lease_buyout_return_update_request',
    'asset_lease_buyout_return_status_label',
    'asset_lease_buyout_return_requires_dispatch_block',
    'asset_lease_buyout_return_audit_event',
    'asset_lease_buyout_return_updated',
    'asset_lease_buyout_return_audit_failed',
    'GET /api/assets/:id/lease-buyout-return',
    'PUT /api/assets/:id/lease-buyout-return',
    '/assets?selected_id={asset_id}',
    'Lease Buyout Return',
    'Buyout review',
    'Return inspection',
    'Dispatch blocked',
    'Assets lease buyout and return workflow contract passed.'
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
        $Missing += "asset lease buyout and return workflow term: $Term"
    }
}

foreach ($Term in @('scripts/assets-lease-buyout-return-workflow-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset lease buyout and return workflow script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden lease buyout return docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets lease buyout and return workflow contract passed.'
