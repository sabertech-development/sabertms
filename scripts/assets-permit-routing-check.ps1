$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0382_asset_permit_routing.sql',
    'docs/assets-permit-routing.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset permit routing file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset permit routing is documented in `docs/assets-permit-routing.md`',
    'asset_permit_routing_rules',
    'AssetPermitRoutingRuleRecord',
    'AssetPermitRoutingRuleView',
    'AssetPermitRoutingRuleMutationRequest',
    'validate_asset_permit_routing_rule_request',
    'asset_permit_routing_rule_view',
    'asset_permit_routing_audit_event',
    'asset_permit_routing_updated',
    'asset_permit_routing_audit_failed',
    'asset type',
    'lane',
    'state',
    'jurisdiction',
    'commodity',
    'size',
    'weight',
    'missing permit blockers',
    'permit documents',
    'permit matching',
    'GET /api/assets/:id/permit-routing',
    'PUT /api/assets/:id/permit-routing',
    'Permit Routing'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset permit routing contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-permit-routing.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset permit routing documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets permit routing contract passed.'
