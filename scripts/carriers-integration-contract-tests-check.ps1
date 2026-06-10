$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-integration-contract-tests.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_integration_contract_route_coverage',
    'carrier_integration_contract_version_required_fields',
    'carrier_integration_contract_redaction_duplicate_failure',
    'carrier_integration_contract_external_provider_failure',
    'carrier_integration_contract_fixture_library',
    'carrier_integration_contract_audit'
)

$sourceTerms = @(
    'CarrierIntegrationContractTestPolicy',
    'CarrierIntegrationContractFixture',
    'carrier_integration_contract_test_policies',
    'carrier_integration_contract_fixture_rows',
    'carrier_integration_contract_fixture_covers_required_surface',
    'carrier_integration_contract_tests_contract_covers_routes_fixtures_failures_and_redaction',
    'carrier_list',
    'carrier_detail',
    'carrier_compliance',
    'carrier_insurance',
    'carrier_onboarding',
    'carrier_document',
    'carrier_lane',
    'carrier_performance',
    'carrier_payment_profile',
    'carrier_webhook_payload',
    'contract_version',
    'required_fields',
    'redaction_assertions',
    'duplicate_handling',
    'failure_response_behavior',
    'external_provider_failure_case',
    'fixture_path',
    'stable_error',
    'audit_operation'
) + $controls

$docTerms = @(
    'Carrier Integration Contract Tests',
    'Test carrier list, detail, compliance, insurance, onboarding, document, lane, performance, payment profile, and webhook payload contracts',
    'Validate version, required fields, redaction, duplicate handling, and failure response behavior',
    'Cover external verification provider failure cases',
    'Document contract fixtures',
    'carrier_integration_contract_fixture_missing',
    'carrier_integration_contract_version_mismatch',
    'carrier_integration_contract_redaction_failed',
    'carrier_integration_contract_duplicate_handling_failed',
    'carrier_integration_contract_provider_failure_uncovered',
    'carrier_integration_contract_audit_failed',
    'scripts/carriers-integration-contract-tests-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier integration contract tests are documented in `docs/carriers-integration-contract-tests.md`',
    'scripts/carriers-integration-contract-tests-check.ps1',
    'CarrierIntegrationContractTestPolicy',
    'carrier_integration_contract_test_policies',
    'Test carrier list, detail, compliance, insurance, onboarding, document, lane, performance, payment profile, and webhook payload contracts',
    'Validate version, required fields, redaction, duplicate handling, and failure response behavior',
    'Cover external verification provider failure cases',
    'Document contract fixtures'
) + $controls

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier integration contract source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier integration contract documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier integration contract route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier integration contract tests are documented[\s\S]*?This integration contract tests pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier integration contract tests route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier integration contract route inventory entry: $route" } }

Write-Output "Carriers integration contract tests contract passed; route_count=$($carrierRoutes.Count)"
