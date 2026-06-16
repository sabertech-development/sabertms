$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-observability-dashboard.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_observability_dashboard_surface',
    'location_observability_required_signals',
    'location_observability_runbook_links',
    'location_observability_production_blocker',
    'location_observability_route_impact'
)

$Signals = @(
    'list latency',
    'detail latency',
    'mutation failures',
    'geocode failures',
    'geofence failures',
    'duplicate detections',
    'import failures',
    'export failures'
)

$StableErrors = @(
    'location_observability_dashboard_missing',
    'location_observability_signal_missing',
    'location_observability_runbook_link_missing',
    'location_observability_production_blocked',
    'location_observability_route_impact_missing'
)

$SourceTerms = @(
    'LocationObservabilityDashboardPolicy',
    'LocationObservabilityDashboardPanel',
    'location_observability_dashboard_policies',
    'location_observability_dashboard_panels',
    'location_observability_dashboard_rows',
    'location_observability_required_signal',
    'location_observability_panel_has_operational_contract',
    'location_observability_panels_cover_required_signals',
    'location_observability_panels_have_runbook_links',
    'location_observability_panel_blocks_production',
    'location_observability_dashboard_blocks_production',
    'location_observability_dashboard_contract_covers_panels_alerts_runbook_and_routes',
    'panel_key',
    'panel_name',
    'metric_source',
    'alert_threshold',
    'slow_route_signal',
    'error_signal',
    'runbook_section',
    'production_blocker',
    'route_impact'
) + $Controls + $Signals + $StableErrors

$DocTerms = @(
    'Location Observability Dashboard',
    'Define where location metrics, alerts, errors, and slow route signals are viewed',
    'Include list latency, detail latency, mutation failures, geocode failures, geofence failures, duplicate detections, import failures, and export failures',
    'Link dashboard panels to runbook sections',
    'Treat missing observability dashboard as a production blocker',
    'scripts/locations-observability-dashboard-check.ps1',
    'Locations observability dashboard contract passed.'
) + $Controls + $Signals + $StableErrors

$RouteTerms = @(
    'Location observability dashboard is documented in `docs/locations-observability-dashboard.md`',
    'scripts/locations-observability-dashboard-check.ps1',
    'LocationObservabilityDashboardPolicy',
    'LocationObservabilityDashboardPanel',
    'location_observability_dashboard_policies',
    'location_observability_dashboard_panels',
    'location_observability_dashboard_rows',
    'Define where location metrics, alerts, errors, and slow route signals are viewed',
    'Include list latency, detail latency, mutation failures, geocode failures, geofence failures, duplicate detections, import failures, and export failures',
    'Link dashboard panels to runbook sections',
    'Treat missing observability dashboard as a production blocker',
    'Locations observability dashboard contract passed.'
) + $Controls + $Signals + $StableErrors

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

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location observability dashboard source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location observability dashboard documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location observability dashboard route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location observability dashboard is documented[\s\S]*?This location observability dashboard pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location observability dashboard route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location observability dashboard route inventory entry: $Route" }
}

Write-Output "Locations observability dashboard contract passed; route_count=$($LocationRoutes.Count)"
