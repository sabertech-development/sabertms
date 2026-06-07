$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/carriers-acceptance-criteria.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/carriers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredAreas = @(
    'directory',
    'profile',
    'contacts',
    'compliance',
    'insurance',
    'documents',
    'lanes',
    'equipment',
    'performance',
    'rates',
    'onboarding',
    'permissions',
    'import',
    'export',
    'monitoring'
)

$RequiredDocTerms = @(
    'Carriers Acceptance Criteria',
    'done criteria',
    'measurable evidence',
    'linked tests',
    'production release',
    'review before production release',
    'docs/carriers-release-blockers.md',
    'scripts/carriers-acceptance-criteria-check.ps1',
    'GET /api/carriers',
    'GET /api/carriers/:id',
    'GET /api/carriers/:id/performance',
    'POST /api/carriers/import/validate',
    'GET /api/carriers/export',
    'carrier_export',
    'carrier_import',
    'redacted_fields',
    'assignment eligibility'
)

$RequiredRouteDocTerms = @(
    'Carrier acceptance criteria are documented in `docs/carriers-acceptance-criteria.md`',
    'scripts/carriers-acceptance-criteria-check.ps1',
    'carrier_acceptance_criteria',
    'directory, profile, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, permissions, import, export, and monitoring',
    'measurable evidence',
    'linked tests',
    'review before production release'
)

$RequiredFrontendTerms = @(
    'CarrierAcceptanceCriterion',
    'carrier_acceptance_criteria',
    'done_criteria',
    'measurable_evidence',
    'linked_tests',
    'production_review',
    'carrier_acceptance_criteria_contract_covers_required_done_areas'
)

$RequiredScriptTerms = @(
    'docs/carriers-acceptance-criteria.md',
    'apiroutes.md',
    'frontend/src/pages/carriers.rs',
    'Carriers acceptance criteria contract passed.'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Area in $RequiredAreas) {
    if ($Docs.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier acceptance criteria docs area: $Area"
    }
    if ($RouteDocs.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes acceptance criteria area: $Area"
    }
    if ($Frontend.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend acceptance criteria area: $Area"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier acceptance criteria docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend carrier acceptance criteria contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "carrier acceptance criteria script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden carrier acceptance criteria docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Carriers acceptance criteria contract passed.'
