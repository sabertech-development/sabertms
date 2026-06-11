$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0334_asset_replacement_planning.sql',
    'docs/assets-replacement-planning.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset replacement planning file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset replacement planning is documented in `docs/assets-replacement-planning.md`',
    'asset_replacement_plans',
    'AssetReplacementPlanRecord',
    'AssetReplacementPlanView',
    'AssetReplacementPlanMutationRequest',
    'validate_asset_replacement_plan_request',
    'asset_replacement_plan_view',
    'asset_replacement_plan_task_route',
    'asset_replacement_plan_audit_event',
    'asset_replacement_plan_updated',
    'asset_replacement_plan_audit_failed',
    'age',
    'mileage',
    'maintenance cost',
    'downtime',
    'utilization',
    'lease expiration',
    'replacement recommendation',
    'financial recommendation values',
    'Tasks',
    'Audit planning decisions',
    'GET /api/assets/:id/replacement-planning',
    'PUT /api/assets/:id/replacement-planning',
    'Replacement Planning'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset replacement planning contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-replacement-planning.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset replacement planning documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets replacement planning contract passed.'
