$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-facility-congestion-dwell-model.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_facility_congestion_open_appointments',
    'location_facility_congestion_dwell_history',
    'location_facility_congestion_active_loads',
    'location_facility_congestion_geofence_occupancy',
    'location_facility_congestion_recent_delays',
    'location_facility_congestion_directory_inspector',
    'location_facility_congestion_appointment_planning',
    'location_facility_congestion_state_tests'
)

$StableErrors = @(
    'location_facility_congestion_open_appointments_unavailable',
    'location_facility_congestion_dwell_history_unavailable',
    'location_facility_congestion_active_loads_unavailable',
    'location_facility_congestion_geofence_unavailable',
    'location_facility_congestion_recent_delays_unavailable',
    'location_facility_congestion_risk_unavailable',
    'location_facility_congestion_planning_link_required',
    'location_facility_congestion_state_test_failed'
)

$SourceTerms = @(
    'LocationFacilityCongestionDwellPolicy',
    'LocationFacilityCongestionDwellSnapshot',
    'location_facility_congestion_dwell_policies',
    'location_facility_congestion_average_dwell_minutes',
    'location_facility_congestion_score',
    'location_facility_congestion_risk_label',
    'location_facility_congestion_links_to_appointment_planning',
    'location_facility_congestion_dwell_rows',
    'open_appointments',
    'dwell_history_minutes',
    'dwell_sample_count',
    'active_loads',
    'geofence_occupancy_count',
    'recent_delay_count',
    'appointment_planning_link',
    'location_facility_congestion_dwell_model_contract_calculates_state_and_routes'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Facility Congestion Dwell Model',
    'Estimate congestion from open appointments, dwell history, active loads, geofence occupancy, and recent delays',
    'Surface congestion risk in the directory and inspector',
    'Link congestion to appointment planning',
    'Add tests for congestion state',
    'scripts/locations-facility-congestion-dwell-model-check.ps1',
    'Locations facility congestion dwell model contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location facility congestion dwell model is documented in `docs/locations-facility-congestion-dwell-model.md`',
    'scripts/locations-facility-congestion-dwell-model-check.ps1',
    'LocationFacilityCongestionDwellPolicy',
    'LocationFacilityCongestionDwellSnapshot',
    'location_facility_congestion_dwell_policies',
    'location_facility_congestion_average_dwell_minutes',
    'location_facility_congestion_score',
    'location_facility_congestion_risk_label',
    'location_facility_congestion_links_to_appointment_planning',
    'location_facility_congestion_dwell_rows',
    'Estimate congestion from open appointments, dwell history, active loads, geofence occupancy, and recent delays',
    'Surface congestion risk in the directory and inspector',
    'Link congestion to appointment planning',
    'Add tests for congestion state',
    'Locations facility congestion dwell model contract passed.'
) + $Controls + $StableErrors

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

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location facility congestion source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location facility congestion documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location facility congestion route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location facility congestion dwell model is documented[\s\S]*?This facility congestion dwell model pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location facility congestion dwell model route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location facility congestion route inventory entry: $Route"
    }
}

Write-Output "Locations facility congestion dwell model contract passed; route_count=$($LocationRoutes.Count)"
