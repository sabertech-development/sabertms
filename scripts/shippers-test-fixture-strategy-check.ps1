$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-test-fixture-strategy.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_test_fixture_realistic_non_demo',
    'shipper_test_fixture_coverage_matrix',
    'shipper_test_fixture_sensitive_data_safety',
    'shipper_test_fixture_local_automated_tests',
    'shipper_test_fixture_refresh_process',
    'shipper_test_fixture_route_impact'
)

$scenarios = @(
    'realistic non-demo fixtures',
    'local and automated tests',
    'active',
    'blocked',
    'onboarding',
    'needs-review',
    'customer-linked',
    'third-party',
    'warehouse',
    'manufacturer',
    'appointment-required',
    'restricted-access',
    'hazmat',
    'missing-setup',
    'real customer',
    'real carrier',
    'real contact',
    'real credential',
    'restricted instruction data',
    'fixture refresh process'
)

$terms = @(
    'ShipperTestFixtureStrategyPolicy',
    'ShipperTestFixtureProfile',
    'shipper_test_fixture_strategy_policies',
    'shipper_test_fixture_strategy_profiles',
    'shipper_test_fixture_strategy_rows',
    'shipper_test_fixture_profile_has_required_controls',
    'shipper_test_fixture_profile_is_privacy_safe',
    'fixture_key',
    'shipper_state',
    'fixture_scenario',
    'local_test_use',
    'automated_test_use',
    'synthetic_fields',
    'forbidden_real_data',
    'refresh_process',
    'route_impact',
    'shipper_test_fixture_non_demo_missing',
    'shipper_test_fixture_coverage_missing',
    'shipper_test_fixture_real_data_detected',
    'shipper_test_fixture_refresh_process_missing',
    'shipper_test_fixture_route_impact_missing',
    'docs/shippers-test-fixture-strategy.md',
    'scripts/shippers-test-fixture-strategy-check.ps1',
    'Shippers test fixture strategy contract passed.'
) + $controls + $scenarios

$docTerms = @(
    'Create realistic non-demo fixtures for local and automated tests',
    'Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers',
    'Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data',
    'Document fixture refresh process'
) + $terms

$routeTerms = @(
    'Shipper test fixture strategy is documented in `docs/shippers-test-fixture-strategy.md`',
    'scripts/shippers-test-fixture-strategy-check.ps1',
    'ShipperTestFixtureStrategyPolicy',
    'shipper_test_fixture_strategy_policies',
    'Create realistic non-demo fixtures for local and automated tests',
    'Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers',
    'Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data',
    'Document fixture refresh process'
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper test fixture strategy source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper test fixture strategy documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper test fixture strategy route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper test fixture strategy is documented[\s\S]*?This test fixture strategy pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper test fixture strategy route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper test fixture strategy route inventory entry: $route" } }

Write-Output 'Shippers test fixture strategy contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
