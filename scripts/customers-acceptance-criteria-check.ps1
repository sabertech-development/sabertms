$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-acceptance-criteria.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredAreas = @(
    'directory',
    'profile',
    'contacts',
    'locations',
    'billing',
    'documents',
    'service rules',
    'tender rules',
    'contracts',
    'audit',
    'permissions',
    'import',
    'export',
    'monitoring'
)

$RequiredDocTerms = @(
    'Customers Acceptance Criteria',
    'done criteria',
    'measurable evidence',
    'linked tests',
    'production release',
    'review before production release',
    'docs/customers-release-blockers.md',
    'scripts/customers-acceptance-criteria-check.ps1',
    'GET /api/customers',
    'GET /api/customers/:id',
    'POST /api/customers/import/validate',
    'GET /api/customers/export',
    'search_audit_log',
    'redacted_fields'
)

$RequiredRouteDocTerms = @(
    'Customer acceptance criteria are documented in `docs/customers-acceptance-criteria.md`',
    'scripts/customers-acceptance-criteria-check.ps1',
    'customer_acceptance_criteria',
    'directory, profile, contacts, locations, billing, documents, service rules, tender rules, contracts, audit, permissions, import, export, and monitoring',
    'measurable evidence',
    'linked tests',
    'review before production release'
)

$RequiredFrontendTerms = @(
    'CustomerAcceptanceCriterion',
    'customer_acceptance_criteria',
    'done_criteria',
    'measurable_evidence',
    'linked_tests',
    'production_review',
    'customer_acceptance_criteria_contract_covers_required_done_areas'
)

$RequiredScriptTerms = @(
    'docs/customers-acceptance-criteria.md',
    'apiroutes.md',
    'frontend/src/pages/customers.rs',
    'Customers acceptance criteria contract passed.'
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
        $Missing += "customer acceptance criteria docs area: $Area"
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
        $Missing += "customer acceptance criteria docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend customer acceptance criteria contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer acceptance criteria script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden customer acceptance criteria docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers acceptance criteria contract passed.'
