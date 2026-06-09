$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-acceptance-criteria.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredAreas = @(
    'directory',
    'profile',
    'address/geocode',
    'contacts',
    'hours',
    'calendar',
    'appointments',
    'access',
    'geofence',
    'linked customers',
    'linked carriers',
    'documents',
    'permissions',
    'import',
    'export',
    'monitoring'
)

$RequiredRoutes = @(
    '/locations',
    '/locations/:location_id',
    '/locations?selected_id={location_id}',
    'GET /api/locations?q={query}&limit={limit}',
    'POST /api/locations',
    'GET /api/locations/export',
    'POST /api/locations/import',
    'POST /api/locations/import/validate',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags',
    'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block',
    'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore',
    'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive',
    'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore',
    'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks',
    'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review',
    'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers',
    'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers',
    'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history',
    'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents',
    'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions',
    'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts',
    'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id',
    'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours',
    'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar',
    'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules',
    'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence',
    'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

$RequiredDocTerms = @(
    'Locations Acceptance Criteria',
    'done criteria',
    'measurable evidence',
    'linked tests',
    'production release',
    'review before production release',
    'docs/locations-release-blockers.md',
    'scripts/locations-acceptance-criteria-check.ps1',
    'GET /api/locations?q={query}&limit={limit}',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'GET /api/locations/:id/contacts',
    'GET /api/locations/:id/hours',
    'GET /api/locations/:id/calendar',
    'GET /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'GET /api/locations/:id/geofence',
    'GET /api/locations/:id/customers',
    'GET /api/locations/:id/carriers',
    'GET /api/locations/:id/documents',
    'POST /api/locations/import/validate',
    'GET /api/locations/export',
    'redacted_fields',
    'geocode confidence',
    'geofence confidence'
)

$RequiredRouteDocTerms = @(
    'Location acceptance criteria are documented in `docs/locations-acceptance-criteria.md`',
    'scripts/locations-acceptance-criteria-check.ps1',
    'location_acceptance_criteria',
    'directory, profile, address/geocode, contacts, hours, calendar, appointments, access, geofence, linked customers, linked carriers, documents, permissions, import, export, and monitoring',
    'measurable evidence',
    'linked tests',
    'review before production release'
)

$RequiredBackendTerms = @(
    'LocationAcceptanceCriterion',
    'location_acceptance_criteria',
    'done_criteria',
    'measurable_evidence',
    'linked_tests',
    'production_review',
    'location_acceptance_criteria_contract_covers_required_done_areas'
)

$RequiredScriptTerms = @(
    'docs/locations-acceptance-criteria.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Locations acceptance criteria contract passed.'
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
        $Missing += "location acceptance criteria docs area: $Area"
    }
    if ($RouteDocs.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes acceptance criteria area: $Area"
    }
    if ($Backend.IndexOf($Area, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend acceptance criteria area: $Area"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "location acceptance criteria docs route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) {
        $Missing += "apiroutes route: $Route"
    }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "location acceptance criteria docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend location acceptance criteria contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "location acceptance criteria script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden location acceptance criteria docs term: $Fragment"
    }
}

if ($RequiredAreas.Count -ne 16) {
    $Missing += "location acceptance criteria area count: $($RequiredAreas.Count)"
}
if ($RequiredRoutes.Count -ne 54) {
    $Missing += "location acceptance criteria route count: $($RequiredRoutes.Count)"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations acceptance criteria contract passed.'
