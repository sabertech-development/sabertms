$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-operational-acceptance.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_operational_acceptance_roles',
    'shipper_operational_acceptance_allowed_actions',
    'shipper_operational_acceptance_restricted_actions',
    'shipper_operational_acceptance_visible_fields',
    'shipper_operational_acceptance_manual_qa',
    'shipper_operational_acceptance_signoff',
    'shipper_operational_acceptance_route_impact'
)

$roles = @(
    'dispatcher',
    'customer operations',
    'carrier operations',
    'warehouse operations',
    'compliance',
    'admin',
    'read-only users',
    'allowed actions',
    'restricted actions',
    'expected visible fields',
    'manual QA',
    'role-based signoff'
)

$terms = @(
    'ShipperOperationalAcceptancePolicy',
    'ShipperOperationalAcceptanceRoleCheck',
    'shipper_operational_acceptance_policies',
    'shipper_operational_acceptance_role_checks',
    'shipper_operational_acceptance_rows',
    'shipper_operational_acceptance_check_has_required_controls',
    'shipper_operational_acceptance_check_blocks_release',
    'role_key',
    'operator_role',
    'allowed_actions',
    'restricted_actions',
    'expected_visible_fields',
    'manual_qa_link',
    'signoff_role',
    'release_blocker',
    'route_impact',
    'shipper_operational_acceptance_role_missing',
    'shipper_operational_acceptance_allowed_actions_missing',
    'shipper_operational_acceptance_restricted_actions_missing',
    'shipper_operational_acceptance_visible_fields_missing',
    'shipper_operational_acceptance_manual_qa_missing',
    'shipper_operational_acceptance_signoff_missing',
    'shipper_operational_acceptance_route_impact_missing',
    'docs/shippers-operational-acceptance.md',
    'scripts/shippers-operational-acceptance-check.ps1',
    'Shippers operational acceptance contract passed.'
) + $controls + $roles

$docTerms = @(
    'Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users',
    'Include allowed actions, restricted actions, and expected visible fields',
    'Link each role check to manual QA',
    'Require role-based signoff'
) + $terms

$routeTerms = @(
    'Shipper operational acceptance is documented in `docs/shippers-operational-acceptance.md`',
    'scripts/shippers-operational-acceptance-check.ps1',
    'ShipperOperationalAcceptancePolicy',
    'shipper_operational_acceptance_policies',
    'Define acceptance checks for dispatcher, customer operations, carrier operations, warehouse operations, compliance, admin, and read-only users',
    'Include allowed actions, restricted actions, and expected visible fields',
    'Link each role check to manual QA',
    'Require role-based signoff'
) + $terms

$shipperRoutes = @(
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper operational acceptance source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper operational acceptance documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper operational acceptance route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper operational acceptance is documented[\s\S]*?This operational acceptance pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper operational acceptance route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper operational acceptance route inventory entry: $route" } }

Write-Output 'Shippers operational acceptance contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
