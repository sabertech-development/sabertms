$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$ChecklistPath = Join-Path $Root 'docs/shippers-release-blockers.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Checklist = Get-Content -Raw -LiteralPath $ChecklistPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredChecklistTerms = @(
    'Shippers Release Blockers',
    'failed tests',
    'missing route docs',
    'broken auth',
    'tenant isolation failure',
    'unsafe migrations',
    'demo data',
    'missing audit',
    'broken permissions',
    'broken export redaction',
    'invalid pickup rule behavior',
    'failed smoke checks',
    'Document blockers in a production checklist',
    'Require signoff before deploy',
    'must stay current as shipper tasks are completed',
    'engineering owner',
    'security owner',
    'database owner',
    'compliance owner',
    'finance owner',
    'dispatch owner',
    'warehouse owner',
    'QA owner',
    'scripts/shippers-post-deploy-smoke.ps1',
    'apiroutes.md'
)

$RequiredRouteTerms = @(
    'Shipper release blockers are documented in `docs/shippers-release-blockers.md`',
    'scripts/shippers-release-blockers-check.ps1',
    'shipper_release_blockers',
    'failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, invalid pickup rule behavior, and failed smoke checks',
    'signoff before deploy',
    'keep blockers current as shipper tasks are completed'
)

$RequiredFrontendTerms = @(
    'ShipperReleaseBlocker',
    'shipper_release_blockers',
    'failed_tests',
    'missing_route_docs',
    'broken_auth',
    'tenant_isolation_failure',
    'unsafe_migrations',
    'demo_data',
    'missing_audit',
    'broken_permissions',
    'broken_export_redaction',
    'invalid_pickup_rule_behavior',
    'failed_smoke_checks',
    'signoff_role'
)

$RequiredScriptTerms = @(
    'docs/shippers-release-blockers.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Shippers release blockers contract passed.'
)

$ForbiddenChecklistTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredChecklistTerms) {
    if ($Checklist.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper release blocker checklist: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend shipper release blocker contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper release blocker script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenChecklistTerms) {
    if ($Checklist.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden shipper release blocker checklist term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers release blockers contract passed.'
