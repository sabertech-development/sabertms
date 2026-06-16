$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-operational-acceptance-criteria.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_operational_acceptance_role_matrix',
    'location_operational_acceptance_allowed_actions',
    'location_operational_acceptance_restricted_actions',
    'location_operational_acceptance_visible_fields',
    'location_operational_acceptance_manual_qa_link',
    'location_operational_acceptance_role_signoff',
    'location_operational_acceptance_route_impact'
)

$Roles = @(
    'dispatcher',
    'customer operations',
    'carrier operations',
    'compliance',
    'yard user',
    'admin',
    'read-only'
)

$StableErrors = @(
    'location_operational_acceptance_role_missing',
    'location_operational_acceptance_allowed_actions_missing',
    'location_operational_acceptance_restricted_actions_missing',
    'location_operational_acceptance_visible_fields_missing',
    'location_operational_acceptance_manual_qa_missing',
    'location_operational_acceptance_signoff_missing',
    'location_operational_acceptance_route_impact_missing'
)

$SourceTerms = @(
    'LocationOperationalAcceptancePolicy',
    'LocationOperationalAcceptanceRoleCheck',
    'location_operational_acceptance_policies',
    'location_operational_acceptance_role_checks',
    'location_operational_acceptance_rows',
    'location_operational_acceptance_role_blocks_release',
    'location_operational_acceptance_contract_covers_roles_actions_visible_fields_manual_qa_and_signoff',
    'role_key',
    'operator_role',
    'allowed_actions',
    'restricted_actions',
    'expected_visible_fields',
    'manual_qa_link',
    'signoff_required',
    'production_blocker',
    'route_impact'
) + $Controls + $Roles + $StableErrors

$DocTerms = @(
    'Location Operational Acceptance Criteria By Role',
    'Define acceptance checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users',
    'Include allowed actions, restricted actions, and expected visible fields',
    'Link each role check to manual QA',
    'Require role-based signoff',
    'scripts/locations-operational-acceptance-check.ps1',
    'Locations operational acceptance contract passed.'
) + $Controls + $Roles + $StableErrors

$RouteTerms = @(
    'Location operational acceptance criteria by role is documented in `docs/locations-operational-acceptance-criteria.md`',
    'scripts/locations-operational-acceptance-check.ps1',
    'LocationOperationalAcceptancePolicy',
    'LocationOperationalAcceptanceRoleCheck',
    'location_operational_acceptance_policies',
    'location_operational_acceptance_role_checks',
    'location_operational_acceptance_rows',
    'Define acceptance checks for dispatcher, customer operations, carrier operations, compliance, yard user, admin, and read-only users',
    'Include allowed actions, restricted actions, and expected visible fields',
    'Link each role check to manual QA',
    'Require role-based signoff',
    'Locations operational acceptance contract passed.'
) + $Controls + $Roles + $StableErrors

$LocationRoutes = @(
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

if ($LocationRoutes.Count -ne 51) { throw "Expected 51 Location routes, found $($LocationRoutes.Count)" }

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location operational acceptance source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location operational acceptance documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location operational acceptance route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location operational acceptance criteria by role is documented[\s\S]*?This location operational acceptance criteria pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location operational acceptance route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location operational acceptance route inventory entry: $Route" }
}

Write-Output "Locations operational acceptance contract passed; route_count=$($LocationRoutes.Count)"
