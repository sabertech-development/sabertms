$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-manual-qa-script.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_manual_qa_workflow_coverage',
    'carrier_manual_qa_negative_tests',
    'carrier_manual_qa_viewport_matrix',
    'carrier_manual_qa_expected_results',
    'carrier_manual_qa_route_impact'
)

$workflows = @(
    'list, filters, sort, selection',
    'inspector',
    'create, edit, permissions',
    'contacts, documents, lanes, equipment',
    'compliance, insurance, onboarding',
    'performance, rates, import, export',
    'duplicate review, merge, claims, tasks, history'
)

$sourceTerms = @(
    'CarrierManualQaPolicy',
    'CarrierManualQaScenario',
    'carrier_manual_qa_policies',
    'carrier_manual_qa_scenarios',
    'carrier_manual_qa_rows',
    'carrier_manual_qa_scenario_has_negative_coverage',
    'carrier_manual_qa_contract_covers_workflows_negative_mobile_desktop_and_expected_results',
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
    'carrier_manual_qa_workflow_missing',
    'carrier_manual_qa_negative_test_missing',
    'carrier_manual_qa_viewport_missing',
    'carrier_manual_qa_expected_result_missing',
    'carrier_manual_qa_route_impact_missing'
) + $controls + $workflows

$docTerms = @(
    'Carrier Manual QA Script',
    'Cover list, filters, sort, selection, inspector, create, edit, contacts, compliance, insurance, documents, lanes, equipment, onboarding, performance, rates, import, export, and permissions',
    'Include negative tests for unauthorized fields and cross-company access',
    'Include mobile and desktop checks',
    'Document expected results',
    'carrier_manual_qa_workflow_missing',
    'carrier_manual_qa_negative_test_missing',
    'carrier_manual_qa_viewport_missing',
    'carrier_manual_qa_expected_result_missing',
    'carrier_manual_qa_route_impact_missing',
    'scripts/carriers-manual-qa-check.ps1'
) + $controls + $workflows

$routeTerms = @(
    'Carrier manual QA script is documented in `docs/carriers-manual-qa-script.md`',
    'scripts/carriers-manual-qa-check.ps1',
    'CarrierManualQaPolicy',
    'carrier_manual_qa_policies',
    'Cover list, filters, sort, selection, inspector, create, edit, contacts, compliance, insurance, documents, lanes, equipment, onboarding, performance, rates, import, export, and permissions',
    'Include negative tests for unauthorized fields and cross-company access',
    'Include mobile and desktop checks',
    'Document expected results'
) + $controls + $workflows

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier manual QA source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier manual QA documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier manual QA route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier manual QA script is documented[\s\S]*?This manual QA pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier manual QA route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier manual QA route inventory entry: $route" } }

Write-Output "Carriers manual QA contract passed; route_count=$($carrierRoutes.Count)"
