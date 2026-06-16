$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0389_asset_stale_data_review.sql',
    'docs/assets-stale-data-review.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset stale data review file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset stale data review cycle is documented in `docs/assets-stale-data-review.md`',
    'asset_stale_data_reviews',
    'AssetStaleDataReviewRecord',
    'AssetStaleDataReviewView',
    'AssetStaleDataReviewMutationRequest',
    'validate_asset_stale_data_review_request',
    'asset_stale_data_review_view',
    'asset_stale_data_review_audit_event',
    'asset_stale_data_review_updated',
    'asset_stale_data_review_audit_failed',
    'profile',
    'ownership',
    'compliance',
    'maintenance schedule',
    'maintenance_schedule',
    'telematics profile',
    'telematics_profile',
    'terminal',
    'stale data review tasks',
    'review completion',
    'next review date',
    'review outcomes',
    'GET /api/assets/:id/stale-data-review',
    'PUT /api/assets/:id/stale-data-review',
    'Stale Review',
    'asset_stale_data_review_cycle_contract_flags_unreviewed_sections_routes_tasks_and_completion'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset stale data review contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-stale-data-review.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset stale data review documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets stale data review contract passed.'
