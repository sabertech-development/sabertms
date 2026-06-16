$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-dependency-labels.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_dependency_label_map',
    'location_dependency_label_prerequisite_block',
    'location_dependency_label_implementation_sequence',
    'location_dependency_label_map_currency',
    'location_dependency_label_route_coverage'
)

$StableErrors = @(
    'location_dependency_label_map_required',
    'location_dependency_prerequisite_block_required',
    'location_dependency_sequence_required',
    'location_dependency_map_current_required',
    'location_dependency_route_coverage_required'
)

$Labels = @('migrations', 'API routes', 'frontend views', 'geocode provider', 'geofence events', 'documents', 'permissions', 'monitoring')

$SourceTerms = @(
    'LocationDependencyLabelPolicy',
    'LocationDependencyLabelAssignment',
    'location_dependency_label_policies',
    'location_dependency_label_supported',
    'location_dependency_labels_all_supported',
    'location_dependency_label_blocks_incomplete',
    'location_dependency_label_sequence_valid',
    'location_dependency_label_map_current',
    'location_dependency_label_rows',
    'location_dependency_labels_contract_blocks_sequences_and_routes'
) + $Controls + $StableErrors + $Labels

$DocTerms = @(
    'Location Dependency Labels',
    'Record dependencies between migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, and monitoring',
    'Block tasks whose prerequisites are incomplete',
    'Use labels during implementation sequencing',
    'Keep dependency map current',
    'scripts/locations-dependency-labels-check.ps1',
    'Locations dependency labels contract passed.'
) + $Controls + $StableErrors + $Labels

$RouteTerms = @(
    'Location dependency labels is documented in `docs/locations-dependency-labels.md`',
    'scripts/locations-dependency-labels-check.ps1',
    'LocationDependencyLabelPolicy',
    'LocationDependencyLabelAssignment',
    'location_dependency_label_policies',
    'location_dependency_label_supported',
    'location_dependency_labels_all_supported',
    'location_dependency_label_blocks_incomplete',
    'location_dependency_label_sequence_valid',
    'location_dependency_label_map_current',
    'location_dependency_label_rows',
    'Record dependencies between migrations, API routes, frontend views, geocode provider, geofence events, documents, permissions, and monitoring',
    'Block tasks whose prerequisites are incomplete',
    'Use labels during implementation sequencing',
    'Keep dependency map current',
    'Locations dependency labels contract passed.'
) + $Controls + $StableErrors + $Labels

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location dependency labels source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location dependency labels documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location dependency labels route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location dependency labels is documented[\s\S]*?This location dependency labels pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location dependency labels route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location dependency labels route inventory entry: $Route" }
}

Write-Output "Locations dependency labels contract passed; route_count=$($LocationRoutes.Count)"
