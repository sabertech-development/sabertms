$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-data-ownership-labels.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_data_ownership_section_labels',
    'shipper_data_ownership_accountable_owner',
    'shipper_data_ownership_task_approval_routing',
    'shipper_data_ownership_data_quality_audit',
    'shipper_data_ownership_inspector_visibility',
    'shipper_data_ownership_route_impact'
)

$sections = @(
    'profile',
    'contacts',
    'pickup locations',
    'pickup rules',
    'access rules',
    'commodity rules',
    'document requirements',
    'load defaults',
    'customer links',
    'accountable owner group',
    'tasks',
    'approvals',
    'data quality issues',
    'audit',
    'inspector',
    'owner routing'
)

$terms = @(
    'ShipperDataOwnershipLabelPolicy',
    'ShipperDataOwnershipLabel',
    'shipper_data_ownership_label_policies',
    'shipper_data_ownership_labels',
    'shipper_data_ownership_label_rows',
    'shipper_data_ownership_label_has_required_controls',
    'shipper_data_ownership_label_routes_to_owner',
    'label_key',
    'shipper_section',
    'accountable_owner_group',
    'task_routing',
    'approval_routing',
    'data_quality_routing',
    'audit_scope',
    'inspector_visibility',
    'route_impact',
    'shipper_data_ownership_label_missing',
    'shipper_data_ownership_accountable_owner_missing',
    'shipper_data_ownership_task_approval_route_missing',
    'shipper_data_ownership_data_quality_audit_missing',
    'shipper_data_ownership_inspector_missing',
    'shipper_data_ownership_route_impact_missing',
    'docs/shippers-data-ownership-labels.md',
    'scripts/shippers-data-ownership-labels-check.ps1',
    'Shippers data ownership labels contract passed.'
) + $controls + $sections

$docTerms = @(
    'Label each shipper section with accountable owner group',
    'Use ownership labels in tasks, approvals, data quality issues, and audit',
    'Show ownership in the inspector',
    'Add tests for owner routing'
) + $terms

$routeTerms = @(
    'Shipper data ownership labels are documented in `docs/shippers-data-ownership-labels.md`',
    'scripts/shippers-data-ownership-labels-check.ps1',
    'ShipperDataOwnershipLabelPolicy',
    'shipper_data_ownership_label_policies',
    'Label each shipper section with accountable owner group',
    'Use ownership labels in tasks, approvals, data quality issues, and audit',
    'Show ownership in the inspector',
    'Add tests for owner routing'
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper data ownership label source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper data ownership label documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper data ownership label route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper data ownership labels are documented[\s\S]*?This data ownership labels pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper data ownership labels route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper data ownership labels route inventory entry: $route" } }

Write-Output 'Shippers data ownership labels contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
