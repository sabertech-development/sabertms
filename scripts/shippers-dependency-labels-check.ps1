$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-dependency-labels.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_dependency_label_map',
    'shipper_dependency_label_prerequisite_block',
    'shipper_dependency_label_implementation_sequence',
    'shipper_dependency_label_map_current',
    'shipper_dependency_label_route_impact'
)

$dependencyLabels = @(
    'depends on: shipper migrations',
    'depends on: shipper API routes',
    'depends on: shipper frontend views',
    'depends on: pickup rules',
    'depends on: access rules',
    'depends on: document requirements',
    'depends on: load defaults',
    'depends on: EDI/API mapping',
    'depends on: shipper permissions',
    'depends on: shipper monitoring'
)

$sourceTerms = @(
    'ShipperDependencyLabelPolicy',
    'ShipperDependencyLabel',
    'shipper_dependency_label_policies',
    'shipper_dependency_labels',
    'shipper_dependency_label_rows',
    'shipper_dependency_label_blocks_completion',
    'shipper_dependency_labels_contract_blocks_incomplete_prerequisites_and_sequences_work',
    'dependency_key',
    'dependency_label',
    'dependency_category',
    'prerequisite_scope',
    'dependent_scope',
    'blocked_when',
    'sequencing_rule',
    'owner_label',
    'review_trigger',
    'route_impact',
    'stable_error',
    'audit_operation',
    'shipper_dependency_label_missing',
    'shipper_dependency_prerequisite_incomplete',
    'shipper_dependency_sequence_violation',
    'shipper_dependency_map_stale',
    'shipper_dependency_route_impact_missing'
) + $controls + $dependencyLabels

$docTerms = @(
    'Shipper Dependency Labels',
    'Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring',
    'Block tasks whose prerequisites are incomplete',
    'Use labels during implementation sequencing',
    'Keep dependency map current',
    'shipper_dependency_label_missing',
    'shipper_dependency_prerequisite_incomplete',
    'shipper_dependency_sequence_violation',
    'shipper_dependency_map_stale',
    'shipper_dependency_route_impact_missing',
    'scripts/shippers-dependency-labels-check.ps1',
    'Shippers dependency labels contract passed.'
) + $controls + $dependencyLabels

$routeTerms = @(
    'Shipper dependency labels are documented in `docs/shippers-dependency-labels.md`',
    'scripts/shippers-dependency-labels-check.ps1',
    'ShipperDependencyLabelPolicy',
    'shipper_dependency_label_policies',
    'Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring',
    'Block tasks whose prerequisites are incomplete',
    'Use labels during implementation sequencing',
    'Keep dependency map current',
    'Shippers dependency labels contract passed.'
) + $controls + $dependencyLabels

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing shipper dependency labels source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper dependency labels documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper dependency labels route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper dependency labels are documented[\s\S]*?This dependency labels pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper dependency labels route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper dependency labels route inventory entry: $route" } }

Write-Output 'Shippers dependency labels contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
