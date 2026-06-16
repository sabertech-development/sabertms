$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-manual-qa-script.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_manual_qa_workflow_coverage',
    'location_manual_qa_negative_tests',
    'location_manual_qa_viewport_checks',
    'location_manual_qa_expected_results',
    'location_manual_qa_route_coverage'
)

$StableErrors = @(
    'location_manual_qa_workflow_coverage_required',
    'location_manual_qa_negative_tests_required',
    'location_manual_qa_viewport_checks_required',
    'location_manual_qa_expected_results_required',
    'location_manual_qa_route_coverage_required'
)

$Workflows = @('list', 'filters', 'sort', 'selection', 'inspector', 'create', 'edit', 'contacts', 'hours', 'appointment rules', 'access rules', 'geofence', 'linked customers', 'linked carriers', 'documents', 'import', 'export', 'permissions')
$NegativeTests = @('unauthorized fields', 'cross-company access')
$Viewports = @('mobile', 'desktop')

$SourceTerms = @(
    'LocationManualQaPolicy',
    'LocationManualQaScript',
    'location_manual_qa_policies',
    'location_manual_qa_required_workflow',
    'location_manual_qa_workflows_complete',
    'location_manual_qa_negative_tests_complete',
    'location_manual_qa_viewports_complete',
    'location_manual_qa_expected_results_documented',
    'location_manual_qa_rows',
    'location_manual_qa_script_contract_covers_workflows_negative_viewports_and_routes'
) + $Controls + $StableErrors + $Workflows + $NegativeTests + $Viewports

$DocTerms = @(
    'Location Manual QA Script',
    'Cover list, filters, sort, selection, inspector, create, edit, contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, documents, import, export, and permissions',
    'Include negative tests for unauthorized fields and cross-company access',
    'Include mobile and desktop checks',
    'Document expected results',
    'scripts/locations-manual-qa-script-check.ps1',
    'Locations manual QA script contract passed.'
) + $Controls + $StableErrors + $Workflows + $NegativeTests + $Viewports

$RouteTerms = @(
    'Location manual QA script is documented in `docs/locations-manual-qa-script.md`',
    'scripts/locations-manual-qa-script-check.ps1',
    'LocationManualQaPolicy',
    'LocationManualQaScript',
    'location_manual_qa_policies',
    'location_manual_qa_required_workflow',
    'location_manual_qa_workflows_complete',
    'location_manual_qa_negative_tests_complete',
    'location_manual_qa_viewports_complete',
    'location_manual_qa_expected_results_documented',
    'location_manual_qa_rows',
    'Cover list, filters, sort, selection, inspector, create, edit, contacts, hours, appointment rules, access rules, geofence, linked customers, linked carriers, documents, import, export, and permissions',
    'Include negative tests for unauthorized fields and cross-company access',
    'Include mobile and desktop checks',
    'Document expected results',
    'Locations manual QA script contract passed.'
) + $Controls + $StableErrors + $Workflows + $NegativeTests + $Viewports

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location manual QA source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location manual QA documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location manual QA route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location manual QA script is documented[\s\S]*?This location manual QA script pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location manual QA script route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location manual QA route inventory entry: $Route" }
}

Write-Output "Locations manual QA script contract passed; route_count=$($LocationRoutes.Count)"
