$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$ChecklistPath = Join-Path $Root 'docs/carriers-release-blockers.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Checklist = Get-Content -Raw -LiteralPath $ChecklistPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredChecklistTerms = @(
    'Carriers Release Blockers',
    'failed tests',
    'missing route docs',
    'broken auth',
    'tenant isolation failure',
    'unsafe migrations',
    'demo data',
    'missing audit',
    'broken permissions',
    'broken export redaction',
    'broken assignment eligibility',
    'failed smoke checks',
    'Document blockers in a production checklist',
    'Require signoff before deploy',
    'must stay current as carrier tasks are completed',
    'engineering owner',
    'security owner',
    'database owner',
    'compliance owner',
    'finance owner',
    'dispatch owner',
    'QA owner',
    'scripts/carriers-post-deploy-smoke.ps1',
    'apiroutes.md'
)

$RequiredRouteTerms = @(
    'Carrier release blockers are documented in `docs/carriers-release-blockers.md`',
    'scripts/carriers-release-blockers-check.ps1',
    'carrier_release_blockers',
    'failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, broken assignment eligibility, and failed smoke checks',
    'signoff before deploy',
    'keep blockers current as carrier tasks are completed'
)

$RequiredFrontendTerms = @(
    'CarrierReleaseBlocker',
    'carrier_release_blockers',
    'failed_tests',
    'missing_route_docs',
    'broken_auth',
    'tenant_isolation_failure',
    'unsafe_migrations',
    'demo_data',
    'missing_audit',
    'broken_permissions',
    'broken_export_redaction',
    'broken_assignment_eligibility',
    'failed_smoke_checks',
    'signoff_role'
)

$RequiredScriptTerms = @(
    'docs/carriers-release-blockers.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers release blockers contract passed.'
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
        $Missing += "carrier release blocker checklist: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend carrier release blocker contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier release blocker script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenChecklistTerms) {
    if ($Checklist.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden carrier release blocker checklist term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers release blockers contract passed.'
