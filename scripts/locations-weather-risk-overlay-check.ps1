$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-weather-risk-overlay.md'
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
    'location_weather_risk_overlay_weather',
    'location_weather_risk_overlay_road',
    'location_weather_risk_overlay_closure',
    'location_weather_risk_overlay_facility_disruption',
    'location_weather_risk_overlay_non_blocking',
    'location_weather_risk_overlay_label_tests'
)

$StableErrors = @(
    'location_weather_risk_unavailable',
    'location_road_risk_unavailable',
    'location_closure_risk_unavailable',
    'location_facility_disruption_unavailable',
    'location_risk_overlay_data_unavailable',
    'location_risk_overlay_label_failed'
)

$SourceTerms = @(
    'LocationWeatherRiskOverlayPolicy',
    'LocationWeatherRiskOverlay',
    'location_weather_risk_overlay_policies',
    'location_weather_risk_overlay_labels',
    'location_weather_risk_overlay_blocks_core_use',
    'location_weather_risk_overlay_linked_to_tracking_and_appointments',
    'location_weather_risk_overlay_rows',
    'weather_risk',
    'road_risk',
    'closure_risk',
    'facility_disruption_state',
    'tracking_link',
    'appointment_planning_link',
    'unavailable_risk_data',
    'risk_labels',
    'location_weather_risk_overlay_contract_surfaces_links_fallbacks_and_labels'
) + $Controls + $StableErrors

$DocTerms = @(
    'Location Weather And Risk Overlay',
    'Show weather risk, road risk, closure risk, and facility disruption state where available',
    'Link risk overlay to Tracking and appointment planning',
    'Keep unavailable risk data from blocking core location use',
    'Add tests for risk labels',
    'Not available',
    'scripts/locations-weather-risk-overlay-check.ps1',
    'Locations weather and risk overlay contract passed.'
) + $Controls + $StableErrors

$RouteTerms = @(
    'Location weather and risk overlay is documented in `docs/locations-weather-risk-overlay.md`',
    'scripts/locations-weather-risk-overlay-check.ps1',
    'LocationWeatherRiskOverlayPolicy',
    'LocationWeatherRiskOverlay',
    'location_weather_risk_overlay_policies',
    'location_weather_risk_overlay_labels',
    'location_weather_risk_overlay_blocks_core_use',
    'location_weather_risk_overlay_linked_to_tracking_and_appointments',
    'location_weather_risk_overlay_rows',
    'Show weather risk, road risk, closure risk, and facility disruption state where available',
    'Link risk overlay to Tracking and appointment planning',
    'Keep unavailable risk data from blocking core location use',
    'Add tests for risk labels',
    'Locations weather and risk overlay contract passed.'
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
    if (-not $Source.Contains($Term)) { throw "Missing Location weather risk overlay source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location weather risk overlay documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location weather risk overlay route documentation term: $Term" }
}

$RouteSection = [regex]::Match($Routes, 'Location weather and risk overlay is documented[\s\S]*?This weather and risk overlay pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location weather and risk overlay route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location weather risk overlay route inventory entry: $Route"
    }
}

Write-Output "Locations weather and risk overlay contract passed; route_count=$($LocationRoutes.Count)"
