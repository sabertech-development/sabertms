$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-stale-data-review.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_stale_data_review_policy',
    'shipper_stale_data_review_owner_routing',
    'shipper_stale_data_review_completion_tracking',
    'shipper_stale_data_review_next_review_date',
    'shipper_stale_data_review_audit_outcome',
    'shipper_stale_data_review_route_impact'
)

$areas = @(
    'profile',
    'contacts',
    'pickup locations',
    'pickup rules',
    'access rules',
    'commodity rules',
    'document requirements',
    'load defaults',
    'customer links',
    'reviewed within policy',
    'shipper owners',
    'review completion',
    'next review date',
    'Audit review outcomes'
)

$terms = @(
    'ShipperStaleDataReviewPolicy',
    'ShipperStaleDataReviewCheck',
    'shipper_stale_data_review_policies',
    'shipper_stale_data_review_checks',
    'shipper_stale_data_review_rows',
    'shipper_stale_data_review_check_has_required_controls',
    'shipper_stale_data_review_check_tracks_completion',
    'review_key',
    'review_area',
    'review_policy',
    'owner_route',
    'completion_tracking',
    'next_review_date_rule',
    'audit_outcome',
    'route_impact',
    'shipper_stale_data_review_policy_missing',
    'shipper_stale_data_review_owner_missing',
    'shipper_stale_data_review_completion_missing',
    'shipper_stale_data_review_next_date_missing',
    'shipper_stale_data_review_audit_missing',
    'shipper_stale_data_review_route_impact_missing',
    'docs/shippers-stale-data-review.md',
    'scripts/shippers-stale-data-review-check.ps1',
    'Shippers stale data review contract passed.'
) + $controls + $areas

$docTerms = @(
    'Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy',
    'Route stale data reviews to shipper owners',
    'Track review completion and next review date',
    'Audit review outcomes'
) + $terms

$routeTerms = @(
    'Shipper stale data review is documented in `docs/shippers-stale-data-review.md`',
    'scripts/shippers-stale-data-review-check.ps1',
    'ShipperStaleDataReviewPolicy',
    'shipper_stale_data_review_policies',
    'Flag shippers whose profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, or customer links have not been reviewed within policy',
    'Route stale data reviews to shipper owners',
    'Track review completion and next review date',
    'Audit review outcomes'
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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper stale data review source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper stale data review documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper stale data review route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper stale data review is documented[\s\S]*?This stale data review pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper stale data review route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper stale data review route inventory entry: $route" } }

Write-Output 'Shippers stale data review contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
