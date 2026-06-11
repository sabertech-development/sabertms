$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-production-signoff-checklist.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_production_signoff_required_roles',
    'shipper_production_signoff_evidence_packet',
    'shipper_production_signoff_evidence_store',
    'shipper_production_signoff_release_block',
    'shipper_production_signoff_route_impact'
)

$roles = @(
    'engineering signoff',
    'dispatch signoff',
    'customer operations signoff',
    'carrier operations signoff',
    'warehouse operations signoff',
    'compliance signoff',
    'QA signoff',
    'DevOps signoff'
)

$evidence = @(
    'tests',
    'route docs',
    'migrations',
    'smoke checks',
    'monitoring',
    'audit',
    'permissions',
    'EDI/API mapping',
    'rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete'
)

$sourceTerms = @(
    'ShipperProductionSignoffPolicy',
    'ShipperProductionSignoffChecklistItem',
    'shipper_production_signoff_policies',
    'shipper_production_signoff_checklist',
    'shipper_production_signoff_rows',
    'shipper_production_signoff_blocks_release',
    'shipper_production_signoff_contract_requires_roles_evidence_storage_and_release_block',
    'signoff_key',
    'signoff_role',
    'accountable_owner',
    'required_when',
    'required_evidence',
    'stores_evidence',
    'release_blocker',
    'route_impact',
    'stable_error',
    'audit_operation',
    'shipper_production_signoff_missing',
    'shipper_production_signoff_evidence_missing',
    'shipper_production_signoff_store_missing',
    'shipper_production_signoff_incomplete',
    'shipper_production_signoff_route_impact_missing',
    'Shippers production signoff contract passed.'
) + $controls + $roles + $evidence

$docTerms = @(
    'Shipper Production Signoff Checklist',
    'Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable',
    'Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete',
    'shipper_production_signoff_missing',
    'shipper_production_signoff_evidence_missing',
    'shipper_production_signoff_store_missing',
    'shipper_production_signoff_incomplete',
    'shipper_production_signoff_route_impact_missing',
    'docs/shippers-production-signoff-checklist.md',
    'scripts/shippers-production-signoff-check.ps1',
    'Shippers production signoff contract passed.'
) + $controls + $roles + $evidence

$routeTerms = @(
    'Shipper production signoff checklist is documented in `docs/shippers-production-signoff-checklist.md`',
    'scripts/shippers-production-signoff-check.ps1',
    'ShipperProductionSignoffPolicy',
    'shipper_production_signoff_policies',
    'Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable',
    'Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness',
    'Store signoff evidence',
    'Block release when signoff is incomplete',
    'Shippers production signoff contract passed.'
) + $controls + $roles + $evidence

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing shipper production signoff source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper production signoff documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper production signoff route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper production signoff checklist is documented[\s\S]*?This production signoff pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper production signoff route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper production signoff route inventory entry: $route" } }

Write-Output 'Shippers production signoff contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
