$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/assets-damage-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0307_asset_damage_reports.sql'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDocTerms = @(
    'Assets Damage Workflow',
    'severity',
    'location on asset',
    'photos',
    'reporter',
    'reported date',
    'owner',
    'repair requirement',
    'maintenance linkage',
    'claim linkage',
    'document linkage',
    'Dispatch Hold',
    'Audit damage updates'
)

$RequiredImplementationTerms = @(
    'AssetDamageReportRecord',
    'AssetDamageListResponse',
    'AssetDamageMutationResponse',
    'AssetDamageCreateRequest',
    'AssetDamageUpdateRequest',
    'asset_damage_reports',
    'validate_asset_damage_create_request',
    'validate_asset_damage_update_request',
    'asset_damage_blocks_dispatch',
    'apply_asset_damage_dispatch_hold',
    'asset_damage_report_audit_event',
    'asset_damage_report_created',
    'asset_damage_report_updated',
    'asset_damage_audit_failed',
    'GET /api/assets/:id/damage',
    'POST /api/assets/:id/damage',
    'PATCH /api/assets/:id/damage/:damage_id',
    'Damage'
)

$RequiredRouteTerms = @(
    'Asset damage workflow is documented in `docs/assets-damage-workflow.md`',
    'scripts/assets-damage-workflow-check.ps1',
    'severity, location on asset, photos, reporter, reported date, owner, repair requirement, maintenance linkage, claim linkage, document linkage, and dispatch-blocking state',
    'asset_damage_reports',
    'dispatch hold',
    'asset_damage_report_audit_event',
    'GET /api/assets/:id/damage',
    'POST /api/assets/:id/damage',
    'PATCH /api/assets/:id/damage/:damage_id',
    '/assets?selected_id={asset_id}'
)

$RequiredScriptTerms = @(
    'docs/assets-damage-workflow.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0307_asset_damage_reports.sql',
    'Assets damage workflow contract passed.'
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
        $Missing += "asset damage docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredImplementationTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0 -and
        $Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset damage implementation: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes damage: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset damage script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset damage docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets damage workflow contract passed.'
