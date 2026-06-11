$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-data-dictionary.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_data_dictionary_field_contract',
    'shipper_data_dictionary_required_sections',
    'shipper_data_dictionary_machine_label_boundary',
    'shipper_data_dictionary_documentation_blocker',
    'shipper_data_dictionary_route_impact'
)

$sections = @(
    'list',
    'detail',
    'contacts',
    'pickup locations',
    'pickup rules',
    'access rules',
    'commodity rules',
    'document requirements',
    'load defaults',
    'performance',
    'risk',
    'audit'
)

$sourceTerms = @(
    'ShipperDataDictionaryPolicy',
    'ShipperDataDictionaryEntry',
    'shipper_data_dictionary_policies',
    'shipper_data_dictionary_entries',
    'shipper_data_dictionary_rows',
    'shipper_data_dictionary_entry_has_required_metadata',
    'shipper_data_dictionary_keeps_machine_labels_separate',
    'shipper_data_dictionary_contract_defines_fields_sources_permissions_and_labels',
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
    'shipper_data_dictionary_entry_missing',
    'shipper_data_dictionary_section_missing',
    'shipper_data_dictionary_machine_label_mixed',
    'shipper_data_dictionary_documentation_blocked',
    'shipper_data_dictionary_route_impact_missing'
) + $controls + $sections

$docTerms = @(
    'Shipper Data Dictionary',
    'Define every shipper field, data type, nullable state, source of truth, permission class, and owning route',
    'Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields',
    'Keep machine values and operator-facing labels separate',
    'Treat missing dictionary entries as a documentation blocker',
    'shipper_data_dictionary_entry_missing',
    'shipper_data_dictionary_section_missing',
    'shipper_data_dictionary_machine_label_mixed',
    'shipper_data_dictionary_documentation_blocked',
    'shipper_data_dictionary_route_impact_missing',
    'scripts/shippers-data-dictionary-check.ps1'
) + $controls + $sections

$routeTerms = @(
    'Shipper data dictionary is documented in `docs/shippers-data-dictionary.md`',
    'scripts/shippers-data-dictionary-check.ps1',
    'ShipperDataDictionaryPolicy',
    'shipper_data_dictionary_policies',
    'Define every shipper field, data type, nullable state, source of truth, permission class, and owning route',
    'Include list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, risk, and audit fields',
    'Keep machine values and operator-facing labels separate',
    'Treat missing dictionary entries as a documentation blocker'
) + $controls + $sections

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing shipper data dictionary source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper data dictionary documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper data dictionary route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper data dictionary is documented[\s\S]*?This data dictionary pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper data dictionary route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper data dictionary route inventory entry: $route" } }

Write-Output 'Shippers data dictionary contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
