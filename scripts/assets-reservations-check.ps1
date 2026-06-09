$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-reservations.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0305_asset_reservations.sql'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDocTerms = @(
    'Assets Reservations',
    'future loads',
    'customers',
    'drivers',
    'carriers',
    'maintenance windows',
    'conflict',
    'Reservations',
    'Audit reservation lifecycle'
)

$RequiredImplementationTerms = @(
    'AssetReservationRecord',
    'AssetReservationListResponse',
    'AssetReservationMutationResponse',
    'AssetReservationCreateRequest',
    'AssetReservationUpdateRequest',
    'asset_reservations',
    'asset_reservation_conflict_exists',
    'asset_reservation_audit_event',
    'asset_reservation_created',
    'asset_reservation_updated',
    'asset_reservation_conflict',
    'asset_reservation_audit_failed',
    'GET /api/assets/:id/reservations',
    'POST /api/assets/:id/reservations',
    'PATCH /api/assets/:id/reservations/:reservation_id'
)

$RequiredRouteTerms = @(
    'Asset reservations are documented in `docs/assets-reservations.md`',
    'scripts/assets-reservations-check.ps1',
    'future loads, customers, drivers, carriers, or maintenance windows',
    'asset_reservations',
    'asset_reservation_conflict_exists',
    'asset_reservation_audit_event',
    'GET /api/assets/:id/reservations',
    'POST /api/assets/:id/reservations',
    'PATCH /api/assets/:id/reservations/:reservation_id',
    '/assets?selected_id={asset_id}'
)

$RequiredScriptTerms = @(
    'docs/assets-reservations.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0305_asset_reservations.sql',
    'Assets reservations contract passed.'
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
        $Missing += "asset reservations docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredImplementationTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset reservations implementation: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes reservations: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset reservations script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset reservations docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets reservations contract passed.'
