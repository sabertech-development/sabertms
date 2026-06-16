$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-test-fixture-strategy.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_test_fixture_realistic_non_demo',
    'location_test_fixture_coverage_matrix',
    'location_test_fixture_sensitive_data_safety',
    'location_test_fixture_local_automated_tests',
    'location_test_fixture_refresh_process',
    'location_test_fixture_route_impact'
)

$Scenarios = @(
    'realistic non-demo fixtures',
    'local and automated tests',
    'shipper',
    'receiver',
    'yard',
    'terminal',
    'port',
    'rail ramp',
    'warehouse',
    'shop',
    'blocked',
    'missing geocode',
    'geofence-enabled',
    'appointment-required',
    'real customer',
    'real carrier',
    'real contact',
    'real credential',
    'restricted instruction data',
    'fixture refresh process'
)

$Terms = @(
    'LocationTestFixtureStrategyPolicy',
    'LocationTestFixtureProfile',
    'location_test_fixture_strategy_policies',
    'location_test_fixture_strategy_profiles',
    'location_test_fixture_strategy_rows',
    'location_test_fixture_profile_has_required_controls',
    'location_test_fixture_profile_is_privacy_safe',
    'fixture_key',
    'location_state',
    'fixture_scenario',
    'local_test_use',
    'automated_test_use',
    'synthetic_fields',
    'forbidden_real_data',
    'refresh_process',
    'route_impact',
    'location_test_fixture_non_demo_missing',
    'location_test_fixture_coverage_missing',
    'location_test_fixture_real_data_detected',
    'location_test_fixture_refresh_process_missing',
    'location_test_fixture_route_impact_missing',
    'docs/locations-test-fixture-strategy.md',
    'scripts/locations-test-fixture-strategy-check.ps1',
    'Locations test fixture strategy contract passed.'
) + $Controls + $Scenarios

$TaskPhrases = @(
    'Create realistic non-demo fixtures for local and automated tests',
    'Cover shipper, receiver, yard, terminal, port, rail ramp, warehouse, shop, blocked, missing geocode, geofence-enabled, and appointment-required locations',
    'Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data',
    'Document fixture refresh process'
)

$DocTerms = @(
    'Location Test Fixture Strategy',
    'LocationTestFixtureStrategyPolicy',
    'LocationTestFixtureProfile',
    'location_test_fixture_strategy_policies',
    'location_test_fixture_strategy_profiles',
    'location_test_fixture_strategy_rows'
) + $Terms + $TaskPhrases

$RouteTerms = @(
    'Location test fixture strategy is documented in `docs/locations-test-fixture-strategy.md`',
    'scripts/locations-test-fixture-strategy-check.ps1',
    'LocationTestFixtureStrategyPolicy',
    'LocationTestFixtureProfile',
    'location_test_fixture_strategy_policies',
    'location_test_fixture_strategy_profiles',
    'location_test_fixture_strategy_rows',
    'location_test_fixture_profile_has_required_controls',
    'location_test_fixture_profile_is_privacy_safe'
) + $Terms + $TaskPhrases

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

foreach ($Term in $Terms) { if (-not $Source.Contains($Term)) { throw "Missing Location test fixture strategy source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location test fixture strategy documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location test fixture strategy route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location test fixture strategy is documented[\s\S]*?This location test fixture strategy pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location test fixture strategy route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location test fixture strategy route inventory entry: $Route" }
}

Write-Output "Locations test fixture strategy contract passed; route_count=$($LocationRoutes.Count)"
