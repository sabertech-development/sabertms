$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0388_asset_downtime_reason_codes.sql',
    'docs/assets-downtime-reason-codes.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset downtime reason codes file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset downtime reason codes are documented for production in this file',
    'asset_downtime_reason_codes',
    'AssetDowntimeReasonRecord',
    'AssetDowntimeReasonView',
    'AssetDowntimeReasonMutationRequest',
    'validate_asset_downtime_reason_request',
    'asset_downtime_reason_view',
    'asset_downtime_reason_audit_event',
    'asset_downtime_reason_updated',
    'asset_downtime_reason_required_when_unavailable',
    'maintenance',
    'compliance',
    'accident',
    'damage',
    'telematics',
    'dispatch_hold',
    'yard_hold',
    'unknown',
    'reportable downtime',
    'GET /api/assets/:id/downtime-reason',
    'PUT /api/assets/:id/downtime-reason',
    'Downtime Reason'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset downtime reason codes contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-downtime-reason-codes.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset downtime reason codes documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets downtime reason codes contract passed.'
