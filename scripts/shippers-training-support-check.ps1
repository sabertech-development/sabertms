$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-training-support.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_training_support_operator_notes',
    'shipper_training_support_failure_states',
    'shipper_training_support_escalation_path',
    'shipper_training_support_production_focus',
    'shipper_training_support_rollout_review',
    'shipper_training_support_route_impact'
)

$workflows = @(
    'directory',
    'filters',
    'inspector',
    'linked customers',
    'pickup locations',
    'contacts',
    'pickup rules',
    'access rules',
    'commodity rules',
    'documents',
    'load defaults',
    'import',
    'export',
    'common failure states',
    'support escalation path',
    'terse and production-focused',
    'Review notes before rollout'
)

$terms = @(
    'ShipperTrainingSupportPolicy',
    'ShipperTrainingSupportNote',
    'shipper_training_support_policies',
    'shipper_training_support_notes',
    'shipper_training_support_rows',
    'shipper_training_support_note_has_required_controls',
    'shipper_training_support_note_ready_for_rollout',
    'note_key',
    'workflow',
    'operator_steps',
    'common_failure_states',
    'support_escalation_path',
    'production_note',
    'rollout_review',
    'route_impact',
    'shipper_training_support_notes_missing',
    'shipper_training_support_failure_states_missing',
    'shipper_training_support_escalation_missing',
    'shipper_training_support_production_focus_missing',
    'shipper_training_support_rollout_review_missing',
    'shipper_training_support_route_impact_missing',
    'docs/shippers-training-support.md',
    'scripts/shippers-training-support-check.ps1',
    'Shippers training support contract passed.'
) + $controls + $workflows

$docTerms = @(
    'Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export',
    'Include common failure states and support escalation path',
    'Keep notes terse and production-focused',
    'Review notes before rollout'
) + $terms

$routeTerms = @(
    'Shipper training support is documented in `docs/shippers-training-support.md`',
    'scripts/shippers-training-support-check.ps1',
    'ShipperTrainingSupportPolicy',
    'shipper_training_support_policies',
    'Document how operators use directory, filters, inspector, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, and export',
    'Include common failure states and support escalation path',
    'Keep notes terse and production-focused',
    'Review notes before rollout'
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper training support source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper training support documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper training support route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper training support is documented[\s\S]*?This training support pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper training support route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper training support route inventory entry: $route" } }

Write-Output 'Shippers training support contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
