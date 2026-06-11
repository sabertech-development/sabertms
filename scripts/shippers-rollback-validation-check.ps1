$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-rollback-validation.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_rollback_previous_revision_read',
    'shipper_rollback_migration_notes',
    'shipper_rollback_workflow_validation',
    'shipper_rollback_evidence_packet',
    'shipper_rollback_release_blocker',
    'shipper_rollback_route_impact'
)

$workflows = @(
    'previous application revision',
    'rollback or forward-fix notes',
    'shipper list',
    'shipper detail',
    'contacts',
    'pickup locations',
    'pickup rules',
    'access rules',
    'commodity rules',
    'documents',
    'load defaults'
)

$terms = @(
    'ShipperRollbackValidationPolicy',
    'ShipperRollbackValidationCheck',
    'shipper_rollback_validation_policies',
    'shipper_rollback_validation_checks',
    'shipper_rollback_validation_rows',
    'shipper_rollback_check_has_required_evidence',
    'shipper_rollback_check_blocks_release',
    'check_key',
    'workflow',
    'previous_revision_read',
    'migration_evidence',
    'validation_steps',
    'expected_result',
    'evidence_required',
    'release_blocker',
    'route_impact',
    'shipper_rollback_previous_revision_unreadable',
    'shipper_rollback_migration_notes_missing',
    'shipper_rollback_workflow_validation_missing',
    'shipper_rollback_evidence_missing',
    'shipper_rollback_release_blocker_missing',
    'shipper_rollback_route_impact_missing',
    'docs/shippers-rollback-validation.md',
    'scripts/shippers-rollback-validation-check.ps1',
    'Shippers rollback validation contract passed.'
) + $controls + $workflows

$docTerms = @(
    'Verify previous application revision can read shipper routes after rollback',
    'Verify migrations have rollback or forward-fix notes',
    'Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback',
    'Document rollback validation evidence'
) + $terms

$routeTerms = @(
    'Shipper rollback validation is documented in `docs/shippers-rollback-validation.md`',
    'scripts/shippers-rollback-validation-check.ps1',
    'ShipperRollbackValidationPolicy',
    'shipper_rollback_validation_policies',
    'Verify previous application revision can read shipper routes after rollback',
    'Verify migrations have rollback or forward-fix notes',
    'Verify shipper list, detail, contacts, pickup locations, pickup rules, access rules, commodity rules, documents, and load defaults after rollback',
    'Document rollback validation evidence'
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper rollback source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper rollback documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper rollback route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper rollback validation is documented[\s\S]*?This rollback validation pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper rollback validation route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper rollback route inventory entry: $route" } }

Write-Output 'Shippers rollback validation contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
