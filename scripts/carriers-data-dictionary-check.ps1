$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-data-dictionary.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_data_dictionary_field_contract',
    'carrier_data_dictionary_required_sections',
    'carrier_data_dictionary_machine_label_boundary',
    'carrier_data_dictionary_documentation_blocker',
    'carrier_data_dictionary_route_impact'
)

$sections = @(
    'list',
    'detail',
    'contacts',
    'compliance',
    'insurance',
    'documents',
    'lanes',
    'equipment',
    'performance',
    'rates',
    'onboarding',
    'payment',
    'fraud',
    'audit'
)

$sourceTerms = @(
    'CarrierDataDictionaryPolicy',
    'CarrierDataDictionaryEntry',
    'carrier_data_dictionary_policies',
    'carrier_data_dictionary_entries',
    'carrier_data_dictionary_rows',
    'carrier_data_dictionary_entry_has_required_metadata',
    'carrier_data_dictionary_keeps_machine_labels_separate',
    'carrier_data_dictionary_contract_defines_fields_sources_permissions_and_labels',
    'field_key',
    'field_name',
    'data_type',
    'nullable_state',
    'source_of_truth',
    'permission_class',
    'owning_route',
    'machine_value',
    'operator_label',
    'route_impact',
    'carrier_data_dictionary_entry_missing',
    'carrier_data_dictionary_section_missing',
    'carrier_data_dictionary_machine_label_mixed',
    'carrier_data_dictionary_documentation_blocked',
    'carrier_data_dictionary_route_impact_missing'
) + $controls + $sections

$docTerms = @(
    'Carrier Data Dictionary',
    'Define every carrier field, data type, nullable state, source of truth, permission class, and owning route',
    'Include list, detail, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, payment, fraud, and audit fields',
    'Keep machine values and operator-facing labels separate',
    'Treat missing dictionary entries as a documentation blocker',
    'carrier_data_dictionary_entry_missing',
    'carrier_data_dictionary_section_missing',
    'carrier_data_dictionary_machine_label_mixed',
    'carrier_data_dictionary_documentation_blocked',
    'carrier_data_dictionary_route_impact_missing',
    'scripts/carriers-data-dictionary-check.ps1'
) + $controls + $sections

$routeTerms = @(
    'Carrier data dictionary is documented in `docs/carriers-data-dictionary.md`',
    'scripts/carriers-data-dictionary-check.ps1',
    'CarrierDataDictionaryPolicy',
    'carrier_data_dictionary_policies',
    'Define every carrier field, data type, nullable state, source of truth, permission class, and owning route',
    'Include list, detail, contacts, compliance, insurance, documents, lanes, equipment, performance, rates, onboarding, payment, fraud, and audit fields',
    'Keep machine values and operator-facing labels separate',
    'Treat missing dictionary entries as a documentation blocker'
) + $controls + $sections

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier data dictionary source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier data dictionary documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier data dictionary route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier data dictionary is documented[\s\S]*?This data dictionary pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier data dictionary route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier data dictionary route inventory entry: $route" } }

Write-Output "Carriers data dictionary contract passed; route_count=$($carrierRoutes.Count)"
