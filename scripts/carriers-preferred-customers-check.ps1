$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-preferred-customers.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_preferred_customer_store',
    'carrier_preferred_customer_assignment_surface',
    'carrier_preferred_customer_lane_planning',
    'carrier_preferred_customer_capacity_planning',
    'carrier_preferred_customer_audit'
)

$sourceTerms = @(
    'CarrierPreferredCustomerPolicy',
    'CarrierPreferredCustomer',
    'carrier_preferred_customer_policies',
    'carrier_preferred_customer_assignment_notes',
    'carrier_preferred_customer_rows',
    'customer_id',
    'customer_name',
    'preference_state',
    'customer_specific_notes',
    'lane_planning_notes',
    'capacity_planning_notes',
    'effective_at',
    'expiration_at',
    'assignment_priority',
    'stable_error',
    'audit_operation',
    'carrier_preferred_customers_contract_stores_surfaces_links_and_audits'
) + $controls

$docTerms = @(
    'Carrier Preferred Customers',
    'Store preferred customers and customer-specific notes',
    'Surface preferences during carrier assignment',
    'Link preferences to lane and capacity planning',
    'Audit preference changes',
    'carrier_preferred_customer_update_failed',
    'carrier_preferred_customer_assignment_context_missing',
    'carrier_preferred_customer_lane_capacity_context_missing',
    'carrier_preferred_customer_audit_failed',
    'scripts/carriers-preferred-customers-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier preferred customers are documented in `docs/carriers-preferred-customers.md`',
    'scripts/carriers-preferred-customers-check.ps1',
    'CarrierPreferredCustomerPolicy',
    'carrier_preferred_customer_policies',
    'Store preferred customers and customer-specific notes',
    'Surface preferences during carrier assignment',
    'Link preferences to lane and capacity planning',
    'Audit preference changes'
) + $controls

$carrierRoutes = @(
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    'GET /api/carriers',
    'GET /api/carriers/export',
    'POST /api/carriers',
    'POST /api/carriers/import',
    'POST /api/carriers/import/validate',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'POST /api/carriers/:id/contacts',
    'PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents',
    'POST /api/carriers/:id/documents',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/authority',
    'PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes',
    'POST /api/carriers/:id/lanes',
    'PATCH /api/carriers/:id/lanes/:lane_id',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/:id/packet',
    'PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding',
    'POST /api/carriers/:id/onboarding/actions',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history',
    'GET /api/carriers/:id/tender-history',
    'GET /api/carriers/:id/communication-history',
    'GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents',
    'PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) {
    if (-not $source.Contains($term)) { throw "Missing carrier preferred customer source term: $term" }
}
foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) { throw "Missing carrier preferred customer documentation term: $term" }
}
foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) { throw "Missing carrier preferred customer route documentation term: $term" }
}

$routeSection = [regex]::Match($routes, 'Carrier preferred customers are documented[\s\S]*?This preferred customers pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing carrier preferred customer route documentation section.'
}

foreach ($route in $carrierRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing carrier preferred customer route inventory entry: $route"
    }
}

Write-Output "Carriers preferred customers contract passed; route_count=$($carrierRoutes.Count)"
