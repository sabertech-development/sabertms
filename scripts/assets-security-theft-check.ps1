$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0335_asset_security_theft_workflow.sql',
    'docs/assets-security-theft-workflow.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset security theft workflow file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset security and theft workflow is documented in `docs/assets-security-theft-workflow.md`',
    'asset_security_theft_cases',
    'AssetSecurityTheftCaseRecord',
    'AssetSecurityTheftCaseView',
    'AssetSecurityTheftMutationRequest',
    'validate_asset_security_theft_request',
    'asset_security_theft_case_view',
    'asset_security_theft_audit_event',
    'asset_security_theft_status_updated',
    'asset_security_theft_audit_failed',
    'stolen',
    'suspected theft',
    'recovered',
    'police report',
    'last known location',
    'owner',
    'resolution',
    'sensitive security details',
    'Prevent dispatch while theft state is active',
    'Audit security status changes',
    'GET /api/assets/:id/security-theft',
    'PUT /api/assets/:id/security-theft',
    'Security/Theft'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset security theft workflow contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-security-theft-workflow.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset security theft workflow documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets security theft workflow contract passed.'
