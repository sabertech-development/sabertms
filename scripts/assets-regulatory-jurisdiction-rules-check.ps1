$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot

$Files = @(
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'backend/migrations/0342_asset_regulatory_jurisdiction_rules.sql',
    'docs/assets-regulatory-jurisdiction-rules.md',
    'docs/assets-route-documentation.md',
    'docs/assets-acceptance-criteria.md',
    'apiroutes.md'
)

foreach ($File in $Files) {
    $Path = Join-Path $RepoRoot $File
    if (-not (Test-Path $Path)) {
        throw "Missing required asset regulatory jurisdiction rules file: $File"
    }
}

$Combined = ($Files | ForEach-Object {
    Get-Content -Raw -Path (Join-Path $RepoRoot $_)
}) -join "`n"

$RequiredTerms = @(
    'Asset regulatory jurisdiction rules are documented in `docs/assets-regulatory-jurisdiction-rules.md`',
    'asset_regulatory_jurisdiction_rules',
    'AssetRegulatoryJurisdictionRuleRecord',
    'AssetRegulatoryJurisdictionRuleView',
    'AssetRegulatoryJurisdictionRuleMutationRequest',
    'validate_asset_regulatory_jurisdiction_rule_request',
    'asset_regulatory_jurisdiction_rule_view',
    'asset_regulatory_jurisdiction_audit_event',
    'asset_regulatory_jurisdiction_updated',
    'asset_regulatory_jurisdiction_audit_failed',
    'asset type',
    'operating region',
    'permit type',
    'inspection rule',
    'compliance document',
    'jurisdiction blockers',
    'assignment',
    'missing permits',
    'expired requirements',
    'jurisdiction matching',
    'GET /api/assets/:id/jurisdiction-rules',
    'PUT /api/assets/:id/jurisdiction-rules',
    'Jurisdiction Rules'
)

foreach ($Term in $RequiredTerms) {
    if (-not $Combined.Contains($Term)) {
        throw "Missing asset regulatory jurisdiction rules contract term: $Term"
    }
}

$Docs = Get-Content -Raw -Path (Join-Path $RepoRoot 'docs/assets-regulatory-jurisdiction-rules.md')
foreach ($Forbidden in @('IBM deployment route', 'STLoads mutation route', 'build step', 'commit', 'git push')) {
    if (-not $Docs.Contains("adds no $Forbidden")) {
        throw "Asset regulatory jurisdiction rules documentation must explicitly state it adds no $Forbidden."
    }
}

Write-Host 'Assets regulatory jurisdiction rules contract passed.'
