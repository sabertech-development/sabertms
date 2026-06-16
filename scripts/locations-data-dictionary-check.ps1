$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-data-dictionary.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_data_dictionary_field_contract',
    'location_data_dictionary_required_sections',
    'location_data_dictionary_machine_label_boundary',
    'location_data_dictionary_documentation_blocker',
    'location_data_dictionary_route_impact'
)

$Sections = @(
    'list',
    'detail',
    'contacts',
    'hours',
    'calendars',
    'appointment rules',
    'access rules',
    'geofence',
    'links',
    'documents',
    'load history',
    'risk',
    'audit'
)

$StableErrors = @(
    'location_data_dictionary_entry_missing',
    'location_data_dictionary_section_missing',
    'location_data_dictionary_machine_label_mixed',
    'location_data_dictionary_documentation_blocked',
    'location_data_dictionary_route_impact_missing'
)

$SourceTerms = @(
    'LocationDataDictionaryPolicy',
    'LocationDataDictionaryEntry',
    'location_data_dictionary_policies',
    'location_data_dictionary_entries',
    'location_data_dictionary_rows',
    'location_data_dictionary_required_section',
    'location_data_dictionary_entry_has_required_metadata',
    'location_data_dictionary_sections_complete',
    'location_data_dictionary_keeps_machine_labels_separate',
    'location_data_dictionary_documentation_blocked',
    'location_data_dictionary_contract_defines_fields_sources_permissions_and_labels',
    'field_key',
    'field_name',
    'section',
    'data_type',
    'nullable_state',
    'source_of_truth',
    'permission_class',
    'owning_route',
    'machine_value',
    'operator_label',
    'route_impact'
) + $Controls + $Sections + $StableErrors

$DocTerms = @(
    'Location Data Dictionary',
    'Define every location field, data type, nullable state, source of truth, permission class, and owning route',
    'Include list, detail, contacts, hours, calendars, appointment rules, access rules, geofence, links, documents, load history, risk, and audit fields',
    'Keep machine values and operator-facing labels separate',
    'Treat missing dictionary entries as a documentation blocker',
    'scripts/locations-data-dictionary-check.ps1',
    'Locations data dictionary contract passed.'
) + $Controls + $Sections + $StableErrors

$RouteTerms = @(
    'Location data dictionary is documented in `docs/locations-data-dictionary.md`',
    'scripts/locations-data-dictionary-check.ps1',
    'LocationDataDictionaryPolicy',
    'LocationDataDictionaryEntry',
    'location_data_dictionary_policies',
    'location_data_dictionary_entries',
    'location_data_dictionary_rows',
    'Define every location field, data type, nullable state, source of truth, permission class, and owning route',
    'Include list, detail, contacts, hours, calendars, appointment rules, access rules, geofence, links, documents, load history, risk, and audit fields',
    'Keep machine values and operator-facing labels separate',
    'Treat missing dictionary entries as a documentation blocker',
    'Locations data dictionary contract passed.'
) + $Controls + $Sections + $StableErrors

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location data dictionary source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location data dictionary documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location data dictionary route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location data dictionary is documented[\s\S]*?This location data dictionary pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location data dictionary route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location data dictionary route inventory entry: $Route" }
}

Write-Output "Locations data dictionary contract passed; route_count=$($LocationRoutes.Count)"
