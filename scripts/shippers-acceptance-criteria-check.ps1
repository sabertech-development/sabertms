$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-acceptance-criteria.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredAreas = @(
    'directory',
    'profile',
    'linked customers',
    'pickup locations',
    'contacts',
    'pickup rules',
    'appointments',
    'access',
    'commodity rules',
    'documents',
    'load defaults',
    'pickup history',
    'performance',
    'permissions',
    'import',
    'export',
    'monitoring'
)

$RequiredRoutes = @(
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/export',
    'POST /api/shippers/import',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id',
    'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences',
    'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins',
    'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups',
    'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality',
    'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block',
    'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete',
    'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates',
    'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge',
    'GET /api/shippers/:id/tasks',
    'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules',
    'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules',
    'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules',
    'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions',
    'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules',
    'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules',
    'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements',
    'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents',
    'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults',
    'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules',
    'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

$RequiredDocTerms = @(
    'Shippers Acceptance Criteria',
    'done criteria',
    'measurable evidence',
    'linked tests',
    'production release',
    'review before production release',
    'docs/shippers-release-blockers.md',
    'docs/shippers-acceptance-criteria.md',
    'scripts/shippers-acceptance-criteria-check.ps1',
    'GET /api/shippers',
    'GET /api/shippers/:id',
    'GET /api/shippers/:id/performance',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/export',
    'shipper_export',
    'shipper_import',
    'redacted_fields',
    'pickup rule'
)

$RequiredRouteDocTerms = @(
    'Shipper acceptance criteria are documented in `docs/shippers-acceptance-criteria.md`',
    'scripts/shippers-acceptance-criteria-check.ps1',
    'shipper_acceptance_criteria',
    'directory, profile, linked customers, pickup locations, contacts, pickup rules, appointments, access, commodity rules, documents, load defaults, pickup history, performance, permissions, import, export, and monitoring',
    'measurable evidence',
    'linked tests',
    'review before production release',
    'Shippers acceptance criteria contract passed.'
)

$RequiredFrontendTerms = @(
    'ShipperAcceptanceCriterion',
    'shipper_acceptance_criteria',
    'done_criteria',
    'measurable_evidence',
    'linked_tests',
    'production_review',
    'shipper_acceptance_criteria_contract_covers_required_areas_routes_and_release_review'
)

$RequiredScriptTerms = @(
    'docs/shippers-acceptance-criteria.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Shippers acceptance criteria contract passed.'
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
        $Missing += "shipper acceptance criteria docs area: $Area"
    }
    if ($RouteDocs.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes acceptance criteria area: $Area"
    }
    if ($Frontend.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend acceptance criteria area: $Area"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper acceptance criteria docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes acceptance criteria route: $Route"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper acceptance criteria docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend shipper acceptance criteria contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper acceptance criteria script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden shipper acceptance criteria docs term: $Fragment"
    }
}

if ($RequiredAreas.Count -ne 17) {
    $Missing += "shipper acceptance criteria area count: $($RequiredAreas.Count)"
}

if ($RequiredRoutes.Count -ne 59) {
    $Missing += "shipper acceptance criteria route count: $($RequiredRoutes.Count)"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers acceptance criteria contract passed.'
