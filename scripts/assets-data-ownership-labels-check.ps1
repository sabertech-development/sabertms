$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0400_asset_data_ownership_labels.sql',
    'docs/assets-data-ownership-labels.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset data ownership labels file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset data ownership labels are documented in `docs/assets-data-ownership-labels.md`',
    'asset_data_ownership_labels',
    'AssetDataOwnershipLabelRecord',
    'AssetDataOwnershipLabelView',
    'AssetDataOwnershipLabelsMutationRequest',
    'validate_asset_data_ownership_labels_request',
    'asset_data_ownership_label_view',
    'asset_data_ownership_labels_audit_event',
    'asset_data_ownership_labels_updated',
    'asset_data_ownership_labels_audit_failed',
    'accountable owner group',
    'task_route',
    'approval_route',
    'data_quality_route',
    'audit_scope',
    'tasks',
    'approvals',
    'data quality issues',
    'audit',
    'GET /api/assets/:id/ownership-labels',
    'PUT /api/assets/:id/ownership-labels',
    'Ownership Labels',
    'asset_data_ownership_labels_contract_routes_tasks_approvals_data_quality_and_audit'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset data ownership labels contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-data-ownership-labels.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset data ownership labels documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets data ownership labels contract passed.'
