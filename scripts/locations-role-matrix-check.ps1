$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-role-matrix.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $BackendPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing required file: $Path"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRoles = @(
    'dispatcher',
    'customer_operations',
    'carrier_operations',
    'compliance',
    'yard_user',
    'admin',
    'read_only'
)

$RequiredPermissions = @(
    'locations.read',
    'locations.create',
    'locations.update',
    'locations.contact',
    'locations.hours',
    'locations.appointment',
    'locations.access',
    'locations.geofence',
    'locations.coordinates',
    'locations.restricted_instructions',
    'locations.export',
    'locations.merge',
    'locations.archive',
    'locations.tasks',
    'locations.admin'
)

$RequiredRestrictedFields = @(
    'precise_coordinates',
    'gate_code',
    'security_instructions',
    'restricted_routing_notes',
    'sensitive_facility_instructions',
    'appointment_credentials',
    'private_contact',
    'internal_notes'
)

$RequiredBackendTerms = @(
    'LocationRoleMatrixEntry',
    'location_role_matrix_entries',
    'role_key',
    'operator_role',
    'default_permissions',
    'restricted_fields',
    'allowed_actions',
    'denied_actions',
    'stable_error',
    'location_role_matrix_contract_maps_roles_permissions_restricted_fields_and_routes'
)

$RequiredDocTerms = @(
    'Locations Role Matrix',
    'Define roles for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users',
    'Map each role to location permissions',
    'Document restricted fields by role',
    'Add permission matrix tests',
    'permission matrix',
    'location_role_matrix_permission_denied',
    'scripts/locations-role-matrix-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Location role matrix is documented in `docs/locations-role-matrix.md`',
    'scripts/locations-role-matrix-check.ps1',
    'LocationRoleMatrixEntry',
    'location_role_matrix_entries',
    'dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users',
    'Map each role to location permissions',
    'Document restricted fields by role',
    'Add permission matrix tests',
    'Locations role matrix contract passed.'
)

$FullLocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

foreach ($Role in $RequiredRoles) {
    if ($Docs.IndexOf($Role, [StringComparison]::Ordinal) -lt 0) { $Missing += "location role matrix docs role: $Role" }
    if ($RouteDocs.IndexOf($Role, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location role matrix role: $Role" }
    if ($Backend.IndexOf($Role, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location role matrix role: $Role" }
}

foreach ($Permission in $RequiredPermissions) {
    if ($Docs.IndexOf($Permission, [StringComparison]::Ordinal) -lt 0) { $Missing += "location role matrix docs permission: $Permission" }
    if ($Backend.IndexOf($Permission, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location role matrix permission: $Permission" }
}

foreach ($Field in $RequiredRestrictedFields) {
    if ($Docs.IndexOf($Field, [StringComparison]::Ordinal) -lt 0) { $Missing += "location role matrix docs restricted field: $Field" }
    if ($Backend.IndexOf($Field, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location role matrix restricted field: $Field" }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location role matrix backend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location role matrix docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location role matrix term: $Fragment" }
}

foreach ($Route in $FullLocationRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location role matrix docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location role matrix route: $Route" }
}

foreach ($Fragment in @(
    'docs/locations-role-matrix.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Define roles for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users',
    'Map each role to location permissions',
    'Document restricted fields by role',
    'Add permission matrix tests',
    'location_role_matrix_permission_denied',
    'Locations role matrix contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location role matrix script term: $Fragment" }
}

if ($FullLocationRoutes.Count -ne 51) { $Missing += "location role matrix full route count: $($FullLocationRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations role matrix contract passed.'
