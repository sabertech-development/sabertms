$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-test-fixture-strategy.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_test_fixture_non_demo_realistic_data',
    'carrier_test_fixture_required_scenarios',
    'carrier_test_fixture_no_real_data',
    'carrier_test_fixture_refresh_process',
    'carrier_test_fixture_local_automated_scope',
    'carrier_test_fixture_route_impact'
)

$scenarios = @(
    'active',
    'onboarding',
    'blocked',
    'compliance hold',
    'insurance hold',
    'do-not-use',
    'preferred',
    'poor tracking',
    'hazmat',
    'factoring',
    'fraud-review'
)

$sourceTerms = @(
    'CarrierTestFixtureStrategyPolicy',
    'CarrierTestFixtureScenario',
    'carrier_test_fixture_strategy_policies',
    'carrier_test_fixture_scenarios',
    'carrier_test_fixture_rows',
    'carrier_test_fixture_scenario_is_production_safe',
    'carrier_test_fixture_strategy_contract_covers_non_demo_scenarios_no_real_data_refresh_and_routes',
    'fixture_key',
    'scenario',
    'fixture_scope',
    'required_records',
    'sanitized_fields',
    'forbidden_real_data',
    'refresh_rule',
    'automated_test_use',
    'production_blocker',
    'route_impact',
    'carrier_test_fixture_non_demo_missing',
    'carrier_test_fixture_scenario_missing',
    'carrier_test_fixture_real_data_forbidden',
    'carrier_test_fixture_refresh_missing',
    'carrier_test_fixture_scope_missing',
    'carrier_test_fixture_route_impact_missing'
) + $controls + $scenarios

$docTerms = @(
    'Carrier Test Fixture Strategy',
    'Create realistic non-demo fixtures for local and automated tests',
    'Cover active, onboarding, blocked, compliance hold, insurance hold, do-not-use, preferred, poor tracking, hazmat, factoring, and fraud-review carriers',
    'Ensure fixtures never use real carrier, contact, banking, credential, or financial data',
    'Document fixture refresh process',
    'carrier_test_fixture_non_demo_missing',
    'carrier_test_fixture_scenario_missing',
    'carrier_test_fixture_real_data_forbidden',
    'carrier_test_fixture_refresh_missing',
    'carrier_test_fixture_scope_missing',
    'carrier_test_fixture_route_impact_missing',
    'scripts/carriers-test-fixture-strategy-check.ps1'
) + $controls + $scenarios

$routeTerms = @(
    'Carrier test fixture strategy is documented in `docs/carriers-test-fixture-strategy.md`',
    'scripts/carriers-test-fixture-strategy-check.ps1',
    'CarrierTestFixtureStrategyPolicy',
    'carrier_test_fixture_strategy_policies',
    'Create realistic non-demo fixtures for local and automated tests',
    'Cover active, onboarding, blocked, compliance hold, insurance hold, do-not-use, preferred, poor tracking, hazmat, factoring, and fraud-review carriers',
    'Ensure fixtures never use real carrier, contact, banking, credential, or financial data',
    'Document fixture refresh process'
) + $controls + $scenarios

$carrierRoutes = @(
    '/carriers','/carriers/:carrier_id','/carriers/:carrier_id/performance',
    'GET /api/carriers','GET /api/carriers/export','POST /api/carriers','POST /api/carriers/import','POST /api/carriers/import/validate',
    'GET /api/carriers/:id','PATCH /api/carriers/:id','GET /api/carriers/:id/contacts','POST /api/carriers/:id/contacts','PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents','POST /api/carriers/:id/documents','GET /api/carriers/:id/compliance','PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance','PUT /api/carriers/:id/insurance','GET /api/carriers/:id/authority','PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes','POST /api/carriers/:id/lanes','PATCH /api/carriers/:id/lanes/:lane_id','GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates','PUT /api/carriers/:id/rates','GET /api/carriers/:id/packet','PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding','POST /api/carriers/:id/onboarding/actions','GET /api/carriers/:id/approval','POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block','POST /api/carriers/:id/block','POST /api/carriers/:id/block/restore','POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history','GET /api/carriers/:id/tender-history','GET /api/carriers/:id/communication-history','GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks','GET /api/carriers/:id/duplicate-candidates','POST /api/carriers/:id/duplicate-review','POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents','PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier test fixture source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier test fixture documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier test fixture route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier test fixture strategy is documented[\s\S]*?This test fixture strategy pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier test fixture strategy route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier test fixture route inventory entry: $route" } }

Write-Output "Carriers test fixture strategy contract passed; route_count=$($carrierRoutes.Count)"
