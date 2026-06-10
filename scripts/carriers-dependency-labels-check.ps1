$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-dependency-labels.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_dependency_label_map',
    'carrier_dependency_label_prerequisite_block',
    'carrier_dependency_label_implementation_sequence',
    'carrier_dependency_label_map_current',
    'carrier_dependency_label_route_impact'
)

$dependencyLabels = @(
    'depends on: carrier migrations',
    'depends on: carrier API routes',
    'depends on: carrier frontend views',
    'depends on: compliance verification',
    'depends on: insurance verification',
    'depends on: carrier payment profile',
    'depends on: carrier documents',
    'depends on: carrier permissions',
    'depends on: carrier monitoring'
)

$sourceTerms = @(
    'CarrierDependencyLabelPolicy',
    'CarrierDependencyLabel',
    'carrier_dependency_label_policies',
    'carrier_dependency_labels',
    'carrier_dependency_label_rows',
    'carrier_dependency_label_blocks_completion',
    'carrier_dependency_labels_contract_blocks_incomplete_prerequisites_and_sequences_work',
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
    'carrier_dependency_label_missing',
    'carrier_dependency_prerequisite_incomplete',
    'carrier_dependency_sequence_violation',
    'carrier_dependency_map_stale',
    'carrier_dependency_route_impact_missing'
) + $controls + $dependencyLabels

$docTerms = @(
    'Carrier Dependency Labels',
    'Record dependencies between migrations, API routes, frontend views, compliance verification, insurance verification, payment profile, documents, permissions, and monitoring',
    'Block tasks whose prerequisites are incomplete',
    'Use labels during implementation sequencing',
    'Keep dependency map current',
    'carrier_dependency_label_missing',
    'carrier_dependency_prerequisite_incomplete',
    'carrier_dependency_sequence_violation',
    'carrier_dependency_map_stale',
    'carrier_dependency_route_impact_missing',
    'scripts/carriers-dependency-labels-check.ps1'
) + $controls + $dependencyLabels

$routeTerms = @(
    'Carrier dependency labels are documented in `docs/carriers-dependency-labels.md`',
    'scripts/carriers-dependency-labels-check.ps1',
    'CarrierDependencyLabelPolicy',
    'carrier_dependency_label_policies',
    'Record dependencies between migrations, API routes, frontend views, compliance verification, insurance verification, payment profile, documents, permissions, and monitoring',
    'Block tasks whose prerequisites are incomplete',
    'Use labels during implementation sequencing',
    'Keep dependency map current'
) + $controls + $dependencyLabels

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier dependency labels source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier dependency labels documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier dependency labels route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier dependency labels are documented[\s\S]*?This dependency labels pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier dependency labels route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier dependency labels route inventory entry: $route" } }

Write-Output "Carriers dependency labels contract passed; route_count=$($carrierRoutes.Count)"
