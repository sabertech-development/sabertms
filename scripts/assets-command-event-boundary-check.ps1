$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0387_asset_command_event_boundary.sql',
    'docs/assets-command-event-boundary.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset command/event boundary file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset command/event boundary rules are documented for production in this file',
    'asset_command_event_boundaries',
    'AssetCommandEventBoundaryRecord',
    'AssetCommandEventBoundaryView',
    'AssetCommandEventBoundaryMutationRequest',
    'validate_asset_command_event_boundary_request',
    'asset_command_event_boundary_view',
    'asset_command_event_boundary_audit_event',
    'asset_command_event_boundary_updated',
    'asset_boundary_violation_blocked',
    'command route',
    'event name',
    'append-only',
    'read-model-only',
    'command owns event',
    'command/event ownership',
    'GET /api/assets/:id/command-event-boundary',
    'PUT /api/assets/:id/command-event-boundary',
    'Command/Event Boundary'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset command/event boundary contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-command-event-boundary.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset command/event boundary documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets command/event boundary contract passed.'
