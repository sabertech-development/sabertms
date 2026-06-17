$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/assets.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/assets.rs'
$DocPath = Join-Path $Root 'docs/assets-sandbox-record-policy.md'
$RouteGuidePath = Join-Path $Root 'docs/assets-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

foreach ($Path in @($SourcePath, $FrontendPath, $DocPath, $RouteGuidePath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Frontend = Get-Content -LiteralPath $FrontendPath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$RouteGuide = Get-Content -LiteralPath $RouteGuidePath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'asset_sandbox_mark_record',
    'asset_sandbox_default_production_view',
    'asset_sandbox_production_load_block',
    'asset_sandbox_export_block',
    'asset_sandbox_assignment_block',
    'asset_sandbox_maintenance_compliance_block',
    'asset_sandbox_telematics_automation_block',
    'asset_sandbox_audit'
)

$SourceTerms = @(
    'AssetSandboxRecordPolicy',
    'AssetSandboxSummary',
    'asset_sandbox_record_policies',
    'asset_is_sandbox_record',
    'asset_default_production_view_allows_record',
    'asset_sandbox_rows',
    'sandbox_record',
    'test_record',
    'sandbox_reason',
    'sandbox_owner',
    'sandbox_created_at',
    'sandbox_created_by',
    'production_blocked_actions',
    'stable_error',
    'audit_operation',
    'asset_sandbox_record_policy_contract_marks_blocks_hides_and_audits'
) + $Controls

$FrontendTerms = @(
    'AssetSandboxSummary',
    'asset_sandbox_rows',
    'asset_default_production_view_allows_record',
    'sandbox_record',
    'test_record',
    'production_blocked_actions',
    '"Sandbox"',
    'Production record'
)

$DocTerms = @(
    'Assets Sandbox Record Policy',
    'Mark sandbox and test asset records explicitly',
    'Prevent sandbox assets from production loads, exports, assignments, maintenance, compliance, and telematics automations',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'asset_sandbox_reason_required',
    'asset_sandbox_record_blocked',
    'asset_sandbox_default_excludes_record',
    'asset_sandbox_audit_failed',
    'asset_sandbox_record_policy_update',
    'scripts/assets-sandbox-record-policy-check.ps1'
) + $Controls

$RouteTerms = @(
    'Asset sandbox record policy is documented in `docs/assets-sandbox-record-policy.md`',
    'scripts/assets-sandbox-record-policy-check.ps1',
    'AssetSandboxRecordPolicy',
    'AssetSandboxSummary',
    'asset_sandbox_record_policies',
    'asset_is_sandbox_record',
    'asset_default_production_view_allows_record',
    'asset_sandbox_rows',
    'Mark sandbox and test asset records explicitly',
    'Prevent sandbox assets from production loads, exports, assignments, maintenance, compliance, and telematics automations',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'sandbox_record',
    'test_record'
) + $Controls

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Asset sandbox policy source term: $Term" }
}

foreach ($Term in $FrontendTerms) {
    if (-not $Frontend.Contains($Term)) { throw "Missing Asset sandbox policy frontend term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Asset sandbox policy documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Asset sandbox policy route documentation term: $Term" }
}

foreach ($Term in @(
    'docs/assets-sandbox-record-policy.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'frontend/src/pages/assets.rs',
    'Mark sandbox and test asset records explicitly',
    'Prevent sandbox assets from production loads, exports, assignments, maintenance, compliance, and telematics automations',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'Assets sandbox record policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing Asset sandbox policy script term: $Term"
    }
}

$RouteSection = [regex]::Match($Routes, 'Asset sandbox record policy is documented[\s\S]*?This sandbox record policy pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Asset sandbox policy route documentation section.'
}

$RouteGuideMatches = [regex]::Matches($RouteGuide, '`(GET|POST|PATCH|PUT|DELETE) /api/assets[^`]*`')
$AssetRoutes = $RouteGuideMatches | ForEach-Object { $_.Value.Trim('`') } | Select-Object -Unique
if ($AssetRoutes.Count -lt 100) {
    throw "Expected complete Asset API route inventory, found $($AssetRoutes.Count) routes"
}

foreach ($Route in $AssetRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "missing Asset API route in apiroutes sandbox policy section: $Route"
    }
}

Write-Output "Assets sandbox record policy contract passed; route_count=$($AssetRoutes.Count)"
