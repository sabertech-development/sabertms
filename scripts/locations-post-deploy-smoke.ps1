$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$SmokePath = Join-Path $Root 'docs/locations-post-deploy-smoke.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$SmokeDocs = Get-Content -Raw -LiteralPath $SmokePath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$CoreSmokeRoutes = @(
    'GET /api/auth/session',
    'GET /api/locations?q={query}&limit={limit}',
    'GET /api/locations/:id',
    'GET /api/locations/:id/contacts',
    'GET /api/locations/:id/hours',
    'GET /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'GET /api/locations/:id/geofence',
    'GET /api/locations/:id/customers',
    'GET /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history',
    'GET /api/locations/:id/restricted-instructions'
)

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

$RequiredSmokeDocs = @(
    'Locations Post-Deploy Smoke',
    'authenticated session',
    'location list',
    'location detail',
    'contacts',
    'hours',
    'appointment rules',
    'access rules',
    'geofence',
    'linked customers',
    'linked carriers',
    'load history',
    'permission-gated coordinates',
    'permission-gated restricted instructions',
    'environment-provided credentials',
    'no demo records',
    'no placeholder records',
    'redacted',
    'release is blocked',
    '/locations',
    '/locations/:location_id',
    '/locations?selected_id={location_id}'
) + $CoreSmokeRoutes + $FullLocationRoutes

$RequiredRouteDocs = @(
    'Location post-deploy smoke is documented in `docs/locations-post-deploy-smoke.md`',
    'scripts/locations-post-deploy-smoke.ps1',
    'authenticated session, location list, location detail, contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, load history, permission-gated coordinates, and permission-gated restricted instructions',
    '/locations',
    '/locations/:location_id',
    '/locations?selected_id={location_id}',
    'release is blocked'
) + $CoreSmokeRoutes + $FullLocationRoutes

$RequiredScriptTerms = @(
    'LOCATIONS_PUBLIC_BASE_URL',
    'LOCATIONS_SMOKE_EMAIL',
    'LOCATIONS_SMOKE_LOCATION_ID',
    'LOCATIONS_SMOKE_COORDINATE_DENY_ROLE',
    'LOCATIONS_SMOKE_RESTRICTED_DENY_ROLE',
    'docs/locations-post-deploy-smoke.md',
    'apiroutes.md',
    'Locations post-deploy smoke contract passed.'
) + $CoreSmokeRoutes + $FullLocationRoutes

$ForbiddenSmokeTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredSmokeDocs) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "location post-deploy smoke docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "location post-deploy smoke script: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenSmokeTerms) {
    if ($SmokeDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden location post-deploy smoke docs term: $Fragment"
    }
}

if ($FullLocationRoutes.Count -ne 51) {
    $Missing += "location post-deploy smoke route inventory count: $($FullLocationRoutes.Count)"
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations post-deploy smoke contract passed.'
