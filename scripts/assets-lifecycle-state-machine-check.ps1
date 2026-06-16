$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0385_asset_lifecycle_state_machine.sql',
    'docs/assets-lifecycle-state-machine.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset lifecycle state machine file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset lifecycle state machine is documented for production in this file',
    'asset_lifecycle_states',
    'AssetLifecycleStateRecord',
    'AssetLifecycleStateView',
    'AssetLifecycleStateMutationRequest',
    'validate_asset_lifecycle_state_request',
    'asset_lifecycle_state_view',
    'asset_lifecycle_state_audit_event',
    'asset_lifecycle_state_transitioned',
    'asset_lifecycle_state_transition_blocked',
    'available',
    'assigned',
    'in_service',
    'out_of_service',
    'maintenance',
    'compliance_hold',
    'dispatch_hold',
    'retired',
    'restored',
    'transition side effects',
    'assignment eligibility',
    'GET /api/assets/:id/lifecycle-state',
    'PUT /api/assets/:id/lifecycle-state',
    'Lifecycle State'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset lifecycle state machine contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-lifecycle-state-machine.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset lifecycle state machine documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets lifecycle state machine contract passed.'
