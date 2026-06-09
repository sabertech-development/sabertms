$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-yard-management.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0304_asset_yard_management.sql'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDocTerms = @(
    'Assets Yard Management',
    'yard',
    'parking spot',
    'check-in time',
    'check-out time',
    'yard move status',
    'yard notes',
    'availability',
    'Audit yard moves'
)

$RequiredImplementationTerms = @(
    'AssetYardStateRecord',
    'AssetYardStateResponse',
    'AssetYardStateUpdateRequest',
    'asset_yard_states',
    'parking_spot',
    'checked_in_at',
    'checked_out_at',
    'move_status',
    'yard_notes',
    'asset_yard_move',
    'asset_yard_state_audit_event',
    'asset_yard_state_audit_failed',
    'asset_yard_state_query_failed',
    'asset_yard_state_update_failed',
    'asset_yard_required',
    'invalid_asset_yard_move_status',
    'asset_yard_checkout_requires_checkin',
    'GET /api/assets/:id/yard',
    'PUT /api/assets/:id/yard'
)

$RequiredRouteTerms = @(
    'Asset yard management is documented in `docs/assets-yard-management.md`',
    'scripts/assets-yard-management-check.ps1',
    'yard, parking spot, check-in time, check-out time, yard move status, and yard notes',
    'asset_yard_states',
    'asset_yard_move',
    'asset_yard_state_audit_event',
    'GET /api/assets/:id/yard',
    'PUT /api/assets/:id/yard',
    '/assets?selected_id={asset_id}'
)

$RequiredScriptTerms = @(
    'docs/assets-yard-management.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0304_asset_yard_management.sql',
    'Assets yard management contract passed.'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset yard management docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredImplementationTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset yard management implementation: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes yard management: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset yard management script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset yard management docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets yard management contract passed.'
