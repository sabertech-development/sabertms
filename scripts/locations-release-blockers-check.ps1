$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$ChecklistPath = Join-Path $Root 'docs/locations-release-blockers.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Checklist = Get-Content -Raw -LiteralPath $ChecklistPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$FullLocationRoutes = @(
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

$RequiredChecklistTerms = @(
    'Locations Release Blockers',
    'failed tests',
    'missing route docs',
    'broken auth',
    'tenant isolation failure',
    'unsafe migrations',
    'demo data',
    'missing audit',
    'broken permissions',
    'broken export redaction',
    'invalid geocode behavior',
    'failed smoke checks',
    'Document blockers in a production checklist',
    'Require signoff before deploy',
    'must stay current as location tasks are completed',
    'engineering owner',
    'security owner',
    'database owner',
    'compliance owner',
    'finance owner',
    'integration owner',
    'operations owner',
    'QA owner',
    'scripts/locations-post-deploy-smoke.ps1',
    'apiroutes.md'
) + $FullLocationRoutes

$RequiredRouteTerms = @(
    'Location release blockers are documented in `docs/locations-release-blockers.md`',
    'scripts/locations-release-blockers-check.ps1',
    'location_release_blockers',
    'failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, invalid geocode behavior, and failed smoke checks',
    'signoff before deploy',
    'keep blockers current as location tasks are completed'
) + $FullLocationRoutes

$RequiredBackendTerms = @(
    'LocationReleaseBlocker',
    'location_release_blockers',
    'failed_tests',
    'missing_route_docs',
    'broken_auth',
    'tenant_isolation_failure',
    'unsafe_migrations',
    'demo_data',
    'missing_audit',
    'broken_permissions',
    'broken_export_redaction',
    'invalid_geocode_behavior',
    'failed_smoke_checks',
    'signoff_role'
)

$RequiredScriptTerms = @(
    'docs/locations-release-blockers.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Locations release blockers contract passed.'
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
        $Missing += "location release blocker checklist: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend location release blocker contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "location release blocker script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenChecklistTerms) {
    if ($Checklist.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden location release blocker checklist term: $Fragment"
    }
}

if ($FullLocationRoutes.Count -ne 51) {
    $Missing += "location release blocker route inventory count: $($FullLocationRoutes.Count)"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations release blockers contract passed.'
