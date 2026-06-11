$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-observability-dashboard.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_observability_dashboard_panels',
    'shipper_observability_metric_alert_contract',
    'shipper_observability_slow_route_signal',
    'shipper_observability_runbook_link',
    'shipper_observability_release_blocker',
    'shipper_observability_route_impact'
)

$panels = @(
    'list latency',
    'detail latency',
    'mutation failures',
    'import failures',
    'export failures',
    'duplicate detections',
    'pickup rule blockers',
    'EDI/API mapping failures',
    'data quality issues'
)

$terms = @(
    'ShipperObservabilityDashboardPolicy',
    'ShipperObservabilityDashboardPanel',
    'shipper_observability_dashboard_policies',
    'shipper_observability_dashboard_rows',
    'shipper_observability_panel_has_operational_contract',
    'shipper_observability_panel_blocks_release',
    'panel_key',
    'panel_name',
    'metric_source',
    'alert_threshold',
    'slow_route_signal',
    'error_signal',
    'runbook_section',
    'release_blocker',
    'route_impact',
    'shipper_observability_dashboard_missing',
    'shipper_observability_metric_missing',
    'shipper_observability_alert_missing',
    'shipper_observability_runbook_missing',
    'shipper_observability_release_blocker_missing',
    'shipper_observability_route_impact_missing',
    'docs/shippers-observability-dashboard.md',
    'scripts/shippers-observability-check.ps1',
    'Shippers observability dashboard contract passed.'
) + $controls + $panels

$docTerms = @(
    'Define where shipper metrics, alerts, errors, and slow route signals are viewed',
    'Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues',
    'Link dashboard panels to runbook sections',
    'Treat missing observability dashboard as a production blocker'
) + $terms

$routeTerms = @(
    'Shipper observability dashboard is documented in `docs/shippers-observability-dashboard.md`',
    'scripts/shippers-observability-check.ps1',
    'ShipperObservabilityDashboardPolicy',
    'shipper_observability_dashboard_policies',
    'Define where shipper metrics, alerts, errors, and slow route signals are viewed',
    'Include list latency, detail latency, mutation failures, import failures, export failures, duplicate detections, pickup rule blockers, EDI/API mapping failures, and data quality issues',
    'Link dashboard panels to runbook sections',
    'Treat missing observability dashboard as a production blocker'
) + $terms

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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper observability source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper observability documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper observability route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper observability dashboard is documented[\s\S]*?This observability dashboard pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper observability dashboard route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper observability route inventory entry: $route" } }

Write-Output 'Shippers observability dashboard contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
