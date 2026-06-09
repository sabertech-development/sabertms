$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$ChecklistPath = Join-Path $Root 'docs/assets-release-blockers.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$SourcePath = Join-Path $Root 'backend/src/api/assets.rs'

$Checklist = Get-Content -Raw -LiteralPath $ChecklistPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Source = Get-Content -Raw -LiteralPath $SourcePath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredChecklistTerms = @(
    'Assets Release Blockers',
    'failed tests',
    'missing route docs',
    'broken auth',
    'tenant isolation failure',
    'unsafe migrations',
    'demo data',
    'missing audit',
    'broken permissions',
    'broken export redaction',
    'failed assignment validation',
    'failed smoke checks',
    'Document blockers in a production checklist',
    'Require signoff before deploy',
    'must stay current as asset tasks are completed',
    'engineering owner',
    'security owner',
    'database owner',
    'compliance owner',
    'finance owner',
    'dispatch owner',
    'QA owner',
    'scripts/assets-post-deploy-smoke.ps1',
    'apiroutes.md'
)

$RequiredRouteTerms = @(
    'Asset release blockers are documented in `docs/assets-release-blockers.md`',
    'scripts/assets-release-blockers-check.ps1',
    'asset_release_blockers',
    'failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, failed assignment validation, and failed smoke checks',
    'signoff before deploy',
    'keep blockers current as asset tasks are completed'
)

$RequiredSourceTerms = @(
    'AssetReleaseBlocker',
    'asset_release_blockers',
    'failed_tests',
    'missing_route_docs',
    'broken_auth',
    'tenant_isolation_failure',
    'unsafe_migrations',
    'demo_data',
    'missing_audit',
    'broken_permissions',
    'broken_export_redaction',
    'failed_assignment_validation',
    'failed_smoke_checks',
    'signoff_role',
    'asset_release_blocked'
)

$RequiredScriptTerms = @(
    'docs/assets-release-blockers.md',
    'apiroutes.md',
    'backend/src/api/assets.rs',
    'Assets release blockers contract passed.'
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
        $Missing += "asset release blocker checklist: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredSourceTerms) {
    if ($Source.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend asset release blocker contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "asset release blocker script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenChecklistTerms) {
    if ($Checklist.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden asset release blocker checklist term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Assets release blockers contract passed.'
