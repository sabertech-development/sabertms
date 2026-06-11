$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-manual-qa-script.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_manual_qa_workflow_coverage',
    'shipper_manual_qa_negative_tests',
    'shipper_manual_qa_viewport_matrix',
    'shipper_manual_qa_expected_results',
    'shipper_manual_qa_route_impact'
)

$workflows = @(
    'list, filters, sort, selection',
    'inspector',
    'create, edit, linked customers',
    'pickup locations, contacts, pickup rules',
    'access rules, commodity rules, documents',
    'load defaults, import, export',
    'permissions, unauthorized, cross-company'
)

$sourceTerms = @(
    'ShipperManualQaPolicy',
    'ShipperManualQaScenario',
    'shipper_manual_qa_policies',
    'shipper_manual_qa_scenarios',
    'shipper_manual_qa_rows',
    'shipper_manual_qa_scenario_has_negative_coverage',
    'shipper_manual_qa_contract_covers_workflows_negative_mobile_desktop_and_expected_results',
    'scenario_key',
    'workflow',
    'viewport_scope',
    'role_scope',
    'steps',
    'expected_result',
    'negative_checks',
    'evidence_required',
    'route_impact',
    'desktop',
    'mobile',
    'unauthorized',
    'cross-company',
    'shipper_manual_qa_workflow_missing',
    'shipper_manual_qa_negative_test_missing',
    'shipper_manual_qa_viewport_missing',
    'shipper_manual_qa_expected_result_missing',
    'shipper_manual_qa_route_impact_missing',
    'Shippers manual QA contract passed.'
) + $controls + $workflows

$docTerms = @(
    'Shipper Manual QA Script',
    'Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions',
    'Include negative tests for unauthorized fields and cross-company access',
    'Include mobile and desktop checks',
    'Document expected results',
    'shipper_manual_qa_workflow_missing',
    'shipper_manual_qa_negative_test_missing',
    'shipper_manual_qa_viewport_missing',
    'shipper_manual_qa_expected_result_missing',
    'shipper_manual_qa_route_impact_missing',
    'docs/shippers-manual-qa-script.md',
    'scripts/shippers-manual-qa-check.ps1',
    'Shippers manual QA contract passed.'
) + $controls + $workflows

$routeTerms = @(
    'Shipper manual QA script is documented in `docs/shippers-manual-qa-script.md`',
    'scripts/shippers-manual-qa-check.ps1',
    'ShipperManualQaPolicy',
    'shipper_manual_qa_policies',
    'Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions',
    'Include negative tests for unauthorized fields and cross-company access',
    'Include mobile and desktop checks',
    'Document expected results',
    'Shippers manual QA contract passed.'
) + $controls + $workflows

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing shipper manual QA source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper manual QA documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper manual QA route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper manual QA script is documented[\s\S]*?This manual QA pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper manual QA route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper manual QA route inventory entry: $route" } }

Write-Output 'Shippers manual QA contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
