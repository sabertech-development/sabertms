$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0386_asset_approval_workflows.sql',
    'docs/assets-approval-workflows.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset approval workflows file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset approval workflows are documented for production in this file',
    'asset_approval_workflows',
    'AssetApprovalWorkflowRecord',
    'AssetApprovalWorkflowView',
    'AssetApprovalWorkflowMutationRequest',
    'validate_asset_approval_workflow_request',
    'asset_approval_workflow_view',
    'asset_approval_workflow_audit_event',
    'asset_approval_workflow_updated',
    'asset_approval_required',
    'retire',
    'restore',
    'assignment_override',
    'compliance_override',
    'maintenance_release',
    'dispatch_hold_override',
    'approved effective',
    'rejection note',
    'GET /api/assets/:id/approvals',
    'PUT /api/assets/:id/approvals',
    'Approvals'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset approval workflows contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-approval-workflows.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset approval workflows documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets approval workflows contract passed.'
