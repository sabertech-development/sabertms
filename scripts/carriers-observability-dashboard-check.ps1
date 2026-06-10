$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-observability-dashboard.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_observability_dashboard_surface',
    'carrier_observability_required_signals',
    'carrier_observability_runbook_links',
    'carrier_observability_production_blocker',
    'carrier_observability_route_impact'
)

$signals = @(
    'list latency',
    'detail latency',
    'mutation failures',
    'onboarding blockers',
    'compliance holds',
    'insurance holds',
    'assignment failures',
    'import failures',
    'export failures'
)

$sourceTerms = @(
    'CarrierObservabilityDashboardPolicy',
    'CarrierObservabilityDashboardPanel',
    'carrier_observability_dashboard_policies',
    'carrier_observability_dashboard_panels',
    'carrier_observability_dashboard_rows',
    'carrier_observability_panel_blocks_production',
    'carrier_observability_dashboard_contract_maps_signals_panels_runbooks_and_blockers',
    'panel_key',
    'panel_title',
    'signal_type',
    'metric_or_log',
    'alert_owner',
    'threshold',
    'viewed_in',
    'runbook_section',
    'production_blocker',
    'route_impact',
    'carrier_observability_dashboard_missing',
    'carrier_observability_signal_missing',
    'carrier_observability_runbook_link_missing',
    'carrier_observability_production_blocked',
    'carrier_observability_route_impact_missing'
) + $controls + $signals

$docTerms = @(
    'Carrier Observability Dashboard',
    'Define where carrier metrics, alerts, errors, and slow route signals are viewed',
    'Include list latency, detail latency, mutation failures, onboarding blockers, compliance holds, insurance holds, assignment failures, import failures, and export failures',
    'Link dashboard panels to runbook sections',
    'Treat missing observability dashboard as a production blocker',
    'carrier_observability_dashboard_missing',
    'carrier_observability_signal_missing',
    'carrier_observability_runbook_link_missing',
    'carrier_observability_production_blocked',
    'carrier_observability_route_impact_missing',
    'scripts/carriers-observability-dashboard-check.ps1'
) + $controls + $signals

$routeTerms = @(
    'Carrier observability dashboard is documented in `docs/carriers-observability-dashboard.md`',
    'scripts/carriers-observability-dashboard-check.ps1',
    'CarrierObservabilityDashboardPolicy',
    'carrier_observability_dashboard_policies',
    'Define where carrier metrics, alerts, errors, and slow route signals are viewed',
    'Include list latency, detail latency, mutation failures, onboarding blockers, compliance holds, insurance holds, assignment failures, import failures, and export failures',
    'Link dashboard panels to runbook sections',
    'Treat missing observability dashboard as a production blocker'
) + $controls + $signals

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier observability dashboard source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier observability dashboard documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier observability dashboard route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier observability dashboard is documented[\s\S]*?This observability dashboard pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier observability dashboard route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier observability dashboard route inventory entry: $route" } }

Write-Output "Carriers observability dashboard contract passed; route_count=$($carrierRoutes.Count)"
