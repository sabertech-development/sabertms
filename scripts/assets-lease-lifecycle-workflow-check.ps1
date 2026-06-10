$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-lease-lifecycle-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0320_asset_lease_lifecycle_workflow.sql'

$Docs = if (Test-Path -LiteralPath $DocsPath) { Get-Content -Raw -LiteralPath $DocsPath } else { '' }
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = if (Test-Path -LiteralPath $MigrationPath) { Get-Content -Raw -LiteralPath $MigrationPath } else { '' }
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredArtifactTerms = @(
    'Asset lease lifecycle workflow is documented in `docs/assets-lease-lifecycle-workflow.md`',
    'Track lease start, lease end, lessor, return requirements, mileage limits, buyout option, renewal state, and return state',
    'Surface expiring leases',
    'Route lease renewal or return tasks',
    'Audit lease lifecycle changes',
    'asset_lease_lifecycle_states',
    'AssetLeaseLifecycleRecord',
    'AssetLeaseLifecycleView',
    'AssetLeaseLifecycleResponse',
    'AssetLeaseLifecycleUpdateRequest',
    'validate_asset_lease_lifecycle_update_request',
    'asset_lease_lifecycle_status_label',
    'asset_lease_lifecycle_task_route',
    'asset_lease_lifecycle_audit_event',
    'asset_lease_lifecycle_updated',
    'asset_lease_lifecycle_audit_failed',
    'GET /api/assets/:id/lease-lifecycle',
    'PUT /api/assets/:id/lease-lifecycle',
    '/assets?selected_id={asset_id}',
    'Lease Lifecycle',
    'Expiring lease',
    'Renewal task',
    'Return task',
    'Assets lease lifecycle workflow contract passed.'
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
        $Missing += "asset lease lifecycle workflow term: $Term"
    }
}

foreach ($Term in @('scripts/assets-lease-lifecycle-workflow-check.ps1')) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset lease lifecycle workflow script term: $Term"
    }
}

foreach ($Forbidden in @('provider_secret', 'secret=', 'token=', 'authorization:', 'postgres://actual')) {
    if ($Docs.IndexOf($Forbidden, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden lease lifecycle docs term: $Forbidden"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets lease lifecycle workflow contract passed.'
