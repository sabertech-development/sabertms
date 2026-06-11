$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-final-production-ready.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_final_production_ready_checklist',
    'shipper_final_production_ready_required_scope',
    'shipper_final_production_ready_release_blocker',
    'shipper_final_production_ready_signoff_evidence',
    'shipper_final_production_ready_no_demo_data',
    'shipper_final_production_ready_route_impact'
)

$areas = @(
    'implemented routes',
    'tests',
    'migrations',
    'route docs',
    'permissions',
    'audit',
    'monitoring',
    'rollback',
    'pickup rule behavior',
    'EDI/API mapping',
    'privacy review',
    'QA',
    'signoff',
    'no demo data',
    'complete production-ready checklist',
    'Block production release',
    'Store final signoff evidence'
)

$terms = @(
    'ShipperFinalProductionReadyPolicy',
    'ShipperFinalProductionReadyChecklistItem',
    'shipper_final_production_ready_policies',
    'shipper_final_production_ready_items',
    'shipper_final_production_ready_rows',
    'shipper_final_production_ready_item_has_required_controls',
    'shipper_final_production_ready_item_blocks_release',
    'ready_key',
    'checklist_area',
    'required_evidence',
    'release_blocker',
    'signoff_evidence',
    'route_impact',
    'shipper_final_production_ready_checklist_missing',
    'shipper_final_production_ready_required_scope_missing',
    'shipper_final_production_ready_release_blocker_missing',
    'shipper_final_production_ready_signoff_evidence_missing',
    'shipper_final_production_ready_demo_data_present',
    'shipper_final_production_ready_route_impact_missing',
    'docs/shippers-final-production-ready.md',
    'scripts/shippers-final-production-ready-check.ps1',
    'Shippers final production ready contract passed.'
) + $controls + $areas

$docTerms = @(
    'Define the complete production-ready checklist for the Shippers tab',
    'Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data',
    'Block production release until every required item is complete',
    'Store final signoff evidence'
) + $terms

$routeTerms = @(
    'Shipper final production ready is documented in `docs/shippers-final-production-ready.md`',
    'scripts/shippers-final-production-ready-check.ps1',
    'ShipperFinalProductionReadyPolicy',
    'shipper_final_production_ready_policies',
    'Define the complete production-ready checklist for the Shippers tab',
    'Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, pickup rule behavior, EDI/API mapping, privacy review, QA, signoff, and no demo data',
    'Block production release until every required item is complete',
    'Store final signoff evidence'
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper final production ready source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper final production ready documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper final production ready route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper final production ready is documented[\s\S]*?This final production ready pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper final production ready route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper final production ready route inventory entry: $route" } }

Write-Output 'Shippers final production ready contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
