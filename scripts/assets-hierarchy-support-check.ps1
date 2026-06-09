$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-hierarchy-support.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0303_asset_hierarchy_support.sql'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDocTerms = @(
    'Assets Hierarchy Support',
    'tractor-trailer pairing',
    'container-chassis pairing',
    'dolly relationships',
    'parent-child equipment records',
    'Hierarchy',
    'circular relationships',
    'Audit hierarchy changes'
)

$RequiredImplementationTerms = @(
    'asset_hierarchy_relationships',
    'tractor_trailer',
    'container_chassis',
    'dolly',
    'parent_child',
    'prevent_asset_hierarchy_cycle',
    'asset_hierarchy_cycle_guard',
    'asset_hierarchy_would_create_cycle',
    'validate_asset_hierarchy_update_request',
    'asset_hierarchy_query_failed',
    'asset_hierarchy_cycle_detected',
    'asset_hierarchy_update',
    'asset_hierarchy_audit_event',
    'asset_hierarchy_audit_failed',
    'GET /api/assets/:id',
    'GET /api/assets/:id/hierarchy',
    'PUT /api/assets/:id/hierarchy'
)

$RequiredRouteTerms = @(
    'Asset hierarchy support is documented in `docs/assets-hierarchy-support.md`',
    'scripts/assets-hierarchy-support-check.ps1',
    'tractor-trailer pairing, container-chassis pairing, dolly relationships, and parent-child equipment records',
    'asset_hierarchy_relationships',
    'asset_hierarchy_would_create_cycle',
    'prevent_asset_hierarchy_cycle',
    'GET /api/assets/:id',
    'GET /api/assets/:id/hierarchy',
    'PUT /api/assets/:id/hierarchy',
    '/assets?selected_id={asset_id}'
)

$RequiredScriptTerms = @(
    'docs/assets-hierarchy-support.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0303_asset_hierarchy_support.sql',
    'Assets hierarchy support contract passed.'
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
        $Missing += "asset hierarchy docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredImplementationTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset hierarchy implementation: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes hierarchy support: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset hierarchy script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset hierarchy docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets hierarchy support contract passed.'
